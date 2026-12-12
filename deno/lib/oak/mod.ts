import { Application } from "@oak/oak";

import { createContext } from "./create_context.ts";
import { timing } from "./timing.ts";
import { gqlRouter } from "./gql.ts";

import tmpfileRouter from "/lib/tmpfile/tmpfile.router.ts";
import ossRouter from "/lib/oss/oss.router.ts";
import websocketRouter from "../websocket/websocket.router.ts";
import healthRouter from "/lib/health/health.router.ts";
import mcpRouter from "/lib/mcp/mcp.router.ts";
import ssoRouter from "/lib/mcp/sso.router.ts";
import devRouter from "/lib/dev/dev.router.ts";
import appRouter from "/lib/app/app.router.ts";
import { oaiMiddleware, oaiRouter } from "/src/base/oai/oai.router.ts";

export function initApp() {
  const app = new Application();
  
  app.use(createContext());
  app.use(timing());
  
  app.use(oaiMiddleware());
  app.use(oaiRouter.routes());
  app.use(gqlRouter.routes());
  app.use(tmpfileRouter.routes());
  app.use(ossRouter.routes());
  app.use(websocketRouter.routes());
  app.use(healthRouter.routes());
  app.use(mcpRouter.routes());
  // 工作台单点登录：先用 MCP access_token 换票据，再用票据打开落地页写登录态
  app.use(ssoRouter.routes());
  // 开发期控制端点（`POST /dev/restart`、`GET /dev/info`）：release 构建不挂载
  if (getNodeEnv() !== "production") {
    app.use(devRouter.routes());
  }
  app.use(appRouter.routes());
  
  return app;
}

function getNodeEnv() {
  return (globalThis as {
    process?: {
      env?: {
        NODE_ENV?: string;
      };
    };
  }).process?.env?.NODE_ENV;
}
