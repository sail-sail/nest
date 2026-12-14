import { ElMessage } from "element-plus";

import useIndexStore from "../store/index.ts";
import useTabsStore from "../store/tabs.ts";
import useUsrStore from "../store/usr.ts";

import {
  wxwGetAppid,
  wxwLoginByCode,
} from "@/layout/Api";

import {
  createWWLoginPanel as createWWLoginPanelFromWxWorkSdk,
  WWLoginRedirectType,
  WWLoginType,
} from "@wecom/jssdk";

const wxworkOAuthStateKey = "pc.wxwork.oauth2_state";

export const authExpiredEventName = "pc-auth-expired";

/// 单点登录跳转是否已经发起: token 过期时会有多个并发请求同时报错, 只允许跳一次
let ssoRedirecting = false;

export function notifyAuthExpired() {
  if (typeof window === "undefined") {
    return;
  }
  // 地址栏还带着 code 说明正在用 code 换 token, 此时再跳一次会把刚拿到的 code 作废
  const code = new URL(window.location.href).searchParams.get("code");
  if (code) {
    return;
  }
  window.dispatchEvent(new Event(authExpiredEventName));
}

export function detectWxWorkSsoEnv(userAgent = globalThis.navigator?.userAgent || "") {
  const ua = userAgent.toLowerCase();
  return ua.includes("wxwork") || ua.includes("micromessenger") || ua.includes("wechat");
}

/// 取 JWT 里的 exp(秒); 解析不出来返回 undefined
export function getAuthorizationExp(authorization: string): number | undefined {
  const payload = authorization.split(".")[1];
  if (!payload) {
    return undefined;
  }
  try {
    const base64 = payload.replace(/-/g, "+").replace(/_/g, "/");
    const padded = base64 + "=".repeat((4 - base64.length % 4) % 4);
    const json = JSON.parse(atob(padded));
    const exp = Number(json?.exp);
    return Number.isFinite(exp) && exp > 0 ? exp : undefined;
  } catch {
    return undefined;
  }
}

/// token 本身的有效期已过(留 60s 容差, 防止时钟偏差导致来回跳)
/// 注意: 后端还有 2×server_tokentimeout 的滑动宽限, 这里只用于判断"该不该重新免密登录"
export function isAuthorizationExpired(authorization: string) {
  const exp = getAuthorizationExp(authorization);
  if (!exp) {
    return true;
  }
  return exp + 60 < Date.now() / 1000;
}

export function saveWxWorkOAuthState(state: string) {
  localStorage.setItem(wxworkOAuthStateKey, state);
}

export function getWxWorkOAuthState() {
  return localStorage.getItem(wxworkOAuthStateKey);
}

export function clearWxWorkOAuthState() {
  localStorage.removeItem(wxworkOAuthStateKey);
}

export function buildWxWorkOAuthUrl(
  appid: string,
  agentid: string,
  scope: string,
  redirectUri: string,
  state: string,
) {
  const url = new URL("https://open.weixin.qq.com/connect/oauth2/authorize");
  url.searchParams.set("appid", appid);
  url.searchParams.set("redirect_uri", redirectUri);
  url.searchParams.set("response_type", "code");
  url.searchParams.set("scope", scope || "snsapi_base");
  url.searchParams.set("state", state);
  if (agentid) {
    url.searchParams.set("agentid", agentid);
  }
  url.hash = "wechat_redirect";
  return url.toString();
}

export async function initWxWorkSso() {
  const usrStore = useUsrStore();

  // 非企微/微信内置浏览器没有免密能力, 只能走账号密码登录
  if (!detectWxWorkSsoEnv(window.navigator.userAgent)) {
    return false;
  }
  // 已经有跳转在途, 别重复 replace(并发 401 会触发多次)
  if (ssoRedirecting) {
    return false;
  }
  // 还留着 token 时: 自身 exp 没过就正常进系统; 已经过了就直接清掉走免密登录。
  // 不等第一个请求失败再跳, 否则会先闪一下登录页(甚至因为没有恢复路径停在那里)。
  if (usrStore.authorization) {
    if (!isAuthorizationExpired(usrStore.authorization)) {
      return false;
    }
    usrStore.authorization = "";
  }
  const indexStore = useIndexStore();
  const tabsStore = useTabsStore();

  const href = new URL(window.location.href);
  const code = href.searchParams.get("code");
  const state = href.searchParams.get("state");
  ssoRedirecting = true;
  if (code) {
    const savedState = getWxWorkOAuthState();
    if (savedState && state && state !== savedState) {
      clearWxWorkOAuthState();
      ssoRedirecting = false;
      return false;
    }
    clearWxWorkOAuthState();
    try {
      const loginModel = await wxwLoginByCode(code, {
        notLoading: true,
        showErrMsg: false,
      });
      if (!loginModel?.authorization) {
        ssoRedirecting = false;
        return false;
      }
      usrStore.authorization = loginModel.authorization;
      usrStore.usr_id = loginModel.usr_id;
      usrStore.username = loginModel.username;
      usrStore.tenant_id = loginModel.tenant_id;
      usrStore.lang = loginModel.lang ?? "";
      tabsStore.clearKeepAliveNames();
      await indexStore.initI18nVersion();
      const nextUrl = `${ window.location.origin }${ window.location.pathname }${ window.location.hash }`;
      window.history.replaceState({}, "", nextUrl);
      window.location.reload();
      return true;
    } catch (err) {
      ssoRedirecting = false;
      ElMessage.error({
        message: err?.toString() || "企业微信登录失败",
      });
      return false;
    }
  }

  try {
    const { appid, agentid, scope } = await wxwGetAppid(window.location.host, {
      notLoading: true,
      showErrMsg: false,
    });
    const redirectUri = `${ window.location.origin }${ window.location.pathname }`;
    const oauthState = `${ Date.now() }-${ Math.random().toString(36).slice(2, 10) }`;
    saveWxWorkOAuthState(oauthState);
    const oauthUrl = buildWxWorkOAuthUrl(appid, agentid, scope || "snsapi_base", redirectUri, oauthState);
    window.location.replace(oauthUrl);
    return true;
  } catch (err) {
    ssoRedirecting = false;
    ElMessage.error({
      message: err?.toString() || "企业微信登录配置异常",
    });
    return false;
  }
}

export async function createWWLoginPanel(
  el: Element | string,
) {
  let host = window.location.host;
  let redirect_uri = `${ window.location.origin }${ window.location.pathname }`;
  const {
    appid,
    agentid,
    scope,
  } = await wxwGetAppid(
    host,
    {
      notLoading: true,
      showErrMsg: false,
    },
  );
  const wwLogin = createWWLoginPanelFromWxWorkSdk({
    el,
    params: {
      login_type: WWLoginType.corpApp,
      appid,
      agentid,
      redirect_uri,
      state: `pc`,
      redirect_type: WWLoginRedirectType.callback,
    },
    onCheckWeComLogin({ isWeComLogin }) {
      console.log(isWeComLogin)
    },
    async onLoginSuccess({ code }) {
      if (!code) {
        ElMessage.error({
          message: "企业微信登录失败",
        });
        return;
      }
      try {
        const loginModel = await wxwLoginByCode(code, {
          notLoading: true,
          showErrMsg: false,
        });
        if (!loginModel?.authorization) {
          return false;
        }
        const usrStore = useUsrStore();
        const tabsStore = useTabsStore();
        const indexStore = useIndexStore();
        usrStore.authorization = loginModel.authorization;
        usrStore.usr_id = loginModel.usr_id;
        usrStore.username = loginModel.username;
        usrStore.tenant_id = loginModel.tenant_id;
        usrStore.lang = loginModel.lang ?? "";
        tabsStore.clearKeepAliveNames();
        await indexStore.initI18nVersion();
        const nextUrl = `${ window.location.origin }${ window.location.pathname }${ window.location.hash }`;
        window.history.replaceState({}, "", nextUrl);
        window.location.reload();
        return true;
      } catch (err) {
        ElMessage.error({
          message: err?.toString() || "企业微信登录失败",
        });
        return false;
      }
    },
    onLoginFail(err) {
      ElMessage.error({
        message: err?.toString() || "企业微信登录失败",
      });
    },
  });
  return wwLogin;
}
