// npm run build -- -- uni
const child_process = require("node:child_process");
const path = require("node:path");
const minimist = require("minimist");
const dotenv = require("dotenv");
const ecosystem = require(`${ __dirname }/../../../ecosystem.config.json`);

const {
  copy,
  remove,
  mkdir,
  move,
  readFile,
  writeFile,
} = require("fs-extra");

const argv = minimist(process.argv.slice(2));

const env = argv.env || "prod";

const projectDir = path.normalize(`${ __dirname }/../../../../`);
const buildDir = path.normalize(process.cwd() + "/../build/");
// nr build-test --command uni
const commands = (argv.command || argv.c || "").split(",").filter((v) => v);

if (commands.length > 0) {
  console.log("commands", commands);
}

const projectName = ecosystem.apps[0].script.replace("./", "");

const rustDir = projectDir + "/rust";
const pcDir = projectDir + "/pc";
const nuxtDir = projectDir + "/nuxt";
const uniDir = projectDir + "/uni";

async function removeExcelTemplate() {
  console.log("removeExcelTemplate");
  await remove(`${ pcDir }/public/import_template/`);
  await remove(`${ pcDir }/public/excel_template/`);
}

async function codegen() {
  console.log("codegen");
  child_process.execSync("npm run codegen", {
    cwd: `${ projectDir }`,
    stdio: "inherit",
  });
}

async function copyEnv() {
  console.log("copyEnv");
  const ecosystemStr = await readFile(`${ rustDir }/ecosystem.config.json`, "utf8");
  const ecosystemStr2 = ecosystemStr.replaceAll("{env}", env);
  await mkdir(`${ buildDir }/rust`, { recursive: true });
  await writeFile(buildDir + "/rust/ecosystem.config.json", ecosystemStr2);
  await copy(rustDir + "/.env." + env, buildDir + "/rust/.env");
}

async function gqlgen() {
  console.log("gqlgen");
  child_process.execSync("npm run gqlgen", {
    cwd: rustDir,
    stdio: "inherit",
  });
}

async function pc() {
  console.log("pc");
  child_process.execSync(`npm run build-${ env }`, {
    cwd: pcDir,
    stdio: "inherit",
  });
  // index.html
  {
    const str = await readFile(`${ buildDir }/pc/index.html`, "utf8");
    const str2 = str.replaceAll("$__version__$", new Date().getTime().toString(16));
    await writeFile(`${ buildDir }/pc/index.html`, str2);
  }
  // ejsexcel.min.js
  await copy(`${ pcDir }/node_modules/ejsexcel-browserify/dist/ejsexcel.min.js`, `${ buildDir }/pc/ejsexcel.min.js`);
}

async function uni() {
  console.log("uni");
  child_process.execSync(`npm run build:h5-${ env }`, {
    cwd: uniDir,
    stdio: "inherit",
  });
  await mkdir(`${ buildDir }/uni`, { recursive: true });
  await remove(`${ buildDir }/uni/`);
  await copy(`${ projectDir }/uni/dist/build/h5/`, `${ buildDir }/uni/`);
}

async function nuxt() {
  console.log("nuxt");
  
  try {
    await remove(`${ buildDir }/nuxt/`);
  } catch (err) { }
  
  await mkdir(`${ buildDir }/nuxt`, { recursive: true });
  
  child_process.execSync(`npm run build-${ env }`, {
    cwd: nuxtDir,
    stdio: "inherit",
  });
  
  // Nuxt 4.7 (compatibilityVersion 5) 会把 Vue 运行时和依赖直接生成到 .output/server/node_modules,
  // 不能再删该目录或执行 npm install, 否则 chunks/_/vue-cjs.mjs 引用的 vue 文件会丢失
  await copy(`${ nuxtDir }/.output/`, `${ buildDir }/nuxt/`, {
    dereference: true,
  });
  const parsedEnv = dotenv.parse(await readFile(`${ nuxtDir }/.env.${ env }`, "utf8"));
  const ecosystemStr = await readFile(`${ nuxtDir }/ecosystem.config.json`, "utf8");
  const ecosystemStr2 = ecosystemStr
    .replaceAll("{env}", env)
    .replaceAll("{NUXT_PORT}", parsedEnv.NUXT_PORT);
  await writeFile(`${ buildDir }/nuxt/ecosystem.config.json`, ecosystemStr2);
  
}

async function widget() {
  console.log("widget");
  // 单发 widget 用: widget 由 build-widget 产出到 ../build/widget, 与 pc/rust/uni 平级
  child_process.execSync("npm run build-widget", {
    cwd: pcDir,
    stdio: "inherit",
  });
}

function docs() {
  console.log("docs");
  child_process.execSync(`npm run build-${ env }`, {
    cwd: `${ projectDir }/`,
    stdio: "inherit",
  });
}

async function compile() {
  console.log("compile");
  const cwd = `${ projectDir }/rust/`;
  let cmd = "";
  cmd += `wsl -e bash -lic `;
  cmd += `"`;
  // cmd += `export HTTPS_PROXY="http://172.18.192.1:7897" && `;
  // cmd += `rustup update`;
  // cmd += ` && rustup target add x86_64-unknown-linux-musl`;
  // cmd += ` && `;
  cmd += `cargo build --bin ${ projectName } --release --target=x86_64-unknown-linux-musl`;
  // cmd += ` && unset HTTPS_PROXY`;
  cmd += `"`;
  child_process.execSync(cmd, {
    cwd,
    stdio: "inherit",
  });
  await mkdir(`${ buildDir }/rust`, { recursive: true });
  await remove(`${ buildDir }/rust/${ projectName }`);
  await copy(`${ cwd }/target/x86_64-unknown-linux-musl/release/${ projectName }`, `${ buildDir }/rust/${ projectName }`);
}

async function publish() {
  console.log("publish");
  child_process.execSync(`npm run publish -- --env=${ env } --command=${ commands.join(",") }`, {
    cwd: `${ rustDir }/`,
    stdio: "inherit",
  });
}

(async function() {

  await remove(buildDir);
  await mkdir(buildDir, { recursive: true });
  try {
    await remove(buildDir + "/deno");
  } catch (err) {
  }
  
  await removeExcelTemplate();
  
  await codegen();
  await gqlgen();
  
  for (let i = 0; i < commands.length; i++) {
    const command = commands[i].trim();
    if (command === "rust") {
      await copyEnv();
      await compile();
    } else if (command === "pc") {
      await pc();
    } else if (command === "uni") {
      await uni();
    } else if (command === "nuxt") {
      await nuxt();
    } else if (command === "widget") {
      await widget();
    } else if (command === "docs") {
      await docs();
    }
  }
  if (commands.length === 0) {
    await copyEnv();
    await compile();
    await pc();
    await uni();
    await nuxt();
    // await docs();
  }
  await publish();
})();
