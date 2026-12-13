
#![allow(clippy::clone_on_copy)]
#![allow(clippy::redundant_clone)]
#![allow(clippy::collapsible_if)]

#[allow(unused_imports)]
use serde::{Serialize, Deserialize};
#[allow(unused_imports)]
use std::collections::HashMap;
#[allow(unused_imports)]
use std::collections::HashSet;

use color_eyre::eyre::{Result, eyre};
#[allow(unused_imports)]
use tracing::{info, error};
#[allow(unused_imports)]
use crate::common::util::string::sql_like;
#[allow(unused_imports)]
use crate::common::gql::model::SortOrderEnum;

#[allow(unused_imports)]
use crate::common::context::{
  get_auth_id,
  get_auth_tenant_id,
  execute,
  query,
  query_one,
  get_now,
  get_req_id,
  QueryArgs,
  Options,
  FIND_ALL_IDS_LIMIT,
  MAX_SAFE_INTEGER,
  get_find_all_result_limit,
  CountModel,
  UniqueType,
  get_short_uuid,
  get_order_by_query,
  get_page_query,
  del_caches,
  get_is_debug,
  get_is_silent_mode,
  get_is_creating,
};
use crate::common::exceptions::service_exception::ServiceException;
use crate::common::validators::ValidateMode;

use crate::common::gql::model::{
  PageInput,
  SortInput,
};

use crate::common::dict_detail::dict_detail_dao::get_dict;

use super::cron_job_log_model::*;

use crate::base::tenant::tenant_model::TenantId;
#[allow(unused_imports)]
use crate::cron::cron_job::cron_job_model::CronJobId;
#[allow(unused_imports)]
use crate::base::usr::usr_model::UsrId;

use crate::base::usr::usr_dao::find_by_id_usr;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&CronJobLogSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);
  
  let mut where_query = String::with_capacity(80 * 13 * 6);
  
  where_query.push_str(" t.is_deleted=?");
  args.push(is_deleted.into());
  {
    if let Some(id) = search.and_then(|item| item.id) {
      where_query.push_str(" and t.id=?");
      args.push(id.into());
    }
  }
  {
    if let Some(ids) = search.and_then(|item| item.ids.as_deref()) {
      let arg = {
        if ids.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(ids.len());
          for id in ids {
            args.push(id.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let tenant_id = {
      let tenant_id = match search {
        Some(item) => item.tenant_id,
        None => None,
      };
      match tenant_id {
        None => get_auth_tenant_id(),
        Some(item) => match item.as_str() {
          "" => None,
          _ => item.into(),
        },
      }
    };
    if let Some(tenant_id) = tenant_id {
      where_query.push_str(" and t.tenant_id=?");
      args.push(tenant_id.into());
    }
  }
  // 定时任务
  {
    if let Some(cron_job_id) = search.and_then(|item| item.cron_job_id.as_deref()) {
      let arg = {
        if cron_job_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(cron_job_id.len());
          for item in cron_job_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.cron_job_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let cron_job_id_is_null: bool = match search {
      Some(item) => item.cron_job_id_is_null.unwrap_or(false),
      None => false,
    };
    if cron_job_id_is_null {
      where_query.push_str(" and t.cron_job_id is null");
    }
  }
  {
    let cron_job_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.cron_job_id_lbl.clone(),
      None => None,
    };
    if let Some(cron_job_id_lbl) = cron_job_id_lbl {
      let arg = {
        if cron_job_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(cron_job_id_lbl.len());
          for item in cron_job_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and cron_job_id_lbl.lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let cron_job_id_lbl_like = match search {
      Some(item) => item.cron_job_id_lbl_like.clone(),
      None => None,
    };
    if let Some(cron_job_id_lbl_like) = cron_job_id_lbl_like {
      where_query.push_str(" and cron_job_id_lbl.lbl like ?");
      args.push(format!("%{}%", sql_like(&cron_job_id_lbl_like)).into());
    }
  }
  // 执行状态
  {
    let exec_state: Option<Vec<CronJobLogExecState>> = match search {
      Some(item) => item.exec_state.clone(),
      None => None,
    };
    if let Some(exec_state) = exec_state {
      let arg = {
        if exec_state.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(exec_state.len());
          for item in exec_state {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.exec_state in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  // 执行结果
  {
    let exec_result = match search {
      Some(item) => item.exec_result.clone(),
      None => None,
    };
    if let Some(exec_result) = exec_result {
      where_query.push_str(" and t.exec_result=?");
      args.push(exec_result.into());
    }
    let exec_result_like = match search {
      Some(item) => item.exec_result_like.clone(),
      None => None,
    };
    if let Some(exec_result_like) = exec_result_like && !exec_result_like.is_empty() {
      where_query.push_str(" and t.exec_result like ?");
      args.push(format!("%{}%", sql_like(&exec_result_like)).into());
    }
  }
  // 开始时间
  {
    let mut begin_time = match search {
      Some(item) => item.begin_time.unwrap_or_default(),
      None => Default::default(),
    };
    let begin_time_gt = begin_time[0].take();
    let begin_time_lt = begin_time[1].take();
    if let Some(begin_time_gt) = begin_time_gt {
      where_query.push_str(" and t.begin_time >= ?");
      args.push(begin_time_gt.into());
    }
    if let Some(begin_time_lt) = begin_time_lt {
      where_query.push_str(" and t.begin_time <= ?");
      args.push(begin_time_lt.into());
    }
  }
  // 结束时间
  {
    let mut end_time = match search {
      Some(item) => item.end_time.unwrap_or_default(),
      None => Default::default(),
    };
    let end_time_gt = end_time[0].take();
    let end_time_lt = end_time[1].take();
    if let Some(end_time_gt) = end_time_gt {
      where_query.push_str(" and t.end_time >= ?");
      args.push(end_time_gt.into());
    }
    if let Some(end_time_lt) = end_time_lt {
      where_query.push_str(" and t.end_time <= ?");
      args.push(end_time_lt.into());
    }
  }
  // 备注
  {
    let rem = match search {
      Some(item) => item.rem.clone(),
      None => None,
    };
    if let Some(rem) = rem {
      where_query.push_str(" and t.rem=?");
      args.push(rem.into());
    }
    let rem_like = match search {
      Some(item) => item.rem_like.clone(),
      None => None,
    };
    if let Some(rem_like) = rem_like && !rem_like.is_empty() {
      where_query.push_str(" and t.rem like ?");
      args.push(format!("%{}%", sql_like(&rem_like)).into());
    }
  }
  // 创建时间
  {
    let mut create_time = match search {
      Some(item) => item.create_time.unwrap_or_default(),
      None => Default::default(),
    };
    let create_time_gt = create_time[0].take();
    let create_time_lt = create_time[1].take();
    if let Some(create_time_gt) = create_time_gt {
      where_query.push_str(" and t.create_time >= ?");
      args.push(create_time_gt.into());
    }
    if let Some(create_time_lt) = create_time_lt {
      where_query.push_str(" and t.create_time <= ?");
      args.push(create_time_lt.into());
    }
  }
  // 创建人
  {
    if let Some(create_usr_id) = search.and_then(|item| item.create_usr_id.as_deref()) {
      let arg = {
        if create_usr_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(create_usr_id.len());
          for item in create_usr_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.create_usr_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let create_usr_id_is_null: bool = match search {
      Some(item) => item.create_usr_id_is_null.unwrap_or(false),
      None => false,
    };
    if create_usr_id_is_null {
      where_query.push_str(" and t.create_usr_id is null");
    }
  }
  {
    let create_usr_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.create_usr_id_lbl.clone(),
      None => None,
    };
    if let Some(create_usr_id_lbl) = create_usr_id_lbl {
      let arg = {
        if create_usr_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(create_usr_id_lbl.len());
          for item in create_usr_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.create_usr_id_lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
    {
      let create_usr_id_lbl_like = match search {
        Some(item) => item.create_usr_id_lbl_like.clone(),
        None => None,
      };
      if let Some(create_usr_id_lbl_like) = create_usr_id_lbl_like {
        if !create_usr_id_lbl_like.is_empty() {
          where_query.push_str(" and create_usr_id_lbl like ?");
          args.push(format!("%{}%", sql_like(&create_usr_id_lbl_like)).into());
        }
      }
    }
  }
  // 更新人
  {
    if let Some(update_usr_id) = search.and_then(|item| item.update_usr_id.as_deref()) {
      let arg = {
        if update_usr_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(update_usr_id.len());
          for item in update_usr_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.update_usr_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let update_usr_id_is_null: bool = match search {
      Some(item) => item.update_usr_id_is_null.unwrap_or(false),
      None => false,
    };
    if update_usr_id_is_null {
      where_query.push_str(" and t.update_usr_id is null");
    }
  }
  {
    let update_usr_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.update_usr_id_lbl.clone(),
      None => None,
    };
    if let Some(update_usr_id_lbl) = update_usr_id_lbl {
      let arg = {
        if update_usr_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(update_usr_id_lbl.len());
          for item in update_usr_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.update_usr_id_lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
    {
      let update_usr_id_lbl_like = match search {
        Some(item) => item.update_usr_id_lbl_like.clone(),
        None => None,
      };
      if let Some(update_usr_id_lbl_like) = update_usr_id_lbl_like {
        if !update_usr_id_lbl_like.is_empty() {
          where_query.push_str(" and update_usr_id_lbl like ?");
          args.push(format!("%{}%", sql_like(&update_usr_id_lbl_like)).into());
        }
      }
    }
  }
  // 更新时间
  {
    let mut update_time = match search {
      Some(item) => item.update_time.unwrap_or_default(),
      None => Default::default(),
    };
    let update_time_gt = update_time[0].take();
    let update_time_lt = update_time[1].take();
    if let Some(update_time_gt) = update_time_gt {
      where_query.push_str(" and t.update_time >= ?");
      args.push(update_time_gt.into());
    }
    if let Some(update_time_lt) = update_time_lt {
      where_query.push_str(" and t.update_time <= ?");
      args.push(update_time_lt.into());
    }
  }
  Ok(where_query)
}

#[allow(unused_variables)]
fn get_from_query(
  args: &mut QueryArgs,
  search: Option<&CronJobLogSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"cron_cron_job_log t
  left join cron_cron_job cron_job_id_lbl on cron_job_id_lbl.id=t.cron_job_id"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_cron_job_log
/// 根据搜索条件和分页查找定时任务日志列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_cron_job_log(
  search: Option<CronJobLogSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<CronJobLogModel>> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_all_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(page) = &page {
      msg += &format!(" page: {page:?}");
    }
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let ids_limit = options
    .as_ref()
    .and_then(|x| x.get_ids_limit())
    .unwrap_or(FIND_ALL_IDS_LIMIT);
  
  if let Some(search) = &search {
    if let Some(id) = &search.id && id.is_empty() {
      return Ok(vec![]);
    }
    if let Some(ids) = &search.ids && ids.is_empty() {
      return Ok(vec![]);
    }
  }
  // 定时任务
  if let Some(search) = &search && let Some(cron_job_id) = &search.cron_job_id {
    let len = cron_job_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.cron_job_id.length > {ids_limit}"));
    }
  }
  // 执行状态
  if let Some(search) = &search && let Some(exec_state) = &search.exec_state {
    let len = exec_state.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.exec_state.length > {ids_limit}"));
    }
  }
  // 创建人
  if let Some(search) = &search && let Some(create_usr_id) = &search.create_usr_id {
    let len = create_usr_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.create_usr_id.length > {ids_limit}"));
    }
  }
  // 更新人
  if let Some(search) = &search && let Some(update_usr_id) = &search.update_usr_id {
    let len = update_usr_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.update_usr_id.length > {ids_limit}"));
    }
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  #[allow(unused_variables)]
  let is_deleted = search.as_ref()
    .and_then(|item| item.is_deleted);
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())?;
  
  let mut sort = sort.unwrap_or_default();
  
  if !sort.iter().any(|item| item.prop == "create_time") {
    sort.push(SortInput {
      prop: "create_time".into(),
      order: SortOrderEnum::Desc,
    });
  }
  
  // 主排序值重复时用 id 兜底定序, 保证 limit/offset 翻页不重复不漏行
  let id_sort_order = sort.first().map(|item| item.order).unwrap_or_default();
  sort.push(SortInput {
    prop: "t.id".into(),
    order: id_sort_order,
  });
  
  let order_by_query = get_order_by_query(Some(sort));
  let is_result_limit = page.as_ref()
    .and_then(|item| item.is_result_limit)
    .unwrap_or(true);
  let page_query = get_page_query(page);
  
  let sql = format!(r#"select f.* from (select t.*
  ,cron_job_id_lbl.lbl cron_job_id_lbl
  from {from_query} where {where_query} group by t.id{order_by_query}) f {page_query}"#);
  
  let args = args.into();
  
  let mut res: Vec<CronJobLogModel> = query(
    sql,
    args,
    options,
  ).await?;
  
  let len = res.len();
  let result_limit_num = get_find_all_result_limit();
  
  if is_result_limit && len > result_limit_num {
    return Err(eyre!(
      ServiceException {
        message: format!("{table}.{method}: result length {len} > {result_limit_num}"),
        trace: true,
        ..Default::default()
      },
    ));
  }
  
  let dict_vec = get_dict(&[
    "cron_job_log_exec_state",
  ]).await?;
  let [
    exec_state_dict,
  ]: [Vec<_>; 1] = dict_vec
    .try_into()
    .map_err(|err| eyre!("{:#?}", err))?;
  
  #[allow(unused_variables)]
  for model in &mut res {
    
    // 执行状态
    model.exec_state_lbl = {
      exec_state_dict
        .iter()
        .find(|item| item.val == model.exec_state.as_str())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.exec_state.clone().into())
    };
    
  }
  
  Ok(res)
}

// MARK: find_count_cron_job_log
/// 根据条件查找定时任务日志总数
pub async fn find_count_cron_job_log(
  search: Option<CronJobLogSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_count_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if let Some(search) = &search {
    if search.id.is_some() && search.id.as_ref().unwrap().is_empty() {
      return Ok(0);
    }
    if search.ids.is_some() && search.ids.as_ref().unwrap().is_empty() {
      return Ok(0);
    }
  }
  // 定时任务
  if let Some(search) = &search && search.cron_job_id.is_some() {
    let len = search.cron_job_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.cron_job_id.length > {ids_limit}"));
    }
  }
  // 执行状态
  if let Some(search) = &search && search.exec_state.is_some() {
    let len = search.exec_state.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.exec_state.length > {ids_limit}"));
    }
  }
  // 创建人
  if let Some(search) = &search && search.create_usr_id.is_some() {
    let len = search.create_usr_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.create_usr_id.length > {ids_limit}"));
    }
  }
  // 更新人
  if let Some(search) = &search && search.update_usr_id.is_some() {
    let len = search.update_usr_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.update_usr_id.length > {ids_limit}"));
    }
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())?;
  
  let sql = format!(r#"select count(1) total from(select 1 from {from_query} where {where_query} group by t.id) t"#);
  
  let args = args.into();
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let res: Option<CountModel> = query_one(
    sql,
    args,
    options,
  ).await?;
  
  let total = res
    .map(|item| item.total)
    .unwrap_or_default();
  
  if total > MAX_SAFE_INTEGER {
    return Err(eyre!("total > MAX_SAFE_INTEGER"));
  }
  
  Ok(total)
}

// MARK: get_field_comments_cron_job_log
/// 获取定时任务日志字段注释
#[allow(unused_mut)]
pub fn get_field_comments_cron_job_log(
  _options: Option<Options>,
) -> Result<CronJobLogFieldComment> {
  
  let mut field_comments = CronJobLogFieldComment {
    id: "ID".into(),
    cron_job_id: "定时任务".into(),
    cron_job_id_lbl: "定时任务".into(),
    exec_state: "执行状态".into(),
    exec_state_lbl: "执行状态".into(),
    exec_result: "执行结果".into(),
    begin_time: "开始时间".into(),
    begin_time_lbl: "开始时间".into(),
    end_time: "结束时间".into(),
    end_time_lbl: "结束时间".into(),
    rem: "备注".into(),
    create_time: "创建时间".into(),
    create_time_lbl: "创建时间".into(),
  };
  Ok(field_comments)
}

// MARK: find_one_ok_cron_job_log
/// 根据条件查找第一个定时任务日志, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_cron_job_log(
  search: Option<CronJobLogSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<CronJobLogModel> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_one_ok_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let cron_job_log_model = find_one_cron_job_log(
    search,
    sort,
    options,
  ).await?;
  
  let Some(cron_job_log_model) = cron_job_log_model else {
    let err_msg = "此 定时任务日志 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(cron_job_log_model)
}

// MARK: find_one_cron_job_log
/// 根据条件查找第一个定时任务日志
#[allow(dead_code)]
pub async fn find_one_cron_job_log(
  search: Option<CronJobLogSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<CronJobLogModel>> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_one_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if let Some(search) = &search && search.id.is_some() && search.id.as_ref().unwrap().is_empty() {
    return Ok(None);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let page = Some(PageInput {
    pg_offset: Some(0),
    pg_size: Some(1),
    is_result_limit: Some(true),
  });
  
  let res = find_all_cron_job_log(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<CronJobLogModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_cron_job_log
/// 根据 id 查找定时任务日志, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_cron_job_log(
  id: CronJobLogId,
  options: Option<Options>,
) -> Result<CronJobLogModel> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_by_id_ok_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let cron_job_log_model = find_by_id_cron_job_log(
    id,
    options,
  ).await?;
  
  let Some(cron_job_log_model) = cron_job_log_model else {
    let err_msg = String::from("此 定时任务日志 已被删除");
    error!(
      "{req_id} {err_msg} id: {id:?}",
      req_id = get_req_id(),
    );
    return Err(eyre!(ServiceException {
      message: err_msg,
      trace: true,
      ..Default::default()
    }));
  };
  
  Ok(cron_job_log_model)
}

// MARK: find_by_id_cron_job_log
/// 根据 id 查找定时任务日志
pub async fn find_by_id_cron_job_log(
  id: CronJobLogId,
  options: Option<Options>,
) -> Result<Option<CronJobLogModel>> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_by_id_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if id.is_empty() {
    return Ok(None);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let search = CronJobLogSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let cron_job_log_model = find_one_cron_job_log(
    search,
    None,
    options,
  ).await?;
  
  Ok(cron_job_log_model)
}

// MARK: find_by_ids_ok_cron_job_log
/// 根据 ids 查找定时任务日志, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_cron_job_log(
  ids: Vec<CronJobLogId>,
  options: Option<Options>,
) -> Result<Vec<CronJobLogModel>> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_by_ids_ok_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(vec![]);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let len = ids.len();
  
  if len > FIND_ALL_IDS_LIMIT {
    return Err(eyre!(
      ServiceException {
        message: "ids.length > FIND_ALL_IDS_LIMIT".into(),
        trace: true,
        ..Default::default()
      },
    ));
  }
  
  let cron_job_log_models = find_by_ids_cron_job_log(
    ids.clone(),
    options,
  ).await?;
  
  if cron_job_log_models.len() != len {
    let err_msg = String::from("此 定时任务日志 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut cron_job_log_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = cron_job_log_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      cron_job_log_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 定时任务日志 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(cron_job_log_models_res)
}

// MARK: find_by_ids_cron_job_log
/// 根据 ids 查找定时任务日志
#[allow(dead_code)]
pub async fn find_by_ids_cron_job_log(
  ids: Vec<CronJobLogId>,
  options: Option<Options>,
) -> Result<Vec<CronJobLogModel>> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_by_ids_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(vec![]);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let len = ids.len();
  
  if len > FIND_ALL_IDS_LIMIT {
    return Err(eyre!(
      ServiceException {
        message: "ids.length > FIND_ALL_IDS_LIMIT".into(),
        trace: true,
        ..Default::default()
      },
    ));
  }
  
  let search = CronJobLogSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let cron_job_log_models = find_all_cron_job_log(
    search,
    None,
    None,
    options,
  ).await?;
  
  let cron_job_log_models = ids
    .into_iter()
    .filter_map(|id| {
      cron_job_log_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<CronJobLogModel>>();
  
  Ok(cron_job_log_models)
}

// MARK: exists_cron_job_log
/// 根据搜索条件判断定时任务日志是否存在
#[allow(dead_code)]
pub async fn exists_cron_job_log(
  search: Option<CronJobLogSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_cron_job_log();
  let method = "exists_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let ids_limit = options
    .as_ref()
    .and_then(|x| x.get_ids_limit())
    .unwrap_or(FIND_ALL_IDS_LIMIT);
  
  if let Some(search) = &search {
    if let Some(id) = &search.id && id.is_empty() {
      return Ok(false);
    }
    if let Some(ids) = &search.ids && ids.is_empty() {
      return Ok(false);
    }
  }
  // 定时任务
  if let Some(search) = &search && let Some(cron_job_id) = &search.cron_job_id {
    let len = cron_job_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.cron_job_id.length > {ids_limit}"));
    }
  }
  // 执行状态
  if let Some(search) = &search && let Some(exec_state) = &search.exec_state {
    let len = exec_state.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.exec_state.length > {ids_limit}"));
    }
  }
  // 创建人
  if let Some(search) = &search && let Some(create_usr_id) = &search.create_usr_id {
    let len = create_usr_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.create_usr_id.length > {ids_limit}"));
    }
  }
  // 更新人
  if let Some(search) = &search && let Some(update_usr_id) = &search.update_usr_id {
    let len = update_usr_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.update_usr_id.length > {ids_limit}"));
    }
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  #[allow(unused_variables)]
  let is_deleted = search.as_ref()
    .and_then(|item| item.is_deleted);
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())?;
  
  let sql = format!(r#"select exists(select 1 from {from_query} where {where_query} group by t.id)"#);
  
  let args = args.into();
  
  let res: Option<(bool,)> = query_one(
    sql,
    args,
    options,
  ).await?;
  
  Ok(res
    .map(|item| item.0)
    .unwrap_or_default())
}

// MARK: exists_by_id_cron_job_log
/// 根据 id 判断定时任务日志是否存在
#[allow(dead_code)]
pub async fn exists_by_id_cron_job_log(
  id: CronJobLogId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_cron_job_log();
  let method = "exists_by_id_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let search = CronJobLogSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_cron_job_log(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_cron_job_log
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_cron_job_log(
  search: CronJobLogSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<CronJobLogModel>> {
  
  let table = get_table_name_cron_job_log();
  let method = "find_by_unique_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" search: {search:?}");
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  if let Some(id) = search.id {
    let model = find_by_id_cron_job_log(
      id,
      options,
    ).await?;
    return Ok(model.map_or_else(Vec::new, |m| vec![m]));
  }
  
  Ok(vec![])
}

/// 根据唯一约束对比对象是否相等
#[allow(dead_code, unused_variables)]
pub fn equals_by_unique(
  input: &CronJobLogInput,
  model: &CronJobLogModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  false
}

// MARK: check_by_unique_cron_job_log
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_cron_job_log(
  input: CronJobLogInput,
  model: CronJobLogModel,
  options: Option<Options>,
) -> Result<Option<CronJobLogId>> {
  
  let table = get_table_name_cron_job_log();
  let method = "check_by_unique_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" input: {input:?}");
    msg += &format!(" model: {model:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let is_equals = equals_by_unique(
    &input,
    &model,
    options.as_ref(),
  );
  if !is_equals {
    return Ok(None);
  }
  
  let unique_type = options
    .as_ref()
    .and_then(|item| item.get_unique_type())
    .unwrap_or_default();
  
  if unique_type == UniqueType::Ignore {
    // 静默跳过: 返回已存在的数据 id, 调用方不会再插入
    return Ok(model.id.into());
  }
  if unique_type == UniqueType::Update {
    let id = update_by_id_cron_job_log(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "定时任务日志 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_cron_job_log
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_cron_job_log(
  input: CronJobLogInput,
) -> Result<CronJobLogInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  // 开始时间
  if input.begin_time.is_none() && let Some(begin_time_lbl) = input.begin_time_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.begin_time = chrono::NaiveDateTime::parse_from_str(begin_time_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.begin_time.is_none() {
      input.begin_time = chrono::NaiveDateTime::parse_from_str(begin_time_lbl, "%Y-%m-%d").ok();
    }
    if input.begin_time.is_none() {
      let field_comments = get_field_comments_cron_job_log(
        None,
      )?;
      let column_comment = field_comments.begin_time;
      
      let err_msg = "日期格式错误";
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }
  
  // 结束时间
  if input.end_time.is_none() && let Some(end_time_lbl) = input.end_time_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.end_time = chrono::NaiveDateTime::parse_from_str(end_time_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.end_time.is_none() {
      input.end_time = chrono::NaiveDateTime::parse_from_str(end_time_lbl, "%Y-%m-%d").ok();
    }
    if input.end_time.is_none() {
      let field_comments = get_field_comments_cron_job_log(
        None,
      )?;
      let column_comment = field_comments.end_time;
      
      let err_msg = "日期格式错误";
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }
  
  let dict_vec = get_dict(&[
    "cron_job_log_exec_state",
  ]).await?;
  
  // 执行状态
  if input.exec_state.is_none() {
    let exec_state_dict = &dict_vec[0];
    if let Some(exec_state_lbl) = input.exec_state_lbl.clone() {
      input.exec_state = exec_state_dict
        .iter()
        .find(|item| {
          item.lbl == exec_state_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }
  
  // 定时任务
  if input.cron_job_id_lbl.is_some()
    && !input.cron_job_id_lbl.as_ref().unwrap().is_empty()
    && input.cron_job_id.is_none()
  {
    input.cron_job_id_lbl = input.cron_job_id_lbl.map(|item| 
      String::from(item.trim())
    );
    let model = crate::cron::cron_job::cron_job_dao::find_one_cron_job(
      crate::cron::cron_job::cron_job_model::CronJobSearch {
        lbl: input.cron_job_id_lbl.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(model) = model {
      input.cron_job_id = model.id.into();
    }
  } else if
    (input.cron_job_id_lbl.is_none() || input.cron_job_id_lbl.as_ref().unwrap().is_empty())
    && input.cron_job_id.is_some()
  {
    let cron_job_model = crate::cron::cron_job::cron_job_dao::find_one_cron_job(
      crate::cron::cron_job::cron_job_model::CronJobSearch {
        id: input.cron_job_id.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(cron_job_model) = cron_job_model {
      input.cron_job_id_lbl = cron_job_model.lbl.into();
    }
  }
  
  // 执行状态
  if
    input.exec_state_lbl.is_some() && !input.exec_state_lbl.as_ref().unwrap().is_empty()
    && input.exec_state.is_none()
  {
    let exec_state_dict = &dict_vec[0];
    let dict_model = exec_state_dict.iter().find(|item| {
      item.lbl == input.exec_state_lbl.clone().unwrap_or_default()
    });
    let val = dict_model.map(|item| item.val.to_string());
    if let Some(val) = val {
      input.exec_state = val.parse::<CronJobLogExecState>()?.into();
    }
  } else if
    (input.exec_state_lbl.is_none() || input.exec_state_lbl.as_ref().unwrap().is_empty())
    && input.exec_state.is_some()
  {
    let exec_state_dict = &dict_vec[0];
    let dict_model = exec_state_dict.iter().find(|item| {
      item.val == input.exec_state.unwrap_or_default().to_string()
    });
    let lbl = dict_model.map(|item| item.lbl.to_string());
    input.exec_state_lbl = lbl;
  }
  
  Ok(input)
}

// MARK: creates_return_cron_job_log
/// 批量创建定时任务日志并返回
#[allow(dead_code)]
pub async fn creates_return_cron_job_log(
  inputs: Vec<CronJobLogInput>,
  options: Option<Options>,
) -> Result<Vec<CronJobLogModel>> {
  
  let table = get_table_name_cron_job_log();
  let method = "creates_return_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" inputs: {inputs:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let ids = _creates(
    inputs.clone(),
    options,
  ).await?;
  
  let models_cron_job_log = find_by_ids_cron_job_log(
    ids,
    options,
  ).await?;
  
  Ok(models_cron_job_log)
}

// MARK: creates_cron_job_log
/// 批量创建定时任务日志
pub async fn creates_cron_job_log(
  inputs: Vec<CronJobLogInput>,
  options: Option<Options>,
) -> Result<Vec<CronJobLogId>> {
  
  let table = get_table_name_cron_job_log();
  let method = "creates_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" inputs: {inputs:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let ids = _creates(
    inputs,
    options,
  ).await?;
  
  Ok(ids)
}

/// 计算唯一键, 用于同一批次内的数据去重
#[allow(dead_code, unused_variables, unused_mut)]
pub fn get_unique_keys_cron_job_log(
  input: &CronJobLogInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(0);
  
  let tenant_id: Option<TenantId> = input.tenant_id.or_else(get_auth_tenant_id);
  let tenant_id = tenant_id
    .map(|item| item.as_str().to_owned())
    .unwrap_or_default();
  
  keys
}

/// 批量创建定时任务日志
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<CronJobLogInput>,
  options: Option<Options>,
) -> Result<Vec<CronJobLogId>> {
  
  let table = get_table_name_cron_job_log();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();
  
  let mut ids2: Vec<CronJobLogId> = vec![];
  let mut inputs2: Vec<CronJobLogInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<CronJobLogId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, CronJobLogId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(CronJobLogId, CronJobLogInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;
    let input = input;
    
    let new_id: CronJobLogId = get_short_uuid().into();
    let unique_keys = get_unique_keys_cron_job_log(
      &input,
      is_silent_mode,
    );
    
    // 同批次去重: 本批次数据尚未入库, 需在内存中判重
    if let Some(old_id) = unique_keys
      .iter()
      .find_map(|key| batch_map.get(key))
      .cloned()
    {
      match unique_type {
        UniqueType::Throw => {
          let err_msg = "定时任务日志 重复";
          return Err(eyre!(err_msg));
        }
        UniqueType::Ignore => {
          ids2.push(old_id);
          continue;
        }
        UniqueType::Update => {
          pending_updates.push((old_id.clone(), input));
          ids2.push(old_id);
          continue;
        }
      }
    }
    
    for key in &unique_keys {
      batch_map.insert(key.clone(), new_id);
    }
    
    let old_models = find_by_unique_cron_job_log(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<CronJobLogId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_cron_job_log(
          input.clone(),
          old_model,
          Some(options),
        ).await?;
        
        if id.is_some() {
          break;
        }
      }
      if let Some(id) = id {
        for key in &unique_keys {
          batch_map.insert(key.clone(), id);
        }
        ids2.push(id);
        continue;
      }
    }
    
    ids2.push(new_id);
    inputs2_ids.push(new_id);
    inputs2.push(input);
  }
  
  if inputs2.is_empty() {
    // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
    for (id, input) in pending_updates.drain(..) {
      update_by_id_cron_job_log(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * 13 * 3 + 60);
  
  sql_fields += "id";
  sql_fields += ",create_time";
  sql_fields += ",update_time";
  sql_fields += ",create_usr_id";
  sql_fields += ",create_usr_id_lbl";
  sql_fields += ",update_usr_id";
  sql_fields += ",update_usr_id_lbl";
  sql_fields += ",tenant_id";
  // 定时任务
  sql_fields += ",cron_job_id";
  // 执行状态
  sql_fields += ",exec_state";
  // 执行结果
  sql_fields += ",exec_result";
  // 开始时间
  sql_fields += ",begin_time";
  // 结束时间
  sql_fields += ",end_time";
  // 备注
  sql_fields += ",rem";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 13 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: CronJobLogId = inputs2_ids[i];
    
    sql_values += "(?";
    args.push(id.into());
    
    if !is_silent_mode {
      if let Some(create_time) = input.create_time {
        sql_values += ",?";
        args.push(create_time.into());
      } else if input.create_time_save_null == Some(true) {
        sql_values += ",null";
      } else {
        sql_values += ",?";
        args.push(get_now().into());
      }
    } else if let Some(create_time) = input.create_time {
      sql_values += ",?";
      args.push(create_time.into());
    } else {
      sql_values += ",null";
    }
    
    if let Some(update_time) = input.update_time {
      sql_values += ",?";
      args.push(update_time.into());
    } else {
      sql_values += ",null";
    }
    
    if !is_silent_mode {
      if input.create_usr_id.is_none() {
        let mut usr_id = get_auth_id();
        let mut usr_lbl = String::from("");
        if usr_id.is_some() {
          let usr_model = find_by_id_usr(
            usr_id.unwrap(),
            options,
          ).await?;
          if let Some(usr_model) = usr_model {
            usr_lbl = usr_model.lbl;
          } else {
            usr_id = None;
          }
        }
        if let Some(usr_id) = usr_id {
          sql_values += ",?";
          args.push(usr_id.into());
        } else {
          sql_values += ",default";
        }
        sql_values += ",?";
        args.push(usr_lbl.into());
      } else if input.create_usr_id.is_none_or(|s| s.is_empty()) {
        sql_values += ",default";
        sql_values += ",default";
      } else {
        let mut usr_id = input.create_usr_id;
        let mut usr_lbl = String::from("");
        let usr_model = find_by_id_usr(
          usr_id.unwrap(),
          options,
        ).await?;
        if let Some(usr_model) = usr_model {
          usr_lbl = usr_model.lbl;
        } else {
          usr_id = None;
        }
        if let Some(usr_id) = usr_id {
          sql_values += ",?";
          args.push(usr_id.into());
        } else {
          sql_values += ",default";
        }
        sql_values += ",?";
        args.push(usr_lbl.into());
      }
    } else {
      if let Some(create_usr_id) = input.create_usr_id {
        sql_values += ",?";
        args.push(create_usr_id.into());
      } else {
        sql_values += ",default";
      }
      if let Some(create_usr_id_lbl) = input.create_usr_id_lbl {
        sql_values += ",?";
        args.push(create_usr_id_lbl.into());
      } else {
        sql_values += ",default";
      }
    }
    
    if let Some(update_usr_id) = input.update_usr_id {
      sql_values += ",?";
      args.push(update_usr_id.into());
    } else {
      sql_values += ",default";
    }
    
    if let Some(update_usr_id_lbl) = input.update_usr_id_lbl {
      sql_values += ",?";
      args.push(update_usr_id_lbl.into());
    } else {
      sql_values += ",default";
    }
    
    if let Some(tenant_id) = input.tenant_id {
      sql_values += ",?";
      args.push(tenant_id.into());
    } else if let Some(tenant_id) = get_auth_tenant_id() {
      sql_values += ",?";
      args.push(tenant_id.into());
    } else {
      sql_values += ",default";
    }
    // 定时任务
    if let Some(cron_job_id) = input.cron_job_id {
      sql_values += ",?";
      args.push(cron_job_id.into());
    } else {
      sql_values += ",default";
    }
    // 执行状态
    if let Some(exec_state) = input.exec_state {
      sql_values += ",?";
      args.push(exec_state.into());
    } else {
      sql_values += ",default";
    }
    // 执行结果
    if let Some(exec_result) = input.exec_result {
      sql_values += ",?";
      args.push(exec_result.into());
    } else {
      sql_values += ",default";
    }
    // 开始时间
    if let Some(begin_time) = input.begin_time {
      sql_values += ",?";
      args.push(begin_time.into());
    } else if input.begin_time_save_null == Some(true) {
      sql_values += ",null";
    } else {
      sql_values += ",default";
    }
    // 结束时间
    if let Some(end_time) = input.end_time {
      sql_values += ",?";
      args.push(end_time.into());
    } else if input.end_time_save_null == Some(true) {
      sql_values += ",null";
    } else {
      sql_values += ",default";
    }
    // 备注
    if let Some(rem) = input.rem {
      sql_values += ",?";
      args.push(rem.into());
    } else {
      sql_values += ",default";
    }
    
    sql_values.push(')');
    if i < inputs2_len - 1 {
      sql_values.push(',');
    }
    
  }
  
  let sql = format!("insert into {table} ({sql_fields}) values {sql_values}");
  
  let args: Vec<_> = args.into();
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_cron_job_log(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_cron_job_log
/// 创建定时任务日志并返回
#[allow(dead_code)]
pub async fn create_return_cron_job_log(
  #[allow(unused_mut)]
  mut input: CronJobLogInput,
  options: Option<Options>,
) -> Result<CronJobLogModel> {
  
  let id = create_cron_job_log(
    input.clone(),
    options,
  ).await?;
  
  let model_cron_job_log = find_by_id_cron_job_log(
    id,
    options,
  ).await?;
  
  let model_cron_job_log = match model_cron_job_log {
    Some(model) => model,
    None => {
      let err_msg = "create_return_cron_job_log: model_cron_job_log.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_cron_job_log)
}

// MARK: create_cron_job_log
/// 创建定时任务日志
#[allow(dead_code)]
pub async fn create_cron_job_log(
  #[allow(unused_mut)]
  mut input: CronJobLogInput,
  options: Option<Options>,
) -> Result<CronJobLogId> {
  
  let table = get_table_name_cron_job_log();
  let method = "create_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" input: {input:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let ids = _creates(
    vec![input],
    options,
  ).await?;
  
  if ids.is_empty() {
    return Err(eyre!("_creates: Create failed in dao: {table}"));
  }
  let id = ids[0].clone();
  
  Ok(id)
}

// MARK: update_tenant_by_id_cron_job_log
/// 定时任务日志根据id修改租户id
pub async fn update_tenant_by_id_cron_job_log(
  id: CronJobLogId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_cron_job_log();
  let method = "update_tenant_by_id_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    msg += &format!(" tenant_id: {tenant_id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut args = QueryArgs::new();
  
  args.push(tenant_id.into());
  args.push(id.into());
  
  let sql = format!("update {table} set tenant_id=? where id=?");
  
  let args: Vec<_> = args.into();
  
  let num = execute(
    sql,
    args,
    options,
  ).await?;
  
  Ok(num)
}

// MARK: sync_usr_lbl_by_usr_id_cron_job_log
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_cron_job_log(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_cron_job_log();
  let method = "sync_usr_lbl_by_usr_id_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" usr_id: {usr_id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if usr_id.is_empty() {
    return Ok(0);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let usr_model = find_by_id_usr(
    usr_id,
    options,
  ).await?;
  
  let Some(usr_model) = usr_model else {
    return Ok(0);
  };
  
  let usr_lbl = usr_model.lbl;
  let mut sql_fields = String::with_capacity(540);
  let mut where_querys = Vec::with_capacity(3);
  let mut args = QueryArgs::new();
  
  sql_fields += "create_usr_id_lbl=case when create_usr_id=? then ? else create_usr_id_lbl end,";
  args.push(usr_id.into());
  args.push(usr_lbl.clone().into());
  where_querys.push("create_usr_id=?");
  
  sql_fields += "update_usr_id_lbl=case when update_usr_id=? then ? else update_usr_id_lbl end,";
  args.push(usr_id.into());
  args.push(usr_lbl.clone().into());
  where_querys.push("update_usr_id=?");
  
  sql_fields += "delete_usr_id_lbl=case when delete_usr_id=? then ? else delete_usr_id_lbl end,";
  args.push(usr_id.into());
  args.push(usr_lbl.clone().into());
  where_querys.push("delete_usr_id=?");
  
  if sql_fields.ends_with(',') {
    sql_fields.pop();
  }
  
  args.push(usr_id.into());
  args.push(usr_id.into());
  args.push(usr_id.into());
  let where_query = where_querys.join(" or ");
  
  let sql = format!("update {table} set {sql_fields} where {where_query}");
  
  let args: Vec<_> = args.into();
  
  let num = execute(
    sql,
    args,
    options,
  ).await?;
  
  Ok(num)
}

// MARK: update_by_id_cron_job_log
/// 根据 id 修改定时任务日志
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_cron_job_log(
  id: CronJobLogId,
  mut input: CronJobLogInput,
  options: Option<Options>,
) -> Result<CronJobLogId> {
  
  let table = get_table_name_cron_job_log();
  let method = "update_by_id_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  let is_creating = get_is_creating(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    msg += &format!(" input: {input:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let old_model = find_by_id_cron_job_log(
    id,
    options,
  ).await?;
  
  let old_model = match old_model {
    Some(model) => model,
    None => {
      return Ok(id);
    }
  };
  
  if !is_silent_mode {
    info!(
      "{} {}.{}: {}",
      get_req_id(),
      table,
      method,
      serde_json::to_string(&old_model)?,
    );
  }
  
  {
    let mut input = input.clone();
    input.id = None;
    
    let models = find_by_unique_cron_job_log(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<CronJobLogModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "定时任务日志 重复";
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * 13 + 20) * 3);
  
  let mut field_num: usize = 0;
  
  if let Some(tenant_id) = input.tenant_id {
    field_num += 1;
    sql_fields += "tenant_id=?,";
    args.push(tenant_id.into());
  }
  // 定时任务
  if let Some(cron_job_id) = input.cron_job_id {
    field_num += 1;
    sql_fields += "cron_job_id=?,";
    args.push(cron_job_id.into());
  }
  // 执行状态
  if let Some(exec_state) = input.exec_state {
    field_num += 1;
    sql_fields += "exec_state=?,";
    args.push(exec_state.into());
  }
  // 执行结果
  if let Some(exec_result) = input.exec_result.clone() {
    field_num += 1;
    sql_fields += "exec_result=?,";
    args.push(exec_result.into());
  }
  // 开始时间
  if let Some(begin_time) = input.begin_time {
    field_num += 1;
    sql_fields += "begin_time=?,";
    args.push(begin_time.into());
  } else if input.begin_time_save_null == Some(true) {
    field_num += 1;
    sql_fields += "begin_time=null,";
  }
  // 结束时间
  if let Some(end_time) = input.end_time {
    field_num += 1;
    sql_fields += "end_time=?,";
    args.push(end_time.into());
  } else if input.end_time_save_null == Some(true) {
    field_num += 1;
    sql_fields += "end_time=null,";
  }
  // 备注
  if let Some(rem) = input.rem.clone() {
    field_num += 1;
    sql_fields += "rem=?,";
    args.push(rem.into());
  }
  
  if field_num > 0 {
    if !is_silent_mode && !is_creating {
      if input.update_usr_id.is_none() {
        let mut usr_id = get_auth_id();
        let mut usr_id_lbl = String::from("");
        if usr_id.is_some() {
          let usr_model = find_by_id_usr(
            usr_id.unwrap(),
            options,
          ).await?;
          if let Some(usr_model) = usr_model {
            usr_id_lbl = usr_model.lbl;
          } else {
            usr_id = None;
          }
        }
        if let Some(usr_id) = usr_id {
          sql_fields += "update_usr_id=?,";
          args.push(usr_id.into());
        }
        if !usr_id_lbl.is_empty() {
          sql_fields += "update_usr_id_lbl=?,";
          args.push(usr_id_lbl.into());
        }
      } else if input.update_usr_id.is_some_and(
        |s| !s.is_empty()
      ) {
        let mut usr_id = input.update_usr_id;
        let mut usr_id_lbl = String::from("");
        if usr_id.is_some() {
          let usr_model = find_by_id_usr(
            usr_id.unwrap(),
            options,
          ).await?;
          if let Some(usr_model) = usr_model {
            usr_id_lbl = usr_model.lbl;
          } else {
            usr_id = None;
          }
        }
        if let Some(usr_id) = usr_id {
          sql_fields += "update_usr_id=?,";
          args.push(usr_id.into());
          sql_fields += "update_usr_id_lbl=?,";
          args.push(usr_id_lbl.into());
        }
      }
    } else {
      if input.update_usr_id.is_some_and(
        |s| !s.is_empty()
      ) {
        let usr_id = input.update_usr_id;
        if let Some(usr_id) = usr_id {
          sql_fields += "update_usr_id=?,";
          args.push(usr_id.into());
        }
      }
      if let Some(update_usr_id_lbl) = input.update_usr_id_lbl {
        sql_fields += "update_usr_id_lbl=?,";
        args.push(update_usr_id_lbl.into());
      }
    }
    if !is_silent_mode && !is_creating {
      if let Some(update_time) = input.update_time {
        sql_fields += "update_time=?,";
        args.push(update_time.into());
      } else {
        sql_fields += "update_time=?,";
        args.push(get_now().into());
      }
    } else if let Some(update_time) = input.update_time {
      sql_fields += "update_time=?,";
      args.push(update_time.into());
    }
    
    if sql_fields.ends_with(',') {
      sql_fields.pop();
    }
    
    let sql_where = "id=?";
    args.push(id.into());
    
    let sql = format!("update {table} set {sql_fields} where {sql_where} limit 1");
    
    let args: Vec<_> = args.into();
    
    execute(
      sql,
      args,
      options,
    ).await?;
    
  }
  
  Ok(id)
}

// MARK: update_by_id_return_cron_job_log
/// 根据 id 更新定时任务日志, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_cron_job_log(
  id: CronJobLogId,
  input: CronJobLogInput,
  options: Option<Options>,
) -> Result<CronJobLogModel> {
  
  update_by_id_cron_job_log(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_cron_job_log(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "定时任务日志 update_by_id_return_cron_job_log id: {id}",
    )),
  }
}

// MARK: delete_by_ids_cron_job_log
/// 根据 ids 删除定时任务日志
#[allow(unused_variables)]
pub async fn delete_by_ids_cron_job_log(
  ids: Vec<CronJobLogId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_cron_job_log();
  let method = "delete_by_ids_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  let is_creating = get_is_creating(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }
  
  if ids.len() as u64 > MAX_SAFE_INTEGER {
    return Err(eyre!("ids.len(): {} > MAX_SAFE_INTEGER", ids.len()));
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let old_models = find_by_ids_cron_job_log(
    ids.clone(),
    options,
  ).await?;
  
  let mut num = 0;
  for old_model in old_models {
    
    let id = old_model.id;
    
    if !is_silent_mode {
      info!(
        "{} {}.{}: {}",
        get_req_id(),
        table,
        method,
        serde_json::to_string(&old_model)?,
      );
    }
    
    let mut args = QueryArgs::new();
    
    let mut sql_fields = String::with_capacity(90);
    sql_fields.push_str("is_deleted=1,");
    let mut usr_id = get_auth_id();
    let mut usr_lbl = String::from("");
    if usr_id.is_some() {
      let usr_model = find_by_id_usr(
        usr_id.unwrap(),
        options,
      ).await?;
      if let Some(usr_model) = usr_model {
        usr_lbl = usr_model.lbl;
      } else {
        usr_id = None;
      }
    }
    
    if !is_silent_mode && !is_creating && let Some(usr_id) = usr_id {
      sql_fields.push_str("delete_usr_id=?,");
      args.push(usr_id.into());
    }
    
    if !is_silent_mode && !is_creating {
      sql_fields.push_str("delete_usr_id_lbl=?,");
      args.push(usr_lbl.into());
    }
    
    if !is_silent_mode && !is_creating {
      sql_fields.push_str("delete_time=?,");
      args.push(get_now().into());
    }
    
    if sql_fields.ends_with(',') {
      sql_fields.pop();
    }
    
    let sql = format!("update {table} set {sql_fields} where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
  }
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}

// MARK: revert_by_ids_cron_job_log
/// 根据 ids 还原定时任务日志
pub async fn revert_by_ids_cron_job_log(
  ids: Vec<CronJobLogId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_cron_job_log();
  let method = "revert_by_ids_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_deleted=0 where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    let mut old_model = find_one_cron_job_log(
      CronJobLogSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_cron_job_log(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: CronJobLogInput = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_cron_job_log(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<CronJobLogModel> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {
        let err_msg = "定时任务日志 重复";
        return Err(eyre!(err_msg));
      }
    }
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
    
  }
  
  Ok(num)
}

// MARK: force_delete_by_ids_cron_job_log
/// 根据 ids 彻底删除定时任务日志
#[allow(unused_variables)]
pub async fn force_delete_by_ids_cron_job_log(
  ids: Vec<CronJobLogId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_cron_job_log();
  let method = "force_delete_by_ids_cron_job_log";
  
  let is_debug = get_is_debug(options.as_ref());
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    
    let old_model = find_one_cron_job_log(
      Some(CronJobLogSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }),
      None,
      options,
    ).await?;
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    if !is_silent_mode {
      info!(
        "{} {}.{}: {}",
        get_req_id(),
        table,
        method,
        serde_json::to_string(&old_model)?,
      );
    }
    
    let mut args = QueryArgs::new();
    
    let sql = format!("delete from {table} where id=? and is_deleted=1 limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
  }
  
  Ok(num)
}

// MARK: validate_option_cron_job_log
/// 校验定时任务日志是否存在
#[allow(dead_code)]
pub async fn validate_option_cron_job_log(
  model: Option<CronJobLogModel>,
) -> Result<CronJobLogModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("定时任务日志不存在");
      error!(
        "{req_id} {err_msg}",
        req_id = get_req_id(),
      );
      return Err(eyre!(
        ServiceException {
          message: err_msg,
          trace: true,
          ..Default::default()
        },
      ));
    },
  };
  
  Ok(model)
}

// MARK: validate_cron_job_log
/// 校验定时任务日志增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_cron_job_log(
  input: &CronJobLogInput,
  mode: ValidateMode,
) -> Result<()> {
  
  use crate::common::validators::required::required;
  use crate::common::validators::chars_max_length::chars_max_length;
  
  // 新增时校验必填
  if mode == ValidateMode::Create {
  
    // 定时任务
    required(
      input.cron_job_id.filter(|v| !v.is_empty()).is_none(),
      "定时任务",
    )?;
  
    // 执行状态
    required(
      input.exec_state.is_none(),
      "执行状态",
    )?;
  }
  
  // 备注
  chars_max_length(
    input.rem.clone(),
    100,
    "备注",
  )?;
  
  Ok(())
}
