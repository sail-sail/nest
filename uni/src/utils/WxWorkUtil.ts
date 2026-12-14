// #ifdef H5
import * as ww from "@wecom/jssdk"
import cfg from "./config";

import {
  wxwLoginByCode,
  wxwGetConfigSignature,
  wxwGetAgentConfigSignature,
} from "./Api";

import type {
  GetLoginInfo,
} from "#/types.ts";

let domain = "";
let appid = "";
let agentid = "";
let scope = "";

export async function wxwGetAppid(): Promise<{
  appid: string;
  agentid: string;
  scope: string;
}> {
  if (appid && agentid && domain === cfg.domain) {
    return {
      appid,
      agentid,
      scope,
    };
  }
  
  const host = cfg.domain;
  
  const res: {
    wxwGetAppid: {
      appid: string,
      agentid: string,
      scope: string,
    },
  } = await query({
    query: /* GraphQL */ `
      query($host: String!) {
        wxwGetAppid(host: $host) {
          appid
          agentid
          scope
        }
      }
    `,
    variables: {
      host,
    },
  });
  const data = res?.wxwGetAppid;
  if (!data || !data.appid || !data.agentid) {
    const err_msg = "请联系管理员配置企业微信 appid 和 agentid";
    await uni.showModal({
      content: err_msg,
      showCancel: false,
    });
    throw new Error(err_msg);
  }
  domain = host;
  appid = data.appid;
  agentid = data.agentid;
  scope = data.scope;
  return data;
}

/// 企微 OAuth 回调参数可能落在 search, 也可能落在 hash 里的 query(uni H5 是 hash 路由)
export function getWxWorkOAuthParams() {
  const url = new URL(location.href);
  const hash = url.hash || "";
  const idx = hash.indexOf("?");
  const hashPath = idx === -1 ? hash : hash.slice(0, idx);
  const hashParams = new URLSearchParams(idx === -1 ? "" : hash.slice(idx + 1));
  const code = url.searchParams.get("code") || hashParams.get("code");
  const state = url.searchParams.get("state") || hashParams.get("state");
  return {
    url,
    code,
    state,
    hashPath,
    hashParams,
  };
}

export function hasWxWorkOAuthCode() {
  return Boolean(getWxWorkOAuthParams().code);
}

const wxworkSsoFailKey = "wxw.sso_failed_at";

/// 记录一次 code 换 token 失败
export function markWxWorkSsoFailure() {
  localStorage.setItem(wxworkSsoFailKey, String(Date.now()));
}

export function clearWxWorkSsoFailure() {
  localStorage.removeItem(wxworkSsoFailKey);
}

/// 刚失败过就别立刻再跳 OAuth, 否则会在登录页和授权页之间来回弹
export function isWxWorkSsoCoolingDown(ms = 30000) {
  const at = Number(localStorage.getItem(wxworkSsoFailKey) || 0);
  return at > 0 && Date.now() - at < ms;
}

/// 摘掉 code/state, 其余参数原样保留(含 hash 路由和 _message_id 之类的落地参数)
function stripOAuthParams(model: ReturnType<typeof getWxWorkOAuthParams>) {
  const {
    url,
    hashPath,
    hashParams,
  } = model;
  url.searchParams.delete("code");
  url.searchParams.delete("state");
  hashParams.delete("code");
  hashParams.delete("state");
  const query = hashParams.toString();
  url.hash = query ? `${ hashPath }?${ query }` : hashPath;
  return url.toString();
}

export async function initWxWorkCfg() {
  const indexStore = useIndexStore();
  const usrStore = useUsrStore();
  const userAgent = indexStore.getUserAgent();
  if (userAgent.isWxwork || userAgent.isWechat) {
    const oauth = getWxWorkOAuthParams();
    if (oauth.code) {
      // state 是一次性的: 取完就删, 再用同一个 state 回来的一定不是本次发起的那次跳转
      const saved_state = localStorage.getItem("oauth2_state");
      localStorage.removeItem("oauth2_state");
      const clean_url = stripOAuthParams(oauth);
      const is_state_ok = !saved_state || !oauth.state || oauth.state === saved_state;
      if (!is_state_ok) {
        console.warn("[auth] 企微 OAuth state 不匹配, 丢弃本次 code");
        location.replace(clean_url);
        return;
      }
      let login_model: Awaited<ReturnType<typeof wxwLoginByCode>> | undefined;
      try {
        login_model = await wxwLoginByCode(oauth.code);
      } catch (err) {
        console.error("[auth] 企微 code 换 token 失败", err);
      }
      if (login_model?.authorization) {
        clearWxWorkSsoFailure();
        usrStore.setAuthorization(login_model.authorization);
        usrStore.setUsrId(login_model.usr_id);
        usrStore.setUsername(login_model.username);
        usrStore.setTenantId(login_model.tenant_id);
        usrStore.setLang(login_model.lang);
        usrStore.setLoginInfo(login_model as GetLoginInfo);
        location.replace(clean_url);
        return;
      }
      // 换 token 失败: 已经有登录态就说明地址上的 code 只是残留, 清掉继续, 不打扰用户
      if (usrStore.getAuthorization()) {
        location.replace(clean_url);
        return;
      }
      // 没有登录态: 地址上的 code 已经没用, 先清掉再回登录页,
      // 否则后续请求会自动跳 OAuth, 而旧 code 一进页面又失败, 来回死循环
      markWxWorkSsoFailure();
      uni.showToast({
        title: "企业微信登录失败, 请重试",
        icon: "none",
        duration: 3000,
      });
      try {
        window.history.replaceState({}, "", clean_url);
      } catch {
        // 忽略: 低版本 webview 可能不支持, 下面 reLaunch 同样能离开
      }
      await uni.reLaunch({
        url: "/pages/index/Login",
      });
      return;
    }
    const {
      appid,
      agentid,
      scope,
    } = await wxwGetAppid();
    ww.register({
      corpId: appid,
      agentId: agentid,
      jsApiList: [
        "checkJsApi",
        "scanQRCode",
        "getLocation",
      ],
      getConfigSignature: async (url) => {
        return await wxwGetConfigSignature(
          appid,
          agentid,
          url,
          {
            notLoading: true,
          },
        );
      },
      getAgentConfigSignature: async (url) => {
        return await wxwGetAgentConfigSignature(
          appid,
          agentid,
          url,
          {
            notLoading: true,
          },
        );
      },
    });
  }
}
// #endif
