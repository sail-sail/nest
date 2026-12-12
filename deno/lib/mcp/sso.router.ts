// 工作台单点登录
//
// 背景：桌面客户端里 MCP 登录发生在系统浏览器，工作台 iframe 跑在宿主自己的浏览器
// 上下文，两边的 localStorage 互不相通，所以同事要拿同一套账号密码登录两次。
//
// 做法：
//   1. 客户端拿 MCP access_token（不透明的 `mcp_at_...`）调 `POST /sso/ticket`，
//      换一张 2 分钟的票据。票据是 JWT，但只当短票用，不等于 web 登录态。
//   2. iframe 打开 `GET /sso?ticket=...`，这个页面与工作台同源，在自己人手里把登录态
//      写进 localStorage，再跳回工作台。工作台从第一帧就是已登录状态。
//
// 为什么不把正式 JWT 直接拼进 URL：票据 2 分钟过期、拒绝"有效期过长的票"，
// 泄漏窗口远小于一张正式 token，而且能随时改落地页逻辑而不动客户端。

import {
  Router,
  type Context as OakContext,
} from "@oak/oak";

import {
  createToken,
  createTokenWithTimeout,
  verifyToken,
} from "/lib/auth/auth.service.ts";

import type {
  AuthModel,
} from "/lib/auth/auth.constants.ts";

import {
  oauthStore,
} from "./oauth_store.ts";

/// 票据有效期：够客户端打开 iframe 即可，越短越好
const SSO_TICKET_TTL_SECONDS = 120;

/// 票据允许的最大剩余有效期。超过这个数说明有人把正式 token 当票塞进 URL 了，直接拒
const SSO_TICKET_MAX_AHEAD_SECONDS = 300;

const router = new Router();

router.options("/sso/ticket", async function(ctx) {
  ctx.response.status = 204;
  applyCorsHeaders(ctx.response.headers, ctx.request.headers.get("origin"));
});

/// 用 MCP access_token 换一张工作台票据
router.post("/sso/ticket", async function(ctx) {
  await ssoTicket(ctx);
});

router.options("/sso", async function(ctx) {
  ctx.response.status = 204;
  applyCorsHeaders(ctx.response.headers, ctx.request.headers.get("origin"));
});

/// 落地页：校验票据 → 重签正式登录态 → 写 localStorage → 跳回工作台
router.get("/sso", async function(ctx) {
  await ssoPage(ctx);
});

async function ssoTicket(ctx: OakContext) {
  const origin = ctx.request.headers.get("origin");
  const accessToken = extractBearerToken(ctx.request.headers.get("authorization"));
  if (!accessToken) {
    respondJson(ctx, 401, { message: "缺少 authorization token" }, origin);
    return;
  }
  let session;
  try {
    session = await oauthStore.findSessionByAccessToken(accessToken);
  } catch (err) {
    respondJson(ctx, 500, { message: `读取 oauth session 失败: ${ asErrorMessage(err) }` }, origin);
    return;
  }
  if (!session) {
    respondJson(ctx, 401, { message: "oauth token 无效或已过期" }, origin);
    return;
  }

  // 票据里带着签发时的 auth_model（用户/租户/组织/姓名），只是把 exp 压短
  const ticketModel: AuthModel = {
    ...session.authModel,
    exp: Math.floor(Date.now() / 1000) + SSO_TICKET_TTL_SECONDS,
  };
  let ticket: string;
  try {
    ticket = (await createTokenWithTimeout(ticketModel, SSO_TICKET_TTL_SECONDS)).authorization;
  } catch (err) {
    respondJson(ctx, 500, { message: `票据签发失败: ${ asErrorMessage(err) }` }, origin);
    return;
  }
  respondJson(ctx, 200, { ticket, expiresIn: SSO_TICKET_TTL_SECONDS }, origin);
}

async function ssoPage(ctx: OakContext) {
  const searchParams = ctx.request.url.searchParams;
  // 出错时也要能回到工作台，所以先把目标路径算出来（失败兜底页会用到）
  const to = safeRedirectPath(searchParams.get("to"));

  const ticket = searchParams.get("ticket")?.trim();
  if (!ticket) {
    respondHtml(ctx, 400, renderSsoError(
      "无法进入工作台",
      "缺少 ticket 参数，请回到标书智能体重新打开工作台。",
      to,
    ));
    return;
  }

  let authModel: AuthModel;
  try {
    authModel = await verifyToken<AuthModel>(ticket);
  } catch (err0) {
    const { JWTExpired } = await import("jose/errors");
    if (err0 instanceof JWTExpired) {
      respondHtml(ctx, 400, renderSsoError(
        "票据已过期",
        "请回到标书智能体重新打开工作台。",
        to,
      ));
    } else {
      respondHtml(ctx, 400, renderSsoError(
        "无法进入工作台",
        "票据无效，请回到标书智能体重新打开工作台。",
        to,
      ));
    }
    return;
  }

  const now = Math.floor(Date.now() / 1000);
  const exp = Number(authModel.exp);
  if (!(exp > 0) || exp <= now) {
    respondHtml(ctx, 400, renderSsoError(
      "票据已过期",
      "请回到标书智能体重新打开工作台。",
      to,
    ));
    return;
  }
  if (exp - now > SSO_TICKET_MAX_AHEAD_SECONDS) {
    respondHtml(ctx, 400, renderSsoError(
      "票据不合法",
      "该地址不是工作台票据。请回到标书智能体重新打开工作台。",
      to,
    ));
    return;
  }

  // 重签正式登录态：有效期回到 server_tokentimeout，票据里的 exp 不能带过去
  const nextModel: AuthModel = {
    ...authModel,
  };
  delete nextModel.exp;
  delete nextModel.iat;
  let authorization: string;
  try {
    authorization = (await createToken(nextModel)).authorization;
  } catch (err) {
    respondHtml(ctx, 500, renderSsoError(
      "无法进入工作台",
      `登录态签发失败: ${ asErrorMessage(err) }`,
      to,
    ));
    return;
  }

  respondHtml(ctx, 200, renderSeedPage(authorization, nextModel, to));
}

/// 落地页失败时的兜底页：3 秒后自动回工作台（没有登录态就落到它自己的登录页）
function renderSsoError(
  title: string,
  message: string,
  to: string,
) {
  const target = jsonForScript(to);
  return `<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>${ escapeHtml(title) }</title>
<style>
body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;padding:24px;background:#f4f1eb;font-family:"Segoe UI","PingFang SC",sans-serif;color:#1f1a15}
main{max-width:560px;background:#fff;border:1px solid #d8ccb8;border-radius:24px;padding:28px 30px;box-shadow:0 20px 60px rgba(78,52,27,.08)}
h1{margin:0 0 12px;font-size:22px}
p{margin:0 0 8px;color:#675c52;line-height:1.7}
small{color:#8b8175}
</style>
</head>
<body>
<main>
<h1>${ escapeHtml(title) }</h1>
<p>${ escapeHtml(message) }</p>
<p><small>3 秒后自动返回工作台。</small></p>
</main>
<script>
setTimeout(function () { location.replace(${ target }); }, 3000);
</script>
</body>
</html>`;
}

/// 只接受站内相对路径，别把落地页变成开放跳转
function safeRedirectPath(raw: string | null) {
  const value = (raw || "").trim();
  const allowed = value.startsWith("/")
    && !value.startsWith("//")
    && !value.includes("\\")
    && value.length <= 512
    && !/\s/.test(value);
  return allowed ? value : "/";
}

/// 把登录态写进 localStorage 的落地页
///
/// 这五个 key 是 pc 端 `useStorage` 的存储键（`pc/src/store/usr.ts`），
/// `pc/src/layout/Login.vue` 登录成功后做的也是同样五个赋值：写完之后工作台就是已登录。
/// `useStorage` 的默认值是空串，走的是 string 序列化，所以这里写**裸串**，不能 JSON.stringify。
function renderSeedPage(
  authorization: string,
  authModel: AuthModel,
  to: string,
) {
  // username 是后加到 AuthModel 上的可选字段（旧 token 没有），用 lbl 兜底
  const username = authModel.username || authModel.lbl || "";
  // JSON 是 JS 的子集，直接内联；把 `<` 转义掉，避免用户名里出现 </script> 截断脚本块
  const state = jsonForScript({
    authorization,
    usr_id: authModel.id,
    username,
    tenant_id: authModel.tenant_id,
    lang: authModel.lang || "",
  });
  const target = jsonForScript(to);
  return `<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>正在进入工作台</title>
<style>
body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;padding:24px;background:#f4f1eb;font-family:"Segoe UI","PingFang SC",sans-serif;color:#1f1a15}
main{max-width:560px;background:#fff;border:1px solid #d8ccb8;border-radius:24px;padding:28px 30px;box-shadow:0 20px 60px rgba(78,52,27,.08)}
h1{margin:0 0 12px;font-size:22px}
p{margin:0;color:#675c52;line-height:1.7}
</style>
</head>
<body>
<main>
<h1>正在进入工作台</h1>
<p id="hint">正在同步登录状态……</p>
</main>
<script>
(function () {
  var state = ${ state };
  var target = ${ target };
  try {
    localStorage.setItem("store.usr.authorization", state.authorization);
    localStorage.setItem("store.usr.usr_id", state.usr_id);
    localStorage.setItem("store.usr.username", state.username);
    localStorage.setItem("store.usr.tenant_id", state.tenant_id);
    localStorage.setItem("store.usr.lang", state.lang);
    localStorage.removeItem("store.usr.loginInfo");
    try { history.replaceState(null, "", "/"); } catch (e) {}
    location.replace(target);
  } catch (err) {
    document.getElementById("hint").textContent =
      "写入登录状态失败：" + err + "，请回到标书智能体重试。";
  }
})();
</script>
</body>
</html>`;
}

function respondJson(
  ctx: OakContext,
  status: number,
  payload: Record<string, unknown>,
  origin: string | null,
) {
  ctx.response.status = status;
  ctx.response.headers.set("cache-control", "no-store");
  applyCorsHeaders(ctx.response.headers, origin);
  ctx.response.body = payload;
}

function respondHtml(
  ctx: OakContext,
  status: number,
  html: string,
) {
  ctx.response.status = status;
  ctx.response.headers.set("cache-control", "no-store, must-revalidate");
  ctx.response.type = "text/html; charset=utf-8";
  ctx.response.body = html;
}

function applyCorsHeaders(
  headers: Headers,
  origin: string | null,
) {
  headers.set("access-control-allow-origin", origin || "*");
  headers.set("access-control-allow-methods", "GET, POST, OPTIONS");
  headers.set("access-control-allow-headers", "Content-Type, Authorization");
  headers.set("access-control-expose-headers", "Authorization");
}

/// 从 `Authorization: Bearer xxx` 里取 token
function extractBearerToken(header: string | null) {
  if (!header) {
    return undefined;
  }
  const [ authType, token ] = header.split(" ");
  if (authType?.toLowerCase() !== "bearer" || !token) {
    return undefined;
  }
  return token.trim() || undefined;
}

function jsonForScript(
  value: unknown,
) {
  return JSON.stringify(value).replaceAll("<", "\\u003c");
}

function escapeHtml(
  value: string,
) {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function asErrorMessage(
  err: unknown,
) {
  if (err instanceof Error) {
    return err.message;
  }
  if (typeof err === "string") {
    return err;
  }
  return String(err);
}

export default router;
