import { execFileSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import fs from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import SSH2Promise from "ssh2-promise";

/** 发布 agent 的 dist 产物：SSH 上传、服务器安装依赖、pm2 启动/重启。 */

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const distDir = path.join(root, "dist");
const cnfFile = path.join(root, "scripts", "publish_cnf.js");
const require = createRequire(import.meta.url);

export function log(message) {
  process.stdout.write(`[publish] ${message}\n`);
}

function indent(text, prefix = "  ") {
  return String(text)
    .split(/\r?\n/)
    .slice(0, 200)
    .map((line) => `${prefix}${line}`)
    .join("\n");
}

function shq(value) {
  return `'${String(value).replaceAll("'", `'\\''`)}'`;
}

function normalizePath(value) {
  return String(value || "").replaceAll("\\", "/").replace(/\/+$/, "");
}

// 项目是 "type": "module"，同名 .js 会被当作 ESM，直接把 CJS 配置当函数体执行
function loadCnfFile(file) {
  const code = fs.readFileSync(file, "utf8");
  if (/^\s*export\s/m.test(code)) {
    throw new Error(
      `${file} 使用了 ESM 语法，但这是 .js 配置文件，请改成 CJS 写法：exports['名称'] = { ... } 或 module.exports = { ... }`,
    );
  }

  const cnfModule = { exports: {} };
  try {
    new Function("exports", "module", "require", "__dirname", "__filename", code)(
      cnfModule.exports,
      cnfModule,
      require,
      path.dirname(file),
      file,
    );
  } catch (err) {
    throw new Error(`解析 ${file} 失败：${err.message}`);
  }
  return cnfModule.exports;
}

// build.mjs 已把 ecosystem.config.json 里的 {env} 替换成 prod
function loadEcosystemName() {
  const file = path.join(distDir, "ecosystem.config.json");
  if (!fs.existsSync(file)) {
    return "";
  }
  try {
    const ecosystem = JSON.parse(fs.readFileSync(file, "utf8"));
    return ecosystem.apps?.[0]?.name || "";
  } catch {
    return "";
  }
}

function loadTarget(key) {
  if (!fs.existsSync(cnfFile)) {
    throw new Error(
      `缺少发布配置 ${cnfFile}（该文件已加入 .gitignore，不会入库），请按下面结构自行创建：\n` +
        `exports['${key}'] = { host, port = 22, username, password | privateKey, publishPath, pm2Name? };`,
    );
  }

  const cnf = loadCnfFile(cnfFile);
  const item = cnf[key];
  if (!item) {
    throw new Error(`scripts/publish_cnf.js 中没有 "${key}" 配置，现有：${Object.keys(cnf).join(", ") || "(空)"}`);
  }

  const publishPath =
    normalizePath(item.publishPath) ||
    (item.publishBase ? normalizePath(`${item.publishBase}/${key}`) : "");
  if (!publishPath) {
    throw new Error(`"${key}" 缺少 publishPath（或 publishBase）配置`);
  }

  if (!item.host || !item.username) {
    throw new Error(`"${key}" 缺少 host / username 配置`);
  }
  if (!item.password && !item.privateKey) {
    throw new Error(`"${key}" 需要提供 password 或 privateKey`);
  }

  return {
    key,
    name: item.pm2Name || path.posix.basename(publishPath),
    ecosystemName: loadEcosystemName(),
    host: item.host,
    port: item.port || 22,
    username: item.username,
    password: item.password,
    privateKey: item.privateKey,
    passphrase: item.passphrase,
    publishPath,
    // 服务器上的依赖安装命令，可在 publish_cnf.js 里覆盖
    // --prefer-online：避免服务器上过期的 npm 元数据缓存导致刚发布的版本装不上
    installCommand:
      item.installCommand || "npm install --omit=dev --no-audit --no-fund --prefer-online",
    // 默认不停机安装：先覆盖代码、装好依赖再重启，停机只剩重启那几秒
    stopBeforeInstall: item.stopBeforeInstall === true,
  };
}

function createConnection(target) {
  const config = {
    host: target.host,
    port: target.port,
    username: target.username,
    readyTimeout: 30_000,
  };

  if (target.privateKey) {
    config.privateKey = fs.existsSync(target.privateKey)
      ? fs.readFileSync(target.privateKey)
      : target.privateKey;
    if (target.passphrase) {
      config.passphrase = target.passphrase;
    }
  } else {
    config.password = target.password;
  }

  return new SSH2Promise(config);
}

function assertDistReady() {
  for (const file of ["index.js", "package.json"]) {
    if (!fs.existsSync(path.join(distDir, file))) {
      throw new Error(`dist/${file} 不存在，请先执行构建：npm run build（或 node scripts/build.mjs）`);
    }
  }
}

// 非交互的 bash -lc 不会执行 .bashrc 里的 nvm 初始化；服务器可能只把 node 软链到
// /usr/local/bin，而 npm 留在 nvm 的 bin 目录。把当前 node 真实所在目录加入 PATH，
// 既保证 npm/npx 可用，也避免切换到与 node 不同的版本。
const remotePathBootstrap = [
  "if command -v node >/dev/null 2>&1; then",
  '  NODE_BIN="$(dirname "$(readlink -f "$(command -v node)")")"',
  '  [ -x "$NODE_BIN/npm" ] && PATH="$NODE_BIN:$PATH"',
  "fi",
  "export PATH",
].join("\n");

async function runRemote(ssh, script, label) {
  const startedAt = Date.now();
  const marker = `__PUBLISH_EXIT_${randomUUID().slice(0, 8)}__`;

  // 子 shell 里执行并把 stdout/stderr 合并、退出码打上标记，避免错误细节丢失
  let output;
  try {
    output = String(
      (await ssh.exec(`bash -lc ${shq(`( ${remotePathBootstrap}\n${script}\n) 2>&1; echo "${marker}:$?"`)}`)) ?? "",
    );
  } catch (err) {
    log(`${label} 失败：SSH 执行错误 ${String(err?.message || err).trim()}`);
    throw err;
  }

  const index = output.lastIndexOf(marker);
  if (index < 0) {
    throw new Error(`${label} 失败：没有拿到命令退出码`);
  }

  const text = output.slice(0, index).trim();
  const exitCode = Number(output.slice(index + marker.length + 1).trim());

  if (exitCode !== 0) {
    log(`${label} 失败（exit ${exitCode}）`);
    if (text) {
      log(indent(text));
    }
    const error = new Error(`${label} 失败（exit ${exitCode}）`);
    error.exitCode = exitCode;
    error.output = text;
    throw error;
  }

  log(`${label} 完成（${((Date.now() - startedAt) / 1000).toFixed(1)}s）`);
  if (text) {
    log(indent(text));
  }
  return text;
}

function packLocal(archiveFile) {
  log("本地打包 dist");
  try {
    execFileSync("tar", ["-czf", archiveFile, "-C", distDir, "."], { stdio: "inherit" });
  } catch {
    throw new Error("本地打包失败，需要系统可用的 tar 命令（Windows 10+ 自带）");
  }
  const size = fs.statSync(archiveFile).size;
  log(`打包完成 ${(size / 1024 / 1024).toFixed(2)} MB`);
}

async function uploadArchive(sftp, archiveFile, remoteFile) {
  const total = fs.statSync(archiveFile).size;
  const startedAt = Date.now();
  let lastPercent = -10;

  log(`上传压缩包 → ${remoteFile}`);
  await sftp.fastPut(archiveFile, remoteFile, {
    step: (transferred) => {
      if (!total) {
        return;
      }
      const percent = Math.floor((transferred / total) * 100);
      if (percent >= lastPercent + 10 || percent === 100) {
        lastPercent = percent;
        log(`  已上传 ${percent}%`);
      }
    },
  });
  log(`上传完成（${((Date.now() - startedAt) / 1000).toFixed(1)}s）`);
}

function pm2Names(target) {
  return [...new Set([target.name, target.ecosystemName].filter(Boolean))];
}

// 已在 pm2 中则原地重启（沿用原有配置），否则优先用服务器上已有的 ecosystem.config.json 启动
function startCommands(target) {
  const dir = shq(target.publishPath);
  const names = pm2Names(target);
  return [
    "set -e",
    `for pm2_name in ${names.map(shq).join(" ")}; do`,
    '  if pm2 describe "$pm2_name" >/dev/null 2>&1; then',
    '    pm2 restart "$pm2_name"',
    "    exit 0",
    "  fi",
    "done",
    `if [ -f ${shq(`${target.publishPath}/ecosystem.config.json`)} ]; then`,
    `  cd ${dir} && pm2 start ecosystem.config.json`,
    `elif [ -f ${shq(`${target.publishPath}/package.json`)} ]; then`,
    `  cd ${dir} && pm2 start package.json --name ${shq(target.name)}`,
    "else",
    `  echo "未找到 ${target.publishPath}/package.json，无法启动" >&2`,
    "  exit 1",
    "fi",
  ].join("\n");
}

function startScript(target) {
  const status = pm2Names(target)
    .map((name) => `pm2 describe ${shq(name)} | grep -iE 'status|restarts|pid' | head -4 || true`)
    .join("\n");
  return [startCommands(target), "sleep 2", status].join("\n");
}

function recoverScript(target) {
  return startCommands(target);
}

// 依赖升级后旧 node_modules 里的 peer 会冲突（ERESOLVE），增量安装失败时清空重装一次
function installScript(target) {
  return [
    `cd ${shq(target.publishPath)}`,
    `if ${target.installCommand}; then exit 0; fi`,
    'echo "增量安装失败，清空 node_modules 后重新安装（耗时约 1 分钟）"',
    "rm -rf node_modules package-lock.json",
    target.installCommand,
  ].join("\n");
}

function inspectScript(target) {
  return [
    `echo "主机: $(hostname)"`,
    `echo "node: $(node -v 2>/dev/null || echo 缺失)"`,
    `echo "npm: $(npm -v 2>/dev/null || echo 缺失)"`,
    `echo "pm2: $(pm2 -v 2>/dev/null || echo 缺失)"`,
    'echo "--- pm2 进程列表 ---"',
    "pm2 ls 2>/dev/null || true",
    'echo "--- 目标目录 ---"',
    `ls -ld ${shq(target.publishPath)} 2>/dev/null || echo "目标目录不存在（首次发布会自动创建）"`,
    `du -sh ${shq(target.publishPath)} 2>/dev/null || true`,
  ].join("\n");
}

export async function publish(key, { dryRun = false } = {}) {
  const target = loadTarget(key);
  const startedAt = Date.now();
  const tag = randomUUID().slice(0, 8);
  const publishPath = target.publishPath;
  const stagingDir = `${path.posix.dirname(publishPath)}/.${target.name}-staging-${tag}`;
  const remoteArchive = `${stagingDir}/upload-${tag}.tar.gz`;
  const localArchive = path.join(os.tmpdir(), `${target.name}-${tag}.tar.gz`);

  log(`目标 ${target.name}：${target.username}@${target.host}:${publishPath}`);
  if (dryRun) {
    log("dry-run：仅做连通性与环境检查，不改动服务器");
  } else {
    assertDistReady();
  }

  const ssh = createConnection(target);

  try {
    await ssh.connect();
    log("SSH 连接成功");

    if (dryRun) {
      await runRemote(ssh, inspectScript(target), "环境检查");
      return;
    }

    const sftp = ssh.sftp();

    await runRemote(ssh, `set -e\nmkdir -p ${shq(stagingDir)}`, "准备临时目录");
    packLocal(localArchive);
    await uploadArchive(sftp, localArchive, remoteArchive);

    const fileCount = await runRemote(
      ssh,
      `set -e\ntar -xzf ${shq(remoteArchive)} -C ${shq(stagingDir)}\nrm -f ${shq(remoteArchive)}\nfind ${shq(stagingDir)} -type f | wc -l`,
      "服务器解压",
    );

    let needRecover = false;
    try {
      if (target.stopBeforeInstall) {
        await runRemote(ssh, `pm2 stop ${shq(target.name)} || true`, `停止 ${target.name}`);
        needRecover = true;
      }

      await runRemote(
        ssh,
        `set -e\nmkdir -p ${shq(publishPath)}\ncp -rf ${shq(`${stagingDir}/.`)} ${shq(publishPath)}/`,
        "覆盖目标文件",
      );

      await runRemote(ssh, installScript(target), "安装依赖");

      needRecover = true;
      await runRemote(ssh, startScript(target), `启动 ${target.name}`);
      needRecover = false;
    } catch (err) {
      if (needRecover) {
        log("发布中断，尝试把进程恢复到可用状态");
        await runRemote(ssh, recoverScript(target), "恢复进程").catch((recoverError) => {
          log(`恢复失败，请手动处理：${recoverError.message}`);
        });
      }
      throw err;
    }

    await runRemote(ssh, `rm -rf ${shq(stagingDir)}`, "清理临时目录");
    log(`发布完成，共 ${fileCount.trim()} 个文件，用时 ${((Date.now() - startedAt) / 1000).toFixed(1)}s`);
  } finally {
    fs.rmSync(localArchive, { force: true });
    if (!dryRun) {
      // 失败兜底：不在服务器上留下临时目录
      await ssh.exec(`bash -lc ${shq(`rm -rf ${shq(stagingDir)}`)}`).catch(() => {});
    }
    await ssh.close().catch(() => {});
  }
}

export async function run(key) {
  if (process.env.PUBLISH_SKIP === "1") {
    log("PUBLISH_SKIP=1，跳过发布");
    return;
  }

  const dryRun = process.argv.includes("--dry-run");
  const targetKey = process.env.PUBLISH_TARGET || key;

  try {
    await publish(targetKey, { dryRun });
  } catch (err) {
    log(`发布失败：${err.message}`);
    process.exitCode = 1;
  }
}
