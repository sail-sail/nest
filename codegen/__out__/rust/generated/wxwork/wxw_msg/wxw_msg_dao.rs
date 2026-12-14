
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

use super::wxw_msg_model::*;

use crate::base::tenant::tenant_model::TenantId;
#[allow(unused_imports)]
use crate::wxwork::wxw_app::wxw_app_model::WxwAppId;
#[allow(unused_imports)]
use crate::base::usr::usr_model::UsrId;

use crate::base::usr::usr_dao::find_by_id_usr;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&WxwMsgSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);
  
  let mut where_query = String::with_capacity(80 * 16 * 6);
  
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
  // 企微应用
  {
    if let Some(wxw_app_id) = search.and_then(|item| item.wxw_app_id.as_deref()) {
      let arg = {
        if wxw_app_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(wxw_app_id.len());
          for item in wxw_app_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.wxw_app_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let wxw_app_id_is_null: bool = match search {
      Some(item) => item.wxw_app_id_is_null.unwrap_or(false),
      None => false,
    };
    if wxw_app_id_is_null {
      where_query.push_str(" and t.wxw_app_id is null");
    }
  }
  {
    let wxw_app_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.wxw_app_id_lbl.clone(),
      None => None,
    };
    if let Some(wxw_app_id_lbl) = wxw_app_id_lbl {
      let arg = {
        if wxw_app_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(wxw_app_id_lbl.len());
          for item in wxw_app_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and wxw_app_id_lbl.lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let wxw_app_id_lbl_like = match search {
      Some(item) => item.wxw_app_id_lbl_like.clone(),
      None => None,
    };
    if let Some(wxw_app_id_lbl_like) = wxw_app_id_lbl_like {
      where_query.push_str(" and wxw_app_id_lbl.lbl like ?");
      args.push(format!("%{}%", sql_like(&wxw_app_id_lbl_like)).into());
    }
  }
  // 发送状态
  {
    let errcode: Option<Vec<String>> = match search {
      Some(item) => item.errcode.clone(),
      None => None,
    };
    if let Some(errcode) = errcode {
      let arg = {
        if errcode.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(errcode.len());
          for item in errcode {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.errcode in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  // 成员ID
  {
    let touser = match search {
      Some(item) => item.touser.clone(),
      None => None,
    };
    if let Some(touser) = touser {
      where_query.push_str(" and t.touser=?");
      args.push(touser.into());
    }
    let touser_like = match search {
      Some(item) => item.touser_like.clone(),
      None => None,
    };
    if let Some(touser_like) = touser_like && !touser_like.is_empty() {
      where_query.push_str(" and t.touser like ?");
      args.push(format!("%{}%", sql_like(&touser_like)).into());
    }
  }
  // 标题
  {
    let title = match search {
      Some(item) => item.title.clone(),
      None => None,
    };
    if let Some(title) = title {
      where_query.push_str(" and t.title=?");
      args.push(title.into());
    }
    let title_like = match search {
      Some(item) => item.title_like.clone(),
      None => None,
    };
    if let Some(title_like) = title_like && !title_like.is_empty() {
      where_query.push_str(" and t.title like ?");
      args.push(format!("%{}%", sql_like(&title_like)).into());
    }
  }
  // 描述
  {
    let description = match search {
      Some(item) => item.description.clone(),
      None => None,
    };
    if let Some(description) = description {
      where_query.push_str(" and t.description=?");
      args.push(description.into());
    }
    let description_like = match search {
      Some(item) => item.description_like.clone(),
      None => None,
    };
    if let Some(description_like) = description_like && !description_like.is_empty() {
      where_query.push_str(" and t.description like ?");
      args.push(format!("%{}%", sql_like(&description_like)).into());
    }
  }
  // 链接
  {
    let url = match search {
      Some(item) => item.url.clone(),
      None => None,
    };
    if let Some(url) = url {
      where_query.push_str(" and t.url=?");
      args.push(url.into());
    }
    let url_like = match search {
      Some(item) => item.url_like.clone(),
      None => None,
    };
    if let Some(url_like) = url_like && !url_like.is_empty() {
      where_query.push_str(" and t.url like ?");
      args.push(format!("%{}%", sql_like(&url_like)).into());
    }
  }
  // 按钮文字
  {
    let btntxt = match search {
      Some(item) => item.btntxt.clone(),
      None => None,
    };
    if let Some(btntxt) = btntxt {
      where_query.push_str(" and t.btntxt=?");
      args.push(btntxt.into());
    }
    let btntxt_like = match search {
      Some(item) => item.btntxt_like.clone(),
      None => None,
    };
    if let Some(btntxt_like) = btntxt_like && !btntxt_like.is_empty() {
      where_query.push_str(" and t.btntxt like ?");
      args.push(format!("%{}%", sql_like(&btntxt_like)).into());
    }
  }
  // 发送时间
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
  // 错误信息
  {
    let errmsg = match search {
      Some(item) => item.errmsg.clone(),
      None => None,
    };
    if let Some(errmsg) = errmsg {
      where_query.push_str(" and t.errmsg=?");
      args.push(errmsg.into());
    }
    let errmsg_like = match search {
      Some(item) => item.errmsg_like.clone(),
      None => None,
    };
    if let Some(errmsg_like) = errmsg_like && !errmsg_like.is_empty() {
      where_query.push_str(" and t.errmsg like ?");
      args.push(format!("%{}%", sql_like(&errmsg_like)).into());
    }
  }
  // 消息ID
  {
    let msgid = match search {
      Some(item) => item.msgid.clone(),
      None => None,
    };
    if let Some(msgid) = msgid {
      where_query.push_str(" and t.msgid=?");
      args.push(msgid.into());
    }
    let msgid_like = match search {
      Some(item) => item.msgid_like.clone(),
      None => None,
    };
    if let Some(msgid_like) = msgid_like && !msgid_like.is_empty() {
      where_query.push_str(" and t.msgid like ?");
      args.push(format!("%{}%", sql_like(&msgid_like)).into());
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
  search: Option<&WxwMsgSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"wxwork_wxw_msg t
  left join wxwork_wxw_app wxw_app_id_lbl on wxw_app_id_lbl.id=t.wxw_app_id"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_wxw_msg
/// 根据搜索条件和分页查找企微消息列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_wxw_msg(
  search: Option<WxwMsgSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_all_wxw_msg";
  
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
  // 企微应用
  if let Some(search) = &search && let Some(wxw_app_id) = &search.wxw_app_id {
    let len = wxw_app_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.wxw_app_id.length > {ids_limit}"));
    }
  }
  // 发送状态
  if let Some(search) = &search && let Some(errcode) = &search.errcode {
    let len = errcode.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.errcode.length > {ids_limit}"));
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
  ,wxw_app_id_lbl.lbl wxw_app_id_lbl
  from {from_query} where {where_query} group by t.id{order_by_query}) f {page_query}"#);
  
  let args = args.into();
  
  let mut res: Vec<WxwMsgModel> = query(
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
    "wxw_msg_errcode",
  ]).await?;
  let [
    errcode_dict,
  ]: [Vec<_>; 1] = dict_vec
    .try_into()
    .map_err(|err| eyre!("{:#?}", err))?;
  
  #[allow(unused_variables)]
  for model in &mut res {
    
    // 发送状态
    model.errcode_lbl = {
      errcode_dict
        .iter()
        .find(|item| item.val == model.errcode.as_str())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.errcode.clone())
    };
    
  }
  
  Ok(res)
}

// MARK: find_count_wxw_msg
/// 根据条件查找企微消息总数
pub async fn find_count_wxw_msg(
  search: Option<WxwMsgSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_count_wxw_msg";
  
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
  // 企微应用
  if let Some(search) = &search && search.wxw_app_id.is_some() {
    let len = search.wxw_app_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.wxw_app_id.length > {ids_limit}"));
    }
  }
  // 发送状态
  if let Some(search) = &search && search.errcode.is_some() {
    let len = search.errcode.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.errcode.length > {ids_limit}"));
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

// MARK: get_field_comments_wxw_msg
/// 获取企微消息字段注释
#[allow(unused_mut)]
pub fn get_field_comments_wxw_msg(
  _options: Option<Options>,
) -> Result<WxwMsgFieldComment> {
  
  let mut field_comments = WxwMsgFieldComment {
    id: "ID".into(),
    wxw_app_id: "企微应用".into(),
    wxw_app_id_lbl: "企微应用".into(),
    errcode: "发送状态".into(),
    errcode_lbl: "发送状态".into(),
    touser: "成员ID".into(),
    title: "标题".into(),
    description: "描述".into(),
    btntxt: "按钮文字".into(),
    create_time: "发送时间".into(),
    create_time_lbl: "发送时间".into(),
    errmsg: "错误信息".into(),
  };
  Ok(field_comments)
}

// MARK: find_one_ok_wxw_msg
/// 根据条件查找第一个企微消息, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_wxw_msg(
  search: Option<WxwMsgSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<WxwMsgModel> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_one_ok_wxw_msg";
  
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
  
  let wxw_msg_model = find_one_wxw_msg(
    search,
    sort,
    options,
  ).await?;
  
  let Some(wxw_msg_model) = wxw_msg_model else {
    let err_msg = "此 企微消息 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(wxw_msg_model)
}

// MARK: find_one_wxw_msg
/// 根据条件查找第一个企微消息
#[allow(dead_code)]
pub async fn find_one_wxw_msg(
  search: Option<WxwMsgSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<WxwMsgModel>> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_one_wxw_msg";
  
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
  
  let res = find_all_wxw_msg(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<WxwMsgModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_wxw_msg
/// 根据 id 查找企微消息, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_wxw_msg(
  id: WxwMsgId,
  options: Option<Options>,
) -> Result<WxwMsgModel> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_by_id_ok_wxw_msg";
  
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
  
  let wxw_msg_model = find_by_id_wxw_msg(
    id,
    options,
  ).await?;
  
  let Some(wxw_msg_model) = wxw_msg_model else {
    let err_msg = String::from("此 企微消息 已被删除");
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
  
  Ok(wxw_msg_model)
}

// MARK: find_by_id_wxw_msg
/// 根据 id 查找企微消息
pub async fn find_by_id_wxw_msg(
  id: WxwMsgId,
  options: Option<Options>,
) -> Result<Option<WxwMsgModel>> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_by_id_wxw_msg";
  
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
  
  let search = WxwMsgSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let wxw_msg_model = find_one_wxw_msg(
    search,
    None,
    options,
  ).await?;
  
  Ok(wxw_msg_model)
}

// MARK: find_by_ids_ok_wxw_msg
/// 根据 ids 查找企微消息, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_wxw_msg(
  ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_by_ids_ok_wxw_msg";
  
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
  
  let wxw_msg_models = find_by_ids_wxw_msg(
    ids.clone(),
    options,
  ).await?;
  
  if wxw_msg_models.len() != len {
    let err_msg = String::from("此 企微消息 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut wxw_msg_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = wxw_msg_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      wxw_msg_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 企微消息 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(wxw_msg_models_res)
}

// MARK: find_by_ids_wxw_msg
/// 根据 ids 查找企微消息
#[allow(dead_code)]
pub async fn find_by_ids_wxw_msg(
  ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_by_ids_wxw_msg";
  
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
  
  let search = WxwMsgSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let wxw_msg_models = find_all_wxw_msg(
    search,
    None,
    None,
    options,
  ).await?;
  
  let wxw_msg_models = ids
    .into_iter()
    .filter_map(|id| {
      wxw_msg_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<WxwMsgModel>>();
  
  Ok(wxw_msg_models)
}

// MARK: exists_wxw_msg
/// 根据搜索条件判断企微消息是否存在
#[allow(dead_code)]
pub async fn exists_wxw_msg(
  search: Option<WxwMsgSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxw_msg();
  let method = "exists_wxw_msg";
  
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
  // 企微应用
  if let Some(search) = &search && let Some(wxw_app_id) = &search.wxw_app_id {
    let len = wxw_app_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.wxw_app_id.length > {ids_limit}"));
    }
  }
  // 发送状态
  if let Some(search) = &search && let Some(errcode) = &search.errcode {
    let len = errcode.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.errcode.length > {ids_limit}"));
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

// MARK: exists_by_id_wxw_msg
/// 根据 id 判断企微消息是否存在
#[allow(dead_code)]
pub async fn exists_by_id_wxw_msg(
  id: WxwMsgId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxw_msg();
  let method = "exists_by_id_wxw_msg";
  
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
  
  let search = WxwMsgSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_wxw_msg(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_wxw_msg
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_wxw_msg(
  search: WxwMsgSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let table = get_table_name_wxw_msg();
  let method = "find_by_unique_wxw_msg";
  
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
    let model = find_by_id_wxw_msg(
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
  input: &WxwMsgInput,
  model: &WxwMsgModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  false
}

// MARK: check_by_unique_wxw_msg
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_wxw_msg(
  input: WxwMsgInput,
  model: WxwMsgModel,
  options: Option<Options>,
) -> Result<Option<WxwMsgId>> {
  
  let table = get_table_name_wxw_msg();
  let method = "check_by_unique_wxw_msg";
  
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
    let id = update_by_id_wxw_msg(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "企微消息 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_wxw_msg
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_wxw_msg(
  input: WxwMsgInput,
) -> Result<WxwMsgInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  let dict_vec = get_dict(&[
    "wxw_msg_errcode",
  ]).await?;
  
  // 发送状态
  if input.errcode.is_none() {
    let errcode_dict = &dict_vec[0];
    if let Some(errcode_lbl) = input.errcode_lbl.clone() {
      input.errcode = errcode_dict
        .iter()
        .find(|item| {
          item.lbl == errcode_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }
  
  // 企微应用
  if input.wxw_app_id_lbl.is_some()
    && !input.wxw_app_id_lbl.as_ref().unwrap().is_empty()
    && input.wxw_app_id.is_none()
  {
    input.wxw_app_id_lbl = input.wxw_app_id_lbl.map(|item| 
      String::from(item.trim())
    );
    let model = crate::wxwork::wxw_app::wxw_app_dao::find_one_wxw_app(
      crate::wxwork::wxw_app::wxw_app_model::WxwAppSearch {
        lbl: input.wxw_app_id_lbl.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(model) = model {
      input.wxw_app_id = model.id.into();
    }
  } else if
    (input.wxw_app_id_lbl.is_none() || input.wxw_app_id_lbl.as_ref().unwrap().is_empty())
    && input.wxw_app_id.is_some()
  {
    let wxw_app_model = crate::wxwork::wxw_app::wxw_app_dao::find_one_wxw_app(
      crate::wxwork::wxw_app::wxw_app_model::WxwAppSearch {
        id: input.wxw_app_id.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(wxw_app_model) = wxw_app_model {
      input.wxw_app_id_lbl = wxw_app_model.lbl.into();
    }
  }
  
  // 发送状态
  if
    input.errcode_lbl.is_some() && !input.errcode_lbl.as_ref().unwrap().is_empty()
    && input.errcode.is_none()
  {
    let errcode_dict = &dict_vec[0];
    let dict_model = errcode_dict.iter().find(|item| {
      item.lbl == input.errcode_lbl.clone().unwrap_or_default()
    });
    let val = dict_model.map(|item| item.val.to_string());
    if let Some(val) = val {
      input.errcode = val.into();
    }
  } else if
    (input.errcode_lbl.is_none() || input.errcode_lbl.as_ref().unwrap().is_empty())
    && input.errcode.is_some()
  {
    let errcode_dict = &dict_vec[0];
    let dict_model = errcode_dict.iter().find(|item| {
      item.val == input.errcode.clone().unwrap_or_default()
    });
    let lbl = dict_model.map(|item| item.lbl.to_string());
    input.errcode_lbl = lbl;
  }
  
  Ok(input)
}

// MARK: creates_return_wxw_msg
/// 批量创建企微消息并返回
#[allow(dead_code)]
pub async fn creates_return_wxw_msg(
  inputs: Vec<WxwMsgInput>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgModel>> {
  
  let table = get_table_name_wxw_msg();
  let method = "creates_return_wxw_msg";
  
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
  
  let models_wxw_msg = find_by_ids_wxw_msg(
    ids,
    options,
  ).await?;
  
  Ok(models_wxw_msg)
}

// MARK: creates_wxw_msg
/// 批量创建企微消息
pub async fn creates_wxw_msg(
  inputs: Vec<WxwMsgInput>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgId>> {
  
  let table = get_table_name_wxw_msg();
  let method = "creates_wxw_msg";
  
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
pub fn get_unique_keys_wxw_msg(
  input: &WxwMsgInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(0);
  
  let tenant_id: Option<TenantId> = input.tenant_id.or_else(get_auth_tenant_id);
  let tenant_id = tenant_id
    .map(|item| item.as_str().to_owned())
    .unwrap_or_default();
  
  keys
}

/// 批量创建企微消息
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<WxwMsgInput>,
  options: Option<Options>,
) -> Result<Vec<WxwMsgId>> {
  
  let table = get_table_name_wxw_msg();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();
  
  let mut ids2: Vec<WxwMsgId> = vec![];
  let mut inputs2: Vec<WxwMsgInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<WxwMsgId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, WxwMsgId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(WxwMsgId, WxwMsgInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;
    let input = input;
    
    let new_id: WxwMsgId = get_short_uuid().into();
    let unique_keys = get_unique_keys_wxw_msg(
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
          let err_msg = "企微消息 重复";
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
    
    let old_models = find_by_unique_wxw_msg(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<WxwMsgId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_wxw_msg(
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
      update_by_id_wxw_msg(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * 16 * 3 + 60);
  
  sql_fields += "id";
  sql_fields += ",create_time";
  sql_fields += ",update_time";
  sql_fields += ",create_usr_id";
  sql_fields += ",create_usr_id_lbl";
  sql_fields += ",update_usr_id";
  sql_fields += ",update_usr_id_lbl";
  sql_fields += ",tenant_id";
  // 企微应用
  sql_fields += ",wxw_app_id";
  // 发送状态
  sql_fields += ",errcode";
  // 成员ID
  sql_fields += ",touser";
  // 标题
  sql_fields += ",title";
  // 描述
  sql_fields += ",description";
  // 链接
  sql_fields += ",url";
  // 按钮文字
  sql_fields += ",btntxt";
  // 错误信息
  sql_fields += ",errmsg";
  // 消息ID
  sql_fields += ",msgid";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 16 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: WxwMsgId = inputs2_ids[i];
    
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
    // 企微应用
    if let Some(wxw_app_id) = input.wxw_app_id {
      sql_values += ",?";
      args.push(wxw_app_id.into());
    } else {
      sql_values += ",default";
    }
    // 发送状态
    if let Some(errcode) = input.errcode {
      sql_values += ",?";
      args.push(errcode.into());
    } else {
      sql_values += ",default";
    }
    // 成员ID
    if let Some(touser) = input.touser {
      sql_values += ",?";
      args.push(touser.into());
    } else {
      sql_values += ",default";
    }
    // 标题
    if let Some(title) = input.title {
      sql_values += ",?";
      args.push(title.into());
    } else {
      sql_values += ",default";
    }
    // 描述
    if let Some(description) = input.description {
      sql_values += ",?";
      args.push(description.into());
    } else {
      sql_values += ",default";
    }
    // 链接
    if let Some(url) = input.url {
      sql_values += ",?";
      args.push(url.into());
    } else {
      sql_values += ",default";
    }
    // 按钮文字
    if let Some(btntxt) = input.btntxt {
      sql_values += ",?";
      args.push(btntxt.into());
    } else {
      sql_values += ",default";
    }
    // 错误信息
    if let Some(errmsg) = input.errmsg {
      sql_values += ",?";
      args.push(errmsg.into());
    } else {
      sql_values += ",default";
    }
    // 消息ID
    if let Some(msgid) = input.msgid {
      sql_values += ",?";
      args.push(msgid.into());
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
    update_by_id_wxw_msg(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_wxw_msg
/// 创建企微消息并返回
#[allow(dead_code)]
pub async fn create_return_wxw_msg(
  #[allow(unused_mut)]
  mut input: WxwMsgInput,
  options: Option<Options>,
) -> Result<WxwMsgModel> {
  
  let id = create_wxw_msg(
    input.clone(),
    options,
  ).await?;
  
  let model_wxw_msg = find_by_id_wxw_msg(
    id,
    options,
  ).await?;
  
  let model_wxw_msg = match model_wxw_msg {
    Some(model) => model,
    None => {
      let err_msg = "create_return_wxw_msg: model_wxw_msg.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_wxw_msg)
}

// MARK: create_wxw_msg
/// 创建企微消息
#[allow(dead_code)]
pub async fn create_wxw_msg(
  #[allow(unused_mut)]
  mut input: WxwMsgInput,
  options: Option<Options>,
) -> Result<WxwMsgId> {
  
  let table = get_table_name_wxw_msg();
  let method = "create_wxw_msg";
  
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

// MARK: update_tenant_by_id_wxw_msg
/// 企微消息根据id修改租户id
pub async fn update_tenant_by_id_wxw_msg(
  id: WxwMsgId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wxw_msg();
  let method = "update_tenant_by_id_wxw_msg";
  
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

// MARK: sync_usr_lbl_by_usr_id_wxw_msg
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_wxw_msg(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wxw_msg();
  let method = "sync_usr_lbl_by_usr_id_wxw_msg";
  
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

// MARK: update_by_id_wxw_msg
/// 根据 id 修改企微消息
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_wxw_msg(
  id: WxwMsgId,
  mut input: WxwMsgInput,
  options: Option<Options>,
) -> Result<WxwMsgId> {
  
  let table = get_table_name_wxw_msg();
  let method = "update_by_id_wxw_msg";
  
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
  
  let old_model = find_by_id_wxw_msg(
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
    
    let models = find_by_unique_wxw_msg(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<WxwMsgModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "企微消息 重复";
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * 16 + 20) * 3);
  
  let mut field_num: usize = 0;
  
  if let Some(tenant_id) = input.tenant_id {
    field_num += 1;
    sql_fields += "tenant_id=?,";
    args.push(tenant_id.into());
  }
  // 企微应用
  if let Some(wxw_app_id) = input.wxw_app_id {
    field_num += 1;
    sql_fields += "wxw_app_id=?,";
    args.push(wxw_app_id.into());
  }
  // 发送状态
  if let Some(errcode) = input.errcode.clone() {
    field_num += 1;
    sql_fields += "errcode=?,";
    args.push(errcode.into());
  }
  // 成员ID
  if let Some(touser) = input.touser.clone() {
    field_num += 1;
    sql_fields += "touser=?,";
    args.push(touser.into());
  }
  // 标题
  if let Some(title) = input.title.clone() {
    field_num += 1;
    sql_fields += "title=?,";
    args.push(title.into());
  }
  // 描述
  if let Some(description) = input.description.clone() {
    field_num += 1;
    sql_fields += "description=?,";
    args.push(description.into());
  }
  // 链接
  if let Some(url) = input.url.clone() {
    field_num += 1;
    sql_fields += "url=?,";
    args.push(url.into());
  }
  // 按钮文字
  if let Some(btntxt) = input.btntxt.clone() {
    field_num += 1;
    sql_fields += "btntxt=?,";
    args.push(btntxt.into());
  }
  // 错误信息
  if let Some(errmsg) = input.errmsg.clone() {
    field_num += 1;
    sql_fields += "errmsg=?,";
    args.push(errmsg.into());
  }
  // 消息ID
  if let Some(msgid) = input.msgid.clone() {
    field_num += 1;
    sql_fields += "msgid=?,";
    args.push(msgid.into());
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

// MARK: update_by_id_return_wxw_msg
/// 根据 id 更新企微消息, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_wxw_msg(
  id: WxwMsgId,
  input: WxwMsgInput,
  options: Option<Options>,
) -> Result<WxwMsgModel> {
  
  update_by_id_wxw_msg(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_wxw_msg(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "企微消息 update_by_id_return_wxw_msg id: {id}",
    )),
  }
}

// MARK: delete_by_ids_wxw_msg
/// 根据 ids 删除企微消息
#[allow(unused_variables)]
pub async fn delete_by_ids_wxw_msg(
  ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_msg();
  let method = "delete_by_ids_wxw_msg";
  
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
  
  let old_models = find_by_ids_wxw_msg(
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

// MARK: revert_by_ids_wxw_msg
/// 根据 ids 还原企微消息
pub async fn revert_by_ids_wxw_msg(
  ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_msg();
  let method = "revert_by_ids_wxw_msg";
  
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
    
    let mut old_model = find_one_wxw_msg(
      WxwMsgSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_wxw_msg(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: WxwMsgInput = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_wxw_msg(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<WxwMsgModel> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {
        let err_msg = "企微消息 重复";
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

// MARK: force_delete_by_ids_wxw_msg
/// 根据 ids 彻底删除企微消息
#[allow(unused_variables)]
pub async fn force_delete_by_ids_wxw_msg(
  ids: Vec<WxwMsgId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_msg();
  let method = "force_delete_by_ids_wxw_msg";
  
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
    
    let old_model = find_one_wxw_msg(
      Some(WxwMsgSearch {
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

// MARK: validate_option_wxw_msg
/// 校验企微消息是否存在
#[allow(dead_code)]
pub async fn validate_option_wxw_msg(
  model: Option<WxwMsgModel>,
) -> Result<WxwMsgModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("企微消息不存在");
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

// MARK: validate_wxw_msg
/// 校验企微消息增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_wxw_msg(
  input: &WxwMsgInput,
  mode: ValidateMode,
) -> Result<()> {
  
  use crate::common::validators::required::required;
  use crate::common::validators::chars_max_length::chars_max_length;
  
  // 新增时校验必填
  if mode == ValidateMode::Create {
  
    // 企微应用
    required(
      input.wxw_app_id.filter(|v| !v.is_empty()).is_none(),
      "企微应用",
    )?;
  
    // 发送状态
    required(
      input.errcode.is_none(),
      "发送状态",
    )?;
  }
  
  // 发送状态
  chars_max_length(
    input.errcode.clone(),
    5,
    "发送状态",
  )?;
  
  // 成员ID
  chars_max_length(
    input.touser.clone(),
    256,
    "成员ID",
  )?;
  
  // 标题
  chars_max_length(
    input.title.clone(),
    64,
    "标题",
  )?;
  
  // 描述
  chars_max_length(
    input.description.clone(),
    2048,
    "描述",
  )?;
  
  // 按钮文字
  chars_max_length(
    input.btntxt.clone(),
    4,
    "按钮文字",
  )?;
  
  // 错误信息
  chars_max_length(
    input.errmsg.clone(),
    256,
    "错误信息",
  )?;
  
  Ok(())
}
