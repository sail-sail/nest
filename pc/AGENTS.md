# 电脑端界面

1. 页面改动优先在 `src/views/{mod}/{table}/` 的既有结构上扩展
2. 新增通用能力前先查 `src/components/`, 不要页面内重复实现
3. 类型检查 `pnpm run typecheck`
4. 技能所在目录：`.agents/skills/`
5. 开发页面需用 unocss 属性的方式开发
