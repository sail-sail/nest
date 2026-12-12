// 开发期控制端点（只在非 production 环境挂载）
//
// 起服务用 `npm run start`（母进程 `lib/script/mother.js`），它负责
// `deno run`、把输出写进 `.dev/server.log`、进程退出后自动拉起。
//
// 改完代码之后：
//   1. `POST /dev/restart` —— 请求重启（先写触发文件，再退出自己）；
//   2. 轮询 `GET /dev/info`，`pid` 变了就是新进程起来了；
//   3. 起不来就看 `.dev/server.log` 里的报错。
//
// 为什么还要写触发文件：进程已经崩了 / 编译失败没起来时，HTTP 端点根本不存在，
// 只有文件这条通道还能用（`npm run restart`，或直接往 `.dev/restart` 写点内容）。

import {
  Router,
  type Context as OakContext,
} from "@oak/oak";

import {
  dirname,
  join,
} from "@std/path";

import {
  getEnv,
} from "/lib/env.ts";

/// 触发文件：母进程按内容变化判定（见 `mother.js` 的 watchTrigger）
/// 母进程会通过 `DEV_RESTART_FILE` 把绝对路径传下来；单独 `deno run` 时没有这个变量，
/// 就按启动目录（项目根）推断
const TRIGGER_FILE = ".dev/restart";

/// 重启用的退出码。母进程不依赖它（任何退出都会拉起），只用来在日志里区分"主动重启"
const EXIT_CODE_RESTART = 75;

/// 进程启动时间，`/dev/info` 用它算 uptime
const STARTED_AT_MS = Date.now();

const router = new Router();

/// 当前进程信息。AI 重启后拿它比对 `pid`，就知道服务是不是已经起来了
router.get("/dev/info", async function(ctx) {
  if (!isLoopbackRequest(ctx)) {
    respondForbidden(ctx);
    return;
  }
  respondJson(ctx, 200, {
    ok: true,
    pid: Deno.pid,
    port: await getEnv("server_port"),
    startedAtMs: STARTED_AT_MS,
    uptimeMs: Date.now() - STARTED_AT_MS,
    profile: getNodeEnv() === "production" ? "release" : "debug",
  });
});

/// 请求重启：写触发文件 → 回响应 → 稍等再退出，让响应先写完
router.post("/dev/restart", async function(ctx) {
  if (!isLoopbackRequest(ctx)) {
    respondForbidden(ctx);
    return;
  }

  const path = triggerPath();
  try {
    await Deno.mkdir(dirname(path), { recursive: true });
    await Deno.writeTextFile(path, Date.now().toString());
  } catch (err) {
    // 写不了文件不算致命：下面照样退出，母进程看到退出也会重启
    console.warn(`写重启触发文件失败: ${ asErrorMessage(err) }`);
  }

  console.warn(`dev restart requested, pid=${ Deno.pid }, exiting with ${ EXIT_CODE_RESTART }`);
  setTimeout(function() {
    Deno.exit(EXIT_CODE_RESTART);
  }, 300);

  respondJson(ctx, 200, {
    ok: true,
    pid: Deno.pid,
    message: "已请求重启，母进程会重新启动",
    info: "/dev/info",
  });
});

function triggerPath() {
  const path = Deno.env.get("DEV_RESTART_FILE")?.trim();
  if (path) {
    return path;
  }
  return join(Deno.cwd(), TRIGGER_FILE);
}

/// 只服务本机：这些端点会直接结束进程，不能被局域网里的机器碰到
function isLoopbackRequest(ctx: OakContext) {
  const ip = ctx.request.ip;
  if (!ip) {
    return false;
  }
  return ip === "::1"
    || ip === "::ffff:127.0.0.1"
    || ip.startsWith("127.");
}

function respondForbidden(ctx: OakContext) {
  respondJson(ctx, 403, {
    ok: false,
    message: "只允许本机访问",
  });
}

function respondJson(
  ctx: OakContext,
  status: number,
  payload: Record<string, unknown>,
) {
  ctx.response.status = status;
  ctx.response.headers.set("content-type", "application/json; charset=utf-8");
  ctx.response.headers.set("cache-control", "no-store");
  ctx.response.body = payload;
}

function getNodeEnv() {
  return (globalThis as {
    process?: {
      env?: {
        NODE_ENV?: string;
      };
    };
  }).process?.env?.NODE_ENV;
}

function asErrorMessage(
  err: unknown,
) {
  if (err instanceof Error) {
    return err.message;
  }
  return String(err);
}

export default router;
