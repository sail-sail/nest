import {
  getAuthModel,
} from "/lib/auth/auth.dao.ts";

import {
  get_is_debug,
  log,
  query,
  QueryArgs,
} from "/lib/context.ts";

import {
  FIND_ALL_IDS_LIMIT,
} from "/lib/util/dao_util.ts";

import {
  getTableNameRole,
} from "/gen/base/role/role.model.ts";

import {
  findByIdUsr,
} from "/gen/base/usr/usr.dao.ts";

// 角色
import {
  findByIdsRole,
} from "/gen/base/role/role.dao.ts";

/**
 * 获取当前用户拥有的角色列表
 * 未登录用户返回角色空数组
 */
export async function getAuthRoleModels(): Promise<RoleModel[]> {
  const auth_model = await getAuthModel(false);
  if (!auth_model) {
    return [ ];
  }
  const usr_model = await findByIdUsr(
    auth_model.id,
    {
      is_debug: false,
    },
  );
  if (!usr_model || !usr_model.is_enabled) {
    return [ ];
  }
  const role_ids = usr_model.role_ids || [ ];
  const role_models = await findByIdsRole(
    role_ids,
    {
      is_debug: false,
    },
  );
  return role_models;
}


/**
 * 获取当前用户拥有的角色id列表
 */
export async function getAuthRoleIds() {
  const auth_model = await getAuthModel(false);
  if (!auth_model) {
    return [ ];
  }
  const usr_model = await findByIdUsr(
    auth_model.id,
    {
      is_debug: false,
    },
  );
  if (!usr_model || !usr_model.is_enabled) {
    return [ ];
  }
  const role_ids = usr_model.role_ids || [ ];
  return role_ids;
}

/**
 * 根据 ids 查找角色编码
 * 只查 code 字段, 不 join 菜单/按钮/数据/字段权限
 * findByIdsRole 会走 findAllRole 的聚合 SQL, 多张一对多表 join 后按角色 group by 会放大成笛卡尔积, 登录等只需要编码的场景应改用本函数
 */
export async function findCodesByIdsRole(
  ids: RoleId[],
  options?: {
    is_debug?: boolean;
  },
): Promise<string[]> {
  if (!ids || ids.length === 0) {
    return [ ];
  }
  if (ids.length > FIND_ALL_IDS_LIMIT) {
    throw new Error("ids.length > FIND_ALL_IDS_LIMIT");
  }

  const table = getTableNameRole();
  const method = "findCodesByIdsRole";
  const is_debug = get_is_debug(options?.is_debug);
  if (is_debug !== false) {
    log(`${ table }.${ method }: ids:${ ids }`);
    options = options ?? { };
    options.is_debug = false;
  }

  const args = new QueryArgs();
  const is_deleted = args.push(0);
  const placeholders = ids.map((id) => args.push(id)).join(",");
  const sql = `select t.id,t.code from ${ table } t where t.is_deleted=${ is_deleted } and t.id in(${ placeholders })`;
  const models = await query<{ id: RoleId, code: string }>(sql, args);
  const codeMap = new Map(models.map((item) => [item.id, item.code]));
  return ids
    .map((id) => codeMap.get(id))
    .filter((code): code is string => code != null);
}

/**
 * 获取用户拥有的角色id列表
 * @param {UsrId} usr_id
 */
export async function getRoleIds(
  usr_id?: UsrId,
) {
  const usr_model = usr_id ? await findByIdUsr(
    usr_id,
    {
      is_debug: false,
    },
  ) : undefined;
  if (!usr_model || !usr_model.is_enabled) {
    return [ ];
  }
  const role_ids = usr_model.role_ids || [ ];
  return role_ids;
}
