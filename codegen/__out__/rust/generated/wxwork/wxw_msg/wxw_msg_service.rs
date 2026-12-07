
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

use super::wxw_msg_model::*;
use super::wxw_msg_dao;
use crate::common::validators::ValidateMode;

#[allow(unused_variables)]
async fn set_search_query(
  search: &mut WxwMsgSearch,
  options: Option<Options>,
) -> Result<()> {
  
  Ok(())
}

/// 根据搜索条件和分页查找企微消息列表
pub async fn find_all_wxw_msg(
  search: Option<WxwMsgSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let wxw_msg_models = wxw_msg_dao::find_all_wxw_msg(
    Some(search),
    page,
    sort,
    options,
  ).await?;
  
  Ok(wxw_msg_models)
}

/// 根据条件查找企微消息总数
pub async fn find_count_wxw_msg(
  search: Option<WxwMsgSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let wxw_msg_num = wxw_msg_dao::find_count_wxw_msg(
    Some(search),
    options,
  ).await?;
  
  Ok(wxw_msg_num)
}

/// 根据条件查找第一个企微消息
pub async fn find_one_wxw_msg(
  search: Option<WxwMsgSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<WxwMsgModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let wxw_msg_model = wxw_msg_dao::find_one_wxw_msg(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(wxw_msg_model)
}

/// 根据条件查找第一个企微消息, 如果不存在则抛错
pub async fn find_one_ok_wxw_msg(
  search: Option<WxwMsgSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<WxwMsgModel> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let wxw_msg_model = wxw_msg_dao::find_one_ok_wxw_msg(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(wxw_msg_model)
}

/// 根据 id 查找企微消息
pub async fn find_by_id_wxw_msg(
  wxw_msg_id: WxwMsgId,
  options: Option<Options>,
) -> Result<Option<WxwMsgModel>> {
  
  let wxw_msg_model = wxw_msg_dao::find_by_id_wxw_msg(
    wxw_msg_id,
    options,
  ).await?;
  
  Ok(wxw_msg_model)
}

/// 根据 id 查找企微消息, 如果不存在则抛错
pub async fn find_by_id_ok_wxw_msg(
  wxw_msg_id: WxwMsgId,
  options: Option<Options>,
) -> Result<WxwMsgModel> {
  
  let wxw_msg_model = wxw_msg_dao::find_by_id_ok_wxw_msg(
    wxw_msg_id,
    options,
  ).await?;
  
  Ok(wxw_msg_model)
}

/// 根据 ids 查找企微消息
pub async fn find_by_ids_wxw_msg(
  wxw_msg_ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let wxw_msg_models = wxw_msg_dao::find_by_ids_wxw_msg(
    wxw_msg_ids,
    options,
  ).await?;
  
  Ok(wxw_msg_models)
}

/// 根据搜索条件判断企微消息是否存在
pub async fn exists_wxw_msg(
  search: Option<WxwMsgSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let exists_res = wxw_msg_dao::exists_wxw_msg(
    Some(search),
    options,
  ).await?;
  
  Ok(exists_res)
}

/// 根据 ids 查找企微消息, 出现查询不到的 id 则报错
pub async fn find_by_ids_ok_wxw_msg(
  wxw_msg_ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let wxw_msg_models = wxw_msg_dao::find_by_ids_ok_wxw_msg(
    wxw_msg_ids,
    options,
  ).await?;
  
  Ok(wxw_msg_models)
}

/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(dead_code)]
pub async fn set_id_by_lbl_wxw_msg(
  wxw_msg_input: WxwMsgInput,
) -> Result<WxwMsgInput> {
  
  let wxw_msg_input = wxw_msg_dao::set_id_by_lbl_wxw_msg(
    wxw_msg_input,
  ).await?;
  
  Ok(wxw_msg_input)
}

/// 创建企微消息
#[allow(dead_code)]
pub async fn creates_wxw_msg(
  wxw_msg_inputs: Vec<WxwMsgInput>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgId>> {
  
  // unique_type=update 时, 唯一键命中已有记录走的是修改, 未传入的字段(None)表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  let validate_mode = match Options::from(options).get_unique_type() {
    Some(UniqueType::Update) => ValidateMode::Update,
    _ => ValidateMode::Create,
  };
  
  for wxw_msg_input in wxw_msg_inputs.iter() {
    wxw_msg_dao::validate_wxw_msg(
      wxw_msg_input,
      validate_mode,
    )?;
  }
  
  let wxw_msg_ids = wxw_msg_dao::creates_wxw_msg(
    wxw_msg_inputs,
    options,
  ).await?;
  
  Ok(wxw_msg_ids)
}

/// 企微消息根据 wxw_msg_id 修改租户id
#[allow(dead_code)]
pub async fn update_tenant_by_id_wxw_msg(
  wxw_msg_id: WxwMsgId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = wxw_msg_dao::update_tenant_by_id_wxw_msg(
    wxw_msg_id,
    tenant_id,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 wxw_msg_id 修改企微消息
#[allow(dead_code, unused_mut)]
pub async fn update_by_id_wxw_msg(
  wxw_msg_id: WxwMsgId,
  mut wxw_msg_input: WxwMsgInput,
  options: Option<Options>,
) -> Result<WxwMsgId> {
  
  wxw_msg_dao::validate_wxw_msg(
    &wxw_msg_input,
    ValidateMode::Update,
  )?;
  
  let wxw_msg_id = wxw_msg_dao::update_by_id_wxw_msg(
    wxw_msg_id,
    wxw_msg_input,
    options,
  ).await?;
  
  Ok(wxw_msg_id)
}

/// 校验企微消息是否存在
#[allow(dead_code)]
pub async fn validate_option_wxw_msg(
  wxw_msg_model: Option<WxwMsgModel>,
) -> Result<WxwMsgModel> {
  
  let wxw_msg_model = wxw_msg_dao::validate_option_wxw_msg(wxw_msg_model).await?;
  
  Ok(wxw_msg_model)
}

/// 根据 wxw_msg_ids 删除企微消息
#[allow(dead_code)]
pub async fn delete_by_ids_wxw_msg(
  wxw_msg_ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = wxw_msg_dao::delete_by_ids_wxw_msg(
    wxw_msg_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 获取企微消息字段注释
pub async fn get_field_comments_wxw_msg(
  options: Option<Options>,
) -> Result<WxwMsgFieldComment> {
  
  let comments = wxw_msg_dao::get_field_comments_wxw_msg(
    options,
  )?;
  
  Ok(comments)
}

/// 根据 wxw_msg_ids 还原企微消息
#[allow(dead_code)]
pub async fn revert_by_ids_wxw_msg(
  wxw_msg_ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = wxw_msg_dao::revert_by_ids_wxw_msg(
    wxw_msg_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 wxw_msg_ids 彻底删除企微消息
#[allow(dead_code)]
pub async fn force_delete_by_ids_wxw_msg(
  wxw_msg_ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = wxw_msg_dao::force_delete_by_ids_wxw_msg(
    wxw_msg_ids,
    options,
  ).await?;
  
  Ok(num)
}
