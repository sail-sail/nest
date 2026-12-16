// 必须在任何业务模块之前: 沙箱里 localStorage 一碰就抛, 而 pc 的 store 在模块作用域用它
import "./sandbox-shim";
import "element-plus/dist/index.css";
import "element-plus/theme-chalk/dark/css-vars.css";
import "virtual:uno.css";
// pc 的业务组件依赖这份全局样式(弹窗头 .full_but 尺寸、.el-icon img、下拉高度…),
// 不引就会出现图标撑满容器这类问题
import "@/assets/style/common.scss";
import "./base.scss";

import { createApp, defineComponent, h, ref, type Ref } from "vue";
import { ElConfigProvider } from "element-plus";

import locale from "@/locales";
import useUsrStore from "@/store/usr";
import { draggable } from "@/components/draggable";
import { headerOrderDragDirective } from "@/components/TableHeaderOrderDrag";
import { tableDataSortable } from "@/components/TableDataSortable";
import { searchFormItemWidthAuto } from "@/components/SearchFormItemWidthAutoDirective";
import { setBaseURL } from "@/utils/base-url";

import Widget from "./Widget.vue";
import { installMcpFetchBridge, readPayload } from "./mcp-bridge";

export type WidgetContext = {
  /** 挂载容器 */
  el: HTMLElement;
  /** MCP 服务的对外基地址 */
  origin: string;
  /** 反向调用同一个 MCP server 的工具；host 会弹授权框 */
  callTool: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
  /** 请求宿主切换显示模式(MCP Apps 的 ui/request-display-mode) */
  requestDisplayMode?: (mode: DisplayMode) => Promise<unknown>;
  /** 宿主当前显示模式 */
  displayMode?: string;
  /** 宿主支持哪些显示模式; 缺省当作支持全屏 */
  availableDisplayModes?: string[];
};

export type DisplayMode = "inline" | "fullscreen" | "pip";

export type WidgetHandle = {
  /** host 推送的工具结果(CallToolResult) */
  render: (result: unknown) => void;
  /** host 主题切换 */
  setTheme: (theme?: string) => void;
  /** host 上下文变化(主题之外还包括显示模式) */
  setHostContext: (context?: { theme?: string; displayMode?: string; availableDisplayModes?: string[] }) => void;
};

const result: Ref<unknown> = ref(null);
const theme: Ref<string | undefined> = ref(undefined);
/** 宿主显示模式: inline 时是对话里的小窗, fullscreen 时宿主会铺满 */
const displayMode = ref<string>("inline");
/** 宿主声明支持的模式; 空数组表示未知, 按"支持"处理 */
const availableDisplayModes: Ref<string[]> = ref([]);
let mounted = false;

/** 和 App.vue 一样套一层 config-provider, 否则 Element Plus 的文案是英文 */
const Root = defineComponent({
  name: "WidgetRoot",
  setup() {
    return () => h(
      ElConfigProvider,
      { locale, button: { autoInsertSpace: false } },
      () => h(Widget),
    );
  },
});

/**
 * 主题落到 html 上。
 *
 * 组件库用的是 Element Plus, 它只认 `html.dark`; 外壳只给宿主约定的 `data-theme`
 * 和 color-scheme, 所以这里两个都写, 否则深色下会出现浅底白字。
 */
function applyTheme(value?: string) {
  if (!value) return;
  const root = document.documentElement;
  root.setAttribute("data-theme", value);
  root.style.colorScheme = value;
  root.classList.toggle("dark", value === "dark");
}

/**
 * 把 MCP 现签的 JWT 灌进 pc 的 usrStore。
 *
 * 桥已经能让 graphql 取数, `/api` 那批(图片、附件下载)则靠 URL 里的 authorization
 * 参数, 所以这个 token 是它们的唯一凭据。失败不阻塞界面, 更不弹错。
 */
function hydrateAuthorization(callTool: WidgetContext["callTool"]) {
  void Promise.resolve()
    .then(() => callTool("session_authorization"))
    .then((response) => {
      const authorization = readPayload(response)?.authorization;
      if (typeof authorization === "string" && authorization) {
        useUsrStore().refreshToken(authorization);
      }
    })
    .catch(() => {
      // 拿不到就继续走桥, 不影响渲染
    });
}

/**
 * widget 入口
 *
 * 协议层(ext-apps)在 rust 返回的壳里, 这里只负责画界面: 结果是 OpenUI Lang 就交给
 * Renderer 用 pc 的组件渲染, 否则回落到查询结果表格。
 */
export function mountWidget(context: WidgetContext): WidgetHandle {
  if (!mounted) {
    // common.scss 只对 `html.is-mcp-widget` 应用"窄容器弹窗"规则(宽度压回视口);
    // 主应用文档没有这个标记, 弹窗尺寸保持桌面行为
    document.documentElement.classList.add("is-mcp-widget");
    // /api 那批不走 fetch 拦截, 靠绝对基地址 + URL 里的 authorization 直连后端;
    // 不设就会落到 host 的沙箱代理上
    setBaseURL(context.origin);
    // 先装桥: 组件挂载时就要取数, 晚装会漏第一批请求
    installMcpFetchBridge(context.callTool);
    hydrateAuthorization(context.callTool);
    const app = createApp(Root);
    // 业务组件里用到了 pc 的全局指令, 不注册会刷 "Failed to resolve directive"
    app.directive("draggable", draggable);
    app.directive("header-order-drag", headerOrderDragDirective);
    app.directive("table-data-sortable", tableDataSortable);
    app.directive("search-form-item-width-auto", searchFormItemWidthAuto);
    displayMode.value = context.displayMode ?? "inline";
    if (context.availableDisplayModes) availableDisplayModes.value = context.availableDisplayModes;
    app.provide("rustWidget", {
      result,
      theme,
      callTool: context.callTool,
      displayMode,
      availableDisplayModes,
      requestDisplayMode: context.requestDisplayMode,
    });
    app.mount(context.el);
    mounted = true;
  }

  return {
    render: (value) => {
      result.value = value;
    },
    setTheme: (value) => {
      theme.value = value;
      applyTheme(value);
    },
    setHostContext: (context) => {
      if (context?.theme) {
        theme.value = context.theme;
        applyTheme(context.theme);
      }
      if (context?.displayMode) displayMode.value = context.displayMode;
      if (context?.availableDisplayModes) availableDisplayModes.value = context.availableDisplayModes;
    },
  };
}
