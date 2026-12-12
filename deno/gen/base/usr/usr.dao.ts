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
  getPassword,
} from "/lib/auth/auth.dao.ts";

import {
  getTenant_id,
} from "/src/base/usr/usr.dao.ts";

import {
  existByIdTenant,
} from "/gen/base/tenant/tenant.dao.ts";

import {
  many2manyUpdate,
} from "/lib/util/dao_util.ts";

import {
  UniqueType,
  SortOrderEnum,
} from "/gen/types.ts";

import type {
  InputMaybe,
  PageInput,
  SortInput,
  UsrType,
} from "/gen/types.ts";

import {
  findOneOrg,
} from "/gen/base/org/org.dao.ts";

import {
  getPagePathUsr,
  getTableNameUsr,
} from "./usr.model.ts";

async function getWhereQuery(
  args: QueryArgs,
  search?: Readonly<UsrSearch>,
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
    whereQuery += ` t.lbl like ${ args.push("%" + sqlLike(search?.keyword) + "%") }`;
    whereQuery += " or";
    whereQuery += ` t.username like ${ args.push("%" + sqlLike(search?.keyword) + "%") }`;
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
  if (search?.img != null) {
    whereQuery += ` and t.img=${ args.push(search.img) }`;
  }
  if (isNotEmpty(search?.img_like)) {
    whereQuery += ` and t.img like ${ args.push("%" + sqlLike(search?.img_like) + "%") }`;
  }
  if (search?.lbl != null) {
    whereQuery += ` and t.lbl=${ args.push(search.lbl) }`;
  }
  if (isNotEmpty(search?.lbl_like)) {
    whereQuery += ` and t.lbl like ${ args.push("%" + sqlLike(search?.lbl_like) + "%") }`;
  }
  if (search?.username != null) {
    whereQuery += ` and t.username=${ args.push(search.username) }`;
  }
  if (isNotEmpty(search?.username_like)) {
    whereQuery += ` and t.username like ${ args.push("%" + sqlLike(search?.username_like) + "%") }`;
  }
  if (search?.role_ids != null) {
    whereQuery += ` and t.id in (select base_usr_role.usr_id from base_usr_role where base_usr_role.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_usr_role.role_id in (${ args.push(search.role_ids) }))`;
  }
  if (search?.role_ids_is_null) {
    whereQuery += ` and not exists (select 1 from base_usr_role where base_usr_role.usr_id=t.id and base_usr_role.is_deleted=${ args.push(search?.is_deleted ?? 0) })`;
  }
  if (search?.role_codes != null) {
    whereQuery += ` and t.id in (select base_usr_role.usr_id from base_usr_role inner join base_role on base_role.id=base_usr_role.role_id where base_usr_role.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role.code in (${ args.push(search.role_codes) }))`;
  }
  if (isNotEmpty(search?.role_ids_lbl_like)) {
    whereQuery += ` and t.id in (select base_usr_role.usr_id from base_usr_role inner join base_role on base_role.id=base_usr_role.role_id where base_usr_role.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role.lbl like ${ args.push("%" + sqlLike(search?.role_ids_lbl_like) + "%") })`;
  }
  if (search?.dept_ids != null) {
    whereQuery += ` and t.id in (select base_usr_dept.usr_id from base_usr_dept where base_usr_dept.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_usr_dept.dept_id in (${ args.push(search.dept_ids) }))`;
  }
  if (search?.dept_ids_is_null) {
    whereQuery += ` and not exists (select 1 from base_usr_dept where base_usr_dept.usr_id=t.id and base_usr_dept.is_deleted=${ args.push(search?.is_deleted ?? 0) })`;
  }
  if (isNotEmpty(search?.dept_ids_lbl_like)) {
    whereQuery += ` and t.id in (select base_usr_dept.usr_id from base_usr_dept inner join base_dept on base_dept.id=base_usr_dept.dept_id where base_usr_dept.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_dept.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_dept.lbl like ${ args.push("%" + sqlLike(search?.dept_ids_lbl_like) + "%") })`;
  }
  if (search?.org_ids != null) {
    whereQuery += ` and t.id in (select base_usr_org.usr_id from base_usr_org where base_usr_org.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_usr_org.org_id in (${ args.push(search.org_ids) }))`;
  }
  if (search?.org_ids_is_null) {
    whereQuery += ` and not exists (select 1 from base_usr_org where base_usr_org.usr_id=t.id and base_usr_org.is_deleted=${ args.push(search?.is_deleted ?? 0) })`;
  }
  if (isNotEmpty(search?.role_ids_lbl_like)) {
    whereQuery += ` and t.id in (select base_usr_org.usr_id from base_usr_org inner join base_org on base_org.id=base_usr_org.org_id where base_usr_org.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_org.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_org.lbl like ${ args.push("%" + sqlLike(search?.role_ids_lbl_like) + "%") })`;
  }
  if (isNotEmpty(search?.org_ids_lbl_like)) {
    whereQuery += ` and t.id in (select base_usr_org.usr_id from base_usr_org inner join base_org on base_org.id=base_usr_org.org_id where base_usr_org.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_org.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_org.lbl like ${ args.push("%" + sqlLike(search?.org_ids_lbl_like) + "%") })`;
  }
  if (search?.default_org_id != null) {
    whereQuery += ` and t.default_org_id in (${ args.push(search.default_org_id) })`;
  }
  if (search?.default_org_id_is_null) {
    whereQuery += ` and t.default_org_id is null`;
  }
  if (search?.default_org_id_lbl != null) {
    whereQuery += ` and default_org_id_lbl.lbl in (${ args.push(search.default_org_id_lbl) })`;
  }
  if (isNotEmpty(search?.default_org_id_lbl_like)) {
    whereQuery += ` and default_org_id_lbl.lbl like ${ args.push("%" + sqlLike(search?.default_org_id_lbl_like) + "%") }`;
  }
  if (search?.type != null) {
    whereQuery += ` and t.type in (${ args.push(search.type) })`;
  }
  if (search?.is_reject_msg != null) {
    whereQuery += ` and t.is_reject_msg in (${ args.push(search.is_reject_msg) })`;
  }
  if (search?.is_locked != null) {
    whereQuery += ` and t.is_locked in (${ args.push(search.is_locked) })`;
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
  if (search?.is_hidden != null) {
    whereQuery += ` and t.is_hidden in (${ args.push(search.is_hidden) })`;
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
  search?: Readonly<UsrSearch>,
  options?: {
  },
) {
  
  const is_deleted = search?.is_deleted ?? 0;
  let fromQuery = `base_usr t
  left join(select
  json_objectagg(base_role.id,base_usr_role.order_by) role_ids,
  json_objectagg(base_role.id,base_role.lbl) role_ids_lbl,
  base_usr.id usr_id
  from base_usr_role
  inner join base_role on base_role.id=base_usr_role.role_id
  inner join base_usr on base_usr.id=base_usr_role.usr_id
  where base_usr_role.is_deleted=${ args.push(is_deleted) }
  group by usr_id) _role on _role.usr_id=t.id
  left join(select
  json_objectagg(base_dept.id,base_usr_dept.order_by) dept_ids,
  json_objectagg(base_dept.id,base_dept.lbl) dept_ids_lbl,
  base_usr.id usr_id
  from base_usr_dept
  inner join base_dept on base_dept.id=base_usr_dept.dept_id
  inner join base_usr on base_usr.id=base_usr_dept.usr_id
  where base_usr_dept.is_deleted=${ args.push(is_deleted) }
  group by usr_id) _dept on _dept.usr_id=t.id
  left join(select
  json_objectagg(base_org.id,base_usr_org.order_by) org_ids,
  json_objectagg(base_org.id,base_org.lbl) org_ids_lbl,
  base_usr.id usr_id
  from base_usr_org
  inner join base_org on base_org.id=base_usr_org.org_id
  inner join base_usr on base_usr.id=base_usr_org.usr_id
  where base_usr_org.is_deleted=${ args.push(is_deleted) }
  group by usr_id) _org on _org.usr_id=t.id
  left join base_org default_org_id_lbl on default_org_id_lbl.id=t.default_org_id`;
  return fromQuery;
}

// MARK: findCountUsr
/** 根据条件查找用户总数 */
export async function findCountUsr(
  search?: Readonly<UsrSearch>,
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "findCountUsr";
  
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
  // 所属角色
  if (search && search.role_ids != null) {
    const len = search.role_ids.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.role_ids.length > ${ ids_limit }`);
    }
  }
  // 所属部门
  if (search && search.dept_ids != null) {
    const len = search.dept_ids.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.dept_ids.length > ${ ids_limit }`);
    }
  }
  // 所属组织
  if (search && search.org_ids != null) {
    const len = search.org_ids.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.org_ids.length > ${ ids_limit }`);
    }
  }
  // 默认组织
  if (search && search.default_org_id != null) {
    const len = search.default_org_id.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.default_org_id.length > ${ ids_limit }`);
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
  // 拒收消息
  if (search && search.is_reject_msg != null) {
    const len = search.is_reject_msg.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_reject_msg.length > ${ ids_limit }`);
    }
  }
  // 锁定
  if (search && search.is_locked != null) {
    const len = search.is_locked.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_locked.length > ${ ids_limit }`);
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
  // 隐藏
  if (search && search.is_hidden != null) {
    const len = search.is_hidden.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_hidden.length > ${ ids_limit }`);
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

// MARK: findAllUsr
/** 根据搜索条件和分页查找用户列表 */
export async function findAllUsr(
  search?: Readonly<UsrSearch>,
  page?: Readonly<PageInput>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<UsrModel[]> {
  
  const table = getTableNameUsr();
  const method = "findAllUsr";
  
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
  // 所属角色
  if (search && search.role_ids != null) {
    const len = search.role_ids.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.role_ids.length > ${ ids_limit }`);
    }
  }
  // 所属角色
  if (search && search.role_codes != null) {
    const len = search.role_codes.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.role_codes.length > ${ ids_limit }`);
    }
  }
  // 所属部门
  if (search && search.dept_ids != null) {
    const len = search.dept_ids.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.dept_ids.length > ${ ids_limit }`);
    }
  }
  // 所属组织
  if (search && search.org_ids != null) {
    const len = search.org_ids.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.org_ids.length > ${ ids_limit }`);
    }
  }
  // 默认组织
  if (search && search.default_org_id != null) {
    const len = search.default_org_id.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.default_org_id.length > ${ ids_limit }`);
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
  // 拒收消息
  if (search && search.is_reject_msg != null) {
    const len = search.is_reject_msg.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_reject_msg.length > ${ ids_limit }`);
    }
  }
  // 锁定
  if (search && search.is_locked != null) {
    const len = search.is_locked.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_locked.length > ${ ids_limit }`);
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
  // 隐藏
  if (search && search.is_hidden != null) {
    const len = search.is_hidden.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_hidden.length > ${ ids_limit }`);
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
      ,max(role_ids) role_ids
      ,max(role_ids_lbl) role_ids_lbl
      ,max(dept_ids) dept_ids
      ,max(dept_ids_lbl) dept_ids_lbl
      ,max(org_ids) org_ids
      ,max(org_ids_lbl) org_ids_lbl
      ,default_org_id_lbl.lbl default_org_id_lbl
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
  
  const result = await query<UsrModel>(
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
  for (const item of result) {
    
    // 所属角色
    const role_ids_items = item.role_ids
      ? Object.entries(item.role_ids as unknown as Record<string, unknown>)
        .sort((a, b) => {
          return Number(a[1]) - Number(b[1])
            || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
        })
      : [ ];
    item.role_ids = role_ids_items.map(([id]) => id) as typeof item.role_ids;
    const role_ids_lbl = item.role_ids_lbl as unknown as Record<string, string> | undefined;
    item.role_ids_lbl = role_ids_items.map(([id]) => role_ids_lbl?.[id] ?? "");
    
    // 所属部门
    const dept_ids_items = item.dept_ids
      ? Object.entries(item.dept_ids as unknown as Record<string, unknown>)
        .sort((a, b) => {
          return Number(a[1]) - Number(b[1])
            || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
        })
      : [ ];
    item.dept_ids = dept_ids_items.map(([id]) => id) as typeof item.dept_ids;
    const dept_ids_lbl = item.dept_ids_lbl as unknown as Record<string, string> | undefined;
    item.dept_ids_lbl = dept_ids_items.map(([id]) => dept_ids_lbl?.[id] ?? "");
    
    // 所属组织
    const org_ids_items = item.org_ids
      ? Object.entries(item.org_ids as unknown as Record<string, unknown>)
        .sort((a, b) => {
          return Number(a[1]) - Number(b[1])
            || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
        })
      : [ ];
    item.org_ids = org_ids_items.map(([id]) => id) as typeof item.org_ids;
    const org_ids_lbl = item.org_ids_lbl as unknown as Record<string, string> | undefined;
    item.org_ids_lbl = org_ids_items.map(([id]) => org_ids_lbl?.[id] ?? "");
  }
  
  const [
    typeDict, // 类型
    is_reject_msgDict, // 拒收消息
    is_lockedDict, // 锁定
    is_enabledDict, // 启用
    is_hiddenDict, // 隐藏
  ] = await getDict([
    "usr_type",
    "yes_no",
    "is_locked",
    "is_enabled",
    "yes_no",
  ]);
  
  for (let i = 0; i < result.length; i++) {
    const model = result[i];
    
    // 默认组织
    model.default_org_id_lbl = model.default_org_id_lbl || "";
    
    // 类型
    let type_lbl = model.type as string;
    if (!isEmpty(model.type)) {
      const dictItem = typeDict.find((dictItem) => dictItem.val === model.type);
      if (dictItem) {
        type_lbl = dictItem.lbl;
      }
    }
    model.type_lbl = type_lbl || "";
    
    // 拒收消息
    let is_reject_msg_lbl = model.is_reject_msg?.toString() || "";
    if (model.is_reject_msg != null) {
      const dictItem = is_reject_msgDict.find((dictItem) => dictItem.val === String(model.is_reject_msg));
      if (dictItem) {
        is_reject_msg_lbl = dictItem.lbl;
      }
    }
    model.is_reject_msg_lbl = is_reject_msg_lbl || "";
    
    // 锁定
    let is_locked_lbl = model.is_locked?.toString() || "";
    if (model.is_locked != null) {
      const dictItem = is_lockedDict.find((dictItem) => dictItem.val === String(model.is_locked));
      if (dictItem) {
        is_locked_lbl = dictItem.lbl;
      }
    }
    model.is_locked_lbl = is_locked_lbl || "";
    
    // 启用
    let is_enabled_lbl = model.is_enabled?.toString() || "";
    if (model.is_enabled != null) {
      const dictItem = is_enabledDict.find((dictItem) => dictItem.val === String(model.is_enabled));
      if (dictItem) {
        is_enabled_lbl = dictItem.lbl;
      }
    }
    model.is_enabled_lbl = is_enabled_lbl || "";
    
    // 隐藏
    let is_hidden_lbl = model.is_hidden?.toString() || "";
    if (model.is_hidden != null) {
      const dictItem = is_hiddenDict.find((dictItem) => dictItem.val === String(model.is_hidden));
      if (dictItem) {
        is_hidden_lbl = dictItem.lbl;
      }
    }
    model.is_hidden_lbl = is_hidden_lbl || "";
    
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

// MARK: setIdByLblUsr
/** 根据lbl翻译业务字典, 外键关联id, 日期 */
export async function setIdByLblUsr(
  input: UsrInput,
) {
  
  const options = {
    is_debug: false,
  };
  
  const [
    typeDict, // 类型
    is_reject_msgDict, // 拒收消息
    is_lockedDict, // 锁定
    is_enabledDict, // 启用
    is_hiddenDict, // 隐藏
  ] = await getDict([
    "usr_type",
    "yes_no",
    "is_locked",
    "is_enabled",
    "yes_no",
  ]);
  
  // 所属角色
  if (!input.role_ids && input.role_ids_lbl) {
    input.role_ids_lbl = input.role_ids_lbl
      .map((item: string) => item.trim())
      .filter((item: string) => item);
    input.role_ids_lbl = Array.from(new Set(input.role_ids_lbl));
    if (input.role_ids_lbl.length === 0) {
      input.role_ids = [ ];
    } else {
      const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
      const args = new QueryArgs();
      const sql = `select t.id from base_role t where t.lbl in (${ args.push(input.role_ids_lbl) })`;
      interface Result {
        id: RoleId;
      }
      const models = await query<Result>(sql, args, {
        debug: is_debug_sql,
      });
      input.role_ids = models.map((item: { id: RoleId }) => item.id);
    }
  }
  
  // 所属部门
  if (!input.dept_ids && input.dept_ids_lbl) {
    input.dept_ids_lbl = input.dept_ids_lbl
      .map((item: string) => item.trim())
      .filter((item: string) => item);
    input.dept_ids_lbl = Array.from(new Set(input.dept_ids_lbl));
    if (input.dept_ids_lbl.length === 0) {
      input.dept_ids = [ ];
    } else {
      const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
      const args = new QueryArgs();
      const sql = `select t.id from base_dept t where t.lbl in (${ args.push(input.dept_ids_lbl) })`;
      interface Result {
        id: DeptId;
      }
      const models = await query<Result>(sql, args, {
        debug: is_debug_sql,
      });
      input.dept_ids = models.map((item: { id: DeptId }) => item.id);
    }
  }
  
  // 所属组织
  if (!input.org_ids && input.org_ids_lbl) {
    input.org_ids_lbl = input.org_ids_lbl
      .map((item: string) => item.trim())
      .filter((item: string) => item);
    input.org_ids_lbl = Array.from(new Set(input.org_ids_lbl));
    if (input.org_ids_lbl.length === 0) {
      input.org_ids = [ ];
    } else {
      const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
      const args = new QueryArgs();
      const sql = `select t.id from base_org t where t.lbl in (${ args.push(input.org_ids_lbl) })`;
      interface Result {
        id: OrgId;
      }
      const models = await query<Result>(sql, args, {
        debug: is_debug_sql,
      });
      input.org_ids = models.map((item: { id: OrgId }) => item.id);
    }
  }
  
  // 默认组织
  if (isNotEmpty(input.default_org_id_lbl) && input.default_org_id == null) {
    input.default_org_id_lbl = String(input.default_org_id_lbl).trim();
    const orgModel = await findOneOrg(
      {
        lbl: input.default_org_id_lbl,
      },
      undefined,
      options,
    );
    if (orgModel) {
      input.default_org_id = orgModel.id;
    }
  } else if (isEmpty(input.default_org_id_lbl) && input.default_org_id != null) {
    const org_model = await findOneOrg(
      {
        id: input.default_org_id,
      },
      undefined,
      options,
    );
    if (org_model) {
      input.default_org_id_lbl = org_model.lbl;
    }
  }
  
  // 类型
  if (isNotEmpty(input.type_lbl) && input.type == null) {
    const val = typeDict.find((itemTmp) => itemTmp.lbl === input.type_lbl)?.val;
    if (val != null) {
      input.type = val as UsrType;
    }
  } else if (isEmpty(input.type_lbl) && input.type != null) {
    const lbl = typeDict.find((itemTmp) => itemTmp.val === input.type)?.lbl || "";
    input.type_lbl = lbl;
  }
  
  // 拒收消息
  if (isNotEmpty(input.is_reject_msg_lbl) && input.is_reject_msg == null) {
    const val = is_reject_msgDict.find((itemTmp) => itemTmp.lbl === input.is_reject_msg_lbl)?.val;
    if (val != null) {
      input.is_reject_msg = Number(val);
    }
  } else if (isEmpty(input.is_reject_msg_lbl) && input.is_reject_msg != null) {
    const lbl = is_reject_msgDict.find((itemTmp) => itemTmp.val === String(input.is_reject_msg))?.lbl || "";
    input.is_reject_msg_lbl = lbl;
  }
  
  // 锁定
  if (isNotEmpty(input.is_locked_lbl) && input.is_locked == null) {
    const val = is_lockedDict.find((itemTmp) => itemTmp.lbl === input.is_locked_lbl)?.val;
    if (val != null) {
      input.is_locked = Number(val);
    }
  } else if (isEmpty(input.is_locked_lbl) && input.is_locked != null) {
    const lbl = is_lockedDict.find((itemTmp) => itemTmp.val === String(input.is_locked))?.lbl || "";
    input.is_locked_lbl = lbl;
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
  
  // 隐藏
  if (isNotEmpty(input.is_hidden_lbl) && input.is_hidden == null) {
    const val = is_hiddenDict.find((itemTmp) => itemTmp.lbl === input.is_hidden_lbl)?.val;
    if (val != null) {
      input.is_hidden = Number(val);
    }
  } else if (isEmpty(input.is_hidden_lbl) && input.is_hidden != null) {
    const lbl = is_hiddenDict.find((itemTmp) => itemTmp.val === String(input.is_hidden))?.lbl || "";
    input.is_hidden_lbl = lbl;
  }
}

// MARK: getFieldCommentsUsr
/** 获取用户字段注释 */
export async function getFieldCommentsUsr(): Promise<UsrFieldComment> {
  const field_comments: UsrFieldComment = {
    id: "ID",
    img: "头像",
    lbl: "名称",
    username: "用户名",
    role_ids: "所属角色",
    role_ids_lbl: "所属角色",
    dept_ids: "所属部门",
    dept_ids_lbl: "所属部门",
    org_ids: "所属组织",
    org_ids_lbl: "所属组织",
    default_org_id: "默认组织",
    default_org_id_lbl: "默认组织",
    type: "类型",
    type_lbl: "类型",
    is_reject_msg: "拒收消息",
    is_reject_msg_lbl: "拒收消息",
    is_locked: "锁定",
    is_locked_lbl: "锁定",
    is_enabled: "启用",
    is_enabled_lbl: "启用",
    order_by: "排序",
    rem: "备注",
    is_hidden: "隐藏",
    is_hidden_lbl: "隐藏",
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

// MARK: findByUniqueUsr
/** 通过唯一约束获得用户列表 */
export async function findByUniqueUsr(
  search0: Readonly<UsrInput>,
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrModel[]> {
  
  const table = getTableNameUsr();
  const method = "findByUniqueUsr";
  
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
    const model = await findOneUsr(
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
  const models: UsrModel[] = [ ];
  {
    let canFind = true;
    if (search0.lbl == null) {
      canFind = false;
    }
    const lbl = search0.lbl;
    if (canFind) {
      const modelTmps = await findAllUsr(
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
  {
    let canFind = true;
    if (search0.username == null) {
      canFind = false;
    }
    const username = search0.username;
    if (canFind) {
      const modelTmps = await findAllUsr(
        {
          tenant_id: search0.tenant_id,
          username,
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
export function equalsByUniqueUsr(
  oldModel: Readonly<UsrModel>,
  input: Readonly<UsrInput>,
): boolean {
  
  if (!oldModel || !input) {
    return false;
  }
  if (
    oldModel.lbl === input.lbl
  ) {
    return true;
  }
  if (
    oldModel.username === input.username
  ) {
    return true;
  }
  return false;
}

// MARK: checkByUniqueUsr
/** 通过唯一约束检查 用户 是否已经存在 */
export async function checkByUniqueUsr(
  input: Readonly<UsrInput>,
  oldModel: Readonly<UsrModel>,
  uniqueType: Readonly<UniqueType> = UniqueType.Throw,
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrId | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const isEquals = equalsByUniqueUsr(oldModel, input);
  
  if (isEquals) {
    if (uniqueType === UniqueType.Throw) {
      throw new UniqueException("用户 重复");
    }
    if (uniqueType === UniqueType.Update) {
      const id: UsrId = await updateByIdUsr(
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

// MARK: getUniqueKeysUsr
/** 计算唯一键, 用于同一批次内的数据去重 */
export function getUniqueKeysUsr(
  input: Readonly<UsrInput>,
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
    
    if (input.lbl != null) {
      parts.push(`lbl=${ input.lbl }`);
    }
    
    if (parts.length === 2) {
      keys.push(parts.join(String.fromCharCode(1)));
    }
  }
  
  {
    const parts: string[] = [ ];
    
    const tenant_id = input.tenant_id ?? auth?.tenant_id ?? "";
    parts.push(`tenant_id=${ tenant_id }`);
    
    if (input.username != null) {
      parts.push(`username=${ input.username }`);
    }
    
    if (parts.length === 2) {
      keys.push(parts.join(String.fromCharCode(1)));
    }
  }
  
  
  return keys;
}

// MARK: findOneUsr
/** 根据条件查找第一用户 */
export async function findOneUsr(
  search?: Readonly<UsrSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrModel | undefined> {
  
  const table = getTableNameUsr();
  const method = "findOneUsr";
  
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
  
  const usr_models = await findAllUsr(
    search,
    page,
    sort,
    options,
  );
  
  const usr_model = usr_models[0];
  
  return usr_model;
}

// MARK: findOneOkUsr
/** 根据条件查找第一用户, 如果不存在则抛错 */
export async function findOneOkUsr(
  search?: Readonly<UsrSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrModel> {
  
  const table = getTableNameUsr();
  const method = "findOneOkUsr";
  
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
  
  const usr_models = await findAllUsr(
    search,
    page,
    sort,
    options,
  );
  
  const usr_model = usr_models[0];
  
  if (!usr_model) {
    const err_msg = "此 用户 已被删除";
    throw new Error(err_msg);
  }
  
  return usr_model;
}

// MARK: findByIdUsr
/** 根据 id 查找用户 */
export async function findByIdUsr(
  id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrModel | undefined> {
  
  const table = getTableNameUsr();
  const method = "findByIdUsr";
  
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
  
  const usr_model = await findOneUsr(
    {
      id,
    },
    undefined,
    options,
  );
  
  return usr_model;
}

// MARK: findByIdOkUsr
/** 根据 id 查找用户, 如果不存在则抛错 */
export async function findByIdOkUsr(
  id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrModel> {
  
  const table = getTableNameUsr();
  const method = "findByIdOkUsr";
  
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
  
  const usr_model = await findByIdUsr(
    id,
    options,
  );
  
  if (!usr_model) {
    const err_msg = "此 用户 已被删除";
    console.error(`${ err_msg } id: ${ id }`);
    throw new Error(err_msg);
  }
  
  return usr_model;
}

// MARK: findByIdsUsr
/** 根据 ids 查找用户 */
export async function findByIdsUsr(
  ids: UsrId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrModel[]> {
  
  const table = getTableNameUsr();
  const method = "findByIdsUsr";
  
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
  
  const models = await findAllUsr(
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

// MARK: findByIdsOkUsr
/** 根据 ids 查找用户, 出现查询不到的 id 则报错 */
export async function findByIdsOkUsr(
  ids: UsrId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<UsrModel[]> {
  
  const table = getTableNameUsr();
  const method = "findByIdsOkUsr";
  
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
  
  const models = await findByIdsUsr(
    ids,
    options,
  );
  
  if (models.length !== ids.length) {
    const err_msg = "此 用户 已被删除";
    throw err_msg;
  }
  
  const models2 = ids.map((id) => {
    const model = models.find((item) => item.id === id);
    if (!model) {
      const err_msg = "此 用户 已被删除";
      throw err_msg;
    }
    return model;
  });
  
  return models2;
}

// MARK: existsUsr
/** 根据搜索条件判断用户是否存在 */
export async function existsUsr(
  search?: Readonly<UsrSearch>,
  options?: {
    is_debug?: boolean;
  },
): Promise<boolean> {
  
  const table = getTableNameUsr();
  const method = "existsUsr";
  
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
  const model = await findOneUsr(search, undefined, options);
  const exist = !!model;
  
  return exist;
}

// MARK: existByIdUsr
/** 根据id判断用户是否存在 */
export async function existByIdUsr(
  id?: UsrId | null,
  options?: {
    is_debug?: boolean;
  },
) {
  
  const table = getTableNameUsr();
  const method = "existByIdUsr";
  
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
  const sql = `select 1 e from base_usr t where t.id=${ args.push(id) } and t.is_deleted = 0 limit 1`;
  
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

// MARK: validateIsEnabledUsr
/** 校验用户是否启用 */
export async function validateIsEnabledUsr(
  model: Readonly<UsrModel>,
) {
  if (model.is_enabled == 0) {
    throw "用户 已禁用";
  }
}

// MARK: validateOptionUsr
/** 校验用户是否存在 */
export async function validateOptionUsr(
  model?: UsrModel,
) {
  if (!model) {
    const err_msg = "用户 不存在";
    error(new Error(err_msg));
    throw err_msg;
  }
  return model;
}

// MARK: validateUsr
/** 用户增加和修改时校验输入 */
export async function validateUsr(
  input: Readonly<UsrInput>,
  options?: {
    /** create: 校验必填; update: 只校验已传字段 */
    mode?: "create" | "update";
  },
) {
  const mode = options?.mode ?? "update";
  const fieldComments = await getFieldCommentsUsr();

  
  if (mode === "create") {
    
    // 名称
    await validators.required(
      input.lbl,
      fieldComments.lbl,
    );
    
    // 用户名
    await validators.required(
      input.username,
      fieldComments.username,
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
  
  // 头像
  await validators.chars_max_length(
    input.img,
    22,
    fieldComments.img,
  );
  
  // 名称
  await validators.chars_max_length(
    input.lbl,
    45,
    fieldComments.lbl,
  );
  
  // 用户名
  await validators.chars_max_length(
    input.username,
    45,
    fieldComments.username,
  );
  
  // 默认组织
  await validators.chars_max_length(
    input.default_org_id,
    22,
    fieldComments.default_org_id,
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

// MARK: createReturnUsr
/** 创建 用户 并返回 */
export async function createReturnUsr(
  input: Readonly<UsrInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<UsrModel> {
  
  const table = getTableNameUsr();
  const method = "createReturnUsr";
  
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
  
  const model = await validateOptionUsr(
    await findOneUsr(
      {
        id,
      },
      undefined,
      options,
    ),
  );
  
  return model;
}

// MARK: createUsr
/** 创建 用户 */
export async function createUsr(
  input: Readonly<UsrInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<UsrId> {
  
  const table = getTableNameUsr();
  const method = "createUsr";
  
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

// MARK: createsReturnUsr
/** 批量创建 用户 并返回 */
export async function createsReturnUsr(
  inputs: UsrInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<UsrModel[]> {
  
  const table = getTableNameUsr();
  const method = "createsReturnUsr";
  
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
  
  const models = await findByIdsUsr(ids, options);
  
  return models;
}

// MARK: createsUsr
/** 批量创建 用户 */
export async function createsUsr(
  inputs: UsrInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<UsrId[]> {
  
  const table = getTableNameUsr();
  const method = "createsUsr";
  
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
  inputs: UsrInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<UsrId[]> {
  
  if (inputs.length === 0) {
    return [ ];
  }
  
  const table = getTableNameUsr();
  
  const is_silent_mode = get_is_silent_mode(options?.is_silent_mode);
  
  const ids2: UsrId[] = [ ];
  const inputs2: UsrInput[] = [ ];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  const batch_map = new Map<string, UsrId>();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  const pending_updates: [ UsrId, UsrInput ][] = [ ];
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
    
    const new_id = shortUuidV4<UsrId>();
    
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
    
    const unique_keys = getUniqueKeysUsr(
      input,
      is_silent_mode,
      batch_auth,
    );
    
    // 同批次去重: 本批次数据尚未入库, 无法通过数据库查询发现批内重复
    let old_id: UsrId | undefined = undefined;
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
        throw new UniqueException("用户 重复");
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
    
    const oldModels = await findByUniqueUsr(input, options);
    if (oldModels.length > 0) {
      let id: UsrId | undefined = undefined;
      for (const oldModel of oldModels) {
        id = await checkByUniqueUsr(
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
      await updateByIdUsr(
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
  
  await delCacheUsr();
  
  const args = new QueryArgs();
  let sql = "insert into base_usr(id,create_time,update_time,tenant_id,create_usr_id,create_usr_id_lbl,update_usr_id,update_usr_id_lbl,img,lbl,username,password,default_org_id,type,is_reject_msg,is_locked,is_enabled,order_by,rem,is_hidden)values";
  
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
      if (input.img != null) {
        sql += `,${ args.push(input.img) }`;
      } else {
        sql += ",default";
      }
      if (input.lbl != null) {
        sql += `,${ args.push(input.lbl) }`;
      } else {
        sql += ",default";
      }
      if (input.username != null) {
        sql += `,${ args.push(input.username) }`;
      } else {
        sql += ",default";
      }
      if (isNotEmpty(input.password)) {
        sql += `,${ args.push(await getPassword(input.password)) }`;
      } else {
        sql += ",default";
      }
      if (input.default_org_id != null) {
        sql += `,${ args.push(input.default_org_id) }`;
      } else {
        sql += ",default";
      }
      if (input.type != null) {
        sql += `,${ args.push(input.type) }`;
      } else {
        sql += ",default";
      }
      if (input.is_reject_msg != null) {
        sql += `,${ args.push(input.is_reject_msg) }`;
      } else {
        sql += ",default";
      }
      if (input.is_locked != null) {
        sql += `,${ args.push(input.is_locked) }`;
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
      if (input.is_hidden != null) {
        sql += `,${ args.push(input.is_hidden) }`;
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
    
    // 所属角色
    await many2manyUpdate(
      input,
      "role_ids",
      {
        mod: "base",
        table: "usr_role",
        column1: "usr_id",
        column2: "role_id",
      },
    );
    
    // 所属部门
    await many2manyUpdate(
      input,
      "dept_ids",
      {
        mod: "base",
        table: "usr_dept",
        column1: "usr_id",
        column2: "dept_id",
      },
    );
    
    // 所属组织
    await many2manyUpdate(
      input,
      "org_ids",
      {
        mod: "base",
        table: "usr_org",
        column1: "usr_id",
        column2: "org_id",
      },
    );
  }
  
  await delCacheUsr();
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (const [ id, input ] of pending_updates) {
    await updateByIdUsr(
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

// MARK: delCacheUsr
/** 删除缓存 */
export async function delCacheUsr() {
  await delCacheCtx(`dao.sql.base_usr`);
  await delCacheCtx(`dao.sql.base_role`);
  await delCacheCtx(`dao.sql.base_dept`);
  await delCacheCtx(`dao.sql.base_org`);
  await delCacheCtx(`dao.sql.base_org`);
  await delCacheCtx(`dao.sql.base_menu._getMenus`);
}

// MARK: updateTenantByIdUsr
/** 用户 根据 id 修改 租户id */
export async function updateTenantByIdUsr(
  id: UsrId,
  tenant_id: TenantId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "updateTenantByIdUsr";
  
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
  const sql = `update base_usr set tenant_id=${ args.push(tenant_id) } where id=${ args.push(id) }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  await delCacheUsr();
  return affectedRows;
}

// MARK: syncUsrLblByUsrIdUsr
/** 根据 usr_id 同步创建人/更新人/删除人标签 */
export async function syncUsrLblByUsrIdUsr(
  usr_id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "syncUsrLblByUsrIdUsr";
  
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
  
  const sql = `update base_usr set ${ sqlFields.join(",") } where ${ whereQuerys.join(" or ") }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  if (affectedRows > 0) {
    await delCacheUsr();
  }
  
  return affectedRows;
}

// MARK: updateByIdUsr
/** 根据 id 修改 用户 */
export async function updateByIdUsr(
  id: UsrId,
  input: UsrInput,
  options?: {
    is_debug?: boolean;
    uniqueType?: Exclude<UniqueType, UniqueType.Update>;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<UsrId> {
  
  const table = getTableNameUsr();
  const method = "updateByIdUsr";
  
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
    throw new Error("updateByIdUsr: id cannot be empty");
  }
  if (!input) {
    throw new Error("updateByIdUsr: input cannot be null");
  }
  
  // 修改租户id
  if (isNotEmpty(input.tenant_id)) {
    await updateTenantByIdUsr(id, input.tenant_id, options);
  }
  
  {
    const input2 = {
      ...input,
      id: undefined,
    };
    let models = await findByUniqueUsr(input2, options);
    models = models.filter((item) => item.id !== id);
    if (models.length > 0) {
      if (!options || !options.uniqueType || options.uniqueType === UniqueType.Throw) {
        throw "用户 重复";
      } else if (options.uniqueType === UniqueType.Ignore) {
        return id;
      }
    }
  }
  
  const oldModel = await findByIdUsr(id, options);
  
  if (!oldModel) {
    return id;
  }
  
  const args = new QueryArgs();
  let sql = `update base_usr set `;
  let updateFldNum = 0;
  if (input.img != null) {
    if (input.img != oldModel.img) {
      sql += `img=${ args.push(input.img) },`;
      updateFldNum++;
    }
  }
  if (input.lbl != null) {
    if (input.lbl != oldModel.lbl) {
      sql += `lbl=${ args.push(input.lbl) },`;
      updateFldNum++;
    }
  }
  if (input.username != null) {
    if (input.username != oldModel.username) {
      sql += `username=${ args.push(input.username) },`;
      updateFldNum++;
    }
  }
  if (isNotEmpty(input.password)) {
    sql += `password=?,`;
    args.push(await getPassword(input.password));
    updateFldNum++;
  }
  if (input.default_org_id != null) {
    if (input.default_org_id != oldModel.default_org_id) {
      sql += `default_org_id=${ args.push(input.default_org_id) },`;
      updateFldNum++;
    }
  }
  if (input.type != null) {
    if (input.type != oldModel.type) {
      sql += `type=${ args.push(input.type) },`;
      updateFldNum++;
    }
  }
  if (input.is_reject_msg != null) {
    if (input.is_reject_msg != oldModel.is_reject_msg) {
      sql += `is_reject_msg=${ args.push(input.is_reject_msg) },`;
      updateFldNum++;
    }
  }
  if (input.is_locked != null) {
    if (input.is_locked != oldModel.is_locked) {
      sql += `is_locked=${ args.push(input.is_locked) },`;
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
  if (input.is_hidden != null) {
    if (input.is_hidden != oldModel.is_hidden) {
      sql += `is_hidden=${ args.push(input.is_hidden) },`;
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
  let sqlSetFldNum = updateFldNum;
  
  updateFldNum++;
  
  // 所属角色
  await many2manyUpdate(
    {
      ...input,
      id: id as unknown as string,
    },
    "role_ids",
    {
      mod: "base",
      table: "usr_role",
      column1: "usr_id",
      column2: "role_id",
    },
  );
  
  updateFldNum++;
  
  // 所属部门
  await many2manyUpdate(
    {
      ...input,
      id: id as unknown as string,
    },
    "dept_ids",
    {
      mod: "base",
      table: "usr_dept",
      column1: "usr_id",
      column2: "dept_id",
    },
  );
  
  updateFldNum++;
  
  // 所属组织
  await many2manyUpdate(
    {
      ...input,
      id: id as unknown as string,
    },
    "org_ids",
    {
      mod: "base",
      table: "usr_org",
      column1: "usr_id",
      column2: "org_id",
    },
  );
  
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
    
    await delCacheUsr();
    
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
    await delCacheUsr();
  }
  
  if (!is_silent_mode) {
    log(`${ table }.${ method }.old_model: ${ JSON.stringify(oldModel) }`);
  }
  
  return id;
}

// MARK: updateByIdUsr
/** 根据 id 更新用户, 并返回更新后的数据 */
export async function updateByIdReturnUsr(
  id: UsrId,
  input: UsrInput,
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<UsrModel> {
  
  await updateByIdUsr(
    id,
    input,
    options,
  );
  
  const model = await findByIdUsr(
    id,
    options,
  );
  
  if (!model) {
    throw new Error(`用户 不存在`);
  }
  
  return model;
}

// MARK: deleteByIdsUsr
/** 根据 ids 删除 用户 */
export async function deleteByIdsUsr(
  ids: UsrId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "deleteByIdsUsr";
  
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
  
  await delCacheUsr();
  
  const oldModels = await findByIdsOkUsr(ids, options);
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
    const args = new QueryArgs();
    let sql = `update base_usr set is_deleted=1`;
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
      const role_ids = oldModel.role_ids;
      if (role_ids && role_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_usr_role set is_deleted=1 where usr_id=${ args.push(id) } and role_id in (${ args.push(role_ids) }) and is_deleted=0`;
        await execute(sql, args);
      }
    }
    {
      const dept_ids = oldModel.dept_ids;
      if (dept_ids && dept_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_usr_dept set is_deleted=1 where usr_id=${ args.push(id) } and dept_id in (${ args.push(dept_ids) }) and is_deleted=0`;
        await execute(sql, args);
      }
    }
    {
      const org_ids = oldModel.org_ids;
      if (org_ids && org_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_usr_org set is_deleted=1 where usr_id=${ args.push(id) } and org_id in (${ args.push(org_ids) }) and is_deleted=0`;
        await execute(sql, args);
      }
    }
    {
      const args = new QueryArgs();
      const sql = `update base_dept_usr set is_deleted=1 where usr_id=${ args.push(id) } and is_deleted=0`;
      await execute(
        sql,
        args,
        {
          debug: is_debug_sql,
        },
      );
    }
  }
  
  await delCacheUsr();
  
  return affectedRows;
}

// MARK: getIsEnabledByIdUsr
/** 根据 id 查找 用户 是否已启用, 不存在则返回 undefined */
export async function getIsEnabledByIdUsr(
  id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<0 | 1 | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const model = await findByIdUsr(
    id,
    options,
  );
  const is_enabled = model?.is_enabled as (0 | 1 | undefined);
  
  return is_enabled;
}

// MARK: enableByIdsUsr
/** 根据 ids 启用或者禁用 用户 */
export async function enableByIdsUsr(
  ids: UsrId[],
  is_enabled: Readonly<0 | 1>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "enableByIdsUsr";
  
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
    await delCacheUsr();
  }
  
  const args = new QueryArgs();
  const sql = `update base_usr set is_enabled=${ args.push(is_enabled) } where id in (${ args.push(ids) })`;
  const result = await execute(sql, args);
  const num = result.affectedRows;
  
  await delCacheUsr();
  
  return num;
}

// MARK: getIsLockedByIdUsr
/** 根据 id 查找 用户 是否已锁定, 不存在则返回 undefined, 已锁定的不能修改和删除 */
export async function getIsLockedByIdUsr(
  id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<0 | 1 | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const usr_model = await findByIdUsr(
    id,
    options,
  );
  const is_locked = usr_model?.is_locked as (0 | 1 | undefined);
  
  return is_locked;
}

// MARK: lockByIdsUsr
/** 根据 ids 锁定或者解锁 用户 */
export async function lockByIdsUsr(
  ids: UsrId[],
  is_locked: Readonly<0 | 1>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "lockByIdsUsr";
  
  const is_debug = get_is_debug(options?.is_debug);
  
  if (is_debug !== false) {
    let msg = `${ table }.${ method }:`;
    if (ids) {
      msg += ` ids:${ JSON.stringify(ids) }`;
    }
    if (is_locked != null) {
      msg += ` is_locked:${ is_locked }`;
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
  
  await delCacheUsr();
  
  const args = new QueryArgs();
  let sql = `update base_usr set is_locked=${ args.push(is_locked) } where id in (${ args.push(ids) })`;
  const result = await execute(
    sql,
    args,
    {
      debug: is_debug_sql,
    },
  );
  const num = result.affectedRows;
  
  await delCacheUsr();
  
  return num;
}

// MARK: revertByIdsUsr
/** 根据 ids 还原 用户 */
export async function revertByIdsUsr(
  ids: UsrId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "revertByIdsUsr";
  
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
  
  await delCacheUsr();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    let old_model = await findOneUsr(
      {
        id,
        is_deleted: 1,
      },
      undefined,
      options,
    );
    if (!old_model) {
      old_model = await findByIdUsr(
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
      } as UsrInput;
      const models = await findByUniqueUsr(input, options);
      for (const model of models) {
        if (model.id === id) {
          continue;
        }
        throw "用户 重复";
      }
    }
    const args = new QueryArgs();
    const sql = `update base_usr set is_deleted=0 where id=${ args.push(id) } limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
    {
      const role_ids = old_model.role_ids;
      if (role_ids && role_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_usr_role set is_deleted=0 where usr_id=${ args.push(id) } and role_id in (${ args.push(role_ids) }) and is_deleted=1`;
        await execute(sql, args);
      }
    }
    {
      const dept_ids = old_model.dept_ids;
      if (dept_ids && dept_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_usr_dept set is_deleted=0 where usr_id=${ args.push(id) } and dept_id in (${ args.push(dept_ids) }) and is_deleted=1`;
        await execute(sql, args);
      }
    }
    {
      const org_ids = old_model.org_ids;
      if (org_ids && org_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_usr_org set is_deleted=0 where usr_id=${ args.push(id) } and org_id in (${ args.push(org_ids) }) and is_deleted=1`;
        await execute(sql, args);
      }
    }
  }
  
  await delCacheUsr();
  
  return num;
}

// MARK: forceDeleteByIdsUsr
/** 根据 ids 彻底删除 用户 */
export async function forceDeleteByIdsUsr(
  ids: UsrId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "forceDeleteByIdsUsr";
  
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
  
  await delCacheUsr();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    const oldModel = await findOneUsr(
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
    const sql = `delete from base_usr where id=${ args.push(id) } and is_deleted = 1 limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
    if (oldModel) {
      const role_ids = oldModel.role_ids;
      if (role_ids && role_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `delete from base_usr_role where usr_id=${ args.push(id) } and role_id in (${ args.push(role_ids) })`;
        await execute(
          sql,
          args,
          {
            debug: is_debug_sql,
          },
        );
      }
    }
    if (oldModel) {
      const dept_ids = oldModel.dept_ids;
      if (dept_ids && dept_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `delete from base_usr_dept where usr_id=${ args.push(id) } and dept_id in (${ args.push(dept_ids) })`;
        await execute(
          sql,
          args,
          {
            debug: is_debug_sql,
          },
        );
      }
    }
    if (oldModel) {
      const org_ids = oldModel.org_ids;
      if (org_ids && org_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `delete from base_usr_org where usr_id=${ args.push(id) } and org_id in (${ args.push(org_ids) })`;
        await execute(
          sql,
          args,
          {
            debug: is_debug_sql,
          },
        );
      }
    }
    {
      const args = new QueryArgs();
      const sql = `delete from base_dept_usr where usr_id=${ args.push(id) }`;
      await execute(
        sql,
        args,
        {
          debug: is_debug_sql,
        },
      );
    }
  }
  
  await delCacheUsr();
  
  return num;
}

// MARK: findLastOrderByUsr
/** 查找 用户 order_by 字段的最大值 */
export async function findLastOrderByUsr(
  search?: Readonly<UsrSearch>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameUsr();
  const method = "findLastOrderByUsr";
  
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
  
  let sql = `select t.order_by from base_usr t`;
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
