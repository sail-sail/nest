# GraphQL API 后端

## 核心约束

1. 手写业务逻辑优先放在 `src/`
2. `gen/` 为生成代码，可改但新接口必须放在 `src/`
3. deno 后端类型检查为：执行 `npm run typecheck`
4. 函数尽量写简要注释, `*.graphql.ts` 中的函数和字段注释尽量详细
5. 业务 HTTP 接口走 `/api/oai/{module}`, 用 `defineOaiRoute` 在 `src/base/{mod}/{table}.oai.ts` 声明, 并只在 `src/base/oai/oai.routes.ts` 登记一次(技能 `oai-api`); 附件、WebSocket、第三方回调等系统级接口继续用原生 Oak 路由
6. `npm run start` 起母进程(日志 `.dev/server.log`); 重启用 `POST /dev/restart`, 服务挂了用 `npm run restart`, 轮询 `GET /dev/info` 等 `pid` 变化; 默认热重载, 批量改文件用 `--no-watch`; 本机端口 4001, 用 `localhost`
7. 工作台 SSO: `POST /sso/ticket` 换票, `GET /sso` 写 `store.usr.*` 后跳转(`lib/mcp/sso.router.ts`)
8. MCP Apps: `graphql_execute`/`ui_render` 的工具定义与结果都带 `_meta.ui.resourceUri`, widget 资源 `ui://rust/graphql-result` 由 `src/base/mcp/mcp_apps.ts` 提供, UI 文件在 `src/base/mcp/ui/`(与 rust 侧同名文件保持一致, 改一边要同步另一边); 运行时脚本 `GET /mcp/ui/ext-apps.js` 匿名可读且放开 CORS; 默认无状态会话(进程重启不打断 widget 反调), `mcp_legacy_session=1` 开回有状态; 前端入口配 `mcp_widget_entry`(留空用内置 HTML), 对外基地址配 `mcp_public_base_url`