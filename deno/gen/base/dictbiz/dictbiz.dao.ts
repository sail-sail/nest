// deno-lint-ignore-file prefer-const no-unused-vars ban-types
import {
  get_is_debug,
  get_is_silent_mode,
  get_is_creating,
  useMaybeContext,
  getCacheEnabled,
} from "/lib/context.ts";

import sqlstring from "sqlstring";

import dayjs from "dayjs";

import {
  getDebugSearch,
  splitCreateArr,
  FIND_ALL_IDS_LIMIT,
} from "/lib/util/dao_util.ts";

import {
  log,
  error,
  escapeDec,
  reqDate,
  delCache as delCacheCtx,
  query,
  queryOne,
  execute,
  QueryArgs,
} from "/lib/context.ts";

import {
  getParsedEnv,
} from "/lib/env.ts";

import {
  isNotEmpty,
  isEmpty,
  sqlLike,
  shortUuidV4,
  hash,
} from "/lib/util/string_util.ts";

import { ServiceException } from "/lib/exceptions/service.exception.ts";

import * as validators from "/lib/validators/mod.ts";

import {
  getDict,
} from "/src/base/dict_detail/dict_detail.dao.ts";

import { UniqueException } from "/lib/exceptions/unique.execption.ts";

import {

  get_usr_id,
} from "/lib/auth/auth.dao.ts";

import {
  getTenant_id,
} from "/src/base/usr/usr.dao.ts";

import {
  existByIdTenant,
} from "/gen/base/tenant/tenant.dao.ts";

import {
  UniqueType,
  SortOrderEnum,
} from "/gen/types.ts";

import type {
  InputMaybe,
  PageInput,
  SortInput,
  DictbizType,
} from "/gen/types.ts";

import {
  findAllDictbizDetail,
  createDictbizDetail,
  deleteByIdsDictbizDetail,
  revertByIdsDictbizDetail,
  updateByIdDictbizDetail,
  forceDeleteByIdsDictbizDetail,
} from "/gen/base/dictbiz_detail/dictbiz_detail.dao.ts";

import {
  findByIdUsr,
} from "/gen/base/usr/usr.dao.ts";

import {
  getPagePathDictbiz,
  getTableNameDictbiz,
} from "./dictbiz.model.ts";

async function getWhereQuery(
  args: QueryArgs,
  search?: Readonly<DictbizSearch>,
  options?: {
  },
): Promise<string> {
  
  let whereQuery = "";
  whereQuery += ` t.is_deleted=${ args.push(search?.is_deleted == null ? 0 : search.is_deleted) }`;
  
  if (search?.tenant_id == null) {
    const usr_id = await get_usr_id();
    const tenant_id = await getTenant_id(usr_id);
    if (tenant_id) {
      whereQuery += ` and t.tenant_id=${ args.push(tenant_id) }`;
    }
  } else if (search?.tenant_id != null && search?.tenant_id !== "-") {
    whereQuery += ` and t.tenant_id=${ args.push(search.tenant_id) }`;
  }
  if (isNotEmpty(search?.keyword)) {
    whereQuery += " and (";
    whereQuery += ` t.code like ${ args.push("%" + sqlLike(search?.keyword) + "%") }`;
    whereQuery += " or";
    whereQuery += ` t.lbl like ${ args.push("%" + sqlLike(search?.keyword) + "%") }`;
    whereQuery += " or";
    whereQuery += ` t.rem like ${ args.push("%" + sqlLike(search?.keyword) + "%") }`;
    whereQuery += ")";
  }
  if (search?.id != null) {
    whereQuery += ` and t.id=${ args.push(search?.id) }`;
  }
  if (search?.ids != null) {
    whereQuery += ` and t.id in (${ args.push(search.ids) })`;
  }
  if (search?.code != null) {
    whereQuery += ` and t.code=${ args.push(search.code) }`;
  }
  if (isNotEmpty(search?.code_like)) {
    whereQuery += ` and t.code like ${ args.push("%" + sqlLike(search?.code_like) + "%") }`;
  }
  if (search?.lbl != null) {
    whereQuery += ` and t.lbl=${ args.push(search.lbl) }`;
  }
  if (isNotEmpty(search?.lbl_like)) {
    whereQuery += ` and t.lbl like ${ args.push("%" + sqlLike(search?.lbl_like) + "%") }`;
  }
  if (search?.is_add != null) {
    whereQuery += ` and t.is_add in (${ args.push(search?.is_add) })`;
  }
  if (search?.type != null) {
    whereQuery += ` and t.type in (${ args.push(search.type) })`;
  }
  if (search?.is_enabled != null) {
    whereQuery += ` and t.is_enabled in (${ args.push(search.is_enabled) })`;
  }
  if (search?.order_by != null) {
    if (search.order_by[0] != null) {
      whereQuery += ` and t.order_by>=${ args.push(search.order_by[0]) }`;
    }
    if (search.order_by[1] != null) {
      whereQuery += ` and t.order_by<=${ args.push(search.order_by[1]) }`;
    }
  }
  if (search?.rem != null) {
    whereQuery += ` and t.rem=${ args.push(search.rem) }`;
  }
  if (isNotEmpty(search?.rem_like)) {
    whereQuery += ` and t.rem like ${ args.push("%" + sqlLike(search?.rem_like) + "%") }`;
  }
  if (search?.create_usr_id != null) {
    whereQuery += ` and t.create_usr_id in (${ args.push(search.create_usr_id) })`;
  }
  if (search?.create_usr_id_is_null) {
    whereQuery += ` and t.create_usr_id is null`;
  }
  if (search?.create_usr_id_lbl != null) {
    whereQuery += ` and t.create_usr_id_lbl in (${ args.push(search.create_usr_id_lbl) })`;
  }
  if (isNotEmpty(search?.create_usr_id_lbl_like)) {
    whereQuery += ` and t.create_usr_id_lbl like ${ args.push("%" + sqlLike(search.create_usr_id_lbl_like) + "%") }`;
  }
  if (search?.create_time != null) {
    if (search.create_time[0] != null) {
      whereQuery += ` and t.create_time>=${ args.push(search.create_time[0]) }`;
    }
    if (search.create_time[1] != null) {
      whereQuery += ` and t.create_time<=${ args.push(search.create_time[1]) }`;
    }
  }
  if (search?.update_usr_id != null) {
    whereQuery += ` and t.update_usr_id in (${ args.push(search.update_usr_id) })`;
  }
  if (search?.update_usr_id_is_null) {
    whereQuery += ` and t.update_usr_id is null`;
  }
  if (search?.update_usr_id_lbl != null) {
    whereQuery += ` and t.update_usr_id_lbl in (${ args.push(search.update_usr_id_lbl) })`;
  }
  if (isNotEmpty(search?.update_usr_id_lbl_like)) {
    whereQuery += ` and t.update_usr_id_lbl like ${ args.push("%" + sqlLike(search.update_usr_id_lbl_like) + "%") }`;
  }
  if (search?.update_time != null) {
    if (search.update_time[0] != null) {
      whereQuery += ` and t.update_time>=${ args.push(search.update_time[0]) }`;
    }
    if (search.update_time[1] != null) {
      whereQuery += ` and t.update_time<=${ args.push(search.update_time[1]) }`;
    }
  }
  return whereQuery;
}

// deno-lint-ignore require-await
async function getFromQuery(
  args: QueryArgs,
  search?: Readonly<DictbizSearch>,
  options?: {
  },
) {
  let fromQuery = `base_dictbiz t`;
  return fromQuery;
}

// MARK: findCountDictbiz
/** 根据条件查找业务字典总数 */
export async function findCountDictbiz(
  search?: Readonly<DictbizSearch>,
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "findCountDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ method }:`;
    if (search) {
      msg += ` search:${ getDebugSearch(search) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (search?.id === "") {
    return 0;
  }
  if (search && search.ids && search.ids.length === 0) {
    return 0;
  }
  // 数据类型
  if (search && search.type != null) {
    const len = search.type.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.type.length > ${ ids_limit }`);
    }
  }
  // 启用
  if (search && search.is_enabled != null) {
    const len = search.is_enabled.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_enabled.length > ${ ids_limit }`);
    }
  }
  // 创建人
  if (search && search.create_usr_id != null) {
    const len = search.create_usr_id.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.create_usr_id.length > ${ ids_limit }`);
    }
  }
  // 更新人
  if (search && search.update_usr_id != null) {
    const len = search.update_usr_id.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.update_usr_id.length > ${ ids_limit }`);
    }
  }
  
  const args = new QueryArgs();
  let sql = `select count(1) total from (select 1 from ${ await getFromQuery(args, search, options) }`;
  const whereQuery = await getWhereQuery(args, search, options);
  if (isNotEmpty(whereQuery)) {
    sql += ` where ${ whereQuery }`;
  }
  sql += ` group by t.id) t`;
  
  const cacheEnabled = getCacheEnabled();
  
  let cacheKey1 = "";
  let cacheKey2 = "";
  
  if (cacheEnabled) {
    cacheKey1 = `dao.sql.${ table }`;
    cacheKey2 = await hash(JSON.stringify({ sql, args }));
  }
  
  interface Result {
    total: number,
  }
  const model = await queryOne<Result>(sql, args, { cacheKey1, cacheKey2 });
  let result = Number(model?.total || 0);
  
  return result;
}

// MARK: findAllDictbiz
/** 根据搜索条件和分页查找业务字典列表 */
export async function findAllDictbiz(
  search?: Readonly<DictbizSearch>,
  page?: Readonly<PageInput>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<DictbizModel[]> {
  
  const table = getTableNameDictbiz();
  const method = "findAllDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (search) {
      msg += ` search:${ getDebugSearch(search) }`;
    }
    if (page && Object.keys(page).length > 0) {
      msg += ` page:${ JSON.stringify(page) }`;
    }
    if (sort && Object.keys(sort).length > 0) {
      msg += ` sort:${ JSON.stringify(sort) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (search?.id === "") {
    return [ ];
  }
  if (search && search.ids && search.ids.length === 0) {
    return [ ];
  }
  // 数据类型
  if (search && search.type != null) {
    const len = search.type.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.type.length > ${ ids_limit }`);
    }
  }
  // 启用
  if (search && search.is_enabled != null) {
    const len = search.is_enabled.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_enabled.length > ${ ids_limit }`);
    }
  }
  // 创建人
  if (search && search.create_usr_id != null) {
    const len = search.create_usr_id.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.create_usr_id.length > ${ ids_limit }`);
    }
  }
  // 更新人
  if (search && search.update_usr_id != null) {
    const len = search.update_usr_id.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.update_usr_id.length > ${ ids_limit }`);
    }
  }
  
  const args = new QueryArgs();
  let sql = `select f.* from (select t.*
    from
      ${ await getFromQuery(args, search, options) }
  `;
  const whereQuery = await getWhereQuery(args, search, options);
  if (isNotEmpty(whereQuery)) {
    sql += ` where ${ whereQuery }`;
  }
  sql += ` group by t.id`;
  
  sort = sort ?? [ ];
  sort = sort.filter((item) => item.prop);
  
  sort.push({
    prop: "order_by",
    order: SortOrderEnum.Asc,
  });
  
  if (!sort.some((item) => item.prop === "create_time")) {
    sort.push({
      prop: "create_time",
      order: SortOrderEnum.Desc,
    });
  }
  
  // 主排序值重复时用 id 兜底定序, 保证 limit/offset 翻页不重复不漏行
  sort.push({
    prop: "t.id",
    order: sort[0]?.order ?? SortOrderEnum.Asc,
  });
  
  // 同一个 prop 只保留第一次出现的排序方向, 避免拼出重复的 order by 项
  const usedProps: string[] = [ ];
  for (let i = 0; i < sort.length; i++) {
    const item = sort[i];
    const prop = item.prop;
    if (!prop || usedProps.includes(prop)) {
      continue;
    }
    usedProps.push(prop);
    if (i === 0) {
      sql += ` order by`;
    } else {
      sql += `,`;
    }
    sql += ` ${ sqlstring.escapeId(prop) } ${ escapeDec(item.order) }`;
  }
  sql += `) f`;
  
  if (page?.pgSize) {
    sql += ` limit ${ Number(page?.pgOffset) || 0 },${ Number(page.pgSize) }`;
  }
  
  const cacheEnabled = getCacheEnabled();
  
  let cacheKey1 = "";
  let cacheKey2 = "";
  
  if (cacheEnabled) {
    cacheKey1 = `dao.sql.${ table }`;
    cacheKey2 = await hash(JSON.stringify({ sql, args }));
  }
  
  const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
  
  const result = await query<DictbizModel>(
    sql,
    args,
    {
      cacheKey1,
      cacheKey2,
      debug: is_debug_sql,
    },
  );
  
  if (page?.isResultLimit !== false) {
    let find_all_result_limit = Number(getParsedEnv("server_find_all_result_limit")) || 1000;
    const len = result.length;
    if (len > find_all_result_limit) {
      throw new Error(`结果集过大, 超过 ${ find_all_result_limit }`);
    }
  }
  
  const [
    typeDict, // 数据类型
    is_enabledDict, // 启用
  ] = await getDict([
    "dict_type",
    "is_enabled",
  ]);
  
  // 业务字典明细
  const dictbiz_detail_models = await findAllDictbizDetail(
    {
      dictbiz_id: result.map((item) => item.id),
      is_deleted: search?.is_deleted,
    },
    undefined,
    undefined,
    options,
  );
  
  for (let i = 0; i < result.length; i++) {
    const model = result[i];
    
    // 数据类型
    let type_lbl = model.type as string;
    if (!isEmpty(model.type)) {
      const dictItem = typeDict.find((dictItem) => dictItem.val === model.type);
      if (dictItem) {
        type_lbl = dictItem.lbl;
      }
    }
    model.type_lbl = type_lbl || "";
    
    // 启用
    let is_enabled_lbl = model.is_enabled?.toString() || "";
    if (model.is_enabled != null) {
      const dictItem = is_enabledDict.find((dictItem) => dictItem.val === String(model.is_enabled));
      if (dictItem) {
        is_enabled_lbl = dictItem.lbl;
      }
    }
    model.is_enabled_lbl = is_enabled_lbl || "";
    
    // 创建时间
    if (model.create_time) {
      const create_time = dayjs(model.create_time);
      if (create_time.isValid()) {
        model.create_time = create_time.format("YYYY-MM-DDTHH:mm:ss");
        model.create_time_lbl = create_time.format("YYYY-MM-DD HH:mm:ss");
      } else {
        model.create_time_lbl = (model.create_time || "").toString();
      }
    } else {
      model.create_time_lbl = "";
    }
    
    // 更新时间
    if (model.update_time) {
      const update_time = dayjs(model.update_time);
      if (update_time.isValid()) {
        model.update_time = update_time.format("YYYY-MM-DDTHH:mm:ss");
        model.update_time_lbl = update_time.format("YYYY-MM-DD HH:mm:ss");
      } else {
        model.update_time_lbl = (model.update_time || "").toString();
      }
    } else {
      model.update_time_lbl = "";
    }
    
    // 业务字典明细
    model.dictbiz_detail = dictbiz_detail_models
      .filter((item) => item.dictbiz_id === model.id);
  }
  
  return result;
}

// MARK: setIdByLblDictbiz
/** 根据lbl翻译业务字典, 外键关联id, 日期 */
export async function setIdByLblDictbiz(
  input: DictbizInput,
) {
  
  const options = {
    is_debug: false,
  };
  
  const [
    typeDict, // 数据类型
    is_enabledDict, // 启用
  ] = await getDict([
    "dict_type",
    "is_enabled",
  ]);
  
  // 数据类型
  if (isNotEmpty(input.type_lbl) && input.type == null) {
    const val = typeDict.find((itemTmp) => itemTmp.lbl === input.type_lbl)?.val;
    if (val != null) {
      input.type = val as DictbizType;
    }
  } else if (isEmpty(input.type_lbl) && input.type != null) {
    const lbl = typeDict.find((itemTmp) => itemTmp.val === input.type)?.lbl || "";
    input.type_lbl = lbl;
  }
  
  // 启用
  if (isNotEmpty(input.is_enabled_lbl) && input.is_enabled == null) {
    const val = is_enabledDict.find((itemTmp) => itemTmp.lbl === input.is_enabled_lbl)?.val;
    if (val != null) {
      input.is_enabled = Number(val);
    }
  } else if (isEmpty(input.is_enabled_lbl) && input.is_enabled != null) {
    const lbl = is_enabledDict.find((itemTmp) => itemTmp.val === String(input.is_enabled))?.lbl || "";
    input.is_enabled_lbl = lbl;
  }
}

// MARK: getFieldCommentsDictbiz
/** 获取业务字典字段注释 */
export async function getFieldCommentsDictbiz(): Promise<DictbizFieldComment> {
  const field_comments: DictbizFieldComment = {
    id: "ID",
    code: "编码",
    lbl: "名称",
    is_add: "可新增",
    type: "数据类型",
    type_lbl: "数据类型",
    is_enabled: "启用",
    is_enabled_lbl: "启用",
    order_by: "排序",
    rem: "备注",
    create_usr_id: "创建人",
    create_usr_id_lbl: "创建人",
    create_time: "创建时间",
    create_time_lbl: "创建时间",
    update_usr_id: "更新人",
    update_usr_id_lbl: "更新人",
    update_time: "更新时间",
    update_time_lbl: "更新时间",
  };
  
  return field_comments;
}

// MARK: findByUniqueDictbiz
/** 通过唯一约束获得业务字典列表 */
export async function findByUniqueDictbiz(
  search0: Readonly<DictbizInput>,
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizModel[]> {
  
  const table = getTableNameDictbiz();
  const method = "findByUniqueDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (search0) {
      msg += ` search0:${ getDebugSearch(search0) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (search0.id) {
    const model = await findOneDictbiz(
      {
        id: search0.id,
      },
      undefined,
      options,
    );
    if (!model) {
      return [ ];
    }
    return [ model ];
  }
  const models: DictbizModel[] = [ ];
  {
    let canFind = true;
    if (search0.code == null) {
      canFind = false;
    }
    const code = search0.code;
    if (canFind) {
      const modelTmps = await findAllDictbiz(
        {
          tenant_id: search0.tenant_id,
          code,
        },
        undefined,
        undefined,
        options,
      );
      models.push(...modelTmps);
    }
  }
  {
    let canFind = true;
    if (search0.lbl == null) {
      canFind = false;
    }
    const lbl = search0.lbl;
    if (canFind) {
      const modelTmps = await findAllDictbiz(
        {
          tenant_id: search0.tenant_id,
          lbl,
        },
        undefined,
        undefined,
        options,
      );
      models.push(...modelTmps);
    }
  }
  
  return models;
}

/** 根据唯一约束对比对象是否相等 */
export function equalsByUniqueDictbiz(
  oldModel: Readonly<DictbizModel>,
  input: Readonly<DictbizInput>,
): boolean {
  
  if (!oldModel || !input) {
    return false;
  }
  if (
    oldModel.code === input.code
  ) {
    return true;
  }
  if (
    oldModel.lbl === input.lbl
  ) {
    return true;
  }
  return false;
}

// MARK: checkByUniqueDictbiz
/** 通过唯一约束检查 业务字典 是否已经存在 */
export async function checkByUniqueDictbiz(
  input: Readonly<DictbizInput>,
  oldModel: Readonly<DictbizModel>,
  uniqueType: Readonly<UniqueType> = UniqueType.Throw,
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizId | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const isEquals = equalsByUniqueDictbiz(oldModel, input);
  
  if (isEquals) {
    if (uniqueType === UniqueType.Throw) {
      throw new UniqueException("业务字典 重复");
    }
    if (uniqueType === UniqueType.Update) {
      const id: DictbizId = await updateByIdDictbiz(
        oldModel.id,
        {
          ...input,
          id: undefined,
        },
        options,
      );
      return id;
    }
    if (uniqueType === UniqueType.Ignore) {
      // 静默跳过: 返回已存在的数据 id, 调用方不会再插入
      return oldModel.id;
    }
  }
  return;
}

// MARK: getUniqueKeysDictbiz
/** 计算唯一键, 用于同一批次内的数据去重 */
export function getUniqueKeysDictbiz(
  input: Readonly<DictbizInput>,
  is_silent_mode: boolean,
  auth?: {
    tenant_id?: TenantId;
    usr_id?: UsrId;
  },
): string[] {
  
  const keys: string[] = [ ];
  
  {
    const parts: string[] = [ ];
    
    const tenant_id = input.tenant_id ?? auth?.tenant_id ?? "";
    parts.push(`tenant_id=${ tenant_id }`);
    
    if (input.code != null) {
      parts.push(`code=${ input.code }`);
    }
    
    if (parts.length === 2) {
      keys.push(parts.join(String.fromCharCode(1)));
    }
  }
  
  {
    const parts: string[] = [ ];
    
    const tenant_id = input.tenant_id ?? auth?.tenant_id ?? "";
    parts.push(`tenant_id=${ tenant_id }`);
    
    if (input.lbl != null) {
      parts.push(`lbl=${ input.lbl }`);
    }
    
    if (parts.length === 2) {
      keys.push(parts.join(String.fromCharCode(1)));
    }
  }
  
  
  return keys;
}

// MARK: findOneDictbiz
/** 根据条件查找第一业务字典 */
export async function findOneDictbiz(
  search?: Readonly<DictbizSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizModel | undefined> {
  
  const table = getTableNameDictbiz();
  const method = "findOneDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (search) {
      msg += ` search:${ getDebugSearch(search) }`;
    }
    if (sort) {
      msg += ` sort:${ JSON.stringify(sort) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const page: PageInput = {
    pgOffset: 0,
    pgSize: 1,
  };
  
  const dictbiz_models = await findAllDictbiz(
    search,
    page,
    sort,
    options,
  );
  
  const dictbiz_model = dictbiz_models[0];
  
  return dictbiz_model;
}

// MARK: findOneOkDictbiz
/** 根据条件查找第一业务字典, 如果不存在则抛错 */
export async function findOneOkDictbiz(
  search?: Readonly<DictbizSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizModel> {
  
  const table = getTableNameDictbiz();
  const method = "findOneOkDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (search) {
      msg += ` search:${ getDebugSearch(search) }`;
    }
    if (sort) {
      msg += ` sort:${ JSON.stringify(sort) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const page: PageInput = {
    pgOffset: 0,
    pgSize: 1,
  };
  
  const dictbiz_models = await findAllDictbiz(
    search,
    page,
    sort,
    options,
  );
  
  const dictbiz_model = dictbiz_models[0];
  
  if (!dictbiz_model) {
    const err_msg = "此 业务字典 已被删除";
    throw new Error(err_msg);
  }
  
  return dictbiz_model;
}

// MARK: findByIdDictbiz
/** 根据 id 查找业务字典 */
export async function findByIdDictbiz(
  id: DictbizId,
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizModel | undefined> {
  
  const table = getTableNameDictbiz();
  const method = "findByIdDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (id) {
      msg += ` id:${ id }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!id) {
    return;
  }
  
  const dictbiz_model = await findOneDictbiz(
    {
      id,
    },
    undefined,
    options,
  );
  
  return dictbiz_model;
}

// MARK: findByIdOkDictbiz
/** 根据 id 查找业务字典, 如果不存在则抛错 */
export async function findByIdOkDictbiz(
  id: DictbizId,
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizModel> {
  
  const table = getTableNameDictbiz();
  const method = "findByIdOkDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (id) {
      msg += ` id:${ id }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const dictbiz_model = await findByIdDictbiz(
    id,
    options,
  );
  
  if (!dictbiz_model) {
    const err_msg = "此 业务字典 已被删除";
    console.error(`${ err_msg } id: ${ id }`);
    throw new Error(err_msg);
  }
  
  return dictbiz_model;
}

// MARK: findByIdsDictbiz
/** 根据 ids 查找业务字典 */
export async function findByIdsDictbiz(
  ids: DictbizId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizModel[]> {
  
  const table = getTableNameDictbiz();
  const method = "findByIdsDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (ids) {
      msg += ` ids:${ ids }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!ids || ids.length === 0) {
    return [ ];
  }
  
  const models = await findAllDictbiz(
    {
      ids,
    },
    undefined,
    undefined,
    options,
  );
  
  const models2 = ids
    .map((id) => models.find((item) => item.id === id))
    .filter((item) => !!item);
  
  return models2;
}

// MARK: findByIdsOkDictbiz
/** 根据 ids 查找业务字典, 出现查询不到的 id 则报错 */
export async function findByIdsOkDictbiz(
  ids: DictbizId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DictbizModel[]> {
  
  const table = getTableNameDictbiz();
  const method = "findByIdsOkDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (ids) {
      msg += ` ids:${ ids }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const models = await findByIdsDictbiz(
    ids,
    options,
  );
  
  if (models.length !== ids.length) {
    const err_msg = "此 业务字典 已被删除";
    throw err_msg;
  }
  
  const models2 = ids.map((id) => {
    const model = models.find((item) => item.id === id);
    if (!model) {
      const err_msg = "此 业务字典 已被删除";
      throw err_msg;
    }
    return model;
  });
  
  return models2;
}

// MARK: existsDictbiz
/** 根据搜索条件判断业务字典是否存在 */
export async function existsDictbiz(
  search?: Readonly<DictbizSearch>,
  options?: {
    is_debug?: boolean;
  },
): Promise<boolean> {
  
  const table = getTableNameDictbiz();
  const method = "existsDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (search) {
      msg += ` search:${ getDebugSearch(search) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  const model = await findOneDictbiz(search, undefined, options);
  const exist = !!model;
  
  return exist;
}

// MARK: existByIdDictbiz
/** 根据id判断业务字典是否存在 */
export async function existByIdDictbiz(
  id?: DictbizId | null,
  options?: {
    is_debug?: boolean;
  },
) {
  
  const table = getTableNameDictbiz();
  const method = "existByIdDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (id == null) {
    return false;
  }
  
  const args = new QueryArgs();
  const sql = `select 1 e from base_dictbiz t where t.id=${ args.push(id) } and t.is_deleted = 0 limit 1`;
  
  const cacheEnabled = getCacheEnabled();
  
  let cacheKey1 = "";
  let cacheKey2 = "";
  
  if (cacheEnabled) {
    cacheKey1 = `dao.sql.${ table }`;
    cacheKey2 = await hash(JSON.stringify({ sql, args }));
  }
  
  const queryOptions = {
    cacheKey1,
    cacheKey2,
  };
  
  interface Result {
    e: number,
  }
  const model = await queryOne<Result>(
    sql,
    args,
    queryOptions,
  );
  const result = !!model?.e;
  
  return result;
}

// MARK: validateIsEnabledDictbiz
/** 校验业务字典是否启用 */
export async function validateIsEnabledDictbiz(
  model: Readonly<DictbizModel>,
) {
  if (model.is_enabled == 0) {
    throw "业务字典 已禁用";
  }
}

// MARK: validateOptionDictbiz
/** 校验业务字典是否存在 */
export async function validateOptionDictbiz(
  model?: DictbizModel,
) {
  if (!model) {
    const err_msg = "业务字典 不存在";
    error(new Error(err_msg));
    throw err_msg;
  }
  return model;
}

// MARK: validateDictbiz
/** 业务字典增加和修改时校验输入 */
export async function validateDictbiz(
  input: Readonly<DictbizInput>,
  options?: {
    /** create: 校验必填; update: 只校验已传字段 */
    mode?: "create" | "update";
  },
) {
  const mode = options?.mode ?? "update";
  const fieldComments = await getFieldCommentsDictbiz();

  
  if (mode === "create") {
    
    // 编码
    await validators.required(
      input.code,
      fieldComments.code,
    );
    
    // 名称
    await validators.required(
      input.lbl,
      fieldComments.lbl,
    );
    
    // 数据类型
    await validators.required(
      input.type,
      fieldComments.type,
    );
    
  }
  
  // ID
  await validators.chars_max_length(
    input.id,
    22,
    fieldComments.id,
  );
  await validators.chars_min_length(
    input.id,
    22,
    fieldComments.id,
  );
  
  // 编码
  await validators.chars_max_length(
    input.code,
    50,
    fieldComments.code,
  );
  
  // 名称
  await validators.chars_max_length(
    input.lbl,
    200,
    fieldComments.lbl,
  );
  
  // 备注
  await validators.chars_max_length(
    input.rem,
    100,
    fieldComments.rem,
  );
  
  // 创建人
  await validators.chars_max_length(
    input.create_usr_id,
    22,
    fieldComments.create_usr_id,
  );
  
  // 更新人
  await validators.chars_max_length(
    input.update_usr_id,
    22,
    fieldComments.update_usr_id,
  );
  
}

// MARK: createReturnDictbiz
/** 创建 业务字典 并返回 */
export async function createReturnDictbiz(
  input: Readonly<DictbizInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DictbizModel> {
  
  const table = getTableNameDictbiz();
  const method = "createReturnDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (input) {
      msg += ` input:${ JSON.stringify(input) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!input) {
    throw new Error(`input is required in dao: ${ table }`);
  }
  
  const [
    id,
  ] = await _creates([ input ], options);
  
  const model = await validateOptionDictbiz(
    await findOneDictbiz(
      {
        id,
      },
      undefined,
      options,
    ),
  );
  
  return model;
}

// MARK: createDictbiz
/** 创建 业务字典 */
export async function createDictbiz(
  input: Readonly<DictbizInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DictbizId> {
  
  const table = getTableNameDictbiz();
  const method = "createDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (input) {
      msg += ` input:${ JSON.stringify(input) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!input) {
    throw new Error(`input is required in dao: ${ table }`);
  }
  
  const [
    id,
  ] = await _creates([ input ], options);
  
  return id;
}

// MARK: createsReturnDictbiz
/** 批量创建 业务字典 并返回 */
export async function createsReturnDictbiz(
  inputs: DictbizInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DictbizModel[]> {
  
  const table = getTableNameDictbiz();
  const method = "createsReturnDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (inputs) {
      msg += ` inputs:${ JSON.stringify(inputs) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const ids = await _creates(inputs, options);
  
  const models = await findByIdsDictbiz(ids, options);
  
  return models;
}

// MARK: createsDictbiz
/** 批量创建 业务字典 */
export async function createsDictbiz(
  inputs: DictbizInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DictbizId[]> {
  
  const table = getTableNameDictbiz();
  const method = "createsDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (inputs) {
      msg += ` inputs:${ JSON.stringify(inputs) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const ids = await _creates(inputs, options);
  
  return ids;
}

async function _creates(
  inputs: DictbizInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DictbizId[]> {
  
  if (inputs.length === 0) {
    return [ ];
  }
  
  const table = getTableNameDictbiz();
  
  const is_silent_mode = get_is_silent_mode(options?.is_silent_mode);
  
  const ids2: DictbizId[] = [ ];
  const inputs2: DictbizInput[] = [ ];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  const batch_map = new Map<string, DictbizId>();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  const pending_updates: [ DictbizId, DictbizInput ][] = [ ];
  // 批内去重所需的有效值, 只解析一次, 避免逐条查询
  const batch_auth: {
    tenant_id?: TenantId;
    usr_id?: UsrId;
  } = { };
  const has_batch_context = !!useMaybeContext();
  let batch_usr_id_loaded = false;
  let batch_tenant_id_loaded = false;
  
  for (const input of inputs) {
  
    if (input.id) {
      throw new Error(`Can not set id when create in dao: ${ table }`);
    }
    
    const new_id = shortUuidV4<DictbizId>();
    
    if (has_batch_context) {
      if (!batch_tenant_id_loaded && input.tenant_id == null) {
        if (!batch_usr_id_loaded) {
          batch_auth.usr_id = await get_usr_id();
          batch_usr_id_loaded = true;
        }
        batch_auth.tenant_id = await getTenant_id(batch_auth.usr_id);
        batch_tenant_id_loaded = true;
      }
    }
    
    const unique_keys = getUniqueKeysDictbiz(
      input,
      is_silent_mode,
      batch_auth,
    );
    
    // 同批次去重: 本批次数据尚未入库, 无法通过数据库查询发现批内重复
    let old_id: DictbizId | undefined = undefined;
    for (const key of unique_keys) {
      const exists_id = batch_map.get(key);
      if (exists_id) {
        old_id = exists_id;
        break;
      }
    }
    if (old_id) {
      const unique_type = options?.uniqueType ?? UniqueType.Throw;
      if (unique_type === UniqueType.Throw) {
        throw new UniqueException("业务字典 重复");
      }
      if (unique_type === UniqueType.Ignore) {
        ids2.push(old_id);
        continue;
      }
      if (unique_type === UniqueType.Update) {
        pending_updates.push([ old_id, input ]);
        ids2.push(old_id);
        continue;
      }
    }
    
    for (const key of unique_keys) {
      batch_map.set(key, new_id);
    }
    
    const oldModels = await findByUniqueDictbiz(input, options);
    if (oldModels.length > 0) {
      let id: DictbizId | undefined = undefined;
      for (const oldModel of oldModels) {
        id = await checkByUniqueDictbiz(
          input,
          oldModel,
          options?.uniqueType,
          options,
        );
        if (id) {
          break;
        }
      }
      if (id) {
        for (const key of unique_keys) {
          batch_map.set(key, id);
        }
        ids2.push(id);
        continue;
      }
      inputs2.push(input);
    } else {
      inputs2.push(input);
    }
    
    input.id = new_id;
    ids2.push(new_id);
  }
  
  if (inputs2.length === 0) {
    // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
    for (const [ id, input ] of pending_updates) {
      await updateByIdDictbiz(
        id,
        input,
        {
          is_debug: options?.is_debug,
          is_silent_mode: options?.is_silent_mode,
          uniqueType: UniqueType.Update as unknown as Exclude<UniqueType, UniqueType.Update>,
        },
      );
    }
    return ids2;
  }
  
  const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
  
  await delCacheDictbiz();
  
  const args = new QueryArgs();
  let sql = "insert into base_dictbiz(id,create_time,update_time,tenant_id,create_usr_id,create_usr_id_lbl,update_usr_id,update_usr_id_lbl,code,lbl,is_add,type,is_enabled,order_by,rem,is_sys)values";
  
  const inputs2Arr = splitCreateArr(inputs2);
  for (const inputs2 of inputs2Arr) {
    for (let i = 0; i < inputs2.length; i++) {
      const input = inputs2[i];
      sql += `(${ args.push(input.id) }`;
      if (!is_silent_mode) {
        if (input.create_time != null || input.create_time_save_null) {
          sql += `,${ args.push(input.create_time) }`;
        } else {
          sql += `,${ args.push(reqDate()) }`;
        }
      } else {
        if (input.create_time != null || input.create_time_save_null) {
          sql += `,${ args.push(input.create_time) }`;
        } else {
          sql += `,null`;
        }
      }
      if (input.update_time != null || input.update_time_save_null) {
        sql += `,${ args.push(input.update_time) }`;
      } else {
        sql += `,null`;
      }
      if (input.tenant_id == null) {
        const usr_id = await get_usr_id();
        const tenant_id = await getTenant_id(usr_id);
        if (tenant_id) {
          sql += `,${ args.push(tenant_id) }`;
        } else {
          sql += ",default";
        }
      } else if (input.tenant_id as unknown as string === "-") {
        sql += ",default";
      } else {
        sql += `,${ args.push(input.tenant_id) }`;
      }
      if (!is_silent_mode) {
        if (input.create_usr_id == null) {
          let usr_id = await get_usr_id();
          let usr_lbl = "";
          if (usr_id) {
            const usr_model = await findByIdUsr(usr_id, options);
            if (!usr_model) {
              usr_id = undefined;
            } else {
              usr_lbl = usr_model.lbl;
            }
          }
          if (usr_id != null) {
            sql += `,${ args.push(usr_id) }`;
          } else {
            sql += ",default";
          }
          sql += `,${ args.push(usr_lbl) }`;
        } else if (input.create_usr_id as unknown as string === "-") {
          sql += ",default";
          sql += ",default";
        } else {
          let usr_id: UsrId | undefined = input.create_usr_id;
          let usr_lbl = "";
          const usr_model = await findByIdUsr(usr_id, options);
          if (!usr_model) {
            usr_id = undefined;
            usr_lbl = "";
          } else {
            usr_lbl = usr_model.lbl;
          }
          if (usr_id) {
            sql += `,${ args.push(usr_id) }`;
          } else {
            sql += ",default";
          }
          sql += `,${ args.push(usr_lbl) }`;
        }
      } else {
        if (input.create_usr_id == null) {
          sql += ",default";
        } else {
          sql += `,${ args.push(input.create_usr_id) }`;
        }
        if (input.create_usr_id_lbl == null) {
          sql += ",default";
        } else {
          sql += `,${ args.push(input.create_usr_id_lbl) }`;
        }
      }
      if (input.update_usr_id != null) {
        sql += `,${ args.push(input.update_usr_id) }`;
      } else {
        sql += ",default";
      }
      if (input.update_usr_id_lbl != null) {
        sql += `,${ args.push(input.update_usr_id_lbl) }`;
      } else {
        sql += ",default";
      }
      if (input.code != null) {
        sql += `,${ args.push(input.code) }`;
      } else {
        sql += ",default";
      }
      if (input.lbl != null) {
        sql += `,${ args.push(input.lbl) }`;
      } else {
        sql += ",default";
      }
      if (input.is_add != null) {
        sql += `,${ args.push(input.is_add) }`;
      } else {
        sql += ",default";
      }
      if (input.type != null) {
        sql += `,${ args.push(input.type) }`;
      } else {
        sql += ",default";
      }
      if (input.is_enabled != null) {
        sql += `,${ args.push(input.is_enabled) }`;
      } else {
        sql += ",default";
      }
      if (input.order_by != null) {
        sql += `,${ args.push(input.order_by) }`;
      } else {
        sql += ",default";
      }
      if (input.rem != null) {
        sql += `,${ args.push(input.rem) }`;
      } else {
        sql += ",default";
      }
      if (input.is_sys != null) {
        sql += `,${ args.push(input.is_sys) }`;
      } else {
        sql += ",default";
      }
      sql += ")";
      if (i !== inputs2.length - 1) {
        sql += ",";
      }
    }
  }
  
  const res = await execute(sql, args, {
    debug: is_debug_sql,
  });
  const affectedRows = res.affectedRows;
  
  if (affectedRows !== inputs2.length) {
    throw new Error(`affectedRows: ${ affectedRows } != ${ inputs2.length }`);
  }
  
  for (let i = 0; i < inputs2.length; i++) {
    const input = inputs2[i];
    
    // 业务字典明细
    const dictbiz_detail_input = input.dictbiz_detail;
    if (dictbiz_detail_input && dictbiz_detail_input.length > 0) {
      for (let i = 0; i < dictbiz_detail_input.length; i++) {
        const model = dictbiz_detail_input[i];
        model.dictbiz_id = input.id;
        await createDictbizDetail(model, options);
      }
    }
  }
  
  await delCacheDictbiz();
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (const [ id, input ] of pending_updates) {
    await updateByIdDictbiz(
      id,
      input,
      {
        is_debug: options?.is_debug,
        is_silent_mode: options?.is_silent_mode,
        uniqueType: UniqueType.Update as unknown as Exclude<UniqueType, UniqueType.Update>,
      },
    );
  }
  
  return ids2;
}

// MARK: delCacheDictbiz
/** 删除缓存 */
export async function delCacheDictbiz() {
  await delCacheCtx(`dao.sql.base_dictbiz`);
}

// MARK: updateTenantByIdDictbiz
/** 业务字典 根据 id 修改 租户id */
export async function updateTenantByIdDictbiz(
  id: DictbizId,
  tenant_id: TenantId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "updateTenantByIdDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (id) {
      msg += ` id:${ id } `;
    }
    if (tenant_id) {
      msg += ` tenant_id:${ tenant_id }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const tenantExist = await existByIdTenant(tenant_id, options);
  if (!tenantExist) {
    return 0;
  }
  
  const args = new QueryArgs();
  const sql = `update base_dictbiz set tenant_id=${ args.push(tenant_id) } where id=${ args.push(id) }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  await delCacheDictbiz();
  return affectedRows;
}

// MARK: syncUsrLblByUsrIdDictbiz
/** 根据 usr_id 同步创建人/更新人/删除人标签 */
export async function syncUsrLblByUsrIdDictbiz(
  usr_id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "syncUsrLblByUsrIdDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (usr_id) {
      msg += ` usr_id:${ usr_id }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
  }
  
  if (!usr_id) {
    return 0;
  }
  
  const findOptions = {
    ...(options ?? { }),
    is_debug: false,
  };
  const usr_model = await findByIdUsr(usr_id, findOptions);
  if (!usr_model) {
    return 0;
  }
  
  const usr_lbl = usr_model.lbl;
  const sqlFields = [ ];
  const whereQuerys = [ ];
  const args = new QueryArgs();
  
  sqlFields.push(`create_usr_id_lbl=case when create_usr_id=${ args.push(usr_id) } then ${ args.push(usr_lbl) } else create_usr_id_lbl end`);
  whereQuerys.push(`create_usr_id=${ args.push(usr_id) }`);
  
  sqlFields.push(`update_usr_id_lbl=case when update_usr_id=${ args.push(usr_id) } then ${ args.push(usr_lbl) } else update_usr_id_lbl end`);
  whereQuerys.push(`update_usr_id=${ args.push(usr_id) }`);
  
  sqlFields.push(`delete_usr_id_lbl=case when delete_usr_id=${ args.push(usr_id) } then ${ args.push(usr_lbl) } else delete_usr_id_lbl end`);
  whereQuerys.push(`delete_usr_id=${ args.push(usr_id) }`);
  
  if (sqlFields.length === 0 || whereQuerys.length === 0) {
    return 0;
  }
  
  const sql = `update base_dictbiz set ${ sqlFields.join(",") } where ${ whereQuerys.join(" or ") }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  if (affectedRows > 0) {
    await delCacheDictbiz();
  }
  
  return affectedRows;
}

// MARK: updateByIdDictbiz
/** 根据 id 修改 业务字典 */
export async function updateByIdDictbiz(
  id: DictbizId,
  input: DictbizInput,
  options?: {
    is_debug?: boolean;
    uniqueType?: Exclude<UniqueType, UniqueType.Update>;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<DictbizId> {
  
  const table = getTableNameDictbiz();
  const method = "updateByIdDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  const is_silent_mode = get_is_silent_mode(options?.is_silent_mode);
  const is_creating = get_is_creating(options?.is_creating);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (id) {
      msg += ` id:${ id }`;
    }
    if (input) {
      msg += ` input:${ JSON.stringify(input) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!id) {
    throw new Error("updateByIdDictbiz: id cannot be empty");
  }
  if (!input) {
    throw new Error("updateByIdDictbiz: input cannot be null");
  }
  
  // 修改租户id
  if (isNotEmpty(input.tenant_id)) {
    await updateTenantByIdDictbiz(id, input.tenant_id, options);
  }
  
  {
    const input2 = {
      ...input,
      id: undefined,
    };
    let models = await findByUniqueDictbiz(input2, options);
    models = models.filter((item) => item.id !== id);
    if (models.length > 0) {
      if (!options || !options.uniqueType || options.uniqueType === UniqueType.Throw) {
        throw "业务字典 重复";
      } else if (options.uniqueType === UniqueType.Ignore) {
        return id;
      }
    }
  }
  
  const oldModel = await findByIdDictbiz(id, options);
  
  if (!oldModel) {
    return id;
  }
  
  const args = new QueryArgs();
  let sql = `update base_dictbiz set `;
  let updateFldNum = 0;
  if (input.code != null) {
    if (input.code != oldModel.code) {
      sql += `code=${ args.push(input.code) },`;
      updateFldNum++;
    }
  }
  if (input.lbl != null) {
    if (input.lbl != oldModel.lbl) {
      sql += `lbl=${ args.push(input.lbl) },`;
      updateFldNum++;
    }
  }
  if (input.is_add != null) {
    if (input.is_add != oldModel.is_add) {
      sql += `is_add=${ args.push(input.is_add) },`;
      updateFldNum++;
    }
  }
  if (input.type != null) {
    if (input.type != oldModel.type) {
      sql += `type=${ args.push(input.type) },`;
      updateFldNum++;
    }
  }
  if (input.is_enabled != null) {
    if (input.is_enabled != oldModel.is_enabled) {
      sql += `is_enabled=${ args.push(input.is_enabled) },`;
      updateFldNum++;
    }
  }
  if (input.order_by != null) {
    if (input.order_by != oldModel.order_by) {
      sql += `order_by=${ args.push(input.order_by) },`;
      updateFldNum++;
    }
  }
  if (input.rem != null) {
    if (input.rem != oldModel.rem) {
      sql += `rem=${ args.push(input.rem) },`;
      updateFldNum++;
    }
  }
  if (isNotEmpty(input.create_usr_id_lbl)) {
    sql += `create_usr_id_lbl=?,`;
    args.push(input.create_usr_id_lbl);
    updateFldNum++;
  }
  if (input.create_usr_id != null) {
    if (input.create_usr_id != oldModel.create_usr_id) {
      sql += `create_usr_id=${ args.push(input.create_usr_id) },`;
      updateFldNum++;
    }
  }
  if (input.create_time != null || input.create_time_save_null) {
    if (input.create_time != oldModel.create_time) {
      sql += `create_time=${ args.push(input.create_time) },`;
      updateFldNum++;
    }
  }
  if (input.is_sys != null) {
    if (input.is_sys != oldModel.is_sys) {
      sql += `is_sys=${ args.push(input.is_sys) },`;
      updateFldNum++;
    }
  }
  let sqlSetFldNum = updateFldNum;
  
  // 业务字典明细
  const dictbiz_detail_input = input.dictbiz_detail;
  if (dictbiz_detail_input) {
    const dictbiz_detail_models = await findAllDictbizDetail(
      {
        dictbiz_id: [ id ],
      },
      undefined,
      undefined,
      options,
    );
    if (dictbiz_detail_models.length > 0 && dictbiz_detail_input.length > 0) {
      updateFldNum++;
    }
    for (let i = 0; i < dictbiz_detail_models.length; i++) {
      const model = dictbiz_detail_models[i];
      if (dictbiz_detail_input.some((item) => item.id === model.id)) {
        continue;
      }
      await deleteByIdsDictbizDetail(
        [ model.id ],
        options,
      );
    }
    for (let i = 0; i < dictbiz_detail_input.length; i++) {
      const model = dictbiz_detail_input[i];
      if (!model.id) {
        model.dictbiz_id = id;
        await createDictbizDetail(
          model,
          options,
        );
        continue;
      }
      if (!dictbiz_detail_models.some((item) => item.id === model.id)) {
        await revertByIdsDictbizDetail(
          [ model.id ],
          options,
        );
      }
      await updateByIdDictbizDetail(
        model.id,
        {
          ...model,
          "dictbiz_id": id,
          id: undefined,
        },
        options,
      );
    }
  }
  
  if (updateFldNum > 0) {
    if (!is_silent_mode && !is_creating) {
      if (input.update_usr_id == null) {
        let usr_id = await get_usr_id();
        let usr_lbl = "";
        if (usr_id) {
          const usr_model = await findByIdUsr(usr_id, options);
          if (!usr_model) {
            usr_id = undefined;
          } else {
            usr_lbl = usr_model.lbl;
          }
        }
        if (usr_id != null) {
          sql += `update_usr_id=${ args.push(usr_id) },`;
        }
        if (usr_lbl) {
          sql += `update_usr_id_lbl=${ args.push(usr_lbl) },`;
        }
      } else if (input.update_usr_id && input.update_usr_id as unknown as string !== "-") {
        let usr_id: UsrId | undefined = input.update_usr_id;
        let usr_lbl = "";
        if (usr_id) {
          const usr_model = await findByIdUsr(usr_id, options);
          if (!usr_model) {
            usr_id = undefined;
          } else {
            usr_lbl = usr_model.lbl;
          }
        }
        if (usr_id) {
          sql += `update_usr_id=${ args.push(usr_id) },`;
          sql += `update_usr_id_lbl=${ args.push(usr_lbl) },`;
        }
      }
    } else {
      if (input.update_usr_id != null) {
        sql += `update_usr_id=${ args.push(input.update_usr_id) },`;
      }
      if (input.update_usr_id_lbl != null) {
        sql += `update_usr_id_lbl=${ args.push(input.update_usr_id_lbl) },`;
      }
    }
    if (!is_silent_mode && !is_creating) {
      if (input.update_time != null || input.update_time_save_null) {
        sql += `update_time=${ args.push(input.update_time) },`;
      } else {
        sql += `update_time=${ args.push(reqDate()) },`;
      }
    } else if (input.update_time != null || input.update_time_save_null) {
      sql += `update_time=${ args.push(input.update_time) },`;
    }
    if (sql.endsWith(",")) {
      sql = sql.substring(0, sql.length - 1);
    }
    sql += ` where id=${ args.push(id) } limit 1`;
    
    await delCacheDictbiz();
    
    if (sqlSetFldNum > 0) {
      const is_debug = getParsedEnv("database_debug_sql") === "true";
      await execute(
        sql,
        args,
        {
          debug: is_debug,
        },
      );
    }
  }
  
  if (updateFldNum > 0) {
    await delCacheDictbiz();
  }
  
  if (!is_silent_mode) {
    log(`${ table }.${ method }.old_model: ${ JSON.stringify(oldModel) }`);
  }
  
  return id;
}

// MARK: updateByIdDictbiz
/** 根据 id 更新业务字典, 并返回更新后的数据 */
export async function updateByIdReturnDictbiz(
  id: DictbizId,
  input: DictbizInput,
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<DictbizModel> {
  
  await updateByIdDictbiz(
    id,
    input,
    options,
  );
  
  const model = await findByIdDictbiz(
    id,
    options,
  );
  
  if (!model) {
    throw new Error(`业务字典 不存在`);
  }
  
  return model;
}

// MARK: deleteByIdsDictbiz
/** 根据 ids 删除 业务字典 */
export async function deleteByIdsDictbiz(
  ids: DictbizId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "deleteByIdsDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  const is_silent_mode = get_is_silent_mode(options?.is_silent_mode);
  const is_creating = get_is_creating(options?.is_creating);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (ids) {
      msg += ` ids:${ JSON.stringify(ids) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!ids || !ids.length) {
    return 0;
  }
  
  const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
  
  await delCacheDictbiz();
  
  const oldModels = await findByIdsOkDictbiz(ids, options);
  let affectedRows = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    const oldModel = oldModels[i];
    if (!oldModel) {
      continue;
    }
    if (!is_silent_mode) {
      log(`${ table }.${ method }.old_model: ${ JSON.stringify(oldModel) }`);
    }
    
    if (oldModel.is_sys === 1) {
      throw "不能删除系统记录";
    }
    const args = new QueryArgs();
    let sql = `update base_dictbiz set is_deleted=1`;
    if (!is_silent_mode && !is_creating) {
      let usr_id = await get_usr_id();
      if (usr_id != null) {
        sql += `,delete_usr_id=${ args.push(usr_id) }`;
      }
      let usr_lbl = "";
      if (usr_id) {
        const usr_model = await findByIdUsr(usr_id, options);
        if (!usr_model) {
          usr_id = undefined;
        } else {
          usr_lbl = usr_model.lbl;
        }
      }
      if (usr_lbl) {
        sql += `,delete_usr_id_lbl=${ args.push(usr_lbl) }`;
      }
      sql += `,delete_time=${ args.push(reqDate()) }`;
    }
    sql += ` where id=${ args.push(id) } limit 1`;
    const res = await execute(
      sql,
      args,
      {
        debug: is_debug_sql,
      },
    );
    affectedRows += res.affectedRows;
  }
  
  // 业务字典明细
  const dictbiz_detail = await findAllDictbizDetail(
    {
      dictbiz_id: ids,
    },
    undefined,
    undefined,
    options,
  );
  await deleteByIdsDictbizDetail(
    dictbiz_detail.map((item) => item.id),
    options,
  );
  
  await delCacheDictbiz();
  
  return affectedRows;
}

// MARK: getIsEnabledByIdDictbiz
/** 根据 id 查找 业务字典 是否已启用, 不存在则返回 undefined */
export async function getIsEnabledByIdDictbiz(
  id: DictbizId,
  options?: {
    is_debug?: boolean;
  },
): Promise<0 | 1 | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const model = await findByIdDictbiz(
    id,
    options,
  );
  const is_enabled = model?.is_enabled as (0 | 1 | undefined);
  
  return is_enabled;
}

// MARK: enableByIdsDictbiz
/** 根据 ids 启用或者禁用 业务字典 */
export async function enableByIdsDictbiz(
  ids: DictbizId[],
  is_enabled: Readonly<0 | 1>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "enableByIdsDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (ids) {
      msg += ` ids:${ JSON.stringify(ids) }`;
    }
    if (is_enabled != null) {
      msg += ` is_enabled:${ is_enabled }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!ids || !ids.length) {
    return 0;
  }
  
  if (ids.length > 0) {
    await delCacheDictbiz();
  }
  
  const args = new QueryArgs();
  const sql = `update base_dictbiz set is_enabled=${ args.push(is_enabled) } where id in (${ args.push(ids) })`;
  const result = await execute(sql, args);
  const num = result.affectedRows;
  
  await delCacheDictbiz();
  
  return num;
}

// MARK: revertByIdsDictbiz
/** 根据 ids 还原 业务字典 */
export async function revertByIdsDictbiz(
  ids: DictbizId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "revertByIdsDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (ids) {
      msg += ` ids:${ JSON.stringify(ids) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!ids || !ids.length) {
    return 0;
  }
  
  await delCacheDictbiz();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    let old_model = await findOneDictbiz(
      {
        id,
        is_deleted: 1,
      },
      undefined,
      options,
    );
    if (!old_model) {
      old_model = await findByIdDictbiz(
        id,
        options,
      );
    }
    if (!old_model) {
      continue;
    }
    {
      const input = {
        ...old_model,
        id: undefined,
      } as DictbizInput;
      const models = await findByUniqueDictbiz(input, options);
      for (const model of models) {
        if (model.id === id) {
          continue;
        }
        throw "业务字典 重复";
      }
    }
    const args = new QueryArgs();
    const sql = `update base_dictbiz set is_deleted=0 where id=${ args.push(id) } limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
  }
  
  // 业务字典明细
  const dictbiz_detail_models = await findAllDictbizDetail(
    {
      dictbiz_id: ids,
      is_deleted: 1,
    },
    undefined,
    undefined,
    options,
  );
  await revertByIdsDictbizDetail(
    dictbiz_detail_models.map((item) => item.id),
    options,
  );
  
  await delCacheDictbiz();
  
  return num;
}

// MARK: forceDeleteByIdsDictbiz
/** 根据 ids 彻底删除 业务字典 */
export async function forceDeleteByIdsDictbiz(
  ids: DictbizId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "forceDeleteByIdsDictbiz";
  
  const is_silent_mode = get_is_silent_mode(options?.is_silent_mode);
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (ids) {
      msg += ` ids:${ JSON.stringify(ids) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  if (!ids || !ids.length) {
    return 0;
  }
  
  const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
  
  await delCacheDictbiz();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    const oldModel = await findOneDictbiz(
      {
        id,
        is_deleted: 1,
      },
      undefined,
      options,
    );
    if (oldModel && !is_silent_mode) {
      log(`${ table }.${ method }: ${ JSON.stringify(oldModel) }`);
    }
    const args = new QueryArgs();
    const sql = `delete from base_dictbiz where id=${ args.push(id) } and is_deleted = 1 limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
  }
  
  // 业务字典明细
  const dictbiz_detail_models = await findAllDictbizDetail(
    {
      dictbiz_id: ids,
      is_deleted: 1,
    },
    undefined,
    undefined,
    options,
  );
  await forceDeleteByIdsDictbizDetail(
    dictbiz_detail_models.map((item) => item.id),
    options,
  );
  
  await delCacheDictbiz();
  
  return num;
}

// MARK: findLastOrderByDictbiz
/** 查找 业务字典 order_by 字段的最大值 */
export async function findLastOrderByDictbiz(
  search?: Readonly<DictbizSearch>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDictbiz();
  const method = "findLastOrderByDictbiz";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (search) {
      msg += ` search:${ getDebugSearch(search) }`;
    }
    if (options && Object.keys(options).length > 0) {
      msg += ` options:${ JSON.stringify(options) }`;
    }
    log(msg);
    options = options ?? { };
    options.is_debug = false;
  }
  
  const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
  
  let sql = `select t.order_by from base_dictbiz t`;
  const args = new QueryArgs();
  const whereQuery = await getWhereQuery(
    args,
    search,
  );
  if (whereQuery) {
    sql += ` where ${ whereQuery }`;
  }
  sql += ` order by t.order_by desc limit 1`;
  
  interface Result {
    order_by: number;
  }
  let model = await queryOne<Result>(
    sql,
    args,
    {
      debug: is_debug_sql,
    },
  );
  let result = model?.order_by ?? 0;
  
  return result;
}
