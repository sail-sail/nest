/**
 * 请求基地址。
 *
 * 单独成一个模块是为了**切断依赖**: `utils/request.ts` 里引了 `WxWorkUtil`，
 * 那条链会一路带进 `store/tabs → router → layout/*.vue`，而 MCP App 的 widget
 * 在沙箱 iframe 里只需要改个 baseURL，不该把整个应用打进产物(实测首包 20MB)。
 *
 * 主应用跑在同源下, 留空即可; widget 由 `setBaseURL(origin)` 改成服务绝对地址。
 *
 * 必须是 `export let`: `graphql.ts` 和 `request.ts` 都用 `export { baseURL }`
 * 再导出这个 live binding，去掉 export 会让整个模块图在 ESM 里报
 * "does not provide an export named 'baseURL'"。
 */
export let baseURL = "";

export function setBaseURL(value: string) {
  baseURL = value.replace(/\/+$/, "");
}
