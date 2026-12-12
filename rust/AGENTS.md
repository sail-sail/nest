# GraphQL API 后端

1. 手写业务逻辑放 `app/`
2. `generated/` 可直接改, 不会被重新生成覆盖
3. `Options` 和所有 id 类型(`UsrId`/`TenantId`)都是 `Copy`, 不要 `.clone()`
4. 不执行 `cargo fmt`; 格式遵循 `.editorconfig`: 2 空格缩进(不是 Rust 惯用的 4), 保留行尾和空白行的尾部空白
5. 函数写简要注释, `*_graphql.rs` 里写详细注释
6. `cargo check` 30 分钟没结束才算卡住
7. 接口有改动跑 `npm run gqlgen` 生成前端类型
8. 布尔字段用 `tinyint unsigned` / `u8`(0/1) 不用 `bool`; 判断 `== 1`, 默认 `0`, 前端拿到的也是数字
9. `pc/graphql.config.js` 用 `generated/common/gql/schema.graphql` 校验 `Api.ts`/`Api2.ts`; 报 `Cannot query field "xxx"` 就是没跑 `gqlgen`
10. 技能所在目录：`.agents/skills/`
11. 业务 HTTP 接口走 `/api/oai/{module}` + `#[OpenApi]`(技能 `oai-api`); 附件、WebSocket、第三方回调等系统级接口才用原生 `#[handler]`(技能 `rest-api`); 新增 oai 模块要在 `register_oai_routes` 和 `oai_modules` 两处登记, 只登记一处会出现「能调但 AI 搜不到」
12. 时间戳统一用 `naive_local_timestamp` / `naive_local_timestamp_millis`; `get_now()` 是本地墙钟时间, 直接 `.and_utc().timestamp()` 会多出一个时区偏移(UTC+8 下是 28800 秒)
13. 起服务用 `npm run start`(母进程 `generated/common/script/mother.mjs`), 别直接 `cargo run`——那样重启只能靠杀终端。母进程负责跑 `cargo run`、把输出写进 `.dev/server.log`、进程退出后自动拉起。改完 Rust 代码的重启流程:
    - **服务在跑**: `curl -X POST http://localhost:4001/dev/restart` → 然后轮询 `curl -s http://localhost:4001/dev/info` 直到返回 200 且 `pid` 与重启前不同(几秒到几十秒, 取决于要编译多少)。**pid 变了才说明新进程起来了**, 这时再跑测试;
    - **服务没起来**(编译失败 / 已 panic): `npm run restart`(写 `.dev/restart` 触发文件, 母进程 400ms 内响应), 再 `tail -50 .dev/server.log` 看编译错误——HTTP 端点这时候是不存在的, 只有文件通道能用;
    - 端口取 `.env` 的 `server_port`(本机 4001)。Windows 上服务绑的是 `::1`, **必须用 `localhost` 不能用 `127.0.0.1`**;
    - `/dev/info` 和 `/dev/restart` 只在 debug 构建注册(`app/dev.rs` 整块 `#[cfg(debug_assertions)]`), release 里不存在, 不要依赖它在服务器上重启;
    - 想边改边跑可以 `npm run start -- --watch`(监听 `app/`、`generated/` 下 `.rs`, 改动 1.2s 后重启), 但 AI 连续改多个文件时会被中途打断, 默认别开。
