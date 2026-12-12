// deno-lint-ignore-file
/**
 * deno 开发期母进程：`npm run start`。
 *
 * 职责：
 *   1. 起 `deno run`，把 stdout/stderr 同时写终端和 `.dev/server.log`
 *      —— 后台跑/打包时终端不一定看得到，AI 更要靠日志读报错；
 *   2. 子进程退出就自动拉起（崩溃、panic、被 `/dev/restart` 结束都算），
 *      短时间内反复退避重试，避免配置错误时空转刷屏；
 *   3. 盯 `.dev/restart` 触发文件：内容一变立刻重启（不管进程还活着还是已经崩了）；
 *   4. Ctrl+C 时连子进程树一起收掉。
 *
 * 为什么用触发器文件而不只靠 HTTP：服务起不来时进程根本不存在，HTTP 端点也没了，
 * 那时候唯一还能用的入口就是文件（`npm run restart`）。
 *
 * 用法：
 *   npm run start             # 起母进程（默认带 --watch-hmr 热重载）
 *   npm run start -- --no-watch  # 关掉自动监听，只按 /dev/restart 或 npm run restart 重启
 *   npm run restart           # 只写触发文件（母进程在跑时等价于重启）
 */
const path = require("path");
const fs = require("fs");
const os = require("os");
const child_process = require("child_process");
const chokidar = require("chokidar");

const projectRoot = path.resolve(__dirname, "../..");
const devDir = path.join(projectRoot, ".dev");
const logFile = path.join(devDir, "server.log");
const triggerFile = path.join(devDir, "restart");

/** 子进程意外退出后多久重启 */
const AUTO_RESTART_DELAY_MS = 1000;
/** 触发文件轮询间隔 */
const TRIGGER_POLL_MS = 400;
/** 等进程树退出的上限 */
const KILL_TIMEOUT_MS = 8000;
/** 连续这么多次在 10s 内退出，就认为起不来，退避到 5s */
const FAST_FAIL_LIMIT = 3;
/** 文件改动合并窗口 */
const WATCH_DEBOUNCE_MS = 300;

const ANSI = /\u001b\[[0-9;]*m/g;
const watchEnabled = !process.argv.includes("--no-watch");

process.title = "deno";

fs.mkdirSync(devDir, { recursive: true });
// 上一轮残留的触发文件没有意义，启动时先清掉，否则一起来就自己重启
fs.rmSync(triggerFile, { force: true });

let child = null;
let childPid = 0;
let childStartedAt = 0;
let startCount = 0;
let fastFailStreak = 0;
let shuttingDown = false;
let restarting = false;
let queuedRestart = "";
let autoRestartTimer = null;
let killedByUs = 0;
let lastTriggerToken = "";
let stopWatch = false;
let codegenChild = null;

function stamp() {
  return new Date().toLocaleTimeString("zh-CN", { hour12: false });
}

/** 终端看得见、日志里也留一份（去掉 ANSI，方便 grep） */
function log(message) {
  const line = `[mother ${stamp()}] ${message}`;
  console.error(line);
  appendLog(line);
}

function appendLog(text) {
  try {
    fs.appendFileSync(logFile, text.endsWith("\n") ? text : `${text}\n`);
  } catch {
    /* 日志写不进去不该影响服务本身 */
  }
}

function readPort() {
  for (const file of [".env.dev", ".env"]) {
    try {
      const text = fs.readFileSync(path.join(projectRoot, file), "utf8");
      const match = text.match(/^\s*server_port\s*=\s*"?(\d+)"?/m);
      if (match) return match[1];
    } catch {
      /* 没有这个 env 文件就试下一个 */
    }
  }
  return "4001";
}

function pipeTo(stream, sink) {
  stream.setEncoding("utf8");
  stream.on("data", (chunk) => {
    sink(chunk);
    appendLog(chunk.replace(ANSI, "").replace(/[ \t]+$/gm, ""));
    if (chunk.includes("app started:")) {
      log(`服务已就绪：http://localhost:${readPort()}  （真实 pid 看 GET /dev/info）`);
    }
  });
}

function waitFor(check, timeoutMs) {
  return new Promise((resolve) => {
    if (check()) return resolve();
    const startedAt = Date.now();
    const timer = setInterval(() => {
      if (check() || Date.now() - startedAt >= timeoutMs) {
        clearInterval(timer);
        resolve();
      }
    }, 100);
  });
}

/**
 * 杀进程树而不是只杀 deno：Windows 上 `deno run` 可能带出子进程（hmr / 工具脚本），
 * 只 kill 父进程会留下端口占用，下一次启动直接 EADDRINUSE。
 */
function killTree(pid) {
  return new Promise((resolve) => {
    if (!pid) return resolve();
    if (os.platform() === "win32") {
      child_process.spawnSync("taskkill", [ "/PID", String(pid), "/T", "/F" ], { stdio: "ignore" });
      return resolve();
    }
    try {
      process.kill(pid, "SIGTERM");
    } catch {
      /* 已经没了 */
    }
    setTimeout(() => {
      try {
        process.kill(pid, "SIGKILL");
      } catch {
        /* 已经没了 */
      }
    }, 2000).unref();
    resolve();
  });
}

function start(reason) {
  const port = readPort();
  const args = [ "run" ];
  if (watchEnabled) {
    args.push("--watch-hmr");
  }
  args.push("--inspect", "-A", "--no-check", "./mod.ts");
  startCount += 1;
  log(`启动 #${startCount}（${reason}）：deno ${args.join(" ")}　→ 端口 ${port}`);
  appendLog(`\n${"=".repeat(78)}\n[mother] ${new Date().toISOString()} 启动 #${startCount}：${reason}\n${"=".repeat(78)}`);

  const spawned = child_process.spawn("deno", args, {
    cwd: projectRoot,
    env: {
      ...process.env,
      // 触发文件路径显式传下去，Rust/Deno 侧不用自己猜项目根
      DEV_RESTART_FILE: triggerFile,
    },
    stdio: [ "ignore", "pipe", "pipe" ],
    windowsHide: true,
  });
  // 抓住这一轮的对象与 pid：后面回调里不能读模块变量，否则晚到的 exit 会认错进程
  const spawnedPid = spawned.pid ?? 0;
  child = spawned;
  childPid = spawnedPid;
  childStartedAt = Date.now();

  pipeTo(spawned.stdout, (chunk) => process.stdout.write(chunk));
  pipeTo(spawned.stderr, (chunk) => process.stderr.write(chunk));

  spawned.on("error", (err) => {
    log(`无法启动 deno：${err.message}`);
  });
  spawned.on("exit", (code, signal) => onChildExit(spawned, spawnedPid, code, signal));
}

function onChildExit(spawned, pid, code, signal) {
  // 只有「当前这一轮」退出才改变状态；旧进程的迟到事件直接忽略
  if (child !== spawned) return;
  child = null;
  childPid = 0;
  if (shuttingDown) return;
  // 主动杀掉的那次退出由 restart() 自己接管，这里不再排重启
  if (pid && pid === killedByUs) {
    killedByUs = 0;
    return;
  }
  const lived = Date.now() - childStartedAt;
  fastFailStreak = lived < 10_000 ? fastFailStreak + 1 : 0;
  // 这次退出本身就是要完成的那次重启，把触发文件消费掉，
  // 免得 400ms 后的轮询又拿着同一个触发再重启一次
  fs.rmSync(triggerFile, { force: true });
  const delay = fastFailStreak >= FAST_FAIL_LIMIT ? 5000 : AUTO_RESTART_DELAY_MS;
  log(`子进程退出：code=${code} signal=${signal ?? "-"}，存活 ${Math.round(lived / 1000)}s，${delay}ms 后重启`);
  if (restarting) return;
  if (autoRestartTimer) clearTimeout(autoRestartTimer);
  autoRestartTimer = setTimeout(() => {
    autoRestartTimer = null;
    if (child || shuttingDown || restarting) return;
    stopWatch = false;
    start("自动拉起");
  }, delay);
}

async function restart(reason) {
  if (shuttingDown) return;
  // 触发文件一律消费掉，避免和"退出后自动拉起"撞成两次启动
  fs.rmSync(triggerFile, { force: true });

  if (restarting) {
    queuedRestart = reason;
    return;
  }
  restarting = true;
  if (autoRestartTimer) {
    clearTimeout(autoRestartTimer);
    autoRestartTimer = null;
  }

  if (child) {
    const pid = childPid;
    killedByUs = pid;
    log(`结束进程树 ${pid}（${reason}）`);
    await killTree(pid);
    await waitFor(() => child === null, KILL_TIMEOUT_MS);
  }

  restarting = false;
  stopWatch = false;
  start(reason);

  if (queuedRestart) {
    const next = queuedRestart;
    queuedRestart = "";
    await restart(next);
  }
}

/** 触发文件：用内容而不是 mtime 判定，NTFS 上同毫秒写入也不会漏 */
function watchTrigger() {
  setInterval(() => {
    if (shuttingDown) return;
    let token = "";
    try {
      token = fs.readFileSync(triggerFile, "utf8").trim();
    } catch {
      return;
    }
    if (!token || token === lastTriggerToken) return;
    lastTriggerToken = token;
    void restart("触发文件");
  }, TRIGGER_POLL_MS).unref();
}

function graphqlCodegen() {
  const arr = [
    "node_modules/@graphql-codegen/cli/cjs/bin.js",
    "--config",
    "./lib/script/graphql_codegen_config.ts",
    "--watch",
  ];
  console.log("node " + arr.join(" "));
  codegenChild = child_process.spawn("node", arr, {
    cwd: projectRoot,
    stdio: "ignore",
  });
}

function watchChanges() {
  const watcher = chokidar.watch(
    projectRoot,
    {
      ignored: [
        /.vscode\/.*/gm,
        /.*\/node_modules\/.*/gm,
        /.*\/package\.json$/gm,
        /.*\.xlsx$/gm,
        /.*\.test\.ts$/gm,
        /.*_test\.ts$/gm,
        /lib\/script\/.*/gm,
        /tmp\/.*/gm,
        /typings\/.*/gm,
        /.*\/types\.ts$/gm,
        /\.gitignore$/gm,
        /.*\.diff$/gm,
        /.*\.md$/gm,
        /error\.js$/gm,
        // 母进程自己的运行目录：日志/触发文件一变就会触发重启，必须排除
        /.*\/\.dev\/.*/gm,
        /.*\.log$/gm,
        /.*\.dao\.ts$/gm,
        /.*\.service\.ts$/gm,
      ],
      ignoreInitial: true,
    },
  );
  let filenames = [];
  let changeTime = null;
  const callback = function(filename) {
    if (!filename) return;
    if (!filenames.includes(filename)) {
      filenames.push(filename);
    }
    if (stopWatch) return;
    clearTimeout(changeTime);
    changeTime = setTimeout(function() {
      stopWatch = true;
      const filenames2 = [];
      const filenamesDao = [];
      for (let i = 0; i < filenames.length; i++) {
        const filename0 = filenames[i].replaceAll("\\", "/");
        if (
          filename0.endsWith(".dao.ts")
          &&
          (
            filename0.includes("/src/")
            || filename0.includes("/client/")
          )
        ) {
          filenamesDao.push(filename0);
        } else {
          filenames2.push(filename0);
        }
      }
      filenames = filenames2;
      if (filenamesDao.length > 0) {
        const arr = [
          "run",
          "-A",
          "--no-check",
          "./lib/script/hmr.ts",
        ];
        child_process.spawn("deno", arr, {
          cwd: projectRoot,
          env: {
            ...process.env,
            "hmr_filenames": filenamesDao.join(","),
          },
          stdio: [ process.stdin, process.stdout, process.stderr ],
        });
      }
      console.log(filenames.slice(0, 4).join("\n"));
      if (filenames.some((filename0) => filename0.endsWith(".graphql.ts"))) {
        graphqlCodegen();
      }
      filenames = [];
      void restart("改动文件");
    }, WATCH_DEBOUNCE_MS);
  };
  watcher.on("change", callback).on("add", callback).on("unlink", callback);
}

async function shutdown(signal) {
  if (shuttingDown) return;
  shuttingDown = true;
  log(`收到 ${signal}，停止子进程树并退出`);
  if (autoRestartTimer) clearTimeout(autoRestartTimer);
  if (codegenChild) {
    try {
      codegenChild.kill("SIGINT");
    } catch {
      /* 已经没了 */
    }
  }
  await killTree(childPid);
  process.exit(0);
}

process.on("SIGINT", () => void shutdown("SIGINT"));
process.on("SIGTERM", () => void shutdown("SIGTERM"));

log(`工作目录 ${projectRoot}`);
log(`日志 ${logFile}`);
log("重启方式：POST /dev/restart（服务在跑时），或 npm run restart（任何时候）");

graphqlCodegen();
watchTrigger();
if (watchEnabled) {
  watchChanges();
} else {
  log("已关闭文件监听（--no-watch），只按触发文件/退出重启");
}
start("首次启动");
