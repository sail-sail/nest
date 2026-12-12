# 项目指引

- `deno/` GraphQL 后端(Deno) · `agent/` 业务智能体服务(Node + DeepSeek Harness) · `pc/` 前端(Vite/Vue 3) · `uni/` 小程序 · `codegen/` 代码生成器
- 技能: `deno/.agents/skills/`、`agent/skills/`、`pc/.agents/skills/`、`codegen/.agents/skills/`
- Deno: `npm run start` 起母进程, 重启用 `POST /dev/restart`(挂了用 `npm run restart`), 日志 `.dev/server.log`
