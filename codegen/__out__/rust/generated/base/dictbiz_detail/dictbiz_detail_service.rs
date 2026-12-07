
#![allow(clippy::clone_on_copy)]
#![allow(clippy::redundant_clone)]

#[allow(unused_imports)]
use std::collections::HashMap;
#[allow(unused_imports)]
use color_eyre::eyre::{Result, eyre};

#[allow(unused_imports)]
use crate::common::context::{
  Options,
  get_auth_id_ok,
  get_auth_org_id,
};

use crate::common::gql::model::{PageInput, SortInput, UniqueType};

use crate::base::tenant::tenant_model::TenantId;

use super::dictbiz_detail_model::*;
use super::dictbiz_detail_dao;
use crate::common::validators::ValidateMode;

#[allow(unused_variables)]
async fn set_search_query(
  search: &mut DictbizDetailSearch,
  options: Option<Options>,
) -> Result<()> {
  
  Ok(())
}

/// 根据搜索条件和分页查找业务字典明细列表
pub async fn find_all_dictbiz_detail(
  search: Option<DictbizDetailSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<DictbizDetailModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let dictbiz_detail_models = dictbiz_detail_dao::find_all_dictbiz_detail(
    Some(search),
    page,
    sort,
    options,
  ).await?;
  
  Ok(dictbiz_detail_models)
}

/// 根据条件查找业务字典明细总数
pub async fn find_count_dictbiz_detail(
  search: Option<DictbizDetailSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let dictbiz_detail_num = dictbiz_detail_dao::find_count_dictbiz_detail(
    Some(search),
    options,
  ).await?;
  
  Ok(dictbiz_detail_num)
}

/// 根据条件查找第一个业务字典明细
pub async fn find_one_dictbiz_detail(
  search: Option<DictbizDetailSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<DictbizDetailModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let dictbiz_detail_model = dictbiz_detail_dao::find_one_dictbiz_detail(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(dictbiz_detail_model)
}

/// 根据条件查找第一个业务字典明细, 如果不存在则抛错
pub async fn find_one_ok_dictbiz_detail(
  search: Option<DictbizDetailSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<DictbizDetailModel> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let dictbiz_detail_model = dictbiz_detail_dao::find_one_ok_dictbiz_detail(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(dictbiz_detail_model)
}

/// 根据 id 查找业务字典明细
pub async fn find_by_id_dictbiz_detail(
  dictbiz_detail_id: DictbizDetailId,
  options: Option<Options>,
) -> Result<Option<DictbizDetailModel>> {
  
  let dictbiz_detail_model = dictbiz_detail_dao::find_by_id_dictbiz_detail(
    dictbiz_detail_id,
    options,
  ).await?;
  
  Ok(dictbiz_detail_model)
}

/// 根据 id 查找业务字典明细, 如果不存在则抛错
pub async fn find_by_id_ok_dictbiz_detail(
  dictbiz_detail_id: DictbizDetailId,
  options: Option<Options>,
) -> Result<DictbizDetailModel> {
  
  let dictbiz_detail_model = dictbiz_detail_dao::find_by_id_ok_dictbiz_detail(
    dictbiz_detail_id,
    options,
  ).await?;
  
  Ok(dictbiz_detail_model)
}

/// 根据 ids 查找业务字典明细
pub async fn find_by_ids_dictbiz_detail(
  dictbiz_detail_ids: Vec<DictbizDetailId>,
  options: Option<Options>,
) -> Result<Vec<DictbizDetailModel>> {
  
  let dictbiz_detail_models = dictbiz_detail_dao::find_by_ids_dictbiz_detail(
    dictbiz_detail_ids,
    options,
  ).await?;
  
  Ok(dictbiz_detail_models)
}

/// 根据搜索条件判断业务字典明细是否存在
pub async fn exists_dictbiz_detail(
  search: Option<DictbizDetailSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let exists_res = dictbiz_detail_dao::exists_dictbiz_detail(
    Some(search),
    options,
  ).await?;
  
  Ok(exists_res)
}

/// 根据 ids 查找业务字典明细, 出现查询不到的 id 则报错
pub async fn find_by_ids_ok_dictbiz_detail(
  dictbiz_detail_ids: Vec<DictbizDetailId>,
  options: Option<Options>,
) -> Result<Vec<DictbizDetailModel>> {
  
  let dictbiz_detail_models = dictbiz_detail_dao::find_by_ids_ok_dictbiz_detail(
    dictbiz_detail_ids,
    options,
  ).await?;
  
  Ok(dictbiz_detail_models)
}

/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(dead_code)]
pub async fn set_id_by_lbl_dictbiz_detail(
  dictbiz_detail_input: DictbizDetailInput,
) -> Result<DictbizDetailInput> {
  
  let dictbiz_detail_input = dictbiz_detail_dao::set_id_by_lbl_dictbiz_detail(
    dictbiz_detail_input,
  ).await?;
  
  Ok(dictbiz_detail_input)
}

/// 创建业务字典明细
#[allow(dead_code)]
pub async fn creates_dictbiz_detail(
  dictbiz_detail_inputs: Vec<DictbizDetailInput>,
  options: Option<Options>,
) -> Result<Vec<DictbizDetailId>> {
  
  // unique_type=update 时, 唯一键命中已有记录走的是修改, 未传入的字段(None)表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  let validate_mode = match Options::from(options).get_unique_type() {
    Some(UniqueType::Update) => ValidateMode::Update,
    _ => ValidateMode::Create,
  };
  
  for dictbiz_detail_input in dictbiz_detail_inputs.iter() {
    dictbiz_detail_dao::validate_dictbiz_detail(
      dictbiz_detail_input,
      validate_mode,
    )?;
  }
  
  let dictbiz_detail_ids = dictbiz_detail_dao::creates_dictbiz_detail(
    dictbiz_detail_inputs,
    options,
  ).await?;
  
  Ok(dictbiz_detail_ids)
}

/// 业务字典明细根据 dictbiz_detail_id 修改租户id
#[allow(dead_code)]
pub async fn update_tenant_by_id_dictbiz_detail(
  dictbiz_detail_id: DictbizDetailId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = dictbiz_detail_dao::update_tenant_by_id_dictbiz_detail(
    dictbiz_detail_id,
    tenant_id,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 dictbiz_detail_id 修改业务字典明细
#[allow(dead_code, unused_mut)]
pub async fn update_by_id_dictbiz_detail(
  dictbiz_detail_id: DictbizDetailId,
  mut dictbiz_detail_input: DictbizDetailInput,
  options: Option<Options>,
) -> Result<DictbizDetailId> {
  
  dictbiz_detail_dao::validate_dictbiz_detail(
    &dictbiz_detail_input,
    ValidateMode::Update,
  )?;
  
  let dictbiz_detail_id = dictbiz_detail_dao::update_by_id_dictbiz_detail(
    dictbiz_detail_id,
    dictbiz_detail_input,
    options,
  ).await?;
  
  Ok(dictbiz_detail_id)
}

/// 校验业务字典明细是否存在
#[allow(dead_code)]
pub async fn validate_option_dictbiz_detail(
  dictbiz_detail_model: Option<DictbizDetailModel>,
) -> Result<DictbizDetailModel> {
  
  let dictbiz_detail_model = dictbiz_detail_dao::validate_option_dictbiz_detail(dictbiz_detail_model).await?;
  
  Ok(dictbiz_detail_model)
}

/// 根据 dictbiz_detail_ids 删除业务字典明细
#[allow(dead_code)]
pub async fn delete_by_ids_dictbiz_detail(
  dictbiz_detail_ids: Vec<DictbizDetailId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = dictbiz_detail_dao::delete_by_ids_dictbiz_detail(
    dictbiz_detail_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 dictbiz_detail_id 查找业务字典明细是否已启用
/// 记录不存在则返回 false
#[allow(dead_code)]
pub async fn get_is_enabled_by_id_dictbiz_detail(
  dictbiz_detail_id: DictbizDetailId,
  options: Option<Options>,
) -> Result<bool> {
  
  let is_enabled = dictbiz_detail_dao::get_is_enabled_by_id_dictbiz_detail(
    dictbiz_detail_id,
    options,
  ).await?;
  
  Ok(is_enabled)
}

/// 根据 dictbiz_detail_ids 启用或者禁用业务字典明细
#[allow(dead_code)]
pub async fn enable_by_ids_dictbiz_detail(
  dictbiz_detail_ids: Vec<DictbizDetailId>,
  is_enabled: u8,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = dictbiz_detail_dao::enable_by_ids_dictbiz_detail(
    dictbiz_detail_ids,
    is_enabled,
    options,
  ).await?;
  
  Ok(num)
}

/// 获取业务字典明细字段注释
pub async fn get_field_comments_dictbiz_detail(
  options: Option<Options>,
) -> Result<DictbizDetailFieldComment> {
  
  let comments = dictbiz_detail_dao::get_field_comments_dictbiz_detail(
    options,
  )?;
  
  Ok(comments)
}

/// 根据 dictbiz_detail_ids 还原业务字典明细
#[allow(dead_code)]
pub async fn revert_by_ids_dictbiz_detail(
  dictbiz_detail_ids: Vec<DictbizDetailId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = dictbiz_detail_dao::revert_by_ids_dictbiz_detail(
    dictbiz_detail_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 dictbiz_detail_ids 彻底删除业务字典明细
#[allow(dead_code)]
pub async fn force_delete_by_ids_dictbiz_detail(
  dictbiz_detail_ids: Vec<DictbizDetailId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = dictbiz_detail_dao::force_delete_by_ids_dictbiz_detail(
    dictbiz_detail_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 查找 业务字典明细 order_by 字段的最大值
pub async fn find_last_order_by_dictbiz_detail(
  search: Option<DictbizDetailSearch>,
  options: Option<Options>,
) -> Result<u32> {
  
  let order_by = dictbiz_detail_dao::find_last_order_by_dictbiz_detail(
    search,
    options,
  ).await?;
  
  Ok(order_by)
}
