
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

use super::field_permit_model::*;
use super::field_permit_dao;
use crate::common::validators::ValidateMode;

#[allow(unused_variables)]
async fn set_search_query(
  search: &mut FieldPermitSearch,
  options: Option<Options>,
) -> Result<()> {
  
  Ok(())
}

/// 根据搜索条件和分页查找字段权限列表
pub async fn find_all_field_permit(
  search: Option<FieldPermitSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<FieldPermitModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let field_permit_models = field_permit_dao::find_all_field_permit(
    Some(search),
    page,
    sort,
    options,
  ).await?;
  
  Ok(field_permit_models)
}

/// 根据条件查找字段权限总数
pub async fn find_count_field_permit(
  search: Option<FieldPermitSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let field_permit_num = field_permit_dao::find_count_field_permit(
    Some(search),
    options,
  ).await?;
  
  Ok(field_permit_num)
}

/// 根据条件查找第一个字段权限
pub async fn find_one_field_permit(
  search: Option<FieldPermitSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<FieldPermitModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let field_permit_model = field_permit_dao::find_one_field_permit(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(field_permit_model)
}

/// 根据条件查找第一个字段权限, 如果不存在则抛错
pub async fn find_one_ok_field_permit(
  search: Option<FieldPermitSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<FieldPermitModel> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let field_permit_model = field_permit_dao::find_one_ok_field_permit(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(field_permit_model)
}

/// 根据 id 查找字段权限
pub async fn find_by_id_field_permit(
  field_permit_id: FieldPermitId,
  options: Option<Options>,
) -> Result<Option<FieldPermitModel>> {
  
  let field_permit_model = field_permit_dao::find_by_id_field_permit(
    field_permit_id,
    options,
  ).await?;
  
  Ok(field_permit_model)
}

/// 根据 id 查找字段权限, 如果不存在则抛错
pub async fn find_by_id_ok_field_permit(
  field_permit_id: FieldPermitId,
  options: Option<Options>,
) -> Result<FieldPermitModel> {
  
  let field_permit_model = field_permit_dao::find_by_id_ok_field_permit(
    field_permit_id,
    options,
  ).await?;
  
  Ok(field_permit_model)
}

/// 根据 ids 查找字段权限
pub async fn find_by_ids_field_permit(
  field_permit_ids: Vec<FieldPermitId>,
  options: Option<Options>,
) -> Result<Vec<FieldPermitModel>> {
  
  let field_permit_models = field_permit_dao::find_by_ids_field_permit(
    field_permit_ids,
    options,
  ).await?;
  
  Ok(field_permit_models)
}

/// 根据搜索条件判断字段权限是否存在
pub async fn exists_field_permit(
  search: Option<FieldPermitSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let exists_res = field_permit_dao::exists_field_permit(
    Some(search),
    options,
  ).await?;
  
  Ok(exists_res)
}

/// 根据 ids 查找字段权限, 出现查询不到的 id 则报错
pub async fn find_by_ids_ok_field_permit(
  field_permit_ids: Vec<FieldPermitId>,
  options: Option<Options>,
) -> Result<Vec<FieldPermitModel>> {
  
  let field_permit_models = field_permit_dao::find_by_ids_ok_field_permit(
    field_permit_ids,
    options,
  ).await?;
  
  Ok(field_permit_models)
}

/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(dead_code)]
pub async fn set_id_by_lbl_field_permit(
  field_permit_input: FieldPermitInput,
) -> Result<FieldPermitInput> {
  
  let field_permit_input = field_permit_dao::set_id_by_lbl_field_permit(
    field_permit_input,
  ).await?;
  
  Ok(field_permit_input)
}

/// 创建字段权限
#[allow(dead_code)]
pub async fn creates_field_permit(
  field_permit_inputs: Vec<FieldPermitInput>,
  options: Option<Options>,
) -> Result<Vec<FieldPermitId>> {
  
  // unique_type=update 时, 唯一键命中已有记录走的是修改, 未传入的字段(None)表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  let validate_mode = match Options::from(options).get_unique_type() {
    Some(UniqueType::Update) => ValidateMode::Update,
    _ => ValidateMode::Create,
  };
  
  for field_permit_input in field_permit_inputs.iter() {
    field_permit_dao::validate_field_permit(
      field_permit_input,
      validate_mode,
    )?;
  }
  
  let field_permit_ids = field_permit_dao::creates_field_permit(
    field_permit_inputs,
    options,
  ).await?;
  
  Ok(field_permit_ids)
}

/// 根据 field_permit_id 修改字段权限
#[allow(dead_code, unused_mut)]
pub async fn update_by_id_field_permit(
  field_permit_id: FieldPermitId,
  mut field_permit_input: FieldPermitInput,
  options: Option<Options>,
) -> Result<FieldPermitId> {
  
  field_permit_dao::validate_field_permit(
    &field_permit_input,
    ValidateMode::Update,
  )?;
  
  let field_permit_id = field_permit_dao::update_by_id_field_permit(
    field_permit_id,
    field_permit_input,
    options,
  ).await?;
  
  Ok(field_permit_id)
}

/// 校验字段权限是否存在
#[allow(dead_code)]
pub async fn validate_option_field_permit(
  field_permit_model: Option<FieldPermitModel>,
) -> Result<FieldPermitModel> {
  
  let field_permit_model = field_permit_dao::validate_option_field_permit(field_permit_model).await?;
  
  Ok(field_permit_model)
}

/// 根据 field_permit_ids 删除字段权限
#[allow(dead_code)]
pub async fn delete_by_ids_field_permit(
  field_permit_ids: Vec<FieldPermitId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = field_permit_dao::delete_by_ids_field_permit(
    field_permit_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 获取字段权限字段注释
pub async fn get_field_comments_field_permit(
  options: Option<Options>,
) -> Result<FieldPermitFieldComment> {
  
  let comments = field_permit_dao::get_field_comments_field_permit(
    options,
  )?;
  
  Ok(comments)
}

/// 查找 字段权限 order_by 字段的最大值
pub async fn find_last_order_by_field_permit(
  search: Option<FieldPermitSearch>,
  options: Option<Options>,
) -> Result<u32> {
  
  let order_by = field_permit_dao::find_last_order_by_field_permit(
    search,
    options,
  ).await?;
  
  Ok(order_by)
}
