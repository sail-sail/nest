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
  DataPermitScope,
  DataPermitType,
} from "/gen/types.ts";

import {
  findOneMenu,
} from "/gen/base/menu/menu.dao.ts";

import {
  findByIdUsr,
} from "/gen/base/usr/usr.dao.ts";

import {
  getPagePathDataPermit,
  getTableNameDataPermit,
} from "./data_permit.model.ts";

async function getWhereQuery(
  args: QueryArgs,
  search?: Readonly<DataPermitSearch>,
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
  if (search?.id != null) {
    whereQuery += ` and t.id=${ args.push(search?.id) }`;
  }
  if (search?.ids != null) {
    whereQuery += ` and t.id in (${ args.push(search.ids) })`;
  }
  if (search?.menu_id != null) {
    whereQuery += ` and t.menu_id in (${ args.push(search.menu_id) })`;
  }
  if (search?.menu_id_is_null) {
    whereQuery += ` and t.menu_id is null`;
  }
  if (search?.menu_id_lbl != null) {
    whereQuery += ` and menu_id_lbl.lbl in (${ args.push(search.menu_id_lbl) })`;
  }
  if (isNotEmpty(search?.menu_id_lbl_like)) {
    whereQuery += ` and menu_id_lbl.lbl like ${ args.push("%" + sqlLike(search?.menu_id_lbl_like) + "%") }`;
  }
  if (search?.scope != null) {
    whereQuery += ` and t.scope in (${ args.push(search.scope) })`;
  }
  if (search?.type != null) {
    whereQuery += ` and t.type in (${ args.push(search.type) })`;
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
  search?: Readonly<DataPermitSearch>,
  options?: {
  },
) {
  let fromQuery = `base_data_permit t
  left join base_menu menu_id_lbl on menu_id_lbl.id=t.menu_id`;
  return fromQuery;
}

// MARK: findCountDataPermit
/** 根据条件查找数据权限总数 */
export async function findCountDataPermit(
  search?: Readonly<DataPermitSearch>,
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<number> {
  
  const table = getTableNameDataPermit();
  const method = "findCountDataPermit";
  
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
  // 菜单
  if (search && search.menu_id != null) {
    const len = search.menu_id.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.menu_id.length > ${ ids_limit }`);
    }
  }
  // 范围
  if (search && search.scope != null) {
    const len = search.scope.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.scope.length > ${ ids_limit }`);
    }
  }
  // 类型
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

// MARK: findAllDataPermit
/** 根据搜索条件和分页查找数据权限列表 */
export async function findAllDataPermit(
  search?: Readonly<DataPermitSearch>,
  page?: Readonly<PageInput>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<DataPermitModel[]> {
  
  const table = getTableNameDataPermit();
  const method = "findAllDataPermit";
  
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
  // 菜单
  if (search && search.menu_id != null) {
    const len = search.menu_id.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.menu_id.length > ${ ids_limit }`);
    }
  }
  // 范围
  if (search && search.scope != null) {
    const len = search.scope.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.scope.length > ${ ids_limit }`);
    }
  }
  // 类型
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
      ,menu_id_lbl.lbl menu_id_lbl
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
    prop: "create_time",
    order: SortOrderEnum.Desc,
  });
  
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
  
  const result = await query<DataPermitModel>(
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
    scopeDict, // 范围
    typeDict, // 类型
  ] = await getDict([
    "data_permit_scope",
    "data_permit_type",
  ]);
  
  for (let i = 0; i < result.length; i++) {
    const model = result[i];
    
    // 菜单
    model.menu_id_lbl = model.menu_id_lbl || "";
    
    // 范围
    let scope_lbl = model.scope as string;
    if (!isEmpty(model.scope)) {
      const dictItem = scopeDict.find((dictItem) => dictItem.val === model.scope);
      if (dictItem) {
        scope_lbl = dictItem.lbl;
      }
    }
    model.scope_lbl = scope_lbl || "";
    
    // 类型
    let type_lbl = model.type as string;
    if (!isEmpty(model.type)) {
      const dictItem = typeDict.find((dictItem) => dictItem.val === model.type);
      if (dictItem) {
        type_lbl = dictItem.lbl;
      }
    }
    model.type_lbl = type_lbl || "";
    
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
  }
  
  return result;
}

// MARK: setIdByLblDataPermit
/** 根据lbl翻译业务字典, 外键关联id, 日期 */
export async function setIdByLblDataPermit(
  input: DataPermitInput,
) {
  
  const options = {
    is_debug: false,
  };
  
  const [
    scopeDict, // 范围
    typeDict, // 类型
  ] = await getDict([
    "data_permit_scope",
    "data_permit_type",
  ]);
  
  // 菜单
  if (isNotEmpty(input.menu_id_lbl) && input.menu_id == null) {
    input.menu_id_lbl = String(input.menu_id_lbl).trim();
    const menuModel = await findOneMenu(
      {
        lbl: input.menu_id_lbl,
      },
      undefined,
      options,
    );
    if (menuModel) {
      input.menu_id = menuModel.id;
    }
  } else if (isEmpty(input.menu_id_lbl) && input.menu_id != null) {
    const menu_model = await findOneMenu(
      {
        id: input.menu_id,
      },
      undefined,
      options,
    );
    if (menu_model) {
      input.menu_id_lbl = menu_model.lbl;
    }
  }
  
  // 范围
  if (isNotEmpty(input.scope_lbl) && input.scope == null) {
    const val = scopeDict.find((itemTmp) => itemTmp.lbl === input.scope_lbl)?.val;
    if (val != null) {
      input.scope = val as DataPermitScope;
    }
  } else if (isEmpty(input.scope_lbl) && input.scope != null) {
    const lbl = scopeDict.find((itemTmp) => itemTmp.val === input.scope)?.lbl || "";
    input.scope_lbl = lbl;
  }
  
  // 类型
  if (isNotEmpty(input.type_lbl) && input.type == null) {
    const val = typeDict.find((itemTmp) => itemTmp.lbl === input.type_lbl)?.val;
    if (val != null) {
      input.type = val as DataPermitType;
    }
  } else if (isEmpty(input.type_lbl) && input.type != null) {
    const lbl = typeDict.find((itemTmp) => itemTmp.val === input.type)?.lbl || "";
    input.type_lbl = lbl;
  }
}

// MARK: getFieldCommentsDataPermit
/** 获取数据权限字段注释 */
export async function getFieldCommentsDataPermit(): Promise<DataPermitFieldComment> {
  const field_comments: DataPermitFieldComment = {
    id: "ID",
    menu_id: "菜单",
    menu_id_lbl: "菜单",
    scope: "范围",
    scope_lbl: "范围",
    type: "类型",
    type_lbl: "类型",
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

// MARK: findByUniqueDataPermit
/** 通过唯一约束获得数据权限列表 */
export async function findByUniqueDataPermit(
  search0: Readonly<DataPermitInput>,
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitModel[]> {
  
  const table = getTableNameDataPermit();
  const method = "findByUniqueDataPermit";
  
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
    const model = await findOneDataPermit(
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
  const models: DataPermitModel[] = [ ];
  {
    let canFind = true;
    if (search0.menu_id == null) {
      canFind = false;
    }
    let menu_id: MenuId[] = [ ];
    if (!Array.isArray(search0.menu_id) && search0.menu_id != null) {
      menu_id = [ search0.menu_id, search0.menu_id ];
    } else {
      menu_id = search0.menu_id || [ ];
    }
    if (search0.scope == null) {
      canFind = false;
    }
    let scope: DataPermitScope[] = [ ];
    if (!Array.isArray(search0.scope) && search0.scope != null) {
      scope = [ search0.scope, search0.scope ];
    } else {
      scope = search0.scope || [ ];
    }
    if (canFind) {
      const modelTmps = await findAllDataPermit(
        {
          tenant_id: search0.tenant_id,
          menu_id,
          scope,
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
export function equalsByUniqueDataPermit(
  oldModel: Readonly<DataPermitModel>,
  input: Readonly<DataPermitInput>,
): boolean {
  
  if (!oldModel || !input) {
    return false;
  }
  if (
    oldModel.menu_id === input.menu_id &&
    oldModel.scope === input.scope
  ) {
    return true;
  }
  return false;
}

// MARK: checkByUniqueDataPermit
/** 通过唯一约束检查 数据权限 是否已经存在 */
export async function checkByUniqueDataPermit(
  input: Readonly<DataPermitInput>,
  oldModel: Readonly<DataPermitModel>,
  uniqueType: Readonly<UniqueType> = UniqueType.Throw,
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitId | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const isEquals = equalsByUniqueDataPermit(oldModel, input);
  
  if (isEquals) {
    if (uniqueType === UniqueType.Throw) {
      throw new UniqueException("数据权限 重复");
    }
    if (uniqueType === UniqueType.Update) {
      const id: DataPermitId = await updateByIdDataPermit(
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

// MARK: getUniqueKeysDataPermit
/** 计算唯一键, 用于同一批次内的数据去重 */
export function getUniqueKeysDataPermit(
  input: Readonly<DataPermitInput>,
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
    
    if (input.menu_id != null) {
      parts.push(`menu_id=${ input.menu_id }`);
    }
    
    if (input.scope != null) {
      parts.push(`scope=${ input.scope }`);
    }
    
    if (parts.length === 3) {
      keys.push(parts.join(String.fromCharCode(1)));
    }
  }
  
  
  return keys;
}

// MARK: findOneDataPermit
/** 根据条件查找第一数据权限 */
export async function findOneDataPermit(
  search?: Readonly<DataPermitSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitModel | undefined> {
  
  const table = getTableNameDataPermit();
  const method = "findOneDataPermit";
  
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
  
  const data_permit_models = await findAllDataPermit(
    search,
    page,
    sort,
    options,
  );
  
  const data_permit_model = data_permit_models[0];
  
  return data_permit_model;
}

// MARK: findOneOkDataPermit
/** 根据条件查找第一数据权限, 如果不存在则抛错 */
export async function findOneOkDataPermit(
  search?: Readonly<DataPermitSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitModel> {
  
  const table = getTableNameDataPermit();
  const method = "findOneOkDataPermit";
  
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
  
  const data_permit_models = await findAllDataPermit(
    search,
    page,
    sort,
    options,
  );
  
  const data_permit_model = data_permit_models[0];
  
  if (!data_permit_model) {
    const err_msg = "此 数据权限 已被删除";
    throw new Error(err_msg);
  }
  
  return data_permit_model;
}

// MARK: findByIdDataPermit
/** 根据 id 查找数据权限 */
export async function findByIdDataPermit(
  id: DataPermitId,
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitModel | undefined> {
  
  const table = getTableNameDataPermit();
  const method = "findByIdDataPermit";
  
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
  
  const data_permit_model = await findOneDataPermit(
    {
      id,
    },
    undefined,
    options,
  );
  
  return data_permit_model;
}

// MARK: findByIdOkDataPermit
/** 根据 id 查找数据权限, 如果不存在则抛错 */
export async function findByIdOkDataPermit(
  id: DataPermitId,
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitModel> {
  
  const table = getTableNameDataPermit();
  const method = "findByIdOkDataPermit";
  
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
  
  const data_permit_model = await findByIdDataPermit(
    id,
    options,
  );
  
  if (!data_permit_model) {
    const err_msg = "此 数据权限 已被删除";
    console.error(`${ err_msg } id: ${ id }`);
    throw new Error(err_msg);
  }
  
  return data_permit_model;
}

// MARK: findByIdsDataPermit
/** 根据 ids 查找数据权限 */
export async function findByIdsDataPermit(
  ids: DataPermitId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitModel[]> {
  
  const table = getTableNameDataPermit();
  const method = "findByIdsDataPermit";
  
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
  
  const models = await findAllDataPermit(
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

// MARK: findByIdsOkDataPermit
/** 根据 ids 查找数据权限, 出现查询不到的 id 则报错 */
export async function findByIdsOkDataPermit(
  ids: DataPermitId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<DataPermitModel[]> {
  
  const table = getTableNameDataPermit();
  const method = "findByIdsOkDataPermit";
  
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
  
  const models = await findByIdsDataPermit(
    ids,
    options,
  );
  
  if (models.length !== ids.length) {
    const err_msg = "此 数据权限 已被删除";
    throw err_msg;
  }
  
  const models2 = ids.map((id) => {
    const model = models.find((item) => item.id === id);
    if (!model) {
      const err_msg = "此 数据权限 已被删除";
      throw err_msg;
    }
    return model;
  });
  
  return models2;
}

// MARK: existsDataPermit
/** 根据搜索条件判断数据权限是否存在 */
export async function existsDataPermit(
  search?: Readonly<DataPermitSearch>,
  options?: {
    is_debug?: boolean;
  },
): Promise<boolean> {
  
  const table = getTableNameDataPermit();
  const method = "existsDataPermit";
  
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
  const model = await findOneDataPermit(search, undefined, options);
  const exist = !!model;
  
  return exist;
}

// MARK: existByIdDataPermit
/** 根据id判断数据权限是否存在 */
export async function existByIdDataPermit(
  id?: DataPermitId | null,
  options?: {
    is_debug?: boolean;
  },
) {
  
  const table = getTableNameDataPermit();
  const method = "existByIdDataPermit";
  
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
  const sql = `select 1 e from base_data_permit t where t.id=${ args.push(id) } and t.is_deleted = 0 limit 1`;
  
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

// MARK: validateOptionDataPermit
/** 校验数据权限是否存在 */
export async function validateOptionDataPermit(
  model?: DataPermitModel,
) {
  if (!model) {
    const err_msg = "数据权限 不存在";
    error(new Error(err_msg));
    throw err_msg;
  }
  return model;
}

// MARK: validateDataPermit
/** 数据权限增加和修改时校验输入 */
export async function validateDataPermit(
  input: Readonly<DataPermitInput>,
  options?: {
    /** create: 校验必填; update: 只校验已传字段 */
    mode?: "create" | "update";
  },
) {
  const mode = options?.mode ?? "update";
  const fieldComments = await getFieldCommentsDataPermit();

  
  if (mode === "create") {
    
    // 菜单
    await validators.required(
      input.menu_id,
      fieldComments.menu_id,
    );
    
    // 范围
    await validators.required(
      input.scope,
      fieldComments.scope,
    );
    
    // 类型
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
  
  // 菜单
  await validators.chars_max_length(
    input.menu_id,
    22,
    fieldComments.menu_id,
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

// MARK: createReturnDataPermit
/** 创建 数据权限 并返回 */
export async function createReturnDataPermit(
  input: Readonly<DataPermitInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DataPermitModel> {
  
  const table = getTableNameDataPermit();
  const method = "createReturnDataPermit";
  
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
  
  const model = await validateOptionDataPermit(
    await findOneDataPermit(
      {
        id,
      },
      undefined,
      options,
    ),
  );
  
  return model;
}

// MARK: createDataPermit
/** 创建 数据权限 */
export async function createDataPermit(
  input: Readonly<DataPermitInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DataPermitId> {
  
  const table = getTableNameDataPermit();
  const method = "createDataPermit";
  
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

// MARK: createsReturnDataPermit
/** 批量创建 数据权限 并返回 */
export async function createsReturnDataPermit(
  inputs: DataPermitInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DataPermitModel[]> {
  
  const table = getTableNameDataPermit();
  const method = "createsReturnDataPermit";
  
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
  
  const models = await findByIdsDataPermit(ids, options);
  
  return models;
}

// MARK: createsDataPermit
/** 批量创建 数据权限 */
export async function createsDataPermit(
  inputs: DataPermitInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DataPermitId[]> {
  
  const table = getTableNameDataPermit();
  const method = "createsDataPermit";
  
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
  inputs: DataPermitInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<DataPermitId[]> {
  
  if (inputs.length === 0) {
    return [ ];
  }
  
  const table = getTableNameDataPermit();
  
  const is_silent_mode = get_is_silent_mode(options?.is_silent_mode);
  
  const ids2: DataPermitId[] = [ ];
  const inputs2: DataPermitInput[] = [ ];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  const batch_map = new Map<string, DataPermitId>();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  const pending_updates: [ DataPermitId, DataPermitInput ][] = [ ];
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
    
    const new_id = shortUuidV4<DataPermitId>();
    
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
    
    const unique_keys = getUniqueKeysDataPermit(
      input,
      is_silent_mode,
      batch_auth,
    );
    
    // 同批次去重: 本批次数据尚未入库, 无法通过数据库查询发现批内重复
    let old_id: DataPermitId | undefined = undefined;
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
        throw new UniqueException("数据权限 重复");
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
    
    const oldModels = await findByUniqueDataPermit(input, options);
    if (oldModels.length > 0) {
      let id: DataPermitId | undefined = undefined;
      for (const oldModel of oldModels) {
        id = await checkByUniqueDataPermit(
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
      await updateByIdDataPermit(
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
  
  await delCacheDataPermit();
  
  const args = new QueryArgs();
  let sql = "insert into base_data_permit(id,create_time,update_time,tenant_id,create_usr_id,create_usr_id_lbl,update_usr_id,update_usr_id_lbl,menu_id,scope,type,rem,is_sys)values";
  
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
      if (input.menu_id != null) {
        sql += `,${ args.push(input.menu_id) }`;
      } else {
        sql += ",default";
      }
      if (input.scope != null) {
        sql += `,${ args.push(input.scope) }`;
      } else {
        sql += ",default";
      }
      if (input.type != null) {
        sql += `,${ args.push(input.type) }`;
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
  
  await delCacheDataPermit();
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (const [ id, input ] of pending_updates) {
    await updateByIdDataPermit(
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

// MARK: delCacheDataPermit
/** 删除缓存 */
export async function delCacheDataPermit() {
  await delCacheCtx(`dao.sql.base_data_permit`);
  await delCacheCtx(`dao.sql.base_menu`);
}

// MARK: updateTenantByIdDataPermit
/** 数据权限 根据 id 修改 租户id */
export async function updateTenantByIdDataPermit(
  id: DataPermitId,
  tenant_id: TenantId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDataPermit();
  const method = "updateTenantByIdDataPermit";
  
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
  const sql = `update base_data_permit set tenant_id=${ args.push(tenant_id) } where id=${ args.push(id) }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  await delCacheDataPermit();
  return affectedRows;
}

// MARK: syncUsrLblByUsrIdDataPermit
/** 根据 usr_id 同步创建人/更新人/删除人标签 */
export async function syncUsrLblByUsrIdDataPermit(
  usr_id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDataPermit();
  const method = "syncUsrLblByUsrIdDataPermit";
  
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
  
  const sql = `update base_data_permit set ${ sqlFields.join(",") } where ${ whereQuerys.join(" or ") }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  if (affectedRows > 0) {
    await delCacheDataPermit();
  }
  
  return affectedRows;
}

// MARK: updateByIdDataPermit
/** 根据 id 修改 数据权限 */
export async function updateByIdDataPermit(
  id: DataPermitId,
  input: DataPermitInput,
  options?: {
    is_debug?: boolean;
    uniqueType?: Exclude<UniqueType, UniqueType.Update>;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<DataPermitId> {
  
  const table = getTableNameDataPermit();
  const method = "updateByIdDataPermit";
  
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
    throw new Error("updateByIdDataPermit: id cannot be empty");
  }
  if (!input) {
    throw new Error("updateByIdDataPermit: input cannot be null");
  }
  
  // 修改租户id
  if (isNotEmpty(input.tenant_id)) {
    await updateTenantByIdDataPermit(id, input.tenant_id, options);
  }
  
  {
    const input2 = {
      ...input,
      id: undefined,
    };
    let models = await findByUniqueDataPermit(input2, options);
    models = models.filter((item) => item.id !== id);
    if (models.length > 0) {
      if (!options || !options.uniqueType || options.uniqueType === UniqueType.Throw) {
        throw "数据权限 重复";
      } else if (options.uniqueType === UniqueType.Ignore) {
        return id;
      }
    }
  }
  
  const oldModel = await findByIdDataPermit(id, options);
  
  if (!oldModel) {
    return id;
  }
  
  // 不能修改系统记录的系统字段
  if (oldModel.is_sys === 1) {
    // 菜单
    input.menu_id = undefined;
    input.menu_id_lbl = "";
    // 范围
    input.scope = undefined;
    input.scope_lbl = "";
  }
  
  const args = new QueryArgs();
  let sql = `update base_data_permit set `;
  let updateFldNum = 0;
  if (input.menu_id != null) {
    if (input.menu_id != oldModel.menu_id) {
      sql += `menu_id=${ args.push(input.menu_id) },`;
      updateFldNum++;
    }
  }
  if (input.scope != null) {
    if (input.scope != oldModel.scope) {
      sql += `scope=${ args.push(input.scope) },`;
      updateFldNum++;
    }
  }
  if (input.type != null) {
    if (input.type != oldModel.type) {
      sql += `type=${ args.push(input.type) },`;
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
    
    await delCacheDataPermit();
    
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
    await delCacheDataPermit();
  }
  
  if (!is_silent_mode) {
    log(`${ table }.${ method }.old_model: ${ JSON.stringify(oldModel) }`);
  }
  
  return id;
}

// MARK: updateByIdDataPermit
/** 根据 id 更新数据权限, 并返回更新后的数据 */
export async function updateByIdReturnDataPermit(
  id: DataPermitId,
  input: DataPermitInput,
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<DataPermitModel> {
  
  await updateByIdDataPermit(
    id,
    input,
    options,
  );
  
  const model = await findByIdDataPermit(
    id,
    options,
  );
  
  if (!model) {
    throw new Error(`数据权限 不存在`);
  }
  
  return model;
}

// MARK: deleteByIdsDataPermit
/** 根据 ids 删除 数据权限 */
export async function deleteByIdsDataPermit(
  ids: DataPermitId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDataPermit();
  const method = "deleteByIdsDataPermit";
  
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
  
  await delCacheDataPermit();
  
  const oldModels = await findByIdsOkDataPermit(ids, options);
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
    let sql = `update base_data_permit set is_deleted=1`;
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
    {
      const args = new QueryArgs();
      const sql = `update base_role_data_permit set is_deleted=1 where data_permit_id=${ args.push(id) } and is_deleted=0`;
      await execute(
        sql,
        args,
        {
          debug: is_debug_sql,
        },
      );
    }
  }
  
  await delCacheDataPermit();
  
  return affectedRows;
}

// MARK: revertByIdsDataPermit
/** 根据 ids 还原 数据权限 */
export async function revertByIdsDataPermit(
  ids: DataPermitId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDataPermit();
  const method = "revertByIdsDataPermit";
  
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
  
  await delCacheDataPermit();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    let old_model = await findOneDataPermit(
      {
        id,
        is_deleted: 1,
      },
      undefined,
      options,
    );
    if (!old_model) {
      old_model = await findByIdDataPermit(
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
      } as DataPermitInput;
      const models = await findByUniqueDataPermit(input, options);
      for (const model of models) {
        if (model.id === id) {
          continue;
        }
        throw "数据权限 重复";
      }
    }
    const args = new QueryArgs();
    const sql = `update base_data_permit set is_deleted=0 where id=${ args.push(id) } limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
  }
  
  await delCacheDataPermit();
  
  return num;
}

// MARK: forceDeleteByIdsDataPermit
/** 根据 ids 彻底删除 数据权限 */
export async function forceDeleteByIdsDataPermit(
  ids: DataPermitId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameDataPermit();
  const method = "forceDeleteByIdsDataPermit";
  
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
  
  await delCacheDataPermit();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    const oldModel = await findOneDataPermit(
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
    const sql = `delete from base_data_permit where id=${ args.push(id) } and is_deleted = 1 limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
    {
      const args = new QueryArgs();
      const sql = `delete from base_role_data_permit where data_permit_id=${ args.push(id) }`;
      await execute(
        sql,
        args,
        {
          debug: is_debug_sql,
        },
      );
    }
  }
  
  await delCacheDataPermit();
  
  return num;
}
