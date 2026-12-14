// MCP Apps 呈现资源
//
// 外部呈现方向: 工具在定义里用 `_meta.ui.resourceUri` 声明 widget, host 通过
// `resources/read` 取回 HTML, 在沙箱 iframe 里渲染, 数据仍然走工具结果本身。
// 服务端因此只需要多声明一个 `resources` 能力, 不新造业务接口。
//
// 这里与 rust 侧的 `rust/app/base/mcp/mcp_apps.rs` 一一对应, UI 文件也复用同一份,
// 改 rust 那边的 ui/ 目录时记得同步过来。

import {
  getEnv,
} from "/lib/env.ts";

import EXT_APPS_SCRIPT_RAW from "./ui/ext-apps-1.7.5.mjs" with { type: "text" };
import GRAPHQL_RESULT_HTML_RAW from "./ui/graphql_result.html" with { type: "text" };
import OPENUI_PROMPT_RAW from "./ui/openui_prompt.txt" with { type: "text" };
import WIDGET_LOADER_HTML_RAW from "./ui/widget_loader.html" with { type: "text" };

/** widget 的 MIME 类型, 只有这个值 host 才当成 widget 源码 */
export const UI_MIME_TYPE = "text/html;profile=mcp-app";

/** widget 运行时(ext-apps 浏览器包)的对外路径 */
export const WIDGET_SCRIPT_PATH = "/mcp/ui/ext-apps.js";

/** `graphql_execute` 结果可视化资源 */
export const GRAPHQL_RESULT_URI = "ui://rust/graphql-result";

/** 前端入口地址的环境变量 */
export const WIDGET_ENTRY_ENV = "mcp_widget_entry";

/** HTML 里待替换成对外基地址的占位符 */
const ORIGIN_PLACEHOLDER = "__RUST_ORIGIN__";
/** 外壳 HTML 里待替换成前端入口地址的占位符 */
const ENTRY_PLACEHOLDER = "__RUST_ENTRY__";
/** 外壳 HTML 里待替换成 CSP 域名白名单的占位符 */
const CSP_DOMAINS_PLACEHOLDER = "__RUST_CSP_DOMAINS__";

/** widget 运行时脚本 */
export function extAppsScript() {
  return EXT_APPS_SCRIPT_RAW;
}

/** `ui_help` 工具返回的 OpenUI Lang 语法手册(含组件签名表) */
export function openuiPrompt() {
  return OPENUI_PROMPT_RAW;
}

/** 前端入口地址 */
export async function widgetEntry(): Promise<string | undefined> {
  const value = (await getEnv(WIDGET_ENTRY_ENV)).trim();
  return value.length > 0 ? value : undefined;
}

/**
 * 工具名 -> widget 资源 URI
 *
 * 两个工具共用一个 widget: `graphql_execute` 出查询结果, `ui_render` 出 OpenUI
 * Lang 描述的界面, 由同一个前端入口按载荷形状分流。
 */
export function toolResourceUri(toolName: string) {
  return toolName === "graphql_execute" || toolName === "ui_render"
    ? GRAPHQL_RESULT_URI
    : undefined;
}

/** 工具定义和工具结果里的 `_meta` */
export function toolMeta(toolName: string) {
  const uri = toolResourceUri(toolName);
  return uri ? { ui: { resourceUri: uri } } : undefined;
}

/** UI 资源的描述, 与 `uiResourceList()` 保持一致 */
export interface UiResource {
  uri: string;
  name: string;
  title?: string;
  description?: string;
  mimeType?: string;
}

/** `resources/read` 返回的资源内容 */
export interface UiResourceContents {
  uri: string;
  mimeType: string;
  text: string;
  _meta?: Record<string, unknown>;
}

export interface UiReadResourceResult {
  contents: UiResourceContents[];
}

/** `resources/list` 返回的 UI 资源 */
export function uiResourceList(): UiResource[] {
  return [
    {
      uri: GRAPHQL_RESULT_URI,
      name: "graphql_result",
      title: "查询结果与界面",
      description: "把 graphql_execute 的返回渲染成可筛选排序的表格, 或把 ui_render 的 OpenUI Lang 渲染成系统界面",
      mimeType: UI_MIME_TYPE,
    },
  ];
}

/**
 * `resources/read` 返回的 UI 资源
 *
 * `origin` 是对外基地址, 既写进 CSP 白名单, 也用来拼 widget 运行时的绝对地址
 * (iframe 是异源的, 相对路径指向 host 的沙箱代理而不是本服务)
 */
export async function readUiResource(
  uri: string,
  origin: string,
): Promise<UiReadResourceResult | undefined> {
  return buildUiResource(uri, origin, await widgetEntry());
}

async function buildUiResource(
  uri: string,
  origin: string,
  entry: string | undefined,
): Promise<UiReadResourceResult | undefined> {
  // 对外基地址统一去掉末尾斜杠: CSP 的 resourceDomains 只认 origin, 带路径会被拒;
  // 拼入口地址时也不会出现双斜杠
  const baseOrigin = origin.replace(/\/+$/, "");
  const domains = [ baseOrigin ];

  let html: string;
  if (uri !== GRAPHQL_RESULT_URI) {
    return undefined;
  }
  if (entry) {
    const nextEntry = resolveEntry(entry, baseOrigin);
    const nextEntryOrigin = entryOrigin(nextEntry);
    if (nextEntryOrigin && !domains.includes(nextEntryOrigin)) {
      domains.push(nextEntryOrigin);
    }
    html = WIDGET_LOADER_HTML_RAW
      .replaceAll(ORIGIN_PLACEHOLDER, baseOrigin)
      .replaceAll(ENTRY_PLACEHOLDER, nextEntry)
      .replaceAll(CSP_DOMAINS_PLACEHOLDER, domains.join(" "));
  } else {
    html = GRAPHQL_RESULT_HTML_RAW.replaceAll(ORIGIN_PLACEHOLDER, baseOrigin);
  }

  return {
    contents: [
      {
        uri,
        mimeType: UI_MIME_TYPE,
        text: html,
        _meta: resourceMeta(domains),
      },
    ],
  };
}

/** 相对路径按对外基地址补全 */
function resolveEntry(
  entry: string,
  origin: string,
) {
  if (entry.startsWith("http://") || entry.startsWith("https://")) {
    return entry;
  }
  return `${ origin }/${ entry.replace(/^\/+/, "") }`;
}

/** 取 `scheme://host[:port]`, 用于补 CSP 白名单 */
function entryOrigin(url: string) {
  const index = url.indexOf("://");
  if (index < 0) {
    return undefined;
  }
  const scheme = url.slice(0, index);
  const host = url.slice(index + 3).split("/")[0];
  if (!scheme || !host) {
    return undefined;
  }
  return `${ scheme }://${ host }`;
}

/**
 * UI 资源的 `_meta.ui`
 *
 * `csp.resourceDomains` 决定 widget 能加载哪些外部脚本; 前端入口可能落在另一个
 * origin(本地 dev server), 所以按实际情况追加。同源的 websocket 也一并放行,
 * 否则 dev 模式的 HMR 连接会在控制台刷错误
 */
function resourceMeta(
  domains: string[],
) {
  const list: string[] = [ ];
  for (const domain of domains) {
    list.push(domain);
    if (domain.startsWith("http://")) {
      list.push(`ws://${ domain.slice("http://".length) }`);
    } else if (domain.startsWith("https://")) {
      list.push(`wss://${ domain.slice("https://".length) }`);
    }
  }
  return {
    ui: {
      csp: {
        resourceDomains: list,
        connectDomains: list,
      },
      prefersBorder: false,
    },
  };
}
