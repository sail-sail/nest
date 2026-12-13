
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

use crate::common::cache::cache_dao;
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

use super::wxw_app_token_model::*;

use crate::base::tenant::tenant_model::TenantId;
#[allow(unused_imports)]
use crate::wxwork::wxw_app::wxw_app_model::WxwAppId;
#[allow(unused_imports)]
use crate::base::usr::usr_model::UsrId;

use crate::base::usr::usr_dao::find_by_id_usr;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&WxwAppTokenSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);
  
  let mut where_query = String::with_capacity(80 * 21 * 6);
  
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
  // 类型corp和contact
  {
    let r#type = match search {
      Some(item) => item.r#type.clone(),
      None => None,
    };
    if let Some(r#type) = r#type {
      where_query.push_str(" and t.type=?");
      args.push(r#type.into());
    }
    let type_like = match search {
      Some(item) => item.type_like.clone(),
      None => None,
    };
    if let Some(type_like) = type_like && !type_like.is_empty() {
      where_query.push_str(" and t.type like ?");
      args.push(format!("%{}%", sql_like(&type_like)).into());
    }
  }
  // 企业ID
  {
    let corpid = match search {
      Some(item) => item.corpid.clone(),
      None => None,
    };
    if let Some(corpid) = corpid {
      where_query.push_str(" and t.corpid=?");
      args.push(corpid.into());
    }
    let corpid_like = match search {
      Some(item) => item.corpid_like.clone(),
      None => None,
    };
    if let Some(corpid_like) = corpid_like && !corpid_like.is_empty() {
      where_query.push_str(" and t.corpid like ?");
      args.push(format!("%{}%", sql_like(&corpid_like)).into());
    }
  }
  // 密钥
  {
    let corpsecret = match search {
      Some(item) => item.corpsecret.clone(),
      None => None,
    };
    if let Some(corpsecret) = corpsecret {
      where_query.push_str(" and t.corpsecret=?");
      args.push(corpsecret.into());
    }
    let corpsecret_like = match search {
      Some(item) => item.corpsecret_like.clone(),
      None => None,
    };
    if let Some(corpsecret_like) = corpsecret_like && !corpsecret_like.is_empty() {
      where_query.push_str(" and t.corpsecret like ?");
      args.push(format!("%{}%", sql_like(&corpsecret_like)).into());
    }
  }
  // 通讯录密钥
  {
    let contactsecret = match search {
      Some(item) => item.contactsecret.clone(),
      None => None,
    };
    if let Some(contactsecret) = contactsecret {
      where_query.push_str(" and t.contactsecret=?");
      args.push(contactsecret.into());
    }
    let contactsecret_like = match search {
      Some(item) => item.contactsecret_like.clone(),
      None => None,
    };
    if let Some(contactsecret_like) = contactsecret_like && !contactsecret_like.is_empty() {
      where_query.push_str(" and t.contactsecret like ?");
      args.push(format!("%{}%", sql_like(&contactsecret_like)).into());
    }
  }
  // 令牌
  {
    let access_token = match search {
      Some(item) => item.access_token.clone(),
      None => None,
    };
    if let Some(access_token) = access_token {
      where_query.push_str(" and t.access_token=?");
      args.push(access_token.into());
    }
    let access_token_like = match search {
      Some(item) => item.access_token_like.clone(),
      None => None,
    };
    if let Some(access_token_like) = access_token_like && !access_token_like.is_empty() {
      where_query.push_str(" and t.access_token like ?");
      args.push(format!("%{}%", sql_like(&access_token_like)).into());
    }
  }
  // 令牌创建时间
  {
    let mut token_time = match search {
      Some(item) => item.token_time.unwrap_or_default(),
      None => Default::default(),
    };
    let token_time_gt = token_time[0].take();
    let token_time_lt = token_time[1].take();
    if let Some(token_time_gt) = token_time_gt {
      where_query.push_str(" and t.token_time >= ?");
      args.push(token_time_gt.into());
    }
    if let Some(token_time_lt) = token_time_lt {
      where_query.push_str(" and t.token_time <= ?");
      args.push(token_time_lt.into());
    }
  }
  // 令牌超时时间
  {
    let mut expires_in = match search {
      Some(item) => item.expires_in.unwrap_or_default(),
      None => Default::default(),
    };
    let expires_in_gt = expires_in[0].take();
    let expires_in_lt = expires_in[1].take();
    if let Some(expires_in_gt) = expires_in_gt {
      where_query.push_str(" and t.expires_in >= ?");
      args.push(expires_in_gt.into());
    }
    if let Some(expires_in_lt) = expires_in_lt {
      where_query.push_str(" and t.expires_in <= ?");
      args.push(expires_in_lt.into());
    }
  }
  // 企业jsapi_ticket
  {
    let jsapi_ticket = match search {
      Some(item) => item.jsapi_ticket.clone(),
      None => None,
    };
    if let Some(jsapi_ticket) = jsapi_ticket {
      where_query.push_str(" and t.jsapi_ticket=?");
      args.push(jsapi_ticket.into());
    }
    let jsapi_ticket_like = match search {
      Some(item) => item.jsapi_ticket_like.clone(),
      None => None,
    };
    if let Some(jsapi_ticket_like) = jsapi_ticket_like && !jsapi_ticket_like.is_empty() {
      where_query.push_str(" and t.jsapi_ticket like ?");
      args.push(format!("%{}%", sql_like(&jsapi_ticket_like)).into());
    }
  }
  // 企业jsapi_ticket创建时间
  {
    let mut jsapi_ticket_time = match search {
      Some(item) => item.jsapi_ticket_time.unwrap_or_default(),
      None => Default::default(),
    };
    let jsapi_ticket_time_gt = jsapi_ticket_time[0].take();
    let jsapi_ticket_time_lt = jsapi_ticket_time[1].take();
    if let Some(jsapi_ticket_time_gt) = jsapi_ticket_time_gt {
      where_query.push_str(" and t.jsapi_ticket_time >= ?");
      args.push(jsapi_ticket_time_gt.into());
    }
    if let Some(jsapi_ticket_time_lt) = jsapi_ticket_time_lt {
      where_query.push_str(" and t.jsapi_ticket_time <= ?");
      args.push(jsapi_ticket_time_lt.into());
    }
  }
  // 企业jsapi_ticket超时时间
  {
    let mut jsapi_ticket_expires_in = match search {
      Some(item) => item.jsapi_ticket_expires_in.unwrap_or_default(),
      None => Default::default(),
    };
    let jsapi_ticket_expires_in_gt = jsapi_ticket_expires_in[0].take();
    let jsapi_ticket_expires_in_lt = jsapi_ticket_expires_in[1].take();
    if let Some(jsapi_ticket_expires_in_gt) = jsapi_ticket_expires_in_gt {
      where_query.push_str(" and t.jsapi_ticket_expires_in >= ?");
      args.push(jsapi_ticket_expires_in_gt.into());
    }
    if let Some(jsapi_ticket_expires_in_lt) = jsapi_ticket_expires_in_lt {
      where_query.push_str(" and t.jsapi_ticket_expires_in <= ?");
      args.push(jsapi_ticket_expires_in_lt.into());
    }
  }
  // 应用jsapi_ticket
  {
    let jsapi_ticket_agent_config = match search {
      Some(item) => item.jsapi_ticket_agent_config.clone(),
      None => None,
    };
    if let Some(jsapi_ticket_agent_config) = jsapi_ticket_agent_config {
      where_query.push_str(" and t.jsapi_ticket_agent_config=?");
      args.push(jsapi_ticket_agent_config.into());
    }
    let jsapi_ticket_agent_config_like = match search {
      Some(item) => item.jsapi_ticket_agent_config_like.clone(),
      None => None,
    };
    if let Some(jsapi_ticket_agent_config_like) = jsapi_ticket_agent_config_like && !jsapi_ticket_agent_config_like.is_empty() {
      where_query.push_str(" and t.jsapi_ticket_agent_config like ?");
      args.push(format!("%{}%", sql_like(&jsapi_ticket_agent_config_like)).into());
    }
  }
  // 应用jsapi_ticket创建时间
  {
    let mut jsapi_ticket_agent_config_time = match search {
      Some(item) => item.jsapi_ticket_agent_config_time.unwrap_or_default(),
      None => Default::default(),
    };
    let jsapi_ticket_agent_config_time_gt = jsapi_ticket_agent_config_time[0].take();
    let jsapi_ticket_agent_config_time_lt = jsapi_ticket_agent_config_time[1].take();
    if let Some(jsapi_ticket_agent_config_time_gt) = jsapi_ticket_agent_config_time_gt {
      where_query.push_str(" and t.jsapi_ticket_agent_config_time >= ?");
      args.push(jsapi_ticket_agent_config_time_gt.into());
    }
    if let Some(jsapi_ticket_agent_config_time_lt) = jsapi_ticket_agent_config_time_lt {
      where_query.push_str(" and t.jsapi_ticket_agent_config_time <= ?");
      args.push(jsapi_ticket_agent_config_time_lt.into());
    }
  }
  // 应用jsapi_ticket超时时间
  {
    let mut jsapi_ticket_agent_config_expires_in = match search {
      Some(item) => item.jsapi_ticket_agent_config_expires_in.unwrap_or_default(),
      None => Default::default(),
    };
    let jsapi_ticket_agent_config_expires_in_gt = jsapi_ticket_agent_config_expires_in[0].take();
    let jsapi_ticket_agent_config_expires_in_lt = jsapi_ticket_agent_config_expires_in[1].take();
    if let Some(jsapi_ticket_agent_config_expires_in_gt) = jsapi_ticket_agent_config_expires_in_gt {
      where_query.push_str(" and t.jsapi_ticket_agent_config_expires_in >= ?");
      args.push(jsapi_ticket_agent_config_expires_in_gt.into());
    }
    if let Some(jsapi_ticket_agent_config_expires_in_lt) = jsapi_ticket_agent_config_expires_in_lt {
      where_query.push_str(" and t.jsapi_ticket_agent_config_expires_in <= ?");
      args.push(jsapi_ticket_agent_config_expires_in_lt.into());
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
  search: Option<&WxwAppTokenSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"wxwork_wxw_app_token t
  left join wxwork_wxw_app wxw_app_id_lbl on wxw_app_id_lbl.id=t.wxw_app_id"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_wxw_app_token
/// 根据搜索条件和分页查找企微应用接口凭据列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_wxw_app_token(
  search: Option<WxwAppTokenSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxwAppTokenModel>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_all_wxw_app_token";
  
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
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let res = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: Vec<WxwAppTokenModel>;
      let res = serde_json::from_str::<Vec<WxwAppTokenModel>>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = vec![];
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let mut res: Vec<WxwAppTokenModel> = if let Some(res) = res {
    res
  } else {
    let res = query(
      sql,
      args,
      options,
    ).await?;
    if cache_enabled {
      let str = serde_json::to_string(&res)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    res
  };
  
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
  
  #[allow(unused_variables)]
  for model in &mut res {
    
  }
  
  Ok(res)
}

// MARK: find_count_wxw_app_token
/// 根据条件查找企微应用接口凭据总数
pub async fn find_count_wxw_app_token(
  search: Option<WxwAppTokenSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_count_wxw_app_token";
  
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
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let total = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: u64;
      let res = serde_json::from_str::<u64>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = 0;
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let total: u64 = if let Some(total) = total {
    total
  } else {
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
    if cache_enabled {
      let str = serde_json::to_string(&total)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    total
  };
  
  if total > MAX_SAFE_INTEGER {
    return Err(eyre!("total > MAX_SAFE_INTEGER"));
  }
  
  Ok(total)
}

// MARK: get_field_comments_wxw_app_token
/// 获取企微应用接口凭据字段注释
#[allow(unused_mut)]
pub fn get_field_comments_wxw_app_token(
  _options: Option<Options>,
) -> Result<WxwAppTokenFieldComment> {
  
  let mut field_comments = WxwAppTokenFieldComment {
    id: "ID".into(),
    wxw_app_id: "企微应用".into(),
    wxw_app_id_lbl: "企微应用".into(),
    r#type: "类型corp和contact".into(),
    corpid: "企业ID".into(),
    corpsecret: "密钥".into(),
    contactsecret: "通讯录密钥".into(),
    access_token: "令牌".into(),
    token_time: "令牌创建时间".into(),
    token_time_lbl: "令牌创建时间".into(),
    expires_in: "令牌超时时间".into(),
    jsapi_ticket: "企业jsapi_ticket".into(),
    jsapi_ticket_time: "企业jsapi_ticket创建时间".into(),
    jsapi_ticket_time_lbl: "企业jsapi_ticket创建时间".into(),
    jsapi_ticket_expires_in: "企业jsapi_ticket超时时间".into(),
    jsapi_ticket_agent_config: "应用jsapi_ticket".into(),
    jsapi_ticket_agent_config_time: "应用jsapi_ticket创建时间".into(),
    jsapi_ticket_agent_config_time_lbl: "应用jsapi_ticket创建时间".into(),
    jsapi_ticket_agent_config_expires_in: "应用jsapi_ticket超时时间".into(),
  };
  Ok(field_comments)
}

// MARK: find_one_ok_wxw_app_token
/// 根据条件查找第一个企微应用接口凭据, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_wxw_app_token(
  search: Option<WxwAppTokenSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<WxwAppTokenModel> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_one_ok_wxw_app_token";
  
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
  
  let wxw_app_token_model = find_one_wxw_app_token(
    search,
    sort,
    options,
  ).await?;
  
  let Some(wxw_app_token_model) = wxw_app_token_model else {
    let err_msg = "此 企微应用接口凭据 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(wxw_app_token_model)
}

// MARK: find_one_wxw_app_token
/// 根据条件查找第一个企微应用接口凭据
#[allow(dead_code)]
pub async fn find_one_wxw_app_token(
  search: Option<WxwAppTokenSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<WxwAppTokenModel>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_one_wxw_app_token";
  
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
  
  let res = find_all_wxw_app_token(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<WxwAppTokenModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_wxw_app_token
/// 根据 id 查找企微应用接口凭据, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_wxw_app_token(
  id: WxwAppTokenId,
  options: Option<Options>,
) -> Result<WxwAppTokenModel> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_by_id_ok_wxw_app_token";
  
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
  
  let wxw_app_token_model = find_by_id_wxw_app_token(
    id,
    options,
  ).await?;
  
  let Some(wxw_app_token_model) = wxw_app_token_model else {
    let err_msg = String::from("此 企微应用接口凭据 已被删除");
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
  
  Ok(wxw_app_token_model)
}

// MARK: find_by_id_wxw_app_token
/// 根据 id 查找企微应用接口凭据
pub async fn find_by_id_wxw_app_token(
  id: WxwAppTokenId,
  options: Option<Options>,
) -> Result<Option<WxwAppTokenModel>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_by_id_wxw_app_token";
  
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
  
  let search = WxwAppTokenSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let wxw_app_token_model = find_one_wxw_app_token(
    search,
    None,
    options,
  ).await?;
  
  Ok(wxw_app_token_model)
}

// MARK: find_by_ids_ok_wxw_app_token
/// 根据 ids 查找企微应用接口凭据, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_wxw_app_token(
  ids: Vec<WxwAppTokenId>,
  options: Option<Options>,
) -> Result<Vec<WxwAppTokenModel>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_by_ids_ok_wxw_app_token";
  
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
  
  let wxw_app_token_models = find_by_ids_wxw_app_token(
    ids.clone(),
    options,
  ).await?;
  
  if wxw_app_token_models.len() != len {
    let err_msg = String::from("此 企微应用接口凭据 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut wxw_app_token_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = wxw_app_token_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      wxw_app_token_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 企微应用接口凭据 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(wxw_app_token_models_res)
}

// MARK: find_by_ids_wxw_app_token
/// 根据 ids 查找企微应用接口凭据
#[allow(dead_code)]
pub async fn find_by_ids_wxw_app_token(
  ids: Vec<WxwAppTokenId>,
  options: Option<Options>,
) -> Result<Vec<WxwAppTokenModel>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_by_ids_wxw_app_token";
  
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
  
  let search = WxwAppTokenSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let wxw_app_token_models = find_all_wxw_app_token(
    search,
    None,
    None,
    options,
  ).await?;
  
  let wxw_app_token_models = ids
    .into_iter()
    .filter_map(|id| {
      wxw_app_token_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<WxwAppTokenModel>>();
  
  Ok(wxw_app_token_models)
}

// MARK: exists_wxw_app_token
/// 根据搜索条件判断企微应用接口凭据是否存在
#[allow(dead_code)]
pub async fn exists_wxw_app_token(
  search: Option<WxwAppTokenSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxw_app_token();
  let method = "exists_wxw_app_token";
  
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
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let exists_res = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: bool;
      let res = serde_json::from_str::<bool>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = false;
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let exists_res: bool = if let Some(exists_res) = exists_res {
    exists_res
  } else {
    let res: Option<(bool,)> = query_one(
      sql,
      args,
      options,
    ).await?;
    let exists_res = res
      .map(|item| item.0)
      .unwrap_or_default();
    if cache_enabled {
      let str = serde_json::to_string(&exists_res)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    exists_res
  };
  
  Ok(exists_res)
}

// MARK: exists_by_id_wxw_app_token
/// 根据 id 判断企微应用接口凭据是否存在
#[allow(dead_code)]
pub async fn exists_by_id_wxw_app_token(
  id: WxwAppTokenId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxw_app_token();
  let method = "exists_by_id_wxw_app_token";
  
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
  
  let search = WxwAppTokenSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_wxw_app_token(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_wxw_app_token
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_wxw_app_token(
  search: WxwAppTokenSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxwAppTokenModel>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "find_by_unique_wxw_app_token";
  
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
    let model = find_by_id_wxw_app_token(
      id,
      options,
    ).await?;
    return Ok(model.map_or_else(Vec::new, |m| vec![m]));
  }
  
  let mut models: Vec<WxwAppTokenModel> = vec![];
  
  let mut models_tmp = if
    search.wxw_app_id.is_none() ||
    search.r#type.is_none()
  {
    vec![]
  } else {
    let search = WxwAppTokenSearch {
      tenant_id: search.tenant_id,
      wxw_app_id: search.wxw_app_id.clone(),
      r#type: search.r#type.clone(),
      ..Default::default()
    };
    
    find_all_wxw_app_token(
      search.into(),
      None,
      sort.clone(),
      options,
    ).await?
  };
  models.append(&mut models_tmp);
  
  let mut models_tmp = if
    search.access_token.is_none()
  {
    vec![]
  } else {
    let search = WxwAppTokenSearch {
      tenant_id: search.tenant_id,
      access_token: search.access_token.clone(),
      ..Default::default()
    };
    
    find_all_wxw_app_token(
      search.into(),
      None,
      sort.clone(),
      options,
    ).await?
  };
  models.append(&mut models_tmp);
  
  Ok(models)
}

/// 根据唯一约束对比对象是否相等
#[allow(dead_code, unused_variables)]
pub fn equals_by_unique(
  input: &WxwAppTokenInput,
  model: &WxwAppTokenModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  
  if
    input.wxw_app_id.as_ref().is_some() && input.wxw_app_id.as_ref().unwrap() == &model.wxw_app_id &&
    input.r#type.as_ref().is_some() && input.r#type.as_ref().unwrap() == &model.r#type
  {
    return true;
  }
  
  if
    input.access_token.as_ref().is_some() && input.access_token.as_ref().unwrap() == &model.access_token
  {
    return true;
  }
  false
}

// MARK: check_by_unique_wxw_app_token
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_wxw_app_token(
  input: WxwAppTokenInput,
  model: WxwAppTokenModel,
  options: Option<Options>,
) -> Result<Option<WxwAppTokenId>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "check_by_unique_wxw_app_token";
  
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
    let id = update_by_id_wxw_app_token(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "企微应用接口凭据 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_wxw_app_token
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_wxw_app_token(
  input: WxwAppTokenInput,
) -> Result<WxwAppTokenInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  // 令牌创建时间
  if input.token_time.is_none() && let Some(token_time_lbl) = input.token_time_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.token_time = chrono::NaiveDateTime::parse_from_str(token_time_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.token_time.is_none() {
      input.token_time = chrono::NaiveDateTime::parse_from_str(token_time_lbl, "%Y-%m-%d").ok();
    }
    if input.token_time.is_none() {
      let field_comments = get_field_comments_wxw_app_token(
        None,
      )?;
      let column_comment = field_comments.token_time;
      
      let err_msg = "日期格式错误";
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }
  
  // 企业jsapi_ticket创建时间
  if input.jsapi_ticket_time.is_none() && let Some(jsapi_ticket_time_lbl) = input.jsapi_ticket_time_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.jsapi_ticket_time = chrono::NaiveDateTime::parse_from_str(jsapi_ticket_time_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.jsapi_ticket_time.is_none() {
      input.jsapi_ticket_time = chrono::NaiveDateTime::parse_from_str(jsapi_ticket_time_lbl, "%Y-%m-%d").ok();
    }
    if input.jsapi_ticket_time.is_none() {
      let field_comments = get_field_comments_wxw_app_token(
        None,
      )?;
      let column_comment = field_comments.jsapi_ticket_time;
      
      let err_msg = "日期格式错误";
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }
  
  // 应用jsapi_ticket创建时间
  if input.jsapi_ticket_agent_config_time.is_none() && let Some(jsapi_ticket_agent_config_time_lbl) = input.jsapi_ticket_agent_config_time_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.jsapi_ticket_agent_config_time = chrono::NaiveDateTime::parse_from_str(jsapi_ticket_agent_config_time_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.jsapi_ticket_agent_config_time.is_none() {
      input.jsapi_ticket_agent_config_time = chrono::NaiveDateTime::parse_from_str(jsapi_ticket_agent_config_time_lbl, "%Y-%m-%d").ok();
    }
    if input.jsapi_ticket_agent_config_time.is_none() {
      let field_comments = get_field_comments_wxw_app_token(
        None,
      )?;
      let column_comment = field_comments.jsapi_ticket_agent_config_time;
      
      let err_msg = "日期格式错误";
      return Err(eyre!("{column_comment} {err_msg}"));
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
  
  Ok(input)
}

// MARK: creates_return_wxw_app_token
/// 批量创建企微应用接口凭据并返回
#[allow(dead_code)]
pub async fn creates_return_wxw_app_token(
  inputs: Vec<WxwAppTokenInput>,
  options: Option<Options>,
) -> Result<Vec<WxwAppTokenModel>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "creates_return_wxw_app_token";
  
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
  
  let models_wxw_app_token = find_by_ids_wxw_app_token(
    ids,
    options,
  ).await?;
  
  Ok(models_wxw_app_token)
}

// MARK: creates_wxw_app_token
/// 批量创建企微应用接口凭据
pub async fn creates_wxw_app_token(
  inputs: Vec<WxwAppTokenInput>,
  options: Option<Options>,
) -> Result<Vec<WxwAppTokenId>> {
  
  let table = get_table_name_wxw_app_token();
  let method = "creates_wxw_app_token";
  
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
pub fn get_unique_keys_wxw_app_token(
  input: &WxwAppTokenInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(2);
  
  let tenant_id: Option<TenantId> = input.tenant_id.or_else(get_auth_tenant_id);
  let tenant_id = tenant_id
    .map(|item| item.as_str().to_owned())
    .unwrap_or_default();
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(3);
    parts.push(format!("tenant_id={tenant_id}"));
    if let Some(wxw_app_id) = input.wxw_app_id.as_ref() {
      parts.push(format!("wxw_app_id={:?}", wxw_app_id));
    }
    if let Some(r#type) = input.r#type.as_ref() {
      parts.push(format!("type={:?}", r#type));
    }
    if parts.len() == 3 {
      keys.push(parts.join("\u{1}"));
    }
  }
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(2);
    parts.push(format!("tenant_id={tenant_id}"));
    if let Some(access_token) = input.access_token.as_ref() {
      parts.push(format!("access_token={:?}", access_token));
    }
    if parts.len() == 2 {
      keys.push(parts.join("\u{1}"));
    }
  }
  
  keys
}

/// 批量创建企微应用接口凭据
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<WxwAppTokenInput>,
  options: Option<Options>,
) -> Result<Vec<WxwAppTokenId>> {
  
  let table = get_table_name_wxw_app_token();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();
  
  let mut ids2: Vec<WxwAppTokenId> = vec![];
  let mut inputs2: Vec<WxwAppTokenInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<WxwAppTokenId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, WxwAppTokenId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(WxwAppTokenId, WxwAppTokenInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;
    let input = input;
    
    let new_id: WxwAppTokenId = get_short_uuid().into();
    let unique_keys = get_unique_keys_wxw_app_token(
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
          let err_msg = "企微应用接口凭据 重复";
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
    
    let old_models = find_by_unique_wxw_app_token(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<WxwAppTokenId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_wxw_app_token(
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
      update_by_id_wxw_app_token(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * 21 * 3 + 60);
  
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
  // 类型corp和contact
  sql_fields += ",type";
  // 企业ID
  sql_fields += ",corpid";
  // 密钥
  sql_fields += ",corpsecret";
  // 通讯录密钥
  sql_fields += ",contactsecret";
  // 令牌
  sql_fields += ",access_token";
  // 令牌创建时间
  sql_fields += ",token_time";
  // 令牌超时时间
  sql_fields += ",expires_in";
  // 企业jsapi_ticket
  sql_fields += ",jsapi_ticket";
  // 企业jsapi_ticket创建时间
  sql_fields += ",jsapi_ticket_time";
  // 企业jsapi_ticket超时时间
  sql_fields += ",jsapi_ticket_expires_in";
  // 应用jsapi_ticket
  sql_fields += ",jsapi_ticket_agent_config";
  // 应用jsapi_ticket创建时间
  sql_fields += ",jsapi_ticket_agent_config_time";
  // 应用jsapi_ticket超时时间
  sql_fields += ",jsapi_ticket_agent_config_expires_in";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 21 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: WxwAppTokenId = inputs2_ids[i];
    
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
    // 类型corp和contact
    if let Some(r#type) = input.r#type {
      sql_values += ",?";
      args.push(r#type.into());
    } else {
      sql_values += ",default";
    }
    // 企业ID
    if let Some(corpid) = input.corpid {
      sql_values += ",?";
      args.push(corpid.into());
    } else {
      sql_values += ",default";
    }
    // 密钥
    if let Some(corpsecret) = input.corpsecret {
      sql_values += ",?";
      args.push(corpsecret.into());
    } else {
      sql_values += ",default";
    }
    // 通讯录密钥
    if let Some(contactsecret) = input.contactsecret {
      sql_values += ",?";
      args.push(contactsecret.into());
    } else {
      sql_values += ",default";
    }
    // 令牌
    if let Some(access_token) = input.access_token {
      sql_values += ",?";
      args.push(access_token.into());
    } else {
      sql_values += ",default";
    }
    // 令牌创建时间
    if let Some(token_time) = input.token_time {
      sql_values += ",?";
      args.push(token_time.into());
    } else if input.token_time_save_null == Some(true) {
      sql_values += ",null";
    } else {
      sql_values += ",default";
    }
    // 令牌超时时间
    if let Some(expires_in) = input.expires_in {
      sql_values += ",?";
      args.push(expires_in.into());
    } else {
      sql_values += ",default";
    }
    // 企业jsapi_ticket
    if let Some(jsapi_ticket) = input.jsapi_ticket {
      sql_values += ",?";
      args.push(jsapi_ticket.into());
    } else {
      sql_values += ",default";
    }
    // 企业jsapi_ticket创建时间
    if let Some(jsapi_ticket_time) = input.jsapi_ticket_time {
      sql_values += ",?";
      args.push(jsapi_ticket_time.into());
    } else if input.jsapi_ticket_time_save_null == Some(true) {
      sql_values += ",null";
    } else {
      sql_values += ",default";
    }
    // 企业jsapi_ticket超时时间
    if let Some(jsapi_ticket_expires_in) = input.jsapi_ticket_expires_in {
      sql_values += ",?";
      args.push(jsapi_ticket_expires_in.into());
    } else {
      sql_values += ",default";
    }
    // 应用jsapi_ticket
    if let Some(jsapi_ticket_agent_config) = input.jsapi_ticket_agent_config {
      sql_values += ",?";
      args.push(jsapi_ticket_agent_config.into());
    } else {
      sql_values += ",default";
    }
    // 应用jsapi_ticket创建时间
    if let Some(jsapi_ticket_agent_config_time) = input.jsapi_ticket_agent_config_time {
      sql_values += ",?";
      args.push(jsapi_ticket_agent_config_time.into());
    } else if input.jsapi_ticket_agent_config_time_save_null == Some(true) {
      sql_values += ",null";
    } else {
      sql_values += ",default";
    }
    // 应用jsapi_ticket超时时间
    if let Some(jsapi_ticket_agent_config_expires_in) = input.jsapi_ticket_agent_config_expires_in {
      sql_values += ",?";
      args.push(jsapi_ticket_agent_config_expires_in.into());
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
  
  del_cache_wxw_app_token().await?;
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;
  
  del_cache_wxw_app_token().await?;
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_wxw_app_token(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_wxw_app_token
/// 创建企微应用接口凭据并返回
#[allow(dead_code)]
pub async fn create_return_wxw_app_token(
  #[allow(unused_mut)]
  mut input: WxwAppTokenInput,
  options: Option<Options>,
) -> Result<WxwAppTokenModel> {
  
  let id = create_wxw_app_token(
    input.clone(),
    options,
  ).await?;
  
  let model_wxw_app_token = find_by_id_wxw_app_token(
    id,
    options,
  ).await?;
  
  let model_wxw_app_token = match model_wxw_app_token {
    Some(model) => model,
    None => {
      let err_msg = "create_return_wxw_app_token: model_wxw_app_token.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_wxw_app_token)
}

// MARK: create_wxw_app_token
/// 创建企微应用接口凭据
#[allow(dead_code)]
pub async fn create_wxw_app_token(
  #[allow(unused_mut)]
  mut input: WxwAppTokenInput,
  options: Option<Options>,
) -> Result<WxwAppTokenId> {
  
  let table = get_table_name_wxw_app_token();
  let method = "create_wxw_app_token";
  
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

// MARK: update_tenant_by_id_wxw_app_token
/// 企微应用接口凭据根据id修改租户id
pub async fn update_tenant_by_id_wxw_app_token(
  id: WxwAppTokenId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wxw_app_token();
  let method = "update_tenant_by_id_wxw_app_token";
  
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

// MARK: sync_usr_lbl_by_usr_id_wxw_app_token
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_wxw_app_token(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wxw_app_token();
  let method = "sync_usr_lbl_by_usr_id_wxw_app_token";
  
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
  
  if num > 0 {
    del_cache_wxw_app_token().await?;
  }
  
  Ok(num)
}

// MARK: update_by_id_wxw_app_token
/// 根据 id 修改企微应用接口凭据
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_wxw_app_token(
  id: WxwAppTokenId,
  mut input: WxwAppTokenInput,
  options: Option<Options>,
) -> Result<WxwAppTokenId> {
  
  let table = get_table_name_wxw_app_token();
  let method = "update_by_id_wxw_app_token";
  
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
  
  let old_model = find_by_id_wxw_app_token(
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
    
    let models = find_by_unique_wxw_app_token(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<WxwAppTokenModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "企微应用接口凭据 重复";
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * 21 + 20) * 3);
  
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
  // 类型corp和contact
  if let Some(r#type) = input.r#type.clone() {
    field_num += 1;
    sql_fields += "type=?,";
    args.push(r#type.into());
  }
  // 企业ID
  if let Some(corpid) = input.corpid.clone() {
    field_num += 1;
    sql_fields += "corpid=?,";
    args.push(corpid.into());
  }
  // 密钥
  if let Some(corpsecret) = input.corpsecret.clone() {
    field_num += 1;
    sql_fields += "corpsecret=?,";
    args.push(corpsecret.into());
  }
  // 通讯录密钥
  if let Some(contactsecret) = input.contactsecret.clone() {
    field_num += 1;
    sql_fields += "contactsecret=?,";
    args.push(contactsecret.into());
  }
  // 令牌
  if let Some(access_token) = input.access_token.clone() {
    field_num += 1;
    sql_fields += "access_token=?,";
    args.push(access_token.into());
  }
  // 令牌创建时间
  if let Some(token_time) = input.token_time {
    field_num += 1;
    sql_fields += "token_time=?,";
    args.push(token_time.into());
  } else if input.token_time_save_null == Some(true) {
    field_num += 1;
    sql_fields += "token_time=null,";
  }
  // 令牌超时时间
  if let Some(expires_in) = input.expires_in {
    field_num += 1;
    sql_fields += "expires_in=?,";
    args.push(expires_in.into());
  }
  // 企业jsapi_ticket
  if let Some(jsapi_ticket) = input.jsapi_ticket.clone() {
    field_num += 1;
    sql_fields += "jsapi_ticket=?,";
    args.push(jsapi_ticket.into());
  }
  // 企业jsapi_ticket创建时间
  if let Some(jsapi_ticket_time) = input.jsapi_ticket_time {
    field_num += 1;
    sql_fields += "jsapi_ticket_time=?,";
    args.push(jsapi_ticket_time.into());
  } else if input.jsapi_ticket_time_save_null == Some(true) {
    field_num += 1;
    sql_fields += "jsapi_ticket_time=null,";
  }
  // 企业jsapi_ticket超时时间
  if let Some(jsapi_ticket_expires_in) = input.jsapi_ticket_expires_in {
    field_num += 1;
    sql_fields += "jsapi_ticket_expires_in=?,";
    args.push(jsapi_ticket_expires_in.into());
  }
  // 应用jsapi_ticket
  if let Some(jsapi_ticket_agent_config) = input.jsapi_ticket_agent_config.clone() {
    field_num += 1;
    sql_fields += "jsapi_ticket_agent_config=?,";
    args.push(jsapi_ticket_agent_config.into());
  }
  // 应用jsapi_ticket创建时间
  if let Some(jsapi_ticket_agent_config_time) = input.jsapi_ticket_agent_config_time {
    field_num += 1;
    sql_fields += "jsapi_ticket_agent_config_time=?,";
    args.push(jsapi_ticket_agent_config_time.into());
  } else if input.jsapi_ticket_agent_config_time_save_null == Some(true) {
    field_num += 1;
    sql_fields += "jsapi_ticket_agent_config_time=null,";
  }
  // 应用jsapi_ticket超时时间
  if let Some(jsapi_ticket_agent_config_expires_in) = input.jsapi_ticket_agent_config_expires_in {
    field_num += 1;
    sql_fields += "jsapi_ticket_agent_config_expires_in=?,";
    args.push(jsapi_ticket_agent_config_expires_in.into());
  }
  
  if field_num > 0 {
    del_cache_wxw_app_token().await?;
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
    
    del_cache_wxw_app_token().await?;
    
  }
  
  Ok(id)
}

// MARK: update_by_id_return_wxw_app_token
/// 根据 id 更新企微应用接口凭据, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_wxw_app_token(
  id: WxwAppTokenId,
  input: WxwAppTokenInput,
  options: Option<Options>,
) -> Result<WxwAppTokenModel> {
  
  update_by_id_wxw_app_token(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_wxw_app_token(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "企微应用接口凭据 update_by_id_return_wxw_app_token id: {id}",
    )),
  }
}

/// 获取需要清空缓存的表名
#[allow(dead_code)]
fn get_cache_tables() -> Vec<&'static str> {
  let table = get_table_name_wxw_app_token();
  vec![
    table,
    "wxwork_wxw_app",
  ]
}

// MARK: del_cache_wxw_app_token
/// 清空缓存
#[allow(dead_code)]
pub async fn del_cache_wxw_app_token() -> Result<()> {
  
  let cache_key1s = get_cache_tables();
  
  let cache_key1s = cache_key1s
    .into_iter()
    .map(|x|
      format!("dao.sql.{x}")
    )
    .collect::<Vec<String>>();
  
  let cache_key1s_str = cache_key1s
    .iter()
    .map(|item| item.as_str())
    .collect::<Vec<&str>>();
  
  del_caches(
    cache_key1s_str.as_slice(),
  ).await?;
  
  Ok(())
}

// MARK: delete_by_ids_wxw_app_token
/// 根据 ids 删除企微应用接口凭据
#[allow(unused_variables)]
pub async fn delete_by_ids_wxw_app_token(
  ids: Vec<WxwAppTokenId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app_token();
  let method = "delete_by_ids_wxw_app_token";
  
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
  
  del_cache_wxw_app_token().await?;
  
  let old_models = find_by_ids_wxw_app_token(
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
  
  del_cache_wxw_app_token().await?;
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}

// MARK: revert_by_ids_wxw_app_token
/// 根据 ids 还原企微应用接口凭据
pub async fn revert_by_ids_wxw_app_token(
  ids: Vec<WxwAppTokenId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app_token();
  let method = "revert_by_ids_wxw_app_token";
  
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
  
  del_cache_wxw_app_token().await?;
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_deleted=0 where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    let mut old_model = find_one_wxw_app_token(
      WxwAppTokenSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_wxw_app_token(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: WxwAppTokenInput = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_wxw_app_token(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<WxwAppTokenModel> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {
        let err_msg = "企微应用接口凭据 重复";
        return Err(eyre!(err_msg));
      }
    }
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
    
  }
  
  del_cache_wxw_app_token().await?;
  
  Ok(num)
}

// MARK: force_delete_by_ids_wxw_app_token
/// 根据 ids 彻底删除企微应用接口凭据
#[allow(unused_variables)]
pub async fn force_delete_by_ids_wxw_app_token(
  ids: Vec<WxwAppTokenId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app_token();
  let method = "force_delete_by_ids_wxw_app_token";
  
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
  
  del_cache_wxw_app_token().await?;
  
  let mut num = 0;
  for id in ids.clone() {
    
    let old_model = find_one_wxw_app_token(
      Some(WxwAppTokenSearch {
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
  
  del_cache_wxw_app_token().await?;
  
  Ok(num)
}

// MARK: validate_option_wxw_app_token
/// 校验企微应用接口凭据是否存在
#[allow(dead_code)]
pub async fn validate_option_wxw_app_token(
  model: Option<WxwAppTokenModel>,
) -> Result<WxwAppTokenModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("企微应用接口凭据不存在");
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

// MARK: validate_wxw_app_token
/// 校验企微应用接口凭据增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_wxw_app_token(
  input: &WxwAppTokenInput,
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
  }
  
  // 类型corp和contact
  chars_max_length(
    input.r#type.clone(),
    10,
    "类型corp和contact",
  )?;
  
  // 企业ID
  chars_max_length(
    input.corpid.clone(),
    18,
    "企业ID",
  )?;
  
  // 密钥
  chars_max_length(
    input.corpsecret.clone(),
    120,
    "密钥",
  )?;
  
  // 通讯录密钥
  chars_max_length(
    input.contactsecret.clone(),
    120,
    "通讯录密钥",
  )?;
  
  // 令牌
  chars_max_length(
    input.access_token.clone(),
    600,
    "令牌",
  )?;
  
  // 企业jsapi_ticket
  chars_max_length(
    input.jsapi_ticket.clone(),
    600,
    "企业jsapi_ticket",
  )?;
  
  // 应用jsapi_ticket
  chars_max_length(
    input.jsapi_ticket_agent_config.clone(),
    600,
    "应用jsapi_ticket",
  )?;
  
  Ok(())
}
