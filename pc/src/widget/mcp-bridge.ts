/**
 * 把 pc 的 GraphQL 请求桥到 MCP。
 *
 * 为什么不是"下发 token 让组件自己发请求": iframe 文档是 host 的沙箱(异源),
 * `fetch("/graphql")` 打到的是宿主代理而不是本服务; 就算拼成绝对地址, CSP
 * `connect-src` 只放行自家 origin, 跨源还要后端放行 null origin 的 CORS。
 * 桥的做法是换传输层: 请求体原样交给 `graphql_execute`, 鉴权由 MCP 侧自己加,
 * 于是所有走 `@/utils/graphql` 的组件(DictSelect、*SelectInput、usePage 列表)
 * 一行都不用改就能取数。
 */

export type CallTool = (name: string, args?: Record<string, unknown>) => Promise<unknown>;

type GraphqlBody = {
  query?: string;
  variables?: Record<string, unknown>;
  operationName?: string;
};

/** 只要路径落在 /graphql 就归桥管, 不解析 origin: 沙箱里相对地址无从解析 */
function isGraphqlUrl(url: string) {
  const path = url.split("?")[0];
  return path === "/graphql" || path.endsWith("/graphql");
}

/** 附件上传: pc 走 multipart, MCP 侧只有 base64 的 oss_upload */
function isUploadUrl(url: string) {
  const path = url.split("?")[0];
  return /\/api\/(oss|tmpfile)\/upload(Public)?$/.test(path);
}

/** 单次工具调用的载荷上限, 超过就走不了桥, 直接告诉用户 */
const UPLOAD_LIMIT_BYTES = 8 * 1024 * 1024;

async function blobToBase64(blob: Blob): Promise<string> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let binary = "";
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunkSize));
  }
  return btoa(binary);
}

/** 工具结果的两种形状: structuredContent 优先, 否则取第一条 text 里的 JSON */
export function readPayload(response: unknown): Record<string, any> | null {
  const value = response as any;
  if (value?.structuredContent && typeof value.structuredContent === "object") {
    return value.structuredContent;
  }
  const text = Array.isArray(value?.content)
    ? value.content.find((block: any) => block?.type === "text")?.text
    : null;
  if (typeof text !== "string") return null;
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

async function readBody(input: RequestInfo | URL, init?: RequestInit): Promise<GraphqlBody> {
  const raw = init?.body
    ?? (input instanceof Request ? await input.clone().text() : null);
  if (typeof raw !== "string" || !raw.trim()) return {};
  try {
    return JSON.parse(raw) as GraphqlBody;
  } catch {
    return {};
  }
}

function jsonResponse(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json; charset=utf-8" },
  });
}

/**
 * multipart 上传 -> base64 -> `oss_upload`
 *
 * pc 的 `uploadFile` 期待 `{ code: 0, data: <附件 id> }`, 这里按它的约定造响应,
 * 上层组件(`UploadImage`、`AttDialog`)就不用改。
 */
async function uploadThroughTool(
  url: string,
  init: RequestInit | undefined,
  callTool: CallTool,
) {
  const form = init?.body;
  if (!(form instanceof FormData)) {
    return jsonResponse({ code: 1, msg: "桥接: 上传请求不是 FormData" });
  }

  const file = form.get("file");
  if (!(file instanceof Blob)) {
    return jsonResponse({ code: 1, msg: "桥接: 上传请求里没有 file" });
  }
  if (file.size > UPLOAD_LIMIT_BYTES) {
    return jsonResponse({
      code: 1,
      msg: `桥接: 文件 ${Math.round(file.size / 1024)}KB 超过 ${UPLOAD_LIMIT_BYTES / 1024 / 1024}MB, 走不了 MCP 通道`,
    });
  }

  try {
    const response = await callTool("oss_upload", {
      filename: file instanceof File ? file.name : "upload.bin",
      contentBase64: await blobToBase64(file),
      contentType: file.type || "application/octet-stream",
      isPublic: /uploadPublic/.test(url),
      db: new URLSearchParams(url.split("?")[1] ?? "").get("db") ?? undefined,
    });
    const payload = readPayload(response);
    const id = payload?.id;
    if (typeof id !== "string" || !id) {
      return jsonResponse({ code: 1, msg: "桥接: oss_upload 没有返回附件 id" });
    }
    return jsonResponse({ code: 0, msg: "ok", data: id });
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    return jsonResponse({ code: 1, msg: `桥接失败: ${message}` });
  }
}

/**
 * 装上桥并返回卸载函数。
 *
 * 只拦 `/graphql`; 其余请求(oss 上传/下载、静态资源)继续走原生 fetch, 那些路径
 * 在沙箱里仍然需要单独处理, 不在这一层假装可用。
 */
export function installMcpFetchBridge(callTool: CallTool) {
  const original = globalThis.fetch.bind(globalThis);
  let installed = true;

  globalThis.fetch = async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = typeof input === "string"
      ? input
      : input instanceof URL
        ? input.toString()
        : (input as Request).url;

    if (!installed || (!isGraphqlUrl(url) && !isUploadUrl(url))) {
      return original(input as any, init);
    }

    if (isUploadUrl(url)) {
      return uploadThroughTool(url, init, callTool);
    }

    const body = await readBody(input, init);
    if (!body.query) {
      return jsonResponse({ data: null, errors: [{ message: "桥接: 请求体里没有 query" }] });
    }

    try {
      const response = await callTool("graphql_execute", {
        query: body.query,
        variables: body.variables,
        operationName: body.operationName,
      });
      const payload = readPayload(response);
      if (!payload) {
        return jsonResponse({ data: null, errors: [{ message: "桥接: 工具没有返回可解析的结果" }] });
      }
      // payload 已经是 { data, errors, extensions }, 就是 gqlQuery 期望的响应体
      return jsonResponse(payload);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      return jsonResponse({ data: null, errors: [{ message: `桥接失败: ${message}` }] });
    }
  };

  return () => {
    installed = false;
    globalThis.fetch = original;
  };
}
