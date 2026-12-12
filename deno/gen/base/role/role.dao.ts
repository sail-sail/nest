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
} from "/gen/types.ts";

import {
  findByIdUsr,
} from "/gen/base/usr/usr.dao.ts";

import {
  getPagePathRole,
  getTableNameRole,
} from "./role.model.ts";

async function getWhereQuery(
  args: QueryArgs,
  search?: Readonly<RoleSearch>,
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
  if (search?.code_seq != null) {
    if (search.code_seq[0] != null) {
      whereQuery += ` and t.code_seq>=${ args.push(search.code_seq[0]) }`;
    }
    if (search.code_seq[1] != null) {
      whereQuery += ` and t.code_seq<=${ args.push(search.code_seq[1]) }`;
    }
  }
  if (search?.code != null) {
    whereQuery += ` and t.code=${ args.push(search.code) }`;
  }
  if (search?.codes != null) {
    whereQuery += ` and t.code in (${ args.push(search.codes) })`;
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
  if (search?.home_url != null) {
    whereQuery += ` and t.home_url=${ args.push(search.home_url) }`;
  }
  if (isNotEmpty(search?.home_url_like)) {
    whereQuery += ` and t.home_url like ${ args.push("%" + sqlLike(search?.home_url_like) + "%") }`;
  }
  if (search?.menu_ids != null) {
    whereQuery += ` and t.id in (select base_role_menu.role_id from base_role_menu where base_role_menu.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role_menu.menu_id in (${ args.push(search.menu_ids) }))`;
  }
  if (search?.menu_ids_is_null) {
    whereQuery += ` and not exists (select 1 from base_role_menu where base_role_menu.role_id=t.id and base_role_menu.is_deleted=${ args.push(search?.is_deleted ?? 0) })`;
  }
  if (isNotEmpty(search?.menu_ids_lbl_like)) {
    whereQuery += ` and t.id in (select base_role_menu.role_id from base_role_menu inner join base_menu on base_menu.id=base_role_menu.menu_id where base_role_menu.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_menu.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_menu.lbl like ${ args.push("%" + sqlLike(search?.menu_ids_lbl_like) + "%") })`;
  }
  if (search?.permit_ids != null) {
    whereQuery += ` and t.id in (select base_role_permit.role_id from base_role_permit where base_role_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role_permit.permit_id in (${ args.push(search.permit_ids) }))`;
  }
  if (search?.permit_ids_is_null) {
    whereQuery += ` and not exists (select 1 from base_role_permit where base_role_permit.role_id=t.id and base_role_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) })`;
  }
  if (isNotEmpty(search?.permit_ids_lbl_like)) {
    whereQuery += ` and t.id in (select base_role_permit.role_id from base_role_permit inner join base_permit on base_permit.id=base_role_permit.permit_id where base_role_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_permit.lbl like ${ args.push("%" + sqlLike(search?.permit_ids_lbl_like) + "%") })`;
  }
  if (search?.data_permit_ids != null) {
    whereQuery += ` and t.id in (select base_role_data_permit.role_id from base_role_data_permit where base_role_data_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role_data_permit.data_permit_id in (${ args.push(search.data_permit_ids) }))`;
  }
  if (search?.data_permit_ids_is_null) {
    whereQuery += ` and not exists (select 1 from base_role_data_permit where base_role_data_permit.role_id=t.id and base_role_data_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) })`;
  }
  if (search?.field_permit_ids != null) {
    whereQuery += ` and t.id in (select base_role_field_permit.role_id from base_role_field_permit where base_role_field_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_role_field_permit.field_permit_id in (${ args.push(search.field_permit_ids) }))`;
  }
  if (search?.field_permit_ids_is_null) {
    whereQuery += ` and not exists (select 1 from base_role_field_permit where base_role_field_permit.role_id=t.id and base_role_field_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) })`;
  }
  if (isNotEmpty(search?.field_permit_ids_lbl_like)) {
    whereQuery += ` and t.id in (select base_role_field_permit.role_id from base_role_field_permit inner join base_field_permit on base_field_permit.id=base_role_field_permit.field_permit_id where base_role_field_permit.is_deleted=${ args.push(search?.is_deleted ?? 0) } and base_field_permit.lbl like ${ args.push("%" + sqlLike(search?.field_permit_ids_lbl_like) + "%") })`;
  }
  if (search?.is_audit_msg != null) {
    whereQuery += ` and t.is_audit_msg in (${ args.push(search.is_audit_msg) })`;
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
  search?: Readonly<RoleSearch>,
  options?: {
  },
) {
  
  const is_deleted = search?.is_deleted ?? 0;
  let fromQuery = `base_role t
  left join(select
  json_objectagg(base_menu.id,base_role_menu.order_by) menu_ids,
  json_objectagg(base_menu.id,base_menu.lbl) menu_ids_lbl,
  base_role.id role_id
  from base_role_menu
  inner join base_menu on base_menu.id=base_role_menu.menu_id
  inner join base_role on base_role.id=base_role_menu.role_id
  where base_role_menu.is_deleted=${ args.push(is_deleted) }
  group by role_id) _menu on _menu.role_id=t.id
  left join(select
  json_objectagg(base_permit.id,base_role_permit.order_by) permit_ids,
  json_objectagg(base_permit.id,base_permit.lbl) permit_ids_lbl,
  base_role.id role_id
  from base_role_permit
  inner join base_permit on base_permit.id=base_role_permit.permit_id
  inner join base_role on base_role.id=base_role_permit.role_id
  where base_role_permit.is_deleted=${ args.push(is_deleted) }
  group by role_id) _permit on _permit.role_id=t.id
  left join(select
  json_objectagg(base_data_permit.id,base_role_data_permit.order_by) data_permit_ids,
  base_role.id role_id
  from base_role_data_permit
  inner join base_data_permit on base_data_permit.id=base_role_data_permit.data_permit_id
  inner join base_role on base_role.id=base_role_data_permit.role_id
  where base_role_data_permit.is_deleted=${ args.push(is_deleted) }
  group by role_id) _data_permit on _data_permit.role_id=t.id
  left join(select
  json_objectagg(base_field_permit.id,base_role_field_permit.order_by) field_permit_ids,
  json_objectagg(base_field_permit.id,base_field_permit.lbl) field_permit_ids_lbl,
  base_role.id role_id
  from base_role_field_permit
  inner join base_field_permit on base_field_permit.id=base_role_field_permit.field_permit_id
  inner join base_role on base_role.id=base_role_field_permit.role_id
  where base_role_field_permit.is_deleted=${ args.push(is_deleted) }
  group by role_id) _field_permit on _field_permit.role_id=t.id`;
  return fromQuery;
}

// MARK: findCountRole
/** 根据条件查找角色总数 */
export async function findCountRole(
  search?: Readonly<RoleSearch>,
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "findCountRole";
  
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
  // 编码
  if (search && search.codes != null) {
    const len = search.codes.length;
    if (len === 0) {
      return 0;
    }
  }
  // 菜单权限
  if (search && search.menu_ids != null) {
    const len = search.menu_ids.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.menu_ids.length > ${ ids_limit }`);
    }
  }
  // 按钮权限
  if (search && search.permit_ids != null) {
    const len = search.permit_ids.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.permit_ids.length > ${ ids_limit }`);
    }
  }
  // 数据权限
  if (search && search.data_permit_ids != null) {
    const len = search.data_permit_ids.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.data_permit_ids.length > ${ ids_limit }`);
    }
  }
  // 字段权限
  if (search && search.field_permit_ids != null) {
    const len = search.field_permit_ids.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.field_permit_ids.length > ${ ids_limit }`);
    }
  }
  // 接收审核消息
  if (search && search.is_audit_msg != null) {
    const len = search.is_audit_msg.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_audit_msg.length > ${ ids_limit }`);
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
  // 编码
  if (search && search.codes != null) {
    const len = search.codes.length;
    if (len === 0) {
      return 0;
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.codes.length > ${ ids_limit }`);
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

// MARK: findAllRole
/** 根据搜索条件和分页查找角色列表 */
export async function findAllRole(
  search?: Readonly<RoleSearch>,
  page?: Readonly<PageInput>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
    ids_limit?: number;
  },
): Promise<RoleModel[]> {
  
  const table = getTableNameRole();
  const method = "findAllRole";
  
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
  // 编码
  if (search && search.codes != null) {
    const len = search.codes.length;
    if (len === 0) {
      return [ ];
    }
  }
  // 菜单权限
  if (search && search.menu_ids != null) {
    const len = search.menu_ids.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.menu_ids.length > ${ ids_limit }`);
    }
  }
  // 按钮权限
  if (search && search.permit_ids != null) {
    const len = search.permit_ids.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.permit_ids.length > ${ ids_limit }`);
    }
  }
  // 数据权限
  if (search && search.data_permit_ids != null) {
    const len = search.data_permit_ids.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.data_permit_ids.length > ${ ids_limit }`);
    }
  }
  // 字段权限
  if (search && search.field_permit_ids != null) {
    const len = search.field_permit_ids.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.field_permit_ids.length > ${ ids_limit }`);
    }
  }
  // 接收审核消息
  if (search && search.is_audit_msg != null) {
    const len = search.is_audit_msg.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.is_audit_msg.length > ${ ids_limit }`);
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
  // 编码
  if (search && search.codes != null) {
    const len = search.codes.length;
    if (len === 0) {
      return [ ];
    }
    const ids_limit = options?.ids_limit ?? FIND_ALL_IDS_LIMIT;
    if (len > ids_limit) {
      throw new Error(`search.codes.length > ${ ids_limit }`);
    }
  }
  
  const args = new QueryArgs();
  let sql = `select f.* from (select t.*
      ,max(menu_ids) menu_ids
      ,max(menu_ids_lbl) menu_ids_lbl
      ,max(permit_ids) permit_ids
      ,max(permit_ids_lbl) permit_ids_lbl
      ,max(data_permit_ids) data_permit_ids
      ,max(field_permit_ids) field_permit_ids
      ,max(field_permit_ids_lbl) field_permit_ids_lbl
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
    prop: "code",
    order: SortOrderEnum.Desc,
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
  
  const result = await query<RoleModel>(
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
    
    // 菜单权限
    const menu_ids_items = item.menu_ids
      ? Object.entries(item.menu_ids as unknown as Record<string, unknown>)
        .sort((a, b) => {
          return Number(a[1]) - Number(b[1])
            || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
        })
      : [ ];
    item.menu_ids = menu_ids_items.map(([id]) => id) as typeof item.menu_ids;
    const menu_ids_lbl = item.menu_ids_lbl as unknown as Record<string, string> | undefined;
    item.menu_ids_lbl = menu_ids_items.map(([id]) => menu_ids_lbl?.[id] ?? "");
    
    // 按钮权限
    const permit_ids_items = item.permit_ids
      ? Object.entries(item.permit_ids as unknown as Record<string, unknown>)
        .sort((a, b) => {
          return Number(a[1]) - Number(b[1])
            || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
        })
      : [ ];
    item.permit_ids = permit_ids_items.map(([id]) => id) as typeof item.permit_ids;
    const permit_ids_lbl = item.permit_ids_lbl as unknown as Record<string, string> | undefined;
    item.permit_ids_lbl = permit_ids_items.map(([id]) => permit_ids_lbl?.[id] ?? "");
    
    // 数据权限
    const data_permit_ids_items = item.data_permit_ids
      ? Object.entries(item.data_permit_ids as unknown as Record<string, unknown>)
        .sort((a, b) => {
          return Number(a[1]) - Number(b[1])
            || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
        })
      : [ ];
    item.data_permit_ids = data_permit_ids_items.map(([id]) => id) as typeof item.data_permit_ids;
    
    // 字段权限
    const field_permit_ids_items = item.field_permit_ids
      ? Object.entries(item.field_permit_ids as unknown as Record<string, unknown>)
        .sort((a, b) => {
          return Number(a[1]) - Number(b[1])
            || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
        })
      : [ ];
    item.field_permit_ids = field_permit_ids_items.map(([id]) => id) as typeof item.field_permit_ids;
    const field_permit_ids_lbl = item.field_permit_ids_lbl as unknown as Record<string, string> | undefined;
    item.field_permit_ids_lbl = field_permit_ids_items.map(([id]) => field_permit_ids_lbl?.[id] ?? "");
  }
  
  const [
    is_audit_msgDict, // 接收审核消息
    is_lockedDict, // 锁定
    is_enabledDict, // 启用
  ] = await getDict([
    "yes_no",
    "is_locked",
    "is_enabled",
  ]);
  
  for (let i = 0; i < result.length; i++) {
    const model = result[i];
    
    // 接收审核消息
    let is_audit_msg_lbl = model.is_audit_msg?.toString() || "";
    if (model.is_audit_msg != null) {
      const dictItem = is_audit_msgDict.find((dictItem) => dictItem.val === String(model.is_audit_msg));
      if (dictItem) {
        is_audit_msg_lbl = dictItem.lbl;
      }
    }
    model.is_audit_msg_lbl = is_audit_msg_lbl || "";
    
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

// MARK: setIdByLblRole
/** 根据lbl翻译业务字典, 外键关联id, 日期 */
export async function setIdByLblRole(
  input: RoleInput,
) {
  
  const options = {
    is_debug: false,
  };
  
  const [
    is_audit_msgDict, // 接收审核消息
    is_lockedDict, // 锁定
    is_enabledDict, // 启用
  ] = await getDict([
    "yes_no",
    "is_locked",
    "is_enabled",
  ]);
  
  // 菜单权限
  if (!input.menu_ids && input.menu_ids_lbl) {
    input.menu_ids_lbl = input.menu_ids_lbl
      .map((item: string) => item.trim())
      .filter((item: string) => item);
    input.menu_ids_lbl = Array.from(new Set(input.menu_ids_lbl));
    if (input.menu_ids_lbl.length === 0) {
      input.menu_ids = [ ];
    } else {
      const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
      const args = new QueryArgs();
      const sql = `select t.id from base_menu t where t.lbl in (${ args.push(input.menu_ids_lbl) })`;
      interface Result {
        id: MenuId;
      }
      const models = await query<Result>(sql, args, {
        debug: is_debug_sql,
      });
      input.menu_ids = models.map((item: { id: MenuId }) => item.id);
    }
  }
  
  // 按钮权限
  if (!input.permit_ids && input.permit_ids_lbl) {
    input.permit_ids_lbl = input.permit_ids_lbl
      .map((item: string) => item.trim())
      .filter((item: string) => item);
    input.permit_ids_lbl = Array.from(new Set(input.permit_ids_lbl));
    if (input.permit_ids_lbl.length === 0) {
      input.permit_ids = [ ];
    } else {
      const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
      const args = new QueryArgs();
      const sql = `select t.id from base_permit t where t.lbl in (${ args.push(input.permit_ids_lbl) })`;
      interface Result {
        id: PermitId;
      }
      const models = await query<Result>(sql, args, {
        debug: is_debug_sql,
      });
      input.permit_ids = models.map((item: { id: PermitId }) => item.id);
    }
  }
  
  // 字段权限
  if (!input.field_permit_ids && input.field_permit_ids_lbl) {
    input.field_permit_ids_lbl = input.field_permit_ids_lbl
      .map((item: string) => item.trim())
      .filter((item: string) => item);
    input.field_permit_ids_lbl = Array.from(new Set(input.field_permit_ids_lbl));
    if (input.field_permit_ids_lbl.length === 0) {
      input.field_permit_ids = [ ];
    } else {
      const is_debug_sql = getParsedEnv("database_debug_sql") === "true";
      const args = new QueryArgs();
      const sql = `select t.id from base_field_permit t where t.lbl in (${ args.push(input.field_permit_ids_lbl) })`;
      interface Result {
        id: FieldPermitId;
      }
      const models = await query<Result>(sql, args, {
        debug: is_debug_sql,
      });
      input.field_permit_ids = models.map((item: { id: FieldPermitId }) => item.id);
    }
  }
  
  // 接收审核消息
  if (isNotEmpty(input.is_audit_msg_lbl) && input.is_audit_msg == null) {
    const val = is_audit_msgDict.find((itemTmp) => itemTmp.lbl === input.is_audit_msg_lbl)?.val;
    if (val != null) {
      input.is_audit_msg = Number(val);
    }
  } else if (isEmpty(input.is_audit_msg_lbl) && input.is_audit_msg != null) {
    const lbl = is_audit_msgDict.find((itemTmp) => itemTmp.val === String(input.is_audit_msg))?.lbl || "";
    input.is_audit_msg_lbl = lbl;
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
}

// MARK: getFieldCommentsRole
/** 获取角色字段注释 */
export async function getFieldCommentsRole(): Promise<RoleFieldComment> {
  const field_comments: RoleFieldComment = {
    id: "ID",
    code: "编码",
    lbl: "名称",
    home_url: "首页",
    menu_ids: "菜单权限",
    menu_ids_lbl: "菜单权限",
    permit_ids: "按钮权限",
    permit_ids_lbl: "按钮权限",
    data_permit_ids: "数据权限",
    data_permit_ids_lbl: "数据权限",
    field_permit_ids: "字段权限",
    field_permit_ids_lbl: "字段权限",
    is_audit_msg: "接收审核消息",
    is_audit_msg_lbl: "接收审核消息",
    is_locked: "锁定",
    is_locked_lbl: "锁定",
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

// MARK: findByUniqueRole
/** 通过唯一约束获得角色列表 */
export async function findByUniqueRole(
  search0: Readonly<RoleInput>,
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleModel[]> {
  
  const table = getTableNameRole();
  const method = "findByUniqueRole";
  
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
    const model = await findOneRole(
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
  const models: RoleModel[] = [ ];
  {
    let canFind = true;
    if (search0.lbl == null) {
      canFind = false;
    }
    const lbl = search0.lbl;
    if (canFind) {
      const modelTmps = await findAllRole(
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
    if (search0.code == null) {
      canFind = false;
    }
    const code = search0.code;
    if (canFind) {
      const modelTmps = await findAllRole(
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
  
  return models;
}

/** 根据唯一约束对比对象是否相等 */
export function equalsByUniqueRole(
  oldModel: Readonly<RoleModel>,
  input: Readonly<RoleInput>,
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
    oldModel.code === input.code
  ) {
    return true;
  }
  return false;
}

// MARK: checkByUniqueRole
/** 通过唯一约束检查 角色 是否已经存在 */
export async function checkByUniqueRole(
  input: Readonly<RoleInput>,
  oldModel: Readonly<RoleModel>,
  uniqueType: Readonly<UniqueType> = UniqueType.Throw,
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleId | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const isEquals = equalsByUniqueRole(oldModel, input);
  
  if (isEquals) {
    if (uniqueType === UniqueType.Throw) {
      throw new UniqueException("角色 重复");
    }
    if (uniqueType === UniqueType.Update) {
      const id: RoleId = await updateByIdRole(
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

// MARK: getUniqueKeysRole
/** 计算唯一键, 用于同一批次内的数据去重 */
export function getUniqueKeysRole(
  input: Readonly<RoleInput>,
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
    
    if (input.code != null) {
      parts.push(`code=${ input.code }`);
    }
    
    if (parts.length === 2) {
      keys.push(parts.join(String.fromCharCode(1)));
    }
  }
  
  
  return keys;
}

// MARK: findOneRole
/** 根据条件查找第一角色 */
export async function findOneRole(
  search?: Readonly<RoleSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleModel | undefined> {
  
  const table = getTableNameRole();
  const method = "findOneRole";
  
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
  
  const role_models = await findAllRole(
    search,
    page,
    sort,
    options,
  );
  
  const role_model = role_models[0];
  
  return role_model;
}

// MARK: findOneOkRole
/** 根据条件查找第一角色, 如果不存在则抛错 */
export async function findOneOkRole(
  search?: Readonly<RoleSearch>,
  sort?: SortInput[],
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleModel> {
  
  const table = getTableNameRole();
  const method = "findOneOkRole";
  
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
  
  const role_models = await findAllRole(
    search,
    page,
    sort,
    options,
  );
  
  const role_model = role_models[0];
  
  if (!role_model) {
    const err_msg = "此 角色 已被删除";
    throw new Error(err_msg);
  }
  
  return role_model;
}

// MARK: findByIdRole
/** 根据 id 查找角色 */
export async function findByIdRole(
  id: RoleId,
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleModel | undefined> {
  
  const table = getTableNameRole();
  const method = "findByIdRole";
  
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
  
  const role_model = await findOneRole(
    {
      id,
    },
    undefined,
    options,
  );
  
  return role_model;
}

// MARK: findByIdOkRole
/** 根据 id 查找角色, 如果不存在则抛错 */
export async function findByIdOkRole(
  id: RoleId,
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleModel> {
  
  const table = getTableNameRole();
  const method = "findByIdOkRole";
  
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
  
  const role_model = await findByIdRole(
    id,
    options,
  );
  
  if (!role_model) {
    const err_msg = "此 角色 已被删除";
    console.error(`${ err_msg } id: ${ id }`);
    throw new Error(err_msg);
  }
  
  return role_model;
}

// MARK: findByIdsRole
/** 根据 ids 查找角色 */
export async function findByIdsRole(
  ids: RoleId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleModel[]> {
  
  const table = getTableNameRole();
  const method = "findByIdsRole";
  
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
  
  const models = await findAllRole(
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

// MARK: findByIdsOkRole
/** 根据 ids 查找角色, 出现查询不到的 id 则报错 */
export async function findByIdsOkRole(
  ids: RoleId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<RoleModel[]> {
  
  const table = getTableNameRole();
  const method = "findByIdsOkRole";
  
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
  
  const models = await findByIdsRole(
    ids,
    options,
  );
  
  if (models.length !== ids.length) {
    const err_msg = "此 角色 已被删除";
    throw err_msg;
  }
  
  const models2 = ids.map((id) => {
    const model = models.find((item) => item.id === id);
    if (!model) {
      const err_msg = "此 角色 已被删除";
      throw err_msg;
    }
    return model;
  });
  
  return models2;
}

// MARK: existsRole
/** 根据搜索条件判断角色是否存在 */
export async function existsRole(
  search?: Readonly<RoleSearch>,
  options?: {
    is_debug?: boolean;
  },
): Promise<boolean> {
  
  const table = getTableNameRole();
  const method = "existsRole";
  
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
  const model = await findOneRole(search, undefined, options);
  const exist = !!model;
  
  return exist;
}

// MARK: existByIdRole
/** 根据id判断角色是否存在 */
export async function existByIdRole(
  id?: RoleId | null,
  options?: {
    is_debug?: boolean;
  },
) {
  
  const table = getTableNameRole();
  const method = "existByIdRole";
  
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
  const sql = `select 1 e from base_role t where t.id=${ args.push(id) } and t.is_deleted = 0 limit 1`;
  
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

// MARK: validateIsEnabledRole
/** 校验角色是否启用 */
export async function validateIsEnabledRole(
  model: Readonly<RoleModel>,
) {
  if (model.is_enabled == 0) {
    throw "角色 已禁用";
  }
}

// MARK: validateOptionRole
/** 校验角色是否存在 */
export async function validateOptionRole(
  model?: RoleModel,
) {
  if (!model) {
    const err_msg = "角色 不存在";
    error(new Error(err_msg));
    throw err_msg;
  }
  return model;
}

// MARK: validateRole
/** 角色增加和修改时校验输入 */
export async function validateRole(
  input: Readonly<RoleInput>,
  options?: {
    /** create: 校验必填; update: 只校验已传字段 */
    mode?: "create" | "update";
  },
) {
  const mode = options?.mode ?? "update";
  const fieldComments = await getFieldCommentsRole();

  
  if (mode === "create") {
    
    // 名称
    await validators.required(
      input.lbl,
      fieldComments.lbl,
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
    45,
    fieldComments.code,
  );
  
  // 名称
  await validators.chars_max_length(
    input.lbl,
    45,
    fieldComments.lbl,
  );
  
  // 首页
  await validators.chars_max_length(
    input.home_url,
    200,
    fieldComments.home_url,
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

// MARK: findAutoCodeRole
/** 获得 角色 自动编码 */
export async function findAutoCodeRole(
  options?: {
    is_debug?: boolean;
  },
): Promise<{
  code_seq: number;
  code: string;
}>;
export async function findAutoCodeRole(
  num: number,
  options?: {
    is_debug?: boolean;
  },
) : Promise<{
  code_seq: number;
  code: string;
}[]>;
export async function findAutoCodeRole(
  numOrOptions?: number | {
    is_debug?: boolean;
  },
  options?: {
    is_debug?: boolean;
  },
) {
  const legacyMode = typeof numOrOptions !== "number";
  const num = legacyMode ? 1 : numOrOptions;
  options = legacyMode ? numOrOptions : options;
  
  const table = getTableNameRole();
  const method = "findAutoCodeRole";
  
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

  if (num <= 0) {
    return [ ];
  }
  
  const model = await findOneRole(
    undefined,
    [
      {
        prop: "code_seq",
        order: SortOrderEnum.Desc,
      },
    ],
  );
  
  let code_seq = (model?.code_seq || 0) + 1;
  
  const model_deleted = await findOneRole(
    {
      is_deleted: 1,
    },
    [
      {
        prop: "code_seq",
        order: SortOrderEnum.Desc,
      },
    ],
  );
  
  const code_seq_deleted = (model_deleted?.code_seq || 0) + 1;
  if (code_seq_deleted > code_seq) {
    code_seq = code_seq_deleted;
  }

  const code_seq_list = [ ];
  for (let i = 0; i < num; i++) {
    const code_seq_i = code_seq + i;
    const code_i = "JS" + code_seq_i.toString().padStart(3, "0");
    code_seq_list.push({
      code_seq: code_seq_i,
      code: code_i,
    });
  }
  if (legacyMode) {
    return code_seq_list[0];
  }
  return code_seq_list;
}

// MARK: createReturnRole
/** 创建 角色 并返回 */
export async function createReturnRole(
  input: Readonly<RoleInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<RoleModel> {
  
  const table = getTableNameRole();
  const method = "createReturnRole";
  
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
  
  const model = await validateOptionRole(
    await findOneRole(
      {
        id,
      },
      undefined,
      options,
    ),
  );
  
  return model;
}

// MARK: createRole
/** 创建 角色 */
export async function createRole(
  input: Readonly<RoleInput>,
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<RoleId> {
  
  const table = getTableNameRole();
  const method = "createRole";
  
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

// MARK: createsReturnRole
/** 批量创建 角色 并返回 */
export async function createsReturnRole(
  inputs: RoleInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<RoleModel[]> {
  
  const table = getTableNameRole();
  const method = "createsReturnRole";
  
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
  
  const models = await findByIdsRole(ids, options);
  
  return models;
}

// MARK: createsRole
/** 批量创建 角色 */
export async function createsRole(
  inputs: RoleInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<RoleId[]> {
  
  const table = getTableNameRole();
  const method = "createsRole";
  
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
  inputs: RoleInput[],
  options?: {
    is_debug?: boolean;
    uniqueType?: UniqueType;
    hasDataPermit?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<RoleId[]> {
  
  if (inputs.length === 0) {
    return [ ];
  }
  
  // 批量设置自动编码
  const autoCodeNum = inputs.filter((input) => {
    return input.code == null || input.code === "";
  }).length;
  const autoCodes = await findAutoCodeRole(autoCodeNum, options);
  let autoCodeIndex = 0;
  for (const input of inputs) {
    if (input.code != null && input.code !== "") {
      continue;
    }
    const autoCode = autoCodes[autoCodeIndex];
    if (!autoCode) {
      throw new Error("Not enough auto codes");
    }
    autoCodeIndex++;
    const {
      code_seq,
      code,
    } = autoCode;
    input.code_seq = code_seq;
    input.code = code;
  }
  
  const table = getTableNameRole();
  
  const is_silent_mode = get_is_silent_mode(options?.is_silent_mode);
  
  const ids2: RoleId[] = [ ];
  const inputs2: RoleInput[] = [ ];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  const batch_map = new Map<string, RoleId>();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  const pending_updates: [ RoleId, RoleInput ][] = [ ];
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
    
    const new_id = shortUuidV4<RoleId>();
    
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
    
    const unique_keys = getUniqueKeysRole(
      input,
      is_silent_mode,
      batch_auth,
    );
    
    // 同批次去重: 本批次数据尚未入库, 无法通过数据库查询发现批内重复
    let old_id: RoleId | undefined = undefined;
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
        throw new UniqueException("角色 重复");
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
    
    const oldModels = await findByUniqueRole(input, options);
    if (oldModels.length > 0) {
      let id: RoleId | undefined = undefined;
      for (const oldModel of oldModels) {
        id = await checkByUniqueRole(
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
    
    {
      const {
        filterMenuIdsByTenant,
      } = await import("/src/base/tenant/tenant.dao.ts");
      
      input.menu_ids = await filterMenuIdsByTenant(input.menu_ids);
    }
    
    input.id = new_id;
    ids2.push(new_id);
  }
  
  if (inputs2.length === 0) {
    // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
    for (const [ id, input ] of pending_updates) {
      await updateByIdRole(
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
  
  await delCacheRole();
  
  const args = new QueryArgs();
  let sql = "insert into base_role(id,create_time,update_time,tenant_id,create_usr_id,create_usr_id_lbl,update_usr_id,update_usr_id_lbl,code_seq,code,lbl,home_url,is_audit_msg,is_locked,is_enabled,order_by,rem,is_sys)values";
  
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
      if (input.code_seq != null) {
        sql += `,${ args.push(input.code_seq) }`;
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
      if (input.home_url != null) {
        sql += `,${ args.push(input.home_url) }`;
      } else {
        sql += ",default";
      }
      if (input.is_audit_msg != null) {
        sql += `,${ args.push(input.is_audit_msg) }`;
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
    
    // 菜单权限
    await many2manyUpdate(
      input,
      "menu_ids",
      {
        mod: "base",
        table: "role_menu",
        column1: "role_id",
        column2: "menu_id",
      },
    );
    
    // 按钮权限
    await many2manyUpdate(
      input,
      "permit_ids",
      {
        mod: "base",
        table: "role_permit",
        column1: "role_id",
        column2: "permit_id",
      },
    );
    
    // 数据权限
    await many2manyUpdate(
      input,
      "data_permit_ids",
      {
        mod: "base",
        table: "role_data_permit",
        column1: "role_id",
        column2: "data_permit_id",
      },
    );
    
    // 字段权限
    await many2manyUpdate(
      input,
      "field_permit_ids",
      {
        mod: "base",
        table: "role_field_permit",
        column1: "role_id",
        column2: "field_permit_id",
      },
    );
  }
  
  await delCacheRole();
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (const [ id, input ] of pending_updates) {
    await updateByIdRole(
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

// MARK: delCacheRole
/** 删除缓存 */
export async function delCacheRole() {
  await delCacheCtx(`dao.sql.base_role`);
  await delCacheCtx(`dao.sql.base_menu`);
  await delCacheCtx(`dao.sql.base_permit`);
  await delCacheCtx(`dao.sql.base_data_permit`);
  await delCacheCtx(`dao.sql.base_field_permit`);
  await delCacheCtx(`dao.sql.base_menu._getMenus`);
}

// MARK: updateTenantByIdRole
/** 角色 根据 id 修改 租户id */
export async function updateTenantByIdRole(
  id: RoleId,
  tenant_id: TenantId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "updateTenantByIdRole";
  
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
  const sql = `update base_role set tenant_id=${ args.push(tenant_id) } where id=${ args.push(id) }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  await delCacheRole();
  return affectedRows;
}

// MARK: syncUsrLblByUsrIdRole
/** 根据 usr_id 同步创建人/更新人/删除人标签 */
export async function syncUsrLblByUsrIdRole(
  usr_id: UsrId,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "syncUsrLblByUsrIdRole";
  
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
  
  const sql = `update base_role set ${ sqlFields.join(",") } where ${ whereQuerys.join(" or ") }`;
  const res = await execute(sql, args);
  const affectedRows = res.affectedRows;
  
  if (affectedRows > 0) {
    await delCacheRole();
  }
  
  return affectedRows;
}

// MARK: updateByIdRole
/** 根据 id 修改 角色 */
export async function updateByIdRole(
  id: RoleId,
  input: RoleInput,
  options?: {
    is_debug?: boolean;
    uniqueType?: Exclude<UniqueType, UniqueType.Update>;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<RoleId> {
  
  const table = getTableNameRole();
  const method = "updateByIdRole";
  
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
    throw new Error("updateByIdRole: id cannot be empty");
  }
  if (!input) {
    throw new Error("updateByIdRole: input cannot be null");
  }
  
  // 修改租户id
  if (isNotEmpty(input.tenant_id)) {
    await updateTenantByIdRole(id, input.tenant_id, options);
  }
  
  {
    const input2 = {
      ...input,
      id: undefined,
    };
    let models = await findByUniqueRole(input2, options);
    models = models.filter((item) => item.id !== id);
    if (models.length > 0) {
      if (!options || !options.uniqueType || options.uniqueType === UniqueType.Throw) {
        throw "角色 重复";
      } else if (options.uniqueType === UniqueType.Ignore) {
        return id;
      }
    }
  }
  
  const oldModel = await findByIdRole(id, options);
  
  if (!oldModel) {
    return id;
  }
  
  {
    const {
      filterMenuIdsByTenant,
    } = await import("/src/base/tenant/tenant.dao.ts");
    
    input.menu_ids = await filterMenuIdsByTenant(input.menu_ids);
  }
  
  const args = new QueryArgs();
  let sql = `update base_role set `;
  let updateFldNum = 0;
  if (input.code_seq != null) {
    if (input.code_seq != oldModel.code_seq) {
      sql += `code_seq=${ args.push(input.code_seq) },`;
      updateFldNum++;
    }
  }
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
  if (input.home_url != null) {
    if (input.home_url != oldModel.home_url) {
      sql += `home_url=${ args.push(input.home_url) },`;
      updateFldNum++;
    }
  }
  if (input.is_audit_msg != null) {
    if (input.is_audit_msg != oldModel.is_audit_msg) {
      sql += `is_audit_msg=${ args.push(input.is_audit_msg) },`;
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
  
  updateFldNum++;
  
  // 菜单权限
  await many2manyUpdate(
    {
      ...input,
      id: id as unknown as string,
    },
    "menu_ids",
    {
      mod: "base",
      table: "role_menu",
      column1: "role_id",
      column2: "menu_id",
    },
  );
  
  updateFldNum++;
  
  // 按钮权限
  await many2manyUpdate(
    {
      ...input,
      id: id as unknown as string,
    },
    "permit_ids",
    {
      mod: "base",
      table: "role_permit",
      column1: "role_id",
      column2: "permit_id",
    },
  );
  
  updateFldNum++;
  
  // 数据权限
  await many2manyUpdate(
    {
      ...input,
      id: id as unknown as string,
    },
    "data_permit_ids",
    {
      mod: "base",
      table: "role_data_permit",
      column1: "role_id",
      column2: "data_permit_id",
    },
  );
  
  updateFldNum++;
  
  // 字段权限
  await many2manyUpdate(
    {
      ...input,
      id: id as unknown as string,
    },
    "field_permit_ids",
    {
      mod: "base",
      table: "role_field_permit",
      column1: "role_id",
      column2: "field_permit_id",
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
    
    await delCacheRole();
    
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
    await delCacheRole();
  }
  
  if (!is_silent_mode) {
    log(`${ table }.${ method }.old_model: ${ JSON.stringify(oldModel) }`);
  }
  
  return id;
}

// MARK: updateByIdRole
/** 根据 id 更新角色, 并返回更新后的数据 */
export async function updateByIdReturnRole(
  id: RoleId,
  input: RoleInput,
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<RoleModel> {
  
  await updateByIdRole(
    id,
    input,
    options,
  );
  
  const model = await findByIdRole(
    id,
    options,
  );
  
  if (!model) {
    throw new Error(`角色 不存在`);
  }
  
  return model;
}

// MARK: deleteByIdsRole
/** 根据 ids 删除 角色 */
export async function deleteByIdsRole(
  ids: RoleId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
    is_creating?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "deleteByIdsRole";
  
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
  
  await delCacheRole();
  
  const oldModels = await findByIdsOkRole(ids, options);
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
    let sql = `update base_role set is_deleted=1`;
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
      const menu_ids = oldModel.menu_ids;
      if (menu_ids && menu_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_menu set is_deleted=1 where role_id=${ args.push(id) } and menu_id in (${ args.push(menu_ids) }) and is_deleted=0`;
        await execute(sql, args);
      }
    }
    {
      const permit_ids = oldModel.permit_ids;
      if (permit_ids && permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_permit set is_deleted=1 where role_id=${ args.push(id) } and permit_id in (${ args.push(permit_ids) }) and is_deleted=0`;
        await execute(sql, args);
      }
    }
    {
      const data_permit_ids = oldModel.data_permit_ids;
      if (data_permit_ids && data_permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_data_permit set is_deleted=1 where role_id=${ args.push(id) } and data_permit_id in (${ args.push(data_permit_ids) }) and is_deleted=0`;
        await execute(sql, args);
      }
    }
    {
      const field_permit_ids = oldModel.field_permit_ids;
      if (field_permit_ids && field_permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_field_permit set is_deleted=1 where role_id=${ args.push(id) } and field_permit_id in (${ args.push(field_permit_ids) }) and is_deleted=0`;
        await execute(sql, args);
      }
    }
    {
      const args = new QueryArgs();
      const sql = `update base_usr_role set is_deleted=1 where role_id=${ args.push(id) } and is_deleted=0`;
      await execute(
        sql,
        args,
        {
          debug: is_debug_sql,
        },
      );
    }
  }
  
  await delCacheRole();
  
  return affectedRows;
}

// MARK: getIsEnabledByIdRole
/** 根据 id 查找 角色 是否已启用, 不存在则返回 undefined */
export async function getIsEnabledByIdRole(
  id: RoleId,
  options?: {
    is_debug?: boolean;
  },
): Promise<0 | 1 | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const model = await findByIdRole(
    id,
    options,
  );
  const is_enabled = model?.is_enabled as (0 | 1 | undefined);
  
  return is_enabled;
}

// MARK: enableByIdsRole
/** 根据 ids 启用或者禁用 角色 */
export async function enableByIdsRole(
  ids: RoleId[],
  is_enabled: Readonly<0 | 1>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "enableByIdsRole";
  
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
    await delCacheRole();
  }
  
  const args = new QueryArgs();
  const sql = `update base_role set is_enabled=${ args.push(is_enabled) } where id in (${ args.push(ids) })`;
  const result = await execute(sql, args);
  const num = result.affectedRows;
  
  await delCacheRole();
  
  return num;
}

// MARK: getIsLockedByIdRole
/** 根据 id 查找 角色 是否已锁定, 不存在则返回 undefined, 已锁定的不能修改和删除 */
export async function getIsLockedByIdRole(
  id: RoleId,
  options?: {
    is_debug?: boolean;
  },
): Promise<0 | 1 | undefined> {
  
  options = options ?? { };
  options.is_debug = false;
  
  const role_model = await findByIdRole(
    id,
    options,
  );
  const is_locked = role_model?.is_locked as (0 | 1 | undefined);
  
  return is_locked;
}

// MARK: lockByIdsRole
/** 根据 ids 锁定或者解锁 角色 */
export async function lockByIdsRole(
  ids: RoleId[],
  is_locked: Readonly<0 | 1>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "lockByIdsRole";
  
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
  
  await delCacheRole();
  
  const args = new QueryArgs();
  let sql = `update base_role set is_locked=${ args.push(is_locked) } where id in (${ args.push(ids) })`;
  const result = await execute(
    sql,
    args,
    {
      debug: is_debug_sql,
    },
  );
  const num = result.affectedRows;
  
  await delCacheRole();
  
  return num;
}

// MARK: revertByIdsRole
/** 根据 ids 还原 角色 */
export async function revertByIdsRole(
  ids: RoleId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "revertByIdsRole";
  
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
  
  await delCacheRole();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    let old_model = await findOneRole(
      {
        id,
        is_deleted: 1,
      },
      undefined,
      options,
    );
    if (!old_model) {
      old_model = await findByIdRole(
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
      } as RoleInput;
      const models = await findByUniqueRole(input, options);
      for (const model of models) {
        if (model.id === id) {
          continue;
        }
        throw "角色 重复";
      }
    }
    const args = new QueryArgs();
    const sql = `update base_role set is_deleted=0 where id=${ args.push(id) } limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
    {
      const menu_ids = old_model.menu_ids;
      if (menu_ids && menu_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_menu set is_deleted=0 where role_id=${ args.push(id) } and menu_id in (${ args.push(menu_ids) }) and is_deleted=1`;
        await execute(sql, args);
      }
    }
    {
      const permit_ids = old_model.permit_ids;
      if (permit_ids && permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_permit set is_deleted=0 where role_id=${ args.push(id) } and permit_id in (${ args.push(permit_ids) }) and is_deleted=1`;
        await execute(sql, args);
      }
    }
    {
      const data_permit_ids = old_model.data_permit_ids;
      if (data_permit_ids && data_permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_data_permit set is_deleted=0 where role_id=${ args.push(id) } and data_permit_id in (${ args.push(data_permit_ids) }) and is_deleted=1`;
        await execute(sql, args);
      }
    }
    {
      const field_permit_ids = old_model.field_permit_ids;
      if (field_permit_ids && field_permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `update base_role_field_permit set is_deleted=0 where role_id=${ args.push(id) } and field_permit_id in (${ args.push(field_permit_ids) }) and is_deleted=1`;
        await execute(sql, args);
      }
    }
  }
  
  await delCacheRole();
  
  return num;
}

// MARK: forceDeleteByIdsRole
/** 根据 ids 彻底删除 角色 */
export async function forceDeleteByIdsRole(
  ids: RoleId[],
  options?: {
    is_debug?: boolean;
    is_silent_mode?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "forceDeleteByIdsRole";
  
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
  
  await delCacheRole();
  
  let num = 0;
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    const oldModel = await findOneRole(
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
    const sql = `delete from base_role where id=${ args.push(id) } and is_deleted = 1 limit 1`;
    const result = await execute(sql, args);
    num += result.affectedRows;
    if (oldModel) {
      const menu_ids = oldModel.menu_ids;
      if (menu_ids && menu_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `delete from base_role_menu where role_id=${ args.push(id) } and menu_id in (${ args.push(menu_ids) })`;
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
      const permit_ids = oldModel.permit_ids;
      if (permit_ids && permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `delete from base_role_permit where role_id=${ args.push(id) } and permit_id in (${ args.push(permit_ids) })`;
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
      const data_permit_ids = oldModel.data_permit_ids;
      if (data_permit_ids && data_permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `delete from base_role_data_permit where role_id=${ args.push(id) } and data_permit_id in (${ args.push(data_permit_ids) })`;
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
      const field_permit_ids = oldModel.field_permit_ids;
      if (field_permit_ids && field_permit_ids.length > 0) {
        const args = new QueryArgs();
        const sql = `delete from base_role_field_permit where role_id=${ args.push(id) } and field_permit_id in (${ args.push(field_permit_ids) })`;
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
      const sql = `delete from base_usr_role where role_id=${ args.push(id) }`;
      await execute(
        sql,
        args,
        {
          debug: is_debug_sql,
        },
      );
    }
  }
  
  await delCacheRole();
  
  return num;
}

// MARK: findLastOrderByRole
/** 查找 角色 order_by 字段的最大值 */
export async function findLastOrderByRole(
  search?: Readonly<RoleSearch>,
  options?: {
    is_debug?: boolean;
  },
): Promise<number> {
  
  const table = getTableNameRole();
  const method = "findLastOrderByRole";
  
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
  
  let sql = `select t.order_by from base_role t`;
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
