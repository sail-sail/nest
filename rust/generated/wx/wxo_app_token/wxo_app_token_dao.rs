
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

use super::wxo_app_token_model::*;
#[allow(unused_imports)]
use crate::wx::wxo_app::wxo_app_model::WxoAppId;
#[allow(unused_imports)]
use crate::base::usr::usr_model::UsrId;

use crate::base::usr::usr_dao::find_by_id_usr;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&WxoAppTokenSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);
  
  let mut where_query = String::with_capacity(80 * 12 * 6);
  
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
  // 小程序设置
  {
    if let Some(wxo_app_id) = search.and_then(|item| item.wxo_app_id.as_deref()) {
      let arg = {
        if wxo_app_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(wxo_app_id.len());
          for item in wxo_app_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.wxo_app_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let wxo_app_id_is_null: bool = match search {
      Some(item) => item.wxo_app_id_is_null.unwrap_or(false),
      None => false,
    };
    if wxo_app_id_is_null {
      where_query.push_str(" and t.wxo_app_id is null");
    }
  }
  {
    let wxo_app_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.wxo_app_id_lbl.clone(),
      None => None,
    };
    if let Some(wxo_app_id_lbl) = wxo_app_id_lbl {
      let arg = {
        if wxo_app_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(wxo_app_id_lbl.len());
          for item in wxo_app_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and wxo_app_id_lbl.lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let wxo_app_id_lbl_like = match search {
      Some(item) => item.wxo_app_id_lbl_like.clone(),
      None => None,
    };
    if let Some(wxo_app_id_lbl_like) = wxo_app_id_lbl_like {
      where_query.push_str(" and wxo_app_id_lbl.lbl like ?");
      args.push(format!("%{}%", sql_like(&wxo_app_id_lbl_like)).into());
    }
  }
  // 开发者ID
  {
    let appid = match search {
      Some(item) => item.appid.clone(),
      None => None,
    };
    if let Some(appid) = appid {
      where_query.push_str(" and t.appid=?");
      args.push(appid.into());
    }
    let appid_like = match search {
      Some(item) => item.appid_like.clone(),
      None => None,
    };
    if let Some(appid_like) = appid_like && !appid_like.is_empty() {
      where_query.push_str(" and t.appid like ?");
      args.push(format!("%{}%", sql_like(&appid_like)).into());
    }
  }
  // 开发者密码
  {
    let appsecret = match search {
      Some(item) => item.appsecret.clone(),
      None => None,
    };
    if let Some(appsecret) = appsecret {
      where_query.push_str(" and t.appsecret=?");
      args.push(appsecret.into());
    }
    let appsecret_like = match search {
      Some(item) => item.appsecret_like.clone(),
      None => None,
    };
    if let Some(appsecret_like) = appsecret_like && !appsecret_like.is_empty() {
      where_query.push_str(" and t.appsecret like ?");
      args.push(format!("%{}%", sql_like(&appsecret_like)).into());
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
  search: Option<&WxoAppTokenSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"wx_wxo_app_token t
  left join wx_wxo_app wxo_app_id_lbl on wxo_app_id_lbl.id=t.wxo_app_id"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_wxo_app_token
/// 根据搜索条件和分页查找小程序接口凭据列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_wxo_app_token(
  search: Option<WxoAppTokenSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxoAppTokenModel>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_all_wxo_app_token";
  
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
  // 小程序设置
  if let Some(search) = &search && let Some(wxo_app_id) = &search.wxo_app_id {
    let len = wxo_app_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.wxo_app_id.length > {ids_limit}"));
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
  ,wxo_app_id_lbl.lbl wxo_app_id_lbl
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
      let res2: Vec<WxoAppTokenModel>;
      let res = serde_json::from_str::<Vec<WxoAppTokenModel>>(&str);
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
  
  let mut res: Vec<WxoAppTokenModel> = if let Some(res) = res {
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

// MARK: find_count_wxo_app_token
/// 根据条件查找小程序接口凭据总数
pub async fn find_count_wxo_app_token(
  search: Option<WxoAppTokenSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_count_wxo_app_token";
  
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
  // 小程序设置
  if let Some(search) = &search && search.wxo_app_id.is_some() {
    let len = search.wxo_app_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.wxo_app_id.length > {ids_limit}"));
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

// MARK: get_field_comments_wxo_app_token
/// 获取小程序接口凭据字段注释
#[allow(unused_mut)]
pub fn get_field_comments_wxo_app_token(
  _options: Option<Options>,
) -> Result<WxoAppTokenFieldComment> {
  
  let mut field_comments = WxoAppTokenFieldComment {
    id: "ID".into(),
    wxo_app_id: "小程序设置".into(),
    wxo_app_id_lbl: "小程序设置".into(),
    appid: "开发者ID".into(),
    appsecret: "开发者密码".into(),
    access_token: "令牌".into(),
    token_time: "令牌创建时间".into(),
    token_time_lbl: "令牌创建时间".into(),
    expires_in: "令牌超时时间".into(),
  };
  Ok(field_comments)
}

// MARK: find_one_ok_wxo_app_token
/// 根据条件查找第一个小程序接口凭据, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_wxo_app_token(
  search: Option<WxoAppTokenSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<WxoAppTokenModel> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_one_ok_wxo_app_token";
  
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
  
  let wxo_app_token_model = find_one_wxo_app_token(
    search,
    sort,
    options,
  ).await?;
  
  let Some(wxo_app_token_model) = wxo_app_token_model else {
    let err_msg = "此 小程序接口凭据 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(wxo_app_token_model)
}

// MARK: find_one_wxo_app_token
/// 根据条件查找第一个小程序接口凭据
#[allow(dead_code)]
pub async fn find_one_wxo_app_token(
  search: Option<WxoAppTokenSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<WxoAppTokenModel>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_one_wxo_app_token";
  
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
  
  let res = find_all_wxo_app_token(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<WxoAppTokenModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_wxo_app_token
/// 根据 id 查找小程序接口凭据, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_wxo_app_token(
  id: WxoAppTokenId,
  options: Option<Options>,
) -> Result<WxoAppTokenModel> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_by_id_ok_wxo_app_token";
  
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
  
  let wxo_app_token_model = find_by_id_wxo_app_token(
    id,
    options,
  ).await?;
  
  let Some(wxo_app_token_model) = wxo_app_token_model else {
    let err_msg = String::from("此 小程序接口凭据 已被删除");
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
  
  Ok(wxo_app_token_model)
}

// MARK: find_by_id_wxo_app_token
/// 根据 id 查找小程序接口凭据
pub async fn find_by_id_wxo_app_token(
  id: WxoAppTokenId,
  options: Option<Options>,
) -> Result<Option<WxoAppTokenModel>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_by_id_wxo_app_token";
  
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
  
  let search = WxoAppTokenSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let wxo_app_token_model = find_one_wxo_app_token(
    search,
    None,
    options,
  ).await?;
  
  Ok(wxo_app_token_model)
}

// MARK: find_by_ids_ok_wxo_app_token
/// 根据 ids 查找小程序接口凭据, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_wxo_app_token(
  ids: Vec<WxoAppTokenId>,
  options: Option<Options>,
) -> Result<Vec<WxoAppTokenModel>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_by_ids_ok_wxo_app_token";
  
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
  
  let wxo_app_token_models = find_by_ids_wxo_app_token(
    ids.clone(),
    options,
  ).await?;
  
  if wxo_app_token_models.len() != len {
    let err_msg = String::from("此 小程序接口凭据 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut wxo_app_token_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = wxo_app_token_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      wxo_app_token_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 小程序接口凭据 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(wxo_app_token_models_res)
}

// MARK: find_by_ids_wxo_app_token
/// 根据 ids 查找小程序接口凭据
#[allow(dead_code)]
pub async fn find_by_ids_wxo_app_token(
  ids: Vec<WxoAppTokenId>,
  options: Option<Options>,
) -> Result<Vec<WxoAppTokenModel>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_by_ids_wxo_app_token";
  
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
  
  let search = WxoAppTokenSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let wxo_app_token_models = find_all_wxo_app_token(
    search,
    None,
    None,
    options,
  ).await?;
  
  let wxo_app_token_models = ids
    .into_iter()
    .filter_map(|id| {
      wxo_app_token_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<WxoAppTokenModel>>();
  
  Ok(wxo_app_token_models)
}

// MARK: exists_wxo_app_token
/// 根据搜索条件判断小程序接口凭据是否存在
#[allow(dead_code)]
pub async fn exists_wxo_app_token(
  search: Option<WxoAppTokenSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxo_app_token();
  let method = "exists_wxo_app_token";
  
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
  // 小程序设置
  if let Some(search) = &search && let Some(wxo_app_id) = &search.wxo_app_id {
    let len = wxo_app_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.wxo_app_id.length > {ids_limit}"));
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

// MARK: exists_by_id_wxo_app_token
/// 根据 id 判断小程序接口凭据是否存在
#[allow(dead_code)]
pub async fn exists_by_id_wxo_app_token(
  id: WxoAppTokenId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxo_app_token();
  let method = "exists_by_id_wxo_app_token";
  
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
  
  let search = WxoAppTokenSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_wxo_app_token(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_wxo_app_token
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_wxo_app_token(
  search: WxoAppTokenSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxoAppTokenModel>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "find_by_unique_wxo_app_token";
  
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
    let model = find_by_id_wxo_app_token(
      id,
      options,
    ).await?;
    return Ok(model.map_or_else(Vec::new, |m| vec![m]));
  }
  
  let mut models: Vec<WxoAppTokenModel> = vec![];
  
  let mut models_tmp = if
    search.wxo_app_id.is_none()
  {
    vec![]
  } else {
    let search = WxoAppTokenSearch {
      wxo_app_id: search.wxo_app_id.clone(),
      ..Default::default()
    };
    
    find_all_wxo_app_token(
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
  input: &WxoAppTokenInput,
  model: &WxoAppTokenModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  
  if
    input.wxo_app_id.as_ref().is_some() && input.wxo_app_id.as_ref().unwrap() == &model.wxo_app_id
  {
    return true;
  }
  false
}

// MARK: check_by_unique_wxo_app_token
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_wxo_app_token(
  input: WxoAppTokenInput,
  model: WxoAppTokenModel,
  options: Option<Options>,
) -> Result<Option<WxoAppTokenId>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "check_by_unique_wxo_app_token";
  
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
    let id = update_by_id_wxo_app_token(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "小程序接口凭据 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_wxo_app_token
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_wxo_app_token(
  input: WxoAppTokenInput,
) -> Result<WxoAppTokenInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  // 令牌创建时间
  if input.token_time.is_none() && let Some(token_time_lbl) = input.token_time_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.token_time = chrono::NaiveDateTime::parse_from_str(token_time_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.token_time.is_none() {
      input.token_time = chrono::NaiveDateTime::parse_from_str(token_time_lbl, "%Y-%m-%d").ok();
    }
    if input.token_time.is_none() {
      let field_comments = get_field_comments_wxo_app_token(
        None,
      )?;
      let column_comment = field_comments.token_time;
      
      let err_msg = "日期格式错误";
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }
  
  // 小程序设置
  if input.wxo_app_id_lbl.is_some()
    && !input.wxo_app_id_lbl.as_ref().unwrap().is_empty()
    && input.wxo_app_id.is_none()
  {
    input.wxo_app_id_lbl = input.wxo_app_id_lbl.map(|item| 
      String::from(item.trim())
    );
    let model = crate::wx::wxo_app::wxo_app_dao::find_one_wxo_app(
      crate::wx::wxo_app::wxo_app_model::WxoAppSearch {
        lbl: input.wxo_app_id_lbl.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(model) = model {
      input.wxo_app_id = model.id.into();
    }
  } else if
    (input.wxo_app_id_lbl.is_none() || input.wxo_app_id_lbl.as_ref().unwrap().is_empty())
    && input.wxo_app_id.is_some()
  {
    let wxo_app_model = crate::wx::wxo_app::wxo_app_dao::find_one_wxo_app(
      crate::wx::wxo_app::wxo_app_model::WxoAppSearch {
        id: input.wxo_app_id.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(wxo_app_model) = wxo_app_model {
      input.wxo_app_id_lbl = wxo_app_model.lbl.into();
    }
  }
  
  Ok(input)
}

// MARK: creates_return_wxo_app_token
/// 批量创建小程序接口凭据并返回
#[allow(dead_code)]
pub async fn creates_return_wxo_app_token(
  inputs: Vec<WxoAppTokenInput>,
  options: Option<Options>,
) -> Result<Vec<WxoAppTokenModel>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "creates_return_wxo_app_token";
  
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
  
  let models_wxo_app_token = find_by_ids_wxo_app_token(
    ids,
    options,
  ).await?;
  
  Ok(models_wxo_app_token)
}

// MARK: creates_wxo_app_token
/// 批量创建小程序接口凭据
pub async fn creates_wxo_app_token(
  inputs: Vec<WxoAppTokenInput>,
  options: Option<Options>,
) -> Result<Vec<WxoAppTokenId>> {
  
  let table = get_table_name_wxo_app_token();
  let method = "creates_wxo_app_token";
  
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
pub fn get_unique_keys_wxo_app_token(
  input: &WxoAppTokenInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(1);
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(1);
    if let Some(wxo_app_id) = input.wxo_app_id.as_ref() {
      parts.push(format!("wxo_app_id={:?}", wxo_app_id));
    }
    if parts.len() == 1 {
      keys.push(parts.join("\u{1}"));
    }
  }
  
  keys
}

/// 批量创建小程序接口凭据
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<WxoAppTokenInput>,
  options: Option<Options>,
) -> Result<Vec<WxoAppTokenId>> {
  
  let table = get_table_name_wxo_app_token();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();
  
  let mut ids2: Vec<WxoAppTokenId> = vec![];
  let mut inputs2: Vec<WxoAppTokenInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<WxoAppTokenId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, WxoAppTokenId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(WxoAppTokenId, WxoAppTokenInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;
    let input = input;
    
    let new_id: WxoAppTokenId = get_short_uuid().into();
    let unique_keys = get_unique_keys_wxo_app_token(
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
          let err_msg = "小程序接口凭据 重复";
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
    
    let old_models = find_by_unique_wxo_app_token(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<WxoAppTokenId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_wxo_app_token(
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
      update_by_id_wxo_app_token(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * 12 * 3 + 60);
  
  sql_fields += "id";
  sql_fields += ",create_time";
  sql_fields += ",update_time";
  sql_fields += ",create_usr_id";
  sql_fields += ",create_usr_id_lbl";
  sql_fields += ",update_usr_id";
  sql_fields += ",update_usr_id_lbl";
  // 小程序设置
  sql_fields += ",wxo_app_id";
  // 开发者ID
  sql_fields += ",appid";
  // 开发者密码
  sql_fields += ",appsecret";
  // 令牌
  sql_fields += ",access_token";
  // 令牌创建时间
  sql_fields += ",token_time";
  // 令牌超时时间
  sql_fields += ",expires_in";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 12 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: WxoAppTokenId = inputs2_ids[i];
    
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
    // 小程序设置
    if let Some(wxo_app_id) = input.wxo_app_id {
      sql_values += ",?";
      args.push(wxo_app_id.into());
    } else {
      sql_values += ",default";
    }
    // 开发者ID
    if let Some(appid) = input.appid {
      sql_values += ",?";
      args.push(appid.into());
    } else {
      sql_values += ",default";
    }
    // 开发者密码
    if let Some(appsecret) = input.appsecret {
      sql_values += ",?";
      args.push(appsecret.into());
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
    
    sql_values.push(')');
    if i < inputs2_len - 1 {
      sql_values.push(',');
    }
    
  }
  
  let sql = format!("insert into {table} ({sql_fields}) values {sql_values}");
  
  let args: Vec<_> = args.into();
  
  del_cache_wxo_app_token().await?;
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;
  
  del_cache_wxo_app_token().await?;
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_wxo_app_token(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_wxo_app_token
/// 创建小程序接口凭据并返回
#[allow(dead_code)]
pub async fn create_return_wxo_app_token(
  #[allow(unused_mut)]
  mut input: WxoAppTokenInput,
  options: Option<Options>,
) -> Result<WxoAppTokenModel> {
  
  let id = create_wxo_app_token(
    input.clone(),
    options,
  ).await?;
  
  let model_wxo_app_token = find_by_id_wxo_app_token(
    id,
    options,
  ).await?;
  
  let model_wxo_app_token = match model_wxo_app_token {
    Some(model) => model,
    None => {
      let err_msg = "create_return_wxo_app_token: model_wxo_app_token.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_wxo_app_token)
}

// MARK: create_wxo_app_token
/// 创建小程序接口凭据
#[allow(dead_code)]
pub async fn create_wxo_app_token(
  #[allow(unused_mut)]
  mut input: WxoAppTokenInput,
  options: Option<Options>,
) -> Result<WxoAppTokenId> {
  
  let table = get_table_name_wxo_app_token();
  let method = "create_wxo_app_token";
  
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

// MARK: sync_usr_lbl_by_usr_id_wxo_app_token
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_wxo_app_token(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wxo_app_token();
  let method = "sync_usr_lbl_by_usr_id_wxo_app_token";
  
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
    del_cache_wxo_app_token().await?;
  }
  
  Ok(num)
}

// MARK: update_by_id_wxo_app_token
/// 根据 id 修改小程序接口凭据
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_wxo_app_token(
  id: WxoAppTokenId,
  mut input: WxoAppTokenInput,
  options: Option<Options>,
) -> Result<WxoAppTokenId> {
  
  let table = get_table_name_wxo_app_token();
  let method = "update_by_id_wxo_app_token";
  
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
  
  let old_model = find_by_id_wxo_app_token(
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
    
    let models = find_by_unique_wxo_app_token(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<WxoAppTokenModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "小程序接口凭据 重复";
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * 12 + 20) * 3);
  
  let mut field_num: usize = 0;
  // 小程序设置
  if let Some(wxo_app_id) = input.wxo_app_id {
    field_num += 1;
    sql_fields += "wxo_app_id=?,";
    args.push(wxo_app_id.into());
  }
  // 开发者ID
  if let Some(appid) = input.appid.clone() {
    field_num += 1;
    sql_fields += "appid=?,";
    args.push(appid.into());
  }
  // 开发者密码
  if let Some(appsecret) = input.appsecret.clone() {
    field_num += 1;
    sql_fields += "appsecret=?,";
    args.push(appsecret.into());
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
  
  if field_num > 0 {
    del_cache_wxo_app_token().await?;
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
    
    del_cache_wxo_app_token().await?;
    
  }
  
  Ok(id)
}

// MARK: update_by_id_return_wxo_app_token
/// 根据 id 更新小程序接口凭据, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_wxo_app_token(
  id: WxoAppTokenId,
  input: WxoAppTokenInput,
  options: Option<Options>,
) -> Result<WxoAppTokenModel> {
  
  update_by_id_wxo_app_token(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_wxo_app_token(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "小程序接口凭据 update_by_id_return_wxo_app_token id: {id}",
    )),
  }
}

/// 获取需要清空缓存的表名
#[allow(dead_code)]
fn get_cache_tables() -> Vec<&'static str> {
  let table = get_table_name_wxo_app_token();
  vec![
    table,
    "wx_wxo_app",
  ]
}

// MARK: del_cache_wxo_app_token
/// 清空缓存
#[allow(dead_code)]
pub async fn del_cache_wxo_app_token() -> Result<()> {
  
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

// MARK: delete_by_ids_wxo_app_token
/// 根据 ids 删除小程序接口凭据
#[allow(unused_variables)]
pub async fn delete_by_ids_wxo_app_token(
  ids: Vec<WxoAppTokenId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxo_app_token();
  let method = "delete_by_ids_wxo_app_token";
  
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
  
  del_cache_wxo_app_token().await?;
  
  let old_models = find_by_ids_wxo_app_token(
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
  
  del_cache_wxo_app_token().await?;
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}

// MARK: revert_by_ids_wxo_app_token
/// 根据 ids 还原小程序接口凭据
pub async fn revert_by_ids_wxo_app_token(
  ids: Vec<WxoAppTokenId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxo_app_token();
  let method = "revert_by_ids_wxo_app_token";
  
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
  
  del_cache_wxo_app_token().await?;
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_deleted=0 where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    let mut old_model = find_one_wxo_app_token(
      WxoAppTokenSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_wxo_app_token(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: WxoAppTokenInput = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_wxo_app_token(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<WxoAppTokenModel> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {
        let err_msg = "小程序接口凭据 重复";
        return Err(eyre!(err_msg));
      }
    }
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
    
  }
  
  del_cache_wxo_app_token().await?;
  
  Ok(num)
}

// MARK: force_delete_by_ids_wxo_app_token
/// 根据 ids 彻底删除小程序接口凭据
#[allow(unused_variables)]
pub async fn force_delete_by_ids_wxo_app_token(
  ids: Vec<WxoAppTokenId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxo_app_token();
  let method = "force_delete_by_ids_wxo_app_token";
  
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
  
  del_cache_wxo_app_token().await?;
  
  let mut num = 0;
  for id in ids.clone() {
    
    let old_model = find_one_wxo_app_token(
      Some(WxoAppTokenSearch {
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
  
  del_cache_wxo_app_token().await?;
  
  Ok(num)
}

// MARK: validate_option_wxo_app_token
/// 校验小程序接口凭据是否存在
#[allow(dead_code)]
pub async fn validate_option_wxo_app_token(
  model: Option<WxoAppTokenModel>,
) -> Result<WxoAppTokenModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("小程序接口凭据不存在");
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

// MARK: validate_wxo_app_token
/// 校验小程序接口凭据增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_wxo_app_token(
  input: &WxoAppTokenInput,
  mode: ValidateMode,
) -> Result<()> {
  
  use crate::common::validators::required::required;
  use crate::common::validators::chars_max_length::chars_max_length;
  
  // 新增时校验必填
  if mode == ValidateMode::Create {
  
    // 小程序设置
    required(
      input.wxo_app_id.filter(|v| !v.is_empty()).is_none(),
      "小程序设置",
    )?;
  }
  
  // 开发者ID
  chars_max_length(
    input.appid.clone(),
    22,
    "开发者ID",
  )?;
  
  // 开发者密码
  chars_max_length(
    input.appsecret.clone(),
    200,
    "开发者密码",
  )?;
  
  // 令牌
  chars_max_length(
    input.access_token.clone(),
    600,
    "令牌",
  )?;
  
  Ok(())
}
