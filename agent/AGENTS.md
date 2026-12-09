# 业务智能体服务

- `graphql_execute` 默认只读，写操作必须走白名单；Rust MCP schema 变更后同步工具插件
- 技能约定见 `SKILLS.md`；涉及图表、页面操作、记忆或代码执行时加载对应技能
- 流式响应用 POST + `fetch`；浏览器请求通过 `/agent/llm` 代理，禁止注入密钥
- 记忆和 `exec_node` 必须按用户隔离；沙箱按用户和会话鉴权，不得仅依赖 cwd
- 附件优先用 `attachmentId`

## 呈现层战略方向（2026-12-08 确定）

- 外部方向优先: `rust/app/base/mcp/` 的 MCP server 加 MCP Apps（resources capability + `ui://` 资源 + 工具 `_meta.ui.resourceUri`），由 WorkBuddy Web UI / DSH 插件渲染；不改 `agent/` 和 `pc/`。注意当前只支持 `mcp:tools` scope（`mcp_service.rs`），实施时确认 `resources/read` 的授权与 `connector.config.json` 配置。
- 内部方向暂缓，不着急: 后续让 dsh 输出 OpenUI Lang，`pc/` 用 `@openuidev/vue-lang` 渲染；继续复用现有 ECharts/Mermaid 代码块，暂不做方案 C（把 `agent/` + `pc/` 改造成 MCP Apps Host）。
- 共享数据面: 两条路线都调用 `rust/app/base/mcp/` 现有 8 个 MCP 工具（`session_me`、`schema_search`、`schema_get`、`graphql_execute`、`rest_call`、`oss_upload`、`oss_download_url`、`oss_image_url`），不要为 UI 重复造业务接口。
- 优先级: 先做外部方向，内部方向等外部验证完再排期。
