import { run } from "./publish.mjs";

// npm run build-prod 编译成功后会调用到这里；也可单独执行 npm run publish-prod
await run("nest4agent4prod");
