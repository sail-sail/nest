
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

use super::permit_model::*;
use super::permit_dao;
use crate::common::validators::ValidateMode;

#[allow(unused_variables)]
async fn set_search_query(
  search: &mut PermitSearch,
  options: Option<Options>,
) -> Result<()> {
  
  Ok(())
}

/// 根据搜索条件和分页查找按钮权限列表
pub async fn find_all_permit(
  search: Option<PermitSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let permit_models = permit_dao::find_all_permit(
    Some(search),
    page,
    sort,
    options,
  ).await?;
  
  Ok(permit_models)
}

/// 根据条件查找按钮权限总数
pub async fn find_count_permit(
  search: Option<PermitSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let permit_num = permit_dao::find_count_permit(
    Some(search),
    options,
  ).await?;
  
  Ok(permit_num)
}

/// 根据条件查找第一个按钮权限
pub async fn find_one_permit(
  search: Option<PermitSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<PermitModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let permit_model = permit_dao::find_one_permit(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(permit_model)
}

/// 根据条件查找第一个按钮权限, 如果不存在则抛错
pub async fn find_one_ok_permit(
  search: Option<PermitSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<PermitModel> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let permit_model = permit_dao::find_one_ok_permit(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(permit_model)
}

/// 根据 id 查找按钮权限
pub async fn find_by_id_permit(
  permit_id: PermitId,
  options: Option<Options>,
) -> Result<Option<PermitModel>> {
  
  let permit_model = permit_dao::find_by_id_permit(
    permit_id,
    options,
  ).await?;
  
  Ok(permit_model)
}

/// 根据 id 查找按钮权限, 如果不存在则抛错
pub async fn find_by_id_ok_permit(
  permit_id: PermitId,
  options: Option<Options>,
) -> Result<PermitModel> {
  
  let permit_model = permit_dao::find_by_id_ok_permit(
    permit_id,
    options,
  ).await?;
  
  Ok(permit_model)
}

/// 根据 ids 查找按钮权限
pub async fn find_by_ids_permit(
  permit_ids: Vec<PermitId>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let permit_models = permit_dao::find_by_ids_permit(
    permit_ids,
    options,
  ).await?;
  
  Ok(permit_models)
}

/// 根据搜索条件判断按钮权限是否存在
pub async fn exists_permit(
  search: Option<PermitSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let exists_res = permit_dao::exists_permit(
    Some(search),
    options,
  ).await?;
  
  Ok(exists_res)
}

/// 根据 ids 查找按钮权限, 出现查询不到的 id 则报错
pub async fn find_by_ids_ok_permit(
  permit_ids: Vec<PermitId>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let permit_models = permit_dao::find_by_ids_ok_permit(
    permit_ids,
    options,
  ).await?;
  
  Ok(permit_models)
}

/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(dead_code)]
pub async fn set_id_by_lbl_permit(
  permit_input: PermitInput,
) -> Result<PermitInput> {
  
  let permit_input = permit_dao::set_id_by_lbl_permit(
    permit_input,
  ).await?;
  
  Ok(permit_input)
}

/// 创建按钮权限
#[allow(dead_code)]
pub async fn creates_permit(
  permit_inputs: Vec<PermitInput>,
  options: Option<Options>,
) -> Result<Vec<PermitId>> {
  
  // unique_type=update 时, 唯一键命中已有记录走的是修改, 未传入的字段(None)表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  let validate_mode = match Options::from(options).get_unique_type() {
    Some(UniqueType::Update) => ValidateMode::Update,
    _ => ValidateMode::Create,
  };
  
  for permit_input in permit_inputs.iter() {
    permit_dao::validate_permit(
      permit_input,
      validate_mode,
    )?;
  }
  
  let permit_ids = permit_dao::creates_permit(
    permit_inputs,
    options,
  ).await?;
  
  Ok(permit_ids)
}

/// 根据 permit_id 修改按钮权限
#[allow(dead_code, unused_mut)]
pub async fn update_by_id_permit(
  permit_id: PermitId,
  mut permit_input: PermitInput,
  options: Option<Options>,
) -> Result<PermitId> {
  
  permit_dao::validate_permit(
    &permit_input,
    ValidateMode::Update,
  )?;
  
  let permit_id = permit_dao::update_by_id_permit(
    permit_id,
    permit_input,
    options,
  ).await?;
  
  Ok(permit_id)
}

/// 校验按钮权限是否存在
#[allow(dead_code)]
pub async fn validate_option_permit(
  permit_model: Option<PermitModel>,
) -> Result<PermitModel> {
  
  let permit_model = permit_dao::validate_option_permit(permit_model).await?;
  
  Ok(permit_model)
}

/// 根据 permit_ids 删除按钮权限
#[allow(dead_code)]
pub async fn delete_by_ids_permit(
  permit_ids: Vec<PermitId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = permit_dao::delete_by_ids_permit(
    permit_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 获取按钮权限字段注释
pub async fn get_field_comments_permit(
  options: Option<Options>,
) -> Result<PermitFieldComment> {
  
  let comments = permit_dao::get_field_comments_permit(
    options,
  )?;
  
  Ok(comments)
}

/// 查找 按钮权限 order_by 字段的最大值
pub async fn find_last_order_by_permit(
  search: Option<PermitSearch>,
  options: Option<Options>,
) -> Result<u32> {
  
  let order_by = permit_dao::find_last_order_by_permit(
    search,
    options,
  ).await?;
  
  Ok(order_by)
}
