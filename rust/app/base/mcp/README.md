# MCP 使用说明

该目录实现了内嵌在 rust 服务中的 MCP 入口、标准 OAuth2 授权服务，以及 MCP 调试工具。

## 入口

- MCP 端点: `/mcp`
- 手工登录辅助: `POST /mcp/login`
- OAuth Protected Resource Metadata:
  - `/.well-known/oauth-protected-resource/mcp`
  - `/.well-known/oauth-protected-resource`
- OAuth Authorization Server Metadata: `/.well-known/oauth-authorization-server`
- OAuth 端点:
  - `GET/POST /authorize`
  - `POST /token`
  - `POST /register`
  - `POST /revoke`

## 两种使用方式

### 方式一: 标准 MCP OAuth 接入

适用于支持 Streamable HTTP MCP 和 OAuth 授权码 + PKCE 的客户端。

1. 把 MCP 服务地址配置为 `http://<host>:<port>/mcp`
2. 客户端首次访问 `/mcp` 时会收到 `401` 和 `WWW-Authenticate`，并从 `resource_metadata` 继续发现授权服务
3. 客户端读取 `/.well-known/oauth-authorization-server`
4. 客户端如果没有预注册 client，可先调用 `POST /register`
5. 客户端使用 `code_challenge_method=S256` 发起 `/authorize`
6. 用户在授权页里用当前系统的租户、用户名、密码登录并授权
7. 客户端用 `/token` 换取 `access_token / refresh_token`
8. 后续访问 `/mcp` 时带 `Authorization: Bearer <access_token>`

说明:

- 当前只支持 `response_type=code`
- 当前只支持公开客户端 `token_endpoint_auth_method=none`
- 当前只支持 `mcp:tools` scope
- 当前只支持 `code_challenge_method=S256`

### 方式二: 手工调试直连

适用于本地调试、脚本验证，或不想走完整 OAuth 授权码流程时。

1. 调用 `POST /mcp/login`
2. 请求体直接复用系统登录结构:

```json
{
  "username": "admin",
  "password": "***",
  "tenant_id": "...",
  "org_id": null
}
```

3. 返回值里的 `authorization` 就是当前系统 JWT
4. 访问 `/mcp` 时带上 `Authorization: Bearer <authorization>`

这条路径不是标准 OAuth，只用于手工接入和排障。

## 已提供的 MCP tools

- `session_me`: 查看当前登录态和 token 相关信息
- `session_authorization`: 现签一个当前登录态的新 JWT（裸 token），给 widget、页面脚本这类发不了自定义请求头的地方用；权限与正常请求一致，有效期按 `server_tokentimeout`
- `schema_search`: 搜索当前服务的 GraphQL schema，定位 Query、Mutation、Input、返回类型和字段签名；会过滤 `findOneOk*` / `findByIdOk*` / `findByIdsOk*`、`getFieldComments*` 和 `*FieldComment`
- `schema_get`: 按类型名精确返回完整 SDL，适合在搜索后查看某个类型的完整定义；过大的聚合类型会直接拒绝返回
- `graphql_execute`: 直接在进程内执行 GraphQL query / mutation；顶层 `findAll*` 缺 `page` 会拒绝执行，`pgSize` 缺省按 20，超过 2000 自动降到 2000
- `rest_call`: 调用 openapi 描述的 HTTP 接口，method 与 path 先用 `schema_search` 且 `source=rest` 查；JSON 响应原样返回，非 JSON 响应默认保留前 20 万字符（`mcp_rest_call_max_chars` 可调，设 0 不截断），超限时末尾会带上原文总长度
- `ui_help`: 返回 OpenUI Lang 的完整语法与组件签名表；第一次写 `ui_render` 的 `lang` 之前必须先调它
- `ui_render`: 把 OpenUI Lang 画成宿主里的界面（渲染成 pc 的真实组件）；`lang` 只能引用签名表里的组件，数据先用 `graphql_execute` 查真
- `oss_upload`: 上传附件
- `oss_download_url`: 生成附件下载链接
- `oss_image_url`: 生成图片预览链接

建议:

1. 先调用 `session_me` 验证身份是否正确
2. 不清楚 GraphQL 名称时先用 `schema_search` 搜索 Query、Mutation 和相关 Input/Model
3. 已经定位到精确类型名后，用 `schema_get` 拉该类型的完整 SDL
4. 如果是 `findAll*` 列表查询，务必显式传 `page: { pgOffset, pgSize, isResultLimit: true }`；缺 page 会被直接拒绝，`pgSize` 缺省按 20、超过 2000 自动降到 2000，并优先先查对应的 `findCount*`
5. 再用 `graphql_execute` 调试业务接口
6. 要把结果画成界面时，先调 `ui_help` 拿组件签名表，再把真实数据写进 OpenUI Lang 交给 `ui_render`；同一会话取过一次即可
7. 附件相关场景再调用 `oss_*`

## MCP Apps（widget 渲染）

`/mcp` 已开启 `resources` 能力，`graphql_execute` 上挂了 widget。支持
[`io.modelcontextprotocol/ui`](https://github.com/modelcontextprotocol/ext-apps) 扩展的 host
（WorkBuddy 桌面端 / WorkBuddy Code 的 Web UI、IDE 插件）会在工具调用气泡里把查询结果渲染成
可筛选、可排序的表格；终端和 print 模式不渲染，工具照常返回文本。

- UI 资源: `ui://rust/graphql-result`，`resources/read` 返回 `text/html;profile=mcp-app`
- 工具元数据: `tools/list` 里 `graphql_execute` 带 `_meta.ui.resourceUri`，工具结果的 `_meta` 再带一份
- 数据面不变: widget 读 `CallToolResult.structuredContent`，`content` 文本仍然是给模型看的兜底，不新增业务接口
- widget 运行时: `GET /mcp/ui/ext-apps.js`，源码是 npm 包 `@modelcontextprotocol/ext-apps@1.7.5` 的
  `app-with-deps` 浏览器包（只裁掉末尾 `sourceMappingURL`）。升级时替换 `ui/ext-apps-1.7.5.mjs`，
  同步改 `mcp_apps.rs` 的 `include_str!`

关键约束:

- widget HTML 里加载运行时用的是**绝对地址**，iframe 是异源的，相对路径指向 host 的沙箱代理而不是本服务。
  地址和 `_meta.ui.csp.resourceDomains` 都取自本次请求推导出的对外基地址
- 所以反代部署**必须**配 `mcp_public_base_url`，否则会拼出 `http://127.0.0.1:4001/...` 这种浏览器打不开的地址，
  widget 会直接显示"运行时加载失败"
- `/mcp/ui/ext-apps.js` 允许匿名 GET（跨域模块加载要求 `Access-Control-Allow-Origin: *`），只提供公开的前端运行时，不含租户数据
- `resources/read` 仍然要求带 authorization，避免 widget 源码被匿名抓取

新增 widget: 在 `mcp_apps.rs` 的 `tool_resource_uri` 里加「工具名 → 资源 URI」，HTML 放 `ui/`，
`read_ui_resource` 里加一条分支即可；工具定义和结果的 `_meta` 会自动带上。

### 接到 pc 的 Vue 入口（试验中）

`ui/graphql_result.html` 是零依赖的内置实现；配了 `mcp_widget_entry` 就换成「外壳 + 前端入口」：
外壳（`ui/widget_loader.html`）只负责 ext-apps 协议，画面交给 pc 里构建出来的 Vue 模块。

```dotenv
# 绝对地址，或相对路径（会按对外基地址补全）
mcp_widget_entry = "http://localhost:4000/src/widget/main.ts"
```

pc 端契约（`pc/src/widget/main.ts`）：

```ts
export function mountWidget(context: {
  el: HTMLElement;
  origin: string;
  // 反向调用同一个 server 的工具；host 可能弹授权框，也可能直接放行
  callTool: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
}): {
  render: (result: unknown) => void;   // host 推来的 CallToolResult
  setTheme: (theme?: string) => void;  // host 主题
};
```

`callTool` 在外壳里实现为 `app.callServerTool({ name, arguments })`（注意入参是对象，不是裸工具名）。
桌面端实测**不会**每次都弹授权框，但组件仍要处理 `isError` 和异常两种拒绝形态。

- 入口模块由浏览器从**入口自己的 origin** 加载（不是本服务），所以跨域必须放开：
  pc 的 `vite.config.mts` 已有 `server.cors: true`，nginx 上线时要给 `/widget/*` 加 `Access-Control-Allow-Origin`
- CSP 的 `resourceDomains` 会自动带上入口 origin（同源的 `ws://` / `wss://` 也一并放行，否则 dev 模式 HMR 会刷错）
- 本地两种接法：① 直连 `http://localhost:4001/mcp`，入口指 `http://localhost:4000/...`（跨域，已验证可行）；
  ② 走 vite 代理 `http://localhost:4000/mcp`（`/mcp` 已代理到 4001），入口同源，最省事
- 生产环境入口要指向**构建产物**（静态文件），不要指 dev server
- 注意 iframe 的文档 origin 是 host 的沙箱代理，入口必须是绝对地址；也别指望在 widget 里用 pc 的路由或登录态

## token 存储配置

通过 `.env` 配置 `mcp_token_type`:

```dotenv
mcp_token_type = "redis" # "redis" or "memory"
mcp_token_redis_hostname = "127.0.0.1"
mcp_token_redis_username = ""
mcp_token_redis_password = ""
mcp_token_redis_port = 6379
mcp_token_redis_db = 0
```

说明:

- `memory`: 进程内存版，服务重启后 OAuth client、authorization code、OAuth session、rmcp session 恢复状态全部丢失
- `redis`: 持久化到 Redis，适合本地长期调试和单实例部署；rmcp 会用 `SessionStore` 持久化会话恢复所需的 initialize 状态

Redis key 前缀统一为:

- `mcp:oauth:client:*`
- `mcp:oauth:code:*`
- `mcp:oauth:session:*`
- `mcp:oauth:access:*`
- `mcp:oauth:refresh:*`
- `mcp:rmcp:session:*`

## 可选过期配置

```dotenv
mcp_oauth_access_token_timeout = 315360000
mcp_oauth_refresh_token_timeout = 2592000
mcp_oauth_authorization_code_timeout = 300
mcp_rmcp_session_timeout = 300
```

默认值:

- access token: 10 年（315360000 秒）
- refresh token: 30 天
- authorization code: 300 秒
- rmcp session 空闲超时: 300 秒

## 可选：rest_call 响应截断

`rest_call` 只对 **非 JSON** 响应做截断（HTML、CSV、纯文本），JSON 响应一直原样返回。

```dotenv
mcp_rest_call_max_chars = 200000
```

- 默认 200000 字符，已足够覆盖绝大多数导出类响应
- 设 `0` 表示完全不截断
- 超限时正文末尾会补一句「原文 N 字符，仅保留前 M 字符」，模型据此决定要不要收窄请求
- 值写错（非整数）会退回默认值，不会让工具报错

## 可选 Host / Origin allowlist

如果需要启用 rmcp 自带的 Host / Origin 校验，可通过 `.env` 显式配置:

```dotenv
mcp_allowed_hosts = "mcp.example.com,mcp.example.com:8443"
mcp_allowed_origins = "https://client.example.com,https://client.example.com:443"
```

说明:

- 当前默认值为了兼容既有部署，等价于关闭 Host / Origin allowlist 校验
- 一旦配置了 `mcp_allowed_hosts` / `mcp_allowed_origins`，rmcp 会按配置值校验请求头里的 `Host` / `Origin`
- `mcp_allowed_origins` 需要带协议；如需严格浏览器来源控制，建议显式配置而不是依赖默认值

## 可选对外基地址（附件 / 图片链接必配）

`oss_upload`、`oss_download_url`、`oss_image_url` 返回的是**绝对地址**，前缀取自本次 MCP 请求的来源：

1. `mcp_public_base_url`（显式配置，最高优先级）
2. `Forwarded` / `X-Forwarded-Proto` + `X-Forwarded-Host` / `X-Original-*`
3. `Host` 请求头（兜底）

agent 调 `/mcp` 用的是进程间地址（服务器上通常就是 `http://127.0.0.1:4001/mcp`），第 3 条会推导出
`http://127.0.0.1:4001/api/oss/img/...`，浏览器打不开——点下载链接和显示图片都会失败。
因此**只要有 agent 接入，就必须显式配置**：

```dotenv
mcp_public_base_url = "https://mcp.example.com"
```

说明:

- 值写站点对外 origin，不带末尾 `/`，也不要带 `/mcp`
- 该值同时用于 OAuth 元数据（issuer、authorize/token/register/revoke endpoint），语义就是"对外基地址"
- 配置后不再读转发头，反向代理换域名时只改这一处
- 站点反向代理必须能转发 `/api/oss/`，否则链接能拼出来但打不开

## 当前限制

- 当前 `/mcp` 已切到基于 rmcp 的 Streamable HTTP transport，并通过 `SessionStore` 支持会话恢复；OAuth discovery、授权页、token/register/revoke 仍是当前项目内嵌实现
- 当前 OAuth client 注册、token、session 没有做多实例并发协调之外的额外治理策略
- 当前 `mcp_oss_download_url` / `mcp_oss_image_url` 返回的是底层业务 JWT 链接，因为附件和图片接口本身仍走现有业务鉴权
- 当前只做了 OAuth 公开客户端模式，没有实现 client secret 模式
- MCP Apps 目前只有一个 widget（`graphql_execute` 结果表格），只做展示，没有反向 `tools/call`（避免每次都弹授权框）

## 验证建议

1. 用 curl 或 Postman 调 `POST /register`
2. 用返回的 `client_id` 走 `/authorize` + `/token`
3. 拿到 `access_token` 后调用 `/mcp` 的 `initialize`、`tools/list`、`tools/call`
4. 如果只想快速验证，直接用 `POST /mcp/login` + `/mcp`
