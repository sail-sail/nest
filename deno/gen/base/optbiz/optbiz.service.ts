import {
  UniqueType,
} from "/gen/types.ts";

import type {
  PageInput,
  SortInput,
} from "/gen/types.ts";

import * as optbizDao from "./optbiz.dao.ts";

async function setSearchQuery(
  _search: OptbizSearch,
) {
  
}

/**
 * 根据条件查找业务选项总数
 */
export async function findCountOptbiz(
  search?: OptbizSearch,
): Promise<number> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const optbiz_num = await optbizDao.findCountOptbiz(search);
  
  return optbiz_num;
}

/**
 * 根据搜索条件和分页查找业务选项列表
 */
export async function findAllOptbiz(
  search?: OptbizSearch,
  page?: PageInput,
  sort?: SortInput[],
): Promise<OptbizModel[]> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const optbiz_models = await optbizDao.findAllOptbiz(search, page, sort);
  
  return optbiz_models;
}

/**
 * 根据 lbl 翻译业务字典, 外键关联 id, 日期
 */
export async function setIdByLblOptbiz(
  input: OptbizInput,
): Promise<void> {
  await optbizDao.setIdByLblOptbiz(input);
}

/**
 * 根据条件查找第一个业务选项
 */
export async function findOneOptbiz(
  search?: OptbizSearch,
  sort?: SortInput[],
): Promise<OptbizModel | undefined> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const optbiz_model = await optbizDao.findOneOptbiz(search, sort);
  
  return optbiz_model;
}

/**
 * 根据条件查找第一个业务选项, 如果不存在则抛错
 */
export async function findOneOkOptbiz(
  search?: OptbizSearch,
  sort?: SortInput[],
): Promise<OptbizModel> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const optbiz_model = await optbizDao.findOneOkOptbiz(search, sort);
  
  return optbiz_model;
}

/**
 * 根据 id 查找业务选项
 */
export async function findByIdOptbiz(
  optbiz_id: OptbizId,
): Promise<OptbizModel | undefined> {
  
  const optbiz_model = await optbizDao.findByIdOptbiz(optbiz_id);
  
  return optbiz_model;
}

/**
 * 根据 id 查找业务选项, 如果不存在则抛错
 */
export async function findByIdOkOptbiz(
  optbiz_id: OptbizId,
): Promise<OptbizModel> {
  
  const optbiz_model = await optbizDao.findByIdOkOptbiz(optbiz_id);
  
  return optbiz_model;
}

/**
 * 根据 ids 查找业务选项
 */
export async function findByIdsOptbiz(
  optbiz_ids: OptbizId[],
): Promise<OptbizModel[]> {
  
  const optbiz_models = await optbizDao.findByIdsOptbiz(optbiz_ids);
  
  return optbiz_models;
}

/**
 * 根据 ids 查找业务选项, 出现查询不到的 id 则报错
 */
export async function findByIdsOkOptbiz(
  optbiz_ids: OptbizId[],
): Promise<OptbizModel[]> {
  
  const optbiz_models = await optbizDao.findByIdsOkOptbiz(optbiz_ids);
  
  return optbiz_models;
}

/**
 * 根据搜索条件查找业务选项是否存在
 */
export async function existsOptbiz(
  search?: OptbizSearch,
): Promise<boolean> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const optbiz_exist = await optbizDao.existsOptbiz(search);
  
  return optbiz_exist;
}

/**
 * 根据 id 查找业务选项是否存在
 */
export async function existByIdOptbiz(
  optbiz_id?: OptbizId | null,
): Promise<boolean> {
  
  const optbiz_exist = await optbizDao.existByIdOptbiz(optbiz_id);
  
  return optbiz_exist;
}

/**
 * 增加和修改时校验业务选项
 */
export async function validateOptbiz(
  input: OptbizInput,
  options?: {
    /** create: 校验必填; update: 只校验已传字段 */
    mode?: "create" | "update";
  },
): Promise<void> {
  await optbizDao.validateOptbiz(input, options);
}

/**
 * 批量创建业务选项
 */
export async function createsOptbiz(
  inputs: OptbizInput[],
  options?: {
    uniqueType?: UniqueType;
  },
): Promise<OptbizId[]> {
  
  // uniqueType=update 时, 唯一键命中已有记录走的是修改, 未传入的字段表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  const validate_mode = options?.uniqueType === UniqueType.Update ? "update" : "create";
  for (const input of inputs) {
    await validateOptbiz(input, { mode: validate_mode });
  }
  const optbiz_ids = await optbizDao.createsOptbiz(inputs, options);
  
  return optbiz_ids;
}

/**
 * 根据 id 获取业务选项版本号
 */
export async function getVersionByIdOptbiz(id: OptbizId) {
  const version = await optbizDao.getVersionByIdOptbiz(id);
  return version;
}

/**
 * 根据 id 修改业务选项
 */
export async function updateByIdOptbiz(
  optbiz_id: OptbizId,
  input: OptbizInput,
): Promise<OptbizId> {
  
  await validateOptbiz(input, { mode: "update" });
  
  const old_model = await optbizDao.findByIdOkOptbiz(optbiz_id);
  
  const is_locked = await optbizDao.getIsLockedByIdOptbiz(optbiz_id);
  if (is_locked) {
    throw "不能修改已经锁定的 业务选项";
  }
  
  optbiz_id = await optbizDao.updateByIdOptbiz(optbiz_id, input);
  
  return optbiz_id;
}

/** 校验业务选项是否存在 */
export async function validateOptionOptbiz(
  model0?: OptbizModel,
): Promise<OptbizModel> {
  const optbiz_model = await optbizDao.validateOptionOptbiz(model0);
  return optbiz_model;
}

/**
 * 根据 ids 删除业务选项
 */
export async function deleteByIdsOptbiz(
  optbiz_ids: OptbizId[],
): Promise<number> {
  
  const old_models = await optbizDao.findByIdsOptbiz(optbiz_ids);
  
  for (const old_model of old_models) {
    if (old_model.is_locked === 1) {
      throw "不能删除已经锁定的 业务选项";
    }
  }
  
  const optbiz_num = await optbizDao.deleteByIdsOptbiz(optbiz_ids);
  return optbiz_num;
}

/**
 * 根据 ids 启用或者禁用业务选项
 */
export async function enableByIdsOptbiz(
  ids: OptbizId[],
  is_enabled: 0 | 1,
): Promise<number> {
  const optbiz_num = await optbizDao.enableByIdsOptbiz(ids, is_enabled);
  return optbiz_num;
}

/**
 * 根据 ids 锁定或者解锁业务选项
 */
export async function lockByIdsOptbiz(
  optbiz_ids: OptbizId[],
  is_locked: 0 | 1,
): Promise<number> {
  const optbiz_num = await optbizDao.lockByIdsOptbiz(optbiz_ids, is_locked);
  return optbiz_num;
}

/**
 * 根据 ids 还原业务选项
 */
export async function revertByIdsOptbiz(
  optbiz_ids: OptbizId[],
): Promise<number> {
  
  const optbiz_num = await optbizDao.revertByIdsOptbiz(optbiz_ids);
  
  return optbiz_num;
}

/**
 * 根据 ids 彻底删除业务选项
 */
export async function forceDeleteByIdsOptbiz(
  optbiz_ids: OptbizId[],
): Promise<number> {
  
  const optbiz_num = await optbizDao.forceDeleteByIdsOptbiz(optbiz_ids);
  
  return optbiz_num;
}

/**
 * 获取业务选项字段注释
 */
export async function getFieldCommentsOptbiz(): Promise<OptbizFieldComment> {
  const optbiz_fields = await optbizDao.getFieldCommentsOptbiz();
  return optbiz_fields;
}

/**
 * 查找 业务选项 order_by 字段的最大值
 */
export async function findLastOrderByOptbiz(
  search?: OptbizSearch,
): Promise<number> {
  
  const order_by = await optbizDao.findLastOrderByOptbiz(search);
  
  return order_by;
}
