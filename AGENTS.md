# 项目指引

- `rust/` GraphQL 后端(Rust) · `agent/` 业务智能体服务(Node + DeepSeek Harness) · `pc/` 前端(Vite/Vue 3) · `uni/` 小程序 · `codegen/` 代码生成器
- 技能: `rust/.agents/skills/`、`agent/skills/`、`pc/.agents/skills/`、`codegen/.agents/skills/`
- Rust 服务用 `npm run start`(在 `rust/` 下)起母进程; 改完代码 `curl -X POST http://localhost:4001/dev/restart` 重启, 轮询 `GET /dev/info` 看 `pid` 变化判断是否起来; 细节见 `rust/AGENTS.md` 第 13 条
