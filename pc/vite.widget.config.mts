import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

// 直接复用主应用配置的插件, 不要手抄。
// 关键原因: pc 的代码大量依赖 unplugin-auto-import 的隐式导入(如 store 里的
// `useStorage`), 少配一项运行时就会抛 "xxx is not defined"; 手抄的清单必然漂移。
import appConfig from "./vite.config.mts";

/** 构建必需: 编译 .vue、自动导入、组件解析、图标、宏; 其余(检查器/更新提示)是开发期的 */
const KEEP = new Set([
  "vite:vue",
  "vite:vue-jsx",
  "unplugin-auto-import",
  "unplugin-vue-components",
  "unplugin-icons",
  "unplugin-vue-define-options",
  "unplugin-vue-reactivity-transform",
]);

// eslint-disable-next-line @typescript-eslint/no-explicit-any
const plugins = ((appConfig.plugins ?? []) as unknown[]).flat(9).filter((plugin: any) => {
  const name: string = plugin?.name ?? "";
  return KEEP.has(name) || name.startsWith("unocss:");
});

/**
 * widget 的独立产物。
 *
 * 为什么不能复用 `vite.config.mts`: 那份是应用配置(index.html 入口、按路由分包、
 * 带 PWA/更新提示等), 而 widget 是给 iframe 用 `<script type="module">` 直接
 * import 的一个 ESM 模块, 只需要导出 `mountWidget`。
 *
 * 产物落在 `build/widget/`, 和 `build/pc/` 平级, 由 nginx 一起托管:
 *   /        -> build/pc
 *   /widget  -> build/widget
 * 后端 `mcp_widget_entry` 填 `/widget/main.js`。
 */
export default defineConfig({
  plugins,
  resolve: {
    alias: {
      "@": fileURLToPath(new URL("./src", import.meta.url)),
      "#": fileURLToPath(new URL("./src/typings", import.meta.url)),
    },
  },
  // public/ 仍要保留在解析范围内(被拖进来的组件里有 `/login/logo.png` 这类绝对路径),
  // 但不要拷进 widget 产物——那些是主应用的资源
  build: {
    copyPublicDir: false,
    outDir: "../build/widget",
    emptyOutDir: true,
    // iframe 里是 ESM 直接 import, 只要 es 格式
    lib: {
      entry: fileURLToPath(new URL("./src/widget/main.ts", import.meta.url)),
      formats: ["es"],
      fileName: () => "main.js",
    },
    cssCodeSplit: false,
    sourcemap: false,
    reportCompressedSize: false,
    chunkSizeWarningLimit: 5000,
    target: "es2020",
    rollupOptions: {
      output: {
        // 保留分包: 业务选择器(ComponentMap 里几十个 *SelectInput)、echarts 这类
        // 只在用到时才加载, 否则首包会把 pc 整个组件宇宙都塞进来(实测 20MB)
        inlineDynamicImports: false,
        assetFileNames: (info) => {
          const name = info.names?.[0] ?? info.name ?? "";
          return name.endsWith(".css") ? "main.css" : "[name][extname]";
        },
      },
    },
  },
  define: {
    __VUE_OPTIONS_API__: true,
    // 库构建不会替应用替换 NODE_ENV, 不补这句运行时直接 "process is not defined"
    "process.env.NODE_ENV": JSON.stringify("production"),
  },
});
