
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

use super::job_model::*;
use super::job_dao;
use crate::common::validators::ValidateMode;

#[allow(unused_variables)]
async fn set_search_query(
  search: &mut JobSearch,
  options: Option<Options>,
) -> Result<()> {
  
  Ok(())
}

/// 根据搜索条件和分页查找任务列表
pub async fn find_all_job(
  search: Option<JobSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<JobModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let job_models = job_dao::find_all_job(
    Some(search),
    page,
    sort,
    options,
  ).await?;
  
  Ok(job_models)
}

/// 根据条件查找任务总数
pub async fn find_count_job(
  search: Option<JobSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let job_num = job_dao::find_count_job(
    Some(search),
    options,
  ).await?;
  
  Ok(job_num)
}

/// 根据条件查找第一个任务
pub async fn find_one_job(
  search: Option<JobSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<JobModel>> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let job_model = job_dao::find_one_job(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(job_model)
}

/// 根据条件查找第一个任务, 如果不存在则抛错
pub async fn find_one_ok_job(
  search: Option<JobSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<JobModel> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let job_model = job_dao::find_one_ok_job(
    Some(search),
    sort,
    options,
  ).await?;
  
  Ok(job_model)
}

/// 根据 id 查找任务
pub async fn find_by_id_job(
  job_id: JobId,
  options: Option<Options>,
) -> Result<Option<JobModel>> {
  
  let job_model = job_dao::find_by_id_job(
    job_id,
    options,
  ).await?;
  
  Ok(job_model)
}

/// 根据 id 查找任务, 如果不存在则抛错
pub async fn find_by_id_ok_job(
  job_id: JobId,
  options: Option<Options>,
) -> Result<JobModel> {
  
  let job_model = job_dao::find_by_id_ok_job(
    job_id,
    options,
  ).await?;
  
  Ok(job_model)
}

/// 根据 ids 查找任务
pub async fn find_by_ids_job(
  job_ids: Vec<JobId>,
  options: Option<Options>,
) -> Result<Vec<JobModel>> {
  
  let job_models = job_dao::find_by_ids_job(
    job_ids,
    options,
  ).await?;
  
  Ok(job_models)
}

/// 根据搜索条件判断任务是否存在
pub async fn exists_job(
  search: Option<JobSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let mut search = search.unwrap_or_default();
  
  set_search_query(
    &mut search,
    options,
  ).await?;
  
  let exists_res = job_dao::exists_job(
    Some(search),
    options,
  ).await?;
  
  Ok(exists_res)
}

/// 根据 ids 查找任务, 出现查询不到的 id 则报错
pub async fn find_by_ids_ok_job(
  job_ids: Vec<JobId>,
  options: Option<Options>,
) -> Result<Vec<JobModel>> {
  
  let job_models = job_dao::find_by_ids_ok_job(
    job_ids,
    options,
  ).await?;
  
  Ok(job_models)
}

/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(dead_code)]
pub async fn set_id_by_lbl_job(
  job_input: JobInput,
) -> Result<JobInput> {
  
  let job_input = job_dao::set_id_by_lbl_job(
    job_input,
  ).await?;
  
  Ok(job_input)
}

/// 创建任务
#[allow(dead_code)]
pub async fn creates_job(
  job_inputs: Vec<JobInput>,
  options: Option<Options>,
) -> Result<Vec<JobId>> {
  
  // unique_type=update 时, 唯一键命中已有记录走的是修改, 未传入的字段(None)表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  let validate_mode = match Options::from(options).get_unique_type() {
    Some(UniqueType::Update) => ValidateMode::Update,
    _ => ValidateMode::Create,
  };
  
  for job_input in job_inputs.iter() {
    job_dao::validate_job(
      job_input,
      validate_mode,
    )?;
  }
  
  let job_ids = job_dao::creates_job(
    job_inputs,
    options,
  ).await?;
  
  Ok(job_ids)
}

/// 任务根据 job_id 修改租户id
#[allow(dead_code)]
pub async fn update_tenant_by_id_job(
  job_id: JobId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = job_dao::update_tenant_by_id_job(
    job_id,
    tenant_id,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 job_id 修改任务
#[allow(dead_code, unused_mut)]
pub async fn update_by_id_job(
  job_id: JobId,
  mut job_input: JobInput,
  options: Option<Options>,
) -> Result<JobId> {
  
  job_dao::validate_job(
    &job_input,
    ValidateMode::Update,
  )?;
  
  let is_locked = job_dao::get_is_locked_by_id_job(
    job_id,
    None,
  ).await?;
  
  if is_locked {
    let err_msg = "不能修改已经锁定的 任务";
    return Err(eyre!(err_msg));
  }
  
  let job_id = job_dao::update_by_id_job(
    job_id,
    job_input,
    options,
  ).await?;
  
  Ok(job_id)
}

/// 校验任务是否存在
#[allow(dead_code)]
pub async fn validate_option_job(
  job_model: Option<JobModel>,
) -> Result<JobModel> {
  
  let job_model = job_dao::validate_option_job(job_model).await?;
  
  Ok(job_model)
}

/// 根据 job_ids 删除任务
#[allow(dead_code)]
pub async fn delete_by_ids_job(
  job_ids: Vec<JobId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let old_models = job_dao::find_all_job(
    Some(JobSearch {
      ids: Some(job_ids.clone()),
      ..Default::default()
    }),
    None,
    None,
    options,
  ).await?;
  
  for old_model in &old_models {
    if old_model.is_locked == 1 {
      let err_msg = "不能删除已经锁定的 任务";
      return Err(eyre!(err_msg));
    }
  }
  
  let num = job_dao::delete_by_ids_job(
    job_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 job_id 查找任务是否已启用
/// 记录不存在则返回 false
#[allow(dead_code)]
pub async fn get_is_enabled_by_id_job(
  job_id: JobId,
  options: Option<Options>,
) -> Result<bool> {
  
  let is_enabled = job_dao::get_is_enabled_by_id_job(
    job_id,
    options,
  ).await?;
  
  Ok(is_enabled)
}

/// 根据 job_ids 启用或者禁用任务
#[allow(dead_code)]
pub async fn enable_by_ids_job(
  job_ids: Vec<JobId>,
  is_enabled: u8,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = job_dao::enable_by_ids_job(
    job_ids,
    is_enabled,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 job_id 查找任务是否已锁定
/// 已锁定的记录不能修改和删除
/// 记录不存在则返回 false
#[allow(dead_code)]
pub async fn get_is_locked_by_id_job(
  job_id: JobId,
  options: Option<Options>,
) -> Result<bool> {
  
  let is_locked = job_dao::get_is_locked_by_id_job(
    job_id,
    options,
  ).await?;
  
  Ok(is_locked)
}

/// 根据 job_ids 锁定或者解锁任务
#[allow(dead_code)]
pub async fn lock_by_ids_job(
  job_ids: Vec<JobId>,
  is_locked: u8,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = job_dao::lock_by_ids_job(
    job_ids,
    is_locked,
    options,
  ).await?;
  
  Ok(num)
}

/// 获取任务字段注释
pub async fn get_field_comments_job(
  options: Option<Options>,
) -> Result<JobFieldComment> {
  
  let comments = job_dao::get_field_comments_job(
    options,
  )?;
  
  Ok(comments)
}

/// 根据 job_ids 还原任务
#[allow(dead_code)]
pub async fn revert_by_ids_job(
  job_ids: Vec<JobId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = job_dao::revert_by_ids_job(
    job_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 根据 job_ids 彻底删除任务
#[allow(dead_code)]
pub async fn force_delete_by_ids_job(
  job_ids: Vec<JobId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let num = job_dao::force_delete_by_ids_job(
    job_ids,
    options,
  ).await?;
  
  Ok(num)
}

/// 查找 任务 order_by 字段的最大值
pub async fn find_last_order_by_job(
  search: Option<JobSearch>,
  options: Option<Options>,
) -> Result<u32> {
  
  let order_by = job_dao::find_last_order_by_job(
    search,
    options,
  ).await?;
  
  Ok(order_by)
}
