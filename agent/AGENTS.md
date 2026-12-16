# 业务智能体服务

- `graphql_execute` 默认只读，写操作必须走白名单；Rust MCP schema 变更后同步工具插件
- 技能约定见 `SKILLS.md`；涉及图表、页面操作、记忆或代码执行时加载对应技能
- 流式响应用 POST + `fetch`；浏览器请求通过 `/agent/llm` 代理，禁止注入密钥
- 记忆和 `exec_node` 必须按用户隔离；沙箱按用户和会话鉴权，不得仅依赖 cwd
- 附件优先用 `attachmentId`

## 呈现层(MCP App + OpenUI)

外部方向（MCP Apps 渲染）与内部方向（模型产出 OpenUI Lang）都已落地，真机验证过读和写库。实现细节看 `rust/app/base/mcp/README.md` 与 `pc/src/widget/`，这里只留**不知道该踩坑**的约束：

- 数据面仍是那 10 个 MCP 工具，不为 UI 再造业务接口。`ui_render` 与 `graphql_execute` 共用一个 widget 资源，pc 侧按载荷分流（有 `lang` 画界面，否则画结果表格）。
- **MCP 会话默认无状态**（`legacy_session_mode = false`）：会话存内存时 rust 一重启，旧 `Mcp-Session-Id` 全失效，宿主会反复 404 `Session not found`。需要 SSE 推送/断线重连时才用 `mcp_legacy_session=1` 打开。
- 组件单一事实源是 `pc/src/widget/openui/catalog.ts`（纯 TS，可被 node import）。加组件 = 改 catalog + 加 `.vue` + `pnpm gen:openui` 生成描述 + `cargo build`——描述是 `include_str!` 编进二进制的，漏了最后一步工具里看不到新组件。
- 参数约定：**必填在前、可选一律排末尾**。可选参数夹在中间时模型按位置传必错位（已踩两次）。`mutation` 返回标量列表（如 `[ClientContactId!]!`）时不能写选择集。
- 沙箱两条硬限制：`sandbox-shim` 必须是 `main.ts` 第一个 import（pc 的 store 在模块作用域就 `useStorage()`，不垫抛 SecurityError）；`assets/style/common.scss` 不能整份直接用（它把 `html/body/#app` 定成 100% 高 + flex 居中，会顶掉 iframe 宿主布局，必须在其后覆盖）。
- 查数据的习惯：`findAll*` 的 `search.<字段>` 多为**精确匹配**不是模糊；`sort` 只认 `{prop, order}`，部分实体拒绝按 `id` 排；GraphQL 枚举（如 `ClientContactGender`）不是系统字典，展示要用内联选项而不是字典组件。
- 未做：widget 的生产产物。`mcp_widget_entry` 现在只能指 dev server，上线要单独出 lib 构建并放开 loader 的 `style-src` CSP。
