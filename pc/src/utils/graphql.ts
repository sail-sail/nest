/* oxlint-disable @typescript-eslint/no-explicit-any */
import cfg from "@/utils/config.ts";
import { uniqueID, uuid } from "./StringUtil.ts";
import { ElMessage } from "element-plus";

import {
  type FieldNode,
  type OperationDefinitionNode,
  type FragmentDefinitionNode,
  Kind,
  parse,
  print,
} from "graphql";

import combinedQuery from "graphql-combine-query";

import useUsrStore from "../store/usr";

import { notifyAuthExpired } from "./WxWorkUtil.ts";

import { request } from "./request.ts";

export {
  request,
  baseURL,
} from "./request.ts";

declare global {
  
  interface GqlArg {
    operationName?: string,
    query: string,
    variables?: { [key: string]: any },
  }
  
  interface GqlOpt {
    showErrMsg?: boolean;
    duration?: number;
    timeout?: number;
    notLoading?: boolean;
    isMutation?: boolean;
    "x-request-id"?: string;
    client_tenant_id?: TenantId | null;
  }
  
}

let queryInfos: QueryInfo[] = [ ];
let queryInfosRepeat: QueryInfo[][] = [ ];
let tasks: QueryInfo[][] = [ ];
let tasksRepeat: QueryInfo[][][] = [ ];
let mutationQueue: Promise<void> = Promise.resolve();

class QueryInfo {
  gqlArg?: GqlArg = undefined;
  hash?: string = undefined;
  result?: Promise<any> = undefined;
  resolve?: ((value: unknown) => void) = undefined;
  reject?: ((reason?: any) => void) = undefined;
}

function findQueryInfosIdx(queryInfos: QueryInfo[], queryInfo: QueryInfo) {
  const idx = queryInfos.findIndex((item) => {
    if (item.gqlArg!.query !== queryInfo.gqlArg!.query) {
      return false;
    }
    if (item.gqlArg!.variables != null && queryInfo.gqlArg!.variables == null) {
      return false;
    }
    if (item.gqlArg!.variables == null && queryInfo.gqlArg!.variables != null) {
      return false;
    }
    if (item.gqlArg!.variables == null && queryInfo.gqlArg!.variables == null) {
      return true;
    }
    const keys1 = Object.keys(item.gqlArg!.variables!);
    const keys2 = Object.keys(queryInfo.gqlArg!.variables!);
    if (keys1.length !== keys2.length) {
      return false;
    }
    for (let i = 0; i < keys1.length; i++) {
      const key = keys1[i];
      if (item.gqlArg!.variables![key] !== queryInfo.gqlArg!.variables![key]) {
        return false;
      }
    }
    return true;
  });
  return idx;
}

function enqueueMutation<T>(task: () => Promise<T>) {
  const result = mutationQueue.catch(() => undefined).then(task);
  mutationQueue = result.then(() => undefined, () => undefined);
  return result;
}

async function waitForPendingRequests(indexStore: { loading: number; mutationLoading: number }) {
  while (indexStore.loading > indexStore.mutationLoading) {
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

/**
 * 发送 GraphQL 查询请求
 */
export async function query(gqlArg: GqlArg, opt?: GqlOpt): Promise<any> {
  const queryInfo = new QueryInfo();
  queryInfo.gqlArg = gqlArg;
  queryInfo.result = new Promise(function(resolve, reject) {
    queryInfo.resolve = resolve;
    queryInfo.reject = reject;
  });
  const idx = findQueryInfosIdx(queryInfos, queryInfo);
  if (idx !== -1) {
    queryInfosRepeat[idx] = queryInfosRepeat[idx] || [ ];
    queryInfosRepeat[idx].push(queryInfo);
  } else {
    queryInfos.push(queryInfo);
  }
  await nextTick();
  await nextTick();
  gqlArg.query = gqlArg.query.trim();
  if (!gqlArg.query.startsWith("query") && !gqlArg.query.startsWith("fragment ")) {
    throw new Error("query must start with 'query'");
  }
  const queryInfos2 = queryInfos;
  const queryInfosRepeat2 = queryInfosRepeat;
  queryInfos = [ ];
  queryInfosRepeat = [ ];
  if (queryInfos2.length === 1 && queryInfosRepeat2.length === 0) {
    return await gqlQuery(gqlArg, opt);
  }
  if (queryInfos2.length >= 1) {
    for (let i = 0; i < queryInfos2.length; i++) {
      const queryInfo = queryInfos2[i];
      const hash = `l${ uniqueID() }`;
      queryInfo.hash = hash;
    }
    tasks.push(queryInfos2);
    tasksRepeat.push(queryInfosRepeat2);
    (async function() {
      try {
        const queryBuilder = combinedQuery("");
        let queryBuilderAdd: ReturnType<typeof queryBuilder.add> | undefined;
        for (let i = 0; i < queryInfos2.length; i++) {
          const queryInfo = queryInfos2[i];
          const queryTmp = queryInfo.gqlArg!.query!;
          const variablesTmp = queryInfo.gqlArg?.variables;
          const queryDoc = parse(queryTmp);
          let operationDefinitionNode: OperationDefinitionNode | FragmentDefinitionNode | undefined = undefined;
          for (const definition of queryDoc.definitions) {
            if (definition.kind !== Kind.OPERATION_DEFINITION) {
              continue;
            }
            operationDefinitionNode = definition;
            break;
          }
          if (!operationDefinitionNode) {
            throw new Error("operationDefinitionNode is undefined");
          }
          const selections = operationDefinitionNode.selectionSet.selections as FieldNode[];
          const variableDefinitions = operationDefinitionNode.variableDefinitions;
          if (variableDefinitions) {
            for (const variableDefinition of variableDefinitions) {
              (variableDefinition.variable.name as any).value = `${ variableDefinition.variable.name.value }${ i }`;
            }
          }
          for (let kk = 0; kk < selections.length; kk++) {
            const selection = selections[kk];
            let alias = selection.alias;
            if (!alias) {
              alias = {
                kind: Kind.NAME,
                value: "",
              };
              (selection as any).alias = alias;
            }
            (alias as any).value = `${ queryInfo.hash! }_${ alias.value || selection.name.value }`;
            if (selection.arguments) {
              for (const arg of selection.arguments) {
                if (!(arg.value as any).name) {
                  continue;
                }
                (arg.value as any).name.value = `${ (arg.value as any).name.value }${ i }`;
              }
            }
          }
          let newVariables: any;
          if (variablesTmp) {
            newVariables = { };
            for (const key of Object.keys(variablesTmp)) {
              newVariables[`${ key }${ i }`] = variablesTmp[key];
            }
          }
          if (queryBuilderAdd) {
            queryBuilderAdd = queryBuilderAdd.add(queryDoc, newVariables)
          } else {
            queryBuilderAdd = queryBuilder.add(queryDoc, newVariables);
          }
        }
        const newQuery = print(queryBuilderAdd!.document!);
        const newVariables = queryBuilderAdd?.variables as any;
        const newResult = await gqlQuery(
          {
            query: newQuery,
            variables: newVariables,
          },
          opt,
        );
        const results: { [key: string]: any } = { };
        const hashs: string[] = [ ];
        const keys = Object.keys(newResult || { });
        for (let i = 0; i < keys.length; i++) {
          const key = keys[i];
          const val = newResult[key];
          const idx = key.indexOf("_");
          const hash = key.substring(0, idx);
          const name = key.substring(idx + 1);
          results[hash] = results[hash] || { };
          results[hash][name] = val;
          if (!hashs.includes(hash)) {
            hashs.push(hash);
          }
        }
        
        // 从 tasks 中查找 hash 对应的 QueryInfo
        const willRemoves: number[] = [ ];
        for (let l = 0; l < hashs.length; l++) {
          const hash = hashs[l];
          for (let i = 0; i < tasks.length; i++) {
            const task = tasks[i];
            let isTaskEq = false;
            for (let k = 0; k < task.length; k++) {
              const item = task[k];
              if (item.hash === hash) {
                item.resolve!(results[hash]);
                const itemRepeat = queryInfosRepeat2[queryInfos2.indexOf(item)];
                if (itemRepeat && itemRepeat.length > 0) {
                  for (let m = 0; m < itemRepeat.length; m++) {
                    const itemRepeatTmp = itemRepeat[m];
                    itemRepeatTmp.resolve!(results[hash]);
                  }
                }
                isTaskEq = true;
                break;
              }
            }
            if (isTaskEq) {
              if (!willRemoves.includes(i)) {
                willRemoves.push(i);
              }
            }
          }
        }
        tasks = tasks.filter((_, i) => !willRemoves.includes(i));
        tasksRepeat = tasksRepeat.filter((_, i) => !willRemoves.includes(i));
      } catch (err) {
        // 通知所有等待的调用方，避免永久挂起
        for (const queryInfo of queryInfos2) {
          queryInfo.reject?.(err);
        }
        for (const repeats of queryInfosRepeat2) {
          if (repeats) {
            for (const repeat of repeats) {
              repeat.reject?.(err);
            }
          }
        }
        tasks = tasks.filter((t) => t !== queryInfos2);
        tasksRepeat = tasksRepeat.filter((t) => t !== queryInfosRepeat2);
      }
    })();
  }
  for (let i = 0; i < tasks.length; i++) {
    const task = tasks[i];
    for (let k = 0; k < task.length; k++) {
      const item = task[k];
      if (item.gqlArg === gqlArg) {
        return await item.result;
      }
    }
  }
  for (let i = 0; i < tasksRepeat.length; i++) {
    const task = tasksRepeat[i];
    for (let k = 0; k < task.length; k++) {
      const items = task[k];
      if (!items) {
        continue;
      }
      for (let m = 0; m < items.length; m++) {
        const item = items[m];
        if (item.gqlArg === gqlArg) {
          return await item.result;
        }
      }
    }
  }
}

/**
 * 发送 GraphQL 修改请求 
 */
export async function mutation(gqlArg: GqlArg, opt?: GqlOpt): Promise<any> {
  const indexStore = useIndexStore();
  opt = {
    ...opt,
    isMutation: true,
  };
  gqlArg.query = gqlArg.query.trim();
  if (!gqlArg.query.startsWith("mutation") && !gqlArg.query.startsWith("fragment ")) {
    throw new Error("mutation must start with 'mutation'");
  }
  return await enqueueMutation(async () => {
    if (!opt.notLoading) {
      await waitForPendingRequests(indexStore);
    }
    indexStore.mutationLoading += 1;
    try {
      return await gqlQuery(gqlArg, opt);
    } finally {
      indexStore.mutationLoading -= 1;
      if (indexStore.mutationLoading < 0) {
        indexStore.mutationLoading = 0;
      }
    }
  });
}

export function getQueryUrl(gqlArg: GqlArg, opt?: GqlOpt, authorization?: string): string {
  if (!authorization) {
    const usrStore = useUsrStore();
    authorization = usrStore.authorization;
  }
  let request_id: string | undefined;
  if (opt && opt.isMutation) {
    request_id = opt["x-request-id"] || uuid();
  }
  let client_tenant_id = opt?.client_tenant_id;
  if (!client_tenant_id) {
    client_tenant_id = sessionStorage.getItem("client_tenant_id") as TenantId;
  }
  let url = `/graphql?query=${ encodeURIComponent(gqlArg.query) }&variables=${ encodeURIComponent(JSON.stringify(gqlArg.variables)) }`;
  if (request_id) {
    url += `&request_id=${ request_id }`;
  }
  if (client_tenant_id) {
    url += `&client_tenant_id=${ client_tenant_id }`;
  }
  if (authorization) {
    url += `&Authorization=${ authorization }`;
  }
  return url;
}

async function gqlQuery(gqlArg: GqlArg, opt?: GqlOpt): Promise<any> {
  let duration = 3000;
  if (opt && opt.duration != null) {
    duration = opt.duration;
  }
  const headers = new Headers();
  if (opt && opt.isMutation) {
    let requestId = opt["x-request-id"];
    if (!requestId) {
      requestId = uuid();
    }
    headers.set("x-request-id", requestId);
  }
  let rvData: any = undefined;
  try {
    rvData = await request({
      method: "post",
      url: `/graphql`,
      data: gqlArg,
      timeout: opt?.timeout,
      reqType: "graphql",
      notLoading: opt?.notLoading,
      headers,
      // showErrMsg: opt?.showErrMsg,
      // duration: opt?.duration,
      isMutation: opt?.isMutation,
      client_tenant_id: opt?.client_tenant_id,
    } as any);
  } catch (err0) {
    const err = err0 as any;
    if (err.response && err.response.data) {
      rvData = err.response;
    } else {
      if (!opt || opt.showErrMsg !== false) {
        const errMsg = err.message || err.toString();
        if (errMsg) {
          ElMessage({
            offset: 0,
            type: "error",
            showClose: true,
            message: errMsg,
            duration,
          });
        }
      }
      throw err;
    }
  }
  const { data: { data, errors } } = rvData;
  if (errors && errors.length > 0) {
    const is_token_expired = errors.some((item: any) => {
      if (
        item.code === "token_empty" || item.code === "refresh_token_expired" ||
        item.message === "token_empty" || item.message === "refresh_token_expired"
      ) {
        return true;
      }
      return false;
    });
    if (is_token_expired) {
      const usrStore = useUsrStore();
      const expiredMessage = errors.find((item: any) =>
        item.code === "token_empty" || item.code === "refresh_token_expired" ||
        item.message === "token_empty" || item.message === "refresh_token_expired",
      )?.message;
      console.warn("[auth] token 已失效, 清理登录态并尝试重新单点登录", expiredMessage);
      usrStore.logout();
      // 必须发事件: 否则企微里会停在登录页, 要手动刷新(清掉 token)才能重新免密登录
      notifyAuthExpired();
      return data;
    }
  }
  const errMsgArr: string[] = [ ];
  if (errors && errors.length > 0) {
    for (let i = 0; i < errors.length; i++) {
      const item = errors[i];
      if (!item.message || errMsgArr.includes(item.message)) {
        continue;
      }
      errMsgArr.push(item.message);
    }
  }
  const errMsg = errMsgArr.join("\n");
  if (errMsg) {
    if (!opt || opt.showErrMsg !== false) {
      ElMessage({
        offset: 0,
        type: "error",
        showClose: true,
        message: errMsg,
        duration,
      });
    }
    if (errMsg.startsWith("Error: ")) {
      throw new Error(errMsg, { cause: errors });
    } else {
      throw errMsg;
    }
  }
  return data;
}
