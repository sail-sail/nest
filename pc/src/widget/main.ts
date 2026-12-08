import { createApp, ref, type Ref } from "vue";

import Widget from "./Widget.vue";

export type WidgetContext = {
  /** 挂载容器 */
  el: HTMLElement;
  /** MCP 服务的对外基地址 */
  origin: string;
  /** 反向调用同一个 MCP server 的工具；host 会弹授权框 */
  callTool: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
};

export type WidgetHandle = {
  /** host 推送的工具结果(CallToolResult) */
  render: (result: unknown) => void;
  /** host 主题切换 */
  setTheme: (theme?: string) => void;
};

const result: Ref<unknown> = ref(null);
const theme: Ref<string | undefined> = ref(undefined);
let mounted = false;

/**
 * widget 入口
 *
 * 协议层(ext-apps)在 rust 返回的壳里, 这里只负责画界面, 方便以后换成 OpenUI 渲染。
 */
export function mountWidget(context: WidgetContext): WidgetHandle {
  if (!mounted) {
    const app = createApp(Widget);
    app.provide("rustWidget", { result, theme, callTool: context.callTool });
    app.mount(context.el);
    mounted = true;
  }

  return {
    render: (value) => {
      result.value = value;
    },
    setTheme: (value) => {
      theme.value = value;
    },
  };
}
