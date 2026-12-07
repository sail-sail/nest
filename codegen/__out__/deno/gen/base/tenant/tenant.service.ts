import {
  UniqueType,
} from "/gen/types.ts";

import type {
  PageInput,
  SortInput,
} from "/gen/types.ts";

import * as tenantDao from "./tenant.dao.ts";

async function setSearchQuery(
  _search: TenantSearch,
) {
  
}

/**
 * 根据条件查找租户总数
 */
export async function findCountTenant(
  search?: TenantSearch,
): Promise<number> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const tenant_num = await tenantDao.findCountTenant(search);
  
  return tenant_num;
}

/**
 * 根据搜索条件和分页查找租户列表
 */
export async function findAllTenant(
  search?: TenantSearch,
  page?: PageInput,
  sort?: SortInput[],
): Promise<TenantModel[]> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const tenant_models = await tenantDao.findAllTenant(search, page, sort);
  
  return tenant_models;
}

/**
 * 根据 lbl 翻译业务字典, 外键关联 id, 日期
 */
export async function setIdByLblTenant(
  input: TenantInput,
): Promise<void> {
  await tenantDao.setIdByLblTenant(input);
}

/**
 * 根据条件查找第一个租户
 */
export async function findOneTenant(
  search?: TenantSearch,
  sort?: SortInput[],
): Promise<TenantModel | undefined> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const tenant_model = await tenantDao.findOneTenant(search, sort);
  
  return tenant_model;
}

/**
 * 根据条件查找第一个租户, 如果不存在则抛错
 */
export async function findOneOkTenant(
  search?: TenantSearch,
  sort?: SortInput[],
): Promise<TenantModel> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const tenant_model = await tenantDao.findOneOkTenant(search, sort);
  
  return tenant_model;
}

/**
 * 根据 id 查找租户
 */
export async function findByIdTenant(
  tenant_id: TenantId,
): Promise<TenantModel | undefined> {
  
  const tenant_model = await tenantDao.findByIdTenant(tenant_id);
  
  return tenant_model;
}

/**
 * 根据 id 查找租户, 如果不存在则抛错
 */
export async function findByIdOkTenant(
  tenant_id: TenantId,
): Promise<TenantModel> {
  
  const tenant_model = await tenantDao.findByIdOkTenant(tenant_id);
  
  return tenant_model;
}

/**
 * 根据 ids 查找租户
 */
export async function findByIdsTenant(
  tenant_ids: TenantId[],
): Promise<TenantModel[]> {
  
  const tenant_models = await tenantDao.findByIdsTenant(tenant_ids);
  
  return tenant_models;
}

/**
 * 根据 ids 查找租户, 出现查询不到的 id 则报错
 */
export async function findByIdsOkTenant(
  tenant_ids: TenantId[],
): Promise<TenantModel[]> {
  
  const tenant_models = await tenantDao.findByIdsOkTenant(tenant_ids);
  
  return tenant_models;
}

/**
 * 根据搜索条件查找租户是否存在
 */
export async function existsTenant(
  search?: TenantSearch,
): Promise<boolean> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const tenant_exist = await tenantDao.existsTenant(search);
  
  return tenant_exist;
}

/**
 * 根据 id 查找租户是否存在
 */
export async function existByIdTenant(
  tenant_id?: TenantId | null,
): Promise<boolean> {
  
  const tenant_exist = await tenantDao.existByIdTenant(tenant_id);
  
  return tenant_exist;
}

/**
 * 增加和修改时校验租户
 */
export async function validateTenant(
  input: TenantInput,
  options?: {
    /** create: 校验必填; update: 只校验已传字段 */
    mode?: "create" | "update";
  },
): Promise<void> {
  await tenantDao.validateTenant(input, options);
}

/**
 * 批量创建租户
 */
export async function createsTenant(
  inputs: TenantInput[],
  options?: {
    uniqueType?: UniqueType;
  },
): Promise<TenantId[]> {
  
  // uniqueType=update 时, 唯一键命中已有记录走的是修改, 未传入的字段表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  const validate_mode = options?.uniqueType === UniqueType.Update ? "update" : "create";
  for (const input of inputs) {
    await validateTenant(input, { mode: validate_mode });
  }
  const tenant_ids = await tenantDao.createsTenant(inputs, options);
  
  return tenant_ids;
}

/**
 * 根据 id 修改租户
 */
export async function updateByIdTenant(
  tenant_id: TenantId,
  input: TenantInput,
): Promise<TenantId> {
  
  await validateTenant(input, { mode: "update" });
  
  const is_locked = await tenantDao.getIsLockedByIdTenant(tenant_id);
  if (is_locked) {
    throw "不能修改已经锁定的 租户";
  }
  
  tenant_id = await tenantDao.updateByIdTenant(tenant_id, input);
  
  return tenant_id;
}

/** 校验租户是否存在 */
export async function validateOptionTenant(
  model0?: TenantModel,
): Promise<TenantModel> {
  const tenant_model = await tenantDao.validateOptionTenant(model0);
  return tenant_model;
}

/**
 * 根据 ids 删除租户
 */
export async function deleteByIdsTenant(
  tenant_ids: TenantId[],
): Promise<number> {
  
  const old_models = await tenantDao.findByIdsTenant(tenant_ids);
  
  for (const old_model of old_models) {
    if (old_model.is_locked === 1) {
      throw "不能删除已经锁定的 租户";
    }
  }
  
  const tenant_num = await tenantDao.deleteByIdsTenant(tenant_ids);
  return tenant_num;
}

/**
 * 根据 ids 启用或者禁用租户
 */
export async function enableByIdsTenant(
  ids: TenantId[],
  is_enabled: 0 | 1,
): Promise<number> {
  const tenant_num = await tenantDao.enableByIdsTenant(ids, is_enabled);
  return tenant_num;
}

/**
 * 根据 ids 锁定或者解锁租户
 */
export async function lockByIdsTenant(
  tenant_ids: TenantId[],
  is_locked: 0 | 1,
): Promise<number> {
  const tenant_num = await tenantDao.lockByIdsTenant(tenant_ids, is_locked);
  return tenant_num;
}

/**
 * 根据 ids 还原租户
 */
export async function revertByIdsTenant(
  tenant_ids: TenantId[],
): Promise<number> {
  
  const tenant_num = await tenantDao.revertByIdsTenant(tenant_ids);
  
  return tenant_num;
}

/**
 * 根据 ids 彻底删除租户
 */
export async function forceDeleteByIdsTenant(
  tenant_ids: TenantId[],
): Promise<number> {
  
  const tenant_num = await tenantDao.forceDeleteByIdsTenant(tenant_ids);
  
  return tenant_num;
}

/**
 * 获取租户字段注释
 */
export async function getFieldCommentsTenant(): Promise<TenantFieldComment> {
  const tenant_fields = await tenantDao.getFieldCommentsTenant();
  return tenant_fields;
}

/**
 * 查找 租户 order_by 字段的最大值
 */
export async function findLastOrderByTenant(
  search?: TenantSearch,
): Promise<number> {
  
  const order_by = await tenantDao.findLastOrderByTenant(search);
  
  return order_by;
}
