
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

use crate::common::util::dao::encrypt;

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
  OrderByModel,
  get_short_uuid,
  get_order_by_query,
  get_page_query,
  del_caches,
  get_is_debug,
  get_is_silent_mode,
  get_is_creating,
  get_auth_org_id,
};
use crate::common::exceptions::service_exception::ServiceException;
use crate::common::validators::ValidateMode;

use crate::common::gql::model::{
  PageInput,
  SortInput,
};

use crate::common::dict_detail::dict_detail_dao::get_dict;

use super::wxw_app_model::*;

use crate::base::tenant::tenant_model::TenantId;
#[allow(unused_imports)]
use crate::base::domain::domain_model::DomainId;
#[allow(unused_imports)]
use crate::base::usr::usr_model::UsrId;
#[allow(unused_imports)]
use crate::base::org::org_model::OrgId;

use crate::base::usr::usr_dao::find_by_id_usr;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&WxwAppSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);
  
  let mut where_query = String::with_capacity(80 * 23 * 6);
  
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
  // 应用名称
  {
    let lbl = match search {
      Some(item) => item.lbl.clone(),
      None => None,
    };
    if let Some(lbl) = lbl {
      where_query.push_str(" and t.lbl=?");
      args.push(lbl.into());
    }
    let lbl_like = match search {
      Some(item) => item.lbl_like.clone(),
      None => None,
    };
    if let Some(lbl_like) = lbl_like && !lbl_like.is_empty() {
      where_query.push_str(" and t.lbl like ?");
      args.push(format!("%{}%", sql_like(&lbl_like)).into());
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
  // 应用ID
  {
    let agentid = match search {
      Some(item) => item.agentid.clone(),
      None => None,
    };
    if let Some(agentid) = agentid {
      where_query.push_str(" and t.agentid=?");
      args.push(agentid.into());
    }
    let agentid_like = match search {
      Some(item) => item.agentid_like.clone(),
      None => None,
    };
    if let Some(agentid_like) = agentid_like && !agentid_like.is_empty() {
      where_query.push_str(" and t.agentid like ?");
      args.push(format!("%{}%", sql_like(&agentid_like)).into());
    }
  }
  // 可信域名
  {
    if let Some(domain_id) = search.and_then(|item| item.domain_id.as_deref()) {
      let arg = {
        if domain_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(domain_id.len());
          for item in domain_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.domain_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let domain_id_is_null: bool = match search {
      Some(item) => item.domain_id_is_null.unwrap_or(false),
      None => false,
    };
    if domain_id_is_null {
      where_query.push_str(" and t.domain_id is null");
    }
  }
  {
    let domain_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.domain_id_lbl.clone(),
      None => None,
    };
    if let Some(domain_id_lbl) = domain_id_lbl {
      let arg = {
        if domain_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(domain_id_lbl.len());
          for item in domain_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and domain_id_lbl.lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let domain_id_lbl_like = match search {
      Some(item) => item.domain_id_lbl_like.clone(),
      None => None,
    };
    if let Some(domain_id_lbl_like) = domain_id_lbl_like {
      where_query.push_str(" and domain_id_lbl.lbl like ?");
      args.push(format!("%{}%", sql_like(&domain_id_lbl_like)).into());
    }
  }
  // 发送企微消息
  {
    let is_send_msg: Option<Vec<u8>> = match search {
      Some(item) => item.is_send_msg.clone(),
      None => None,
    };
    if let Some(is_send_msg) = is_send_msg {
      let arg = {
        if is_send_msg.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(is_send_msg.len());
          for item in is_send_msg {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.is_send_msg in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  // 锁定
  {
    let is_locked: Option<Vec<u8>> = match search {
      Some(item) => item.is_locked.clone(),
      None => None,
    };
    if let Some(is_locked) = is_locked {
      let arg = {
        if is_locked.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(is_locked.len());
          for item in is_locked {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.is_locked in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  // 启用
  {
    let is_enabled: Option<Vec<u8>> = match search {
      Some(item) => item.is_enabled.clone(),
      None => None,
    };
    if let Some(is_enabled) = is_enabled {
      let arg = {
        if is_enabled.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(is_enabled.len());
          for item in is_enabled {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.is_enabled in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  // 排序
  {
    let mut order_by = match search {
      Some(item) => item.order_by.unwrap_or_default(),
      None => Default::default(),
    };
    let order_by_gt = order_by[0].take();
    let order_by_lt = order_by[1].take();
    if let Some(order_by_gt) = order_by_gt {
      where_query.push_str(" and t.order_by >= ?");
      args.push(order_by_gt.into());
    }
    if let Some(order_by_lt) = order_by_lt {
      where_query.push_str(" and t.order_by <= ?");
      args.push(order_by_lt.into());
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
  // 所属组织
  {
    if let Some(org_id) = search.and_then(|item| item.org_id.as_deref()) {
      let arg = {
        if org_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(org_id.len());
          for item in org_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.org_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let org_id_is_null: bool = match search {
      Some(item) => item.org_id_is_null.unwrap_or(false),
      None => false,
    };
    if org_id_is_null {
      where_query.push_str(" and t.org_id is null");
    }
  }
  {
    let org_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.org_id_lbl.clone(),
      None => None,
    };
    if let Some(org_id_lbl) = org_id_lbl {
      let arg = {
        if org_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(org_id_lbl.len());
          for item in org_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.org_id_lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
    {
      let org_id_lbl_like = match search {
        Some(item) => item.org_id_lbl_like.clone(),
        None => None,
      };
      if let Some(org_id_lbl_like) = org_id_lbl_like {
        if !org_id_lbl_like.is_empty() {
          where_query.push_str(" and org_id_lbl like ?");
          args.push(format!("%{}%", sql_like(&org_id_lbl_like)).into());
        }
      }
    }
  }
  Ok(where_query)
}

#[allow(unused_variables)]
fn get_from_query(
  args: &mut QueryArgs,
  search: Option<&WxwAppSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"wxwork_wxw_app t
  left join base_domain domain_id_lbl on domain_id_lbl.id=t.domain_id"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_wxw_app
/// 根据搜索条件和分页查找企微应用列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_wxw_app(
  search: Option<WxwAppSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxwAppModel>> {
  
  let table = get_table_name_wxw_app();
  let method = "find_all_wxw_app";
  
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
  // 可信域名
  if let Some(search) = &search && let Some(domain_id) = &search.domain_id {
    let len = domain_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.domain_id.length > {ids_limit}"));
    }
  }
  // 发送企微消息
  if let Some(search) = &search && let Some(is_send_msg) = &search.is_send_msg {
    let len = is_send_msg.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.is_send_msg.length > {ids_limit}"));
    }
  }
  // 锁定
  if let Some(search) = &search && let Some(is_locked) = &search.is_locked {
    let len = is_locked.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.is_locked.length > {ids_limit}"));
    }
  }
  // 启用
  if let Some(search) = &search && let Some(is_enabled) = &search.is_enabled {
    let len = is_enabled.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.is_enabled.length > {ids_limit}"));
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
  // 所属组织
  if let Some(search) = &search && let Some(org_id) = &search.org_id {
    let len = org_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.org_id.length > {ids_limit}"));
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
  
  if !sort.iter().any(|item| item.prop == "order_by") {
    sort.push(SortInput {
      prop: "order_by".into(),
      order: SortOrderEnum::Asc,
    });
  }
  
  if !sort.iter().any(|item| item.prop == "create_time") {
    sort.push(SortInput {
      prop: "create_time".into(),
      order: SortOrderEnum::Asc,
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
  ,domain_id_lbl.lbl domain_id_lbl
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
      let res2: Vec<WxwAppModel>;
      let res = serde_json::from_str::<Vec<WxwAppModel>>(&str);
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
  
  let mut res: Vec<WxwAppModel> = if let Some(res) = res {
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
  
  let dict_vec = get_dict(&[
    "yes_no",
    "is_locked",
    "is_enabled",
  ]).await?;
  let [
    is_send_msg_dict,
    is_locked_dict,
    is_enabled_dict,
  ]: [Vec<_>; 3] = dict_vec
    .try_into()
    .map_err(|err| eyre!("{:#?}", err))?;
  
  #[allow(unused_variables)]
  for model in &mut res {
    
    // 发送企微消息
    model.is_send_msg_lbl = {
      is_send_msg_dict
        .iter()
        .find(|item| item.val == model.is_send_msg.to_string())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.is_send_msg.to_string())
    };
    
    // 锁定
    model.is_locked_lbl = {
      is_locked_dict
        .iter()
        .find(|item| item.val == model.is_locked.to_string())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.is_locked.to_string())
    };
    
    // 启用
    model.is_enabled_lbl = {
      is_enabled_dict
        .iter()
        .find(|item| item.val == model.is_enabled.to_string())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.is_enabled.to_string())
    };
    
  }
  
  Ok(res)
}

// MARK: find_count_wxw_app
/// 根据条件查找企微应用总数
pub async fn find_count_wxw_app(
  search: Option<WxwAppSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app();
  let method = "find_count_wxw_app";
  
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
  // 可信域名
  if let Some(search) = &search && search.domain_id.is_some() {
    let len = search.domain_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.domain_id.length > {ids_limit}"));
    }
  }
  // 发送企微消息
  if let Some(search) = &search && search.is_send_msg.is_some() {
    let len = search.is_send_msg.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.is_send_msg.length > {ids_limit}"));
    }
  }
  // 锁定
  if let Some(search) = &search && search.is_locked.is_some() {
    let len = search.is_locked.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.is_locked.length > {ids_limit}"));
    }
  }
  // 启用
  if let Some(search) = &search && search.is_enabled.is_some() {
    let len = search.is_enabled.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.is_enabled.length > {ids_limit}"));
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
  // 所属组织
  if let Some(search) = &search && search.org_id.is_some() {
    let len = search.org_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.org_id.length > {ids_limit}"));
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

// MARK: get_field_comments_wxw_app
/// 获取企微应用字段注释
#[allow(unused_mut)]
pub fn get_field_comments_wxw_app(
  _options: Option<Options>,
) -> Result<WxwAppFieldComment> {
  
  let mut field_comments = WxwAppFieldComment {
    id: "ID".into(),
    lbl: "应用名称".into(),
    corpid: "企业ID".into(),
    agentid: "应用ID".into(),
    domain_id: "可信域名".into(),
    domain_id_lbl: "可信域名".into(),
    corpsecret: "应用密钥".into(),
    notify_token: "应用回调Token".into(),
    notify_aeskey: "应用回调AESKey".into(),
    contactsecret: "通讯录密钥".into(),
    contact_notify_token: "通讯录回调Token".into(),
    contact_notify_aeskey: "通讯录回调AESKey".into(),
    is_send_msg: "发送企微消息".into(),
    is_send_msg_lbl: "发送企微消息".into(),
    is_locked: "锁定".into(),
    is_locked_lbl: "锁定".into(),
    is_enabled: "启用".into(),
    is_enabled_lbl: "启用".into(),
    order_by: "排序".into(),
    rem: "备注".into(),
    create_usr_id: "创建人".into(),
    create_usr_id_lbl: "创建人".into(),
    create_time: "创建时间".into(),
    create_time_lbl: "创建时间".into(),
    update_usr_id: "更新人".into(),
    update_usr_id_lbl: "更新人".into(),
    update_time: "更新时间".into(),
    update_time_lbl: "更新时间".into(),
    org_id: "所属组织".into(),
    org_id_lbl: "所属组织".into(),
  };
  Ok(field_comments)
}

// MARK: find_one_ok_wxw_app
/// 根据条件查找第一个企微应用, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_wxw_app(
  search: Option<WxwAppSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<WxwAppModel> {
  
  let table = get_table_name_wxw_app();
  let method = "find_one_ok_wxw_app";
  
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
  
  let wxw_app_model = find_one_wxw_app(
    search,
    sort,
    options,
  ).await?;
  
  let Some(wxw_app_model) = wxw_app_model else {
    let err_msg = "此 企微应用 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(wxw_app_model)
}

// MARK: find_one_wxw_app
/// 根据条件查找第一个企微应用
#[allow(dead_code)]
pub async fn find_one_wxw_app(
  search: Option<WxwAppSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<WxwAppModel>> {
  
  let table = get_table_name_wxw_app();
  let method = "find_one_wxw_app";
  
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
  
  let res = find_all_wxw_app(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<WxwAppModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_wxw_app
/// 根据 id 查找企微应用, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_wxw_app(
  id: WxwAppId,
  options: Option<Options>,
) -> Result<WxwAppModel> {
  
  let table = get_table_name_wxw_app();
  let method = "find_by_id_ok_wxw_app";
  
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
  
  let wxw_app_model = find_by_id_wxw_app(
    id,
    options,
  ).await?;
  
  let Some(wxw_app_model) = wxw_app_model else {
    let err_msg = String::from("此 企微应用 已被删除");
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
  
  Ok(wxw_app_model)
}

// MARK: find_by_id_wxw_app
/// 根据 id 查找企微应用
pub async fn find_by_id_wxw_app(
  id: WxwAppId,
  options: Option<Options>,
) -> Result<Option<WxwAppModel>> {
  
  let table = get_table_name_wxw_app();
  let method = "find_by_id_wxw_app";
  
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
  
  let search = WxwAppSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let wxw_app_model = find_one_wxw_app(
    search,
    None,
    options,
  ).await?;
  
  Ok(wxw_app_model)
}

// MARK: find_by_ids_ok_wxw_app
/// 根据 ids 查找企微应用, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_wxw_app(
  ids: Vec<WxwAppId>,
  options: Option<Options>,
) -> Result<Vec<WxwAppModel>> {
  
  let table = get_table_name_wxw_app();
  let method = "find_by_ids_ok_wxw_app";
  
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
  
  let wxw_app_models = find_by_ids_wxw_app(
    ids.clone(),
    options,
  ).await?;
  
  if wxw_app_models.len() != len {
    let err_msg = String::from("此 企微应用 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut wxw_app_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = wxw_app_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      wxw_app_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 企微应用 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(wxw_app_models_res)
}

// MARK: find_by_ids_wxw_app
/// 根据 ids 查找企微应用
#[allow(dead_code)]
pub async fn find_by_ids_wxw_app(
  ids: Vec<WxwAppId>,
  options: Option<Options>,
) -> Result<Vec<WxwAppModel>> {
  
  let table = get_table_name_wxw_app();
  let method = "find_by_ids_wxw_app";
  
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
  
  let search = WxwAppSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let wxw_app_models = find_all_wxw_app(
    search,
    None,
    None,
    options,
  ).await?;
  
  let wxw_app_models = ids
    .into_iter()
    .filter_map(|id| {
      wxw_app_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<WxwAppModel>>();
  
  Ok(wxw_app_models)
}

// MARK: exists_wxw_app
/// 根据搜索条件判断企微应用是否存在
#[allow(dead_code)]
pub async fn exists_wxw_app(
  search: Option<WxwAppSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxw_app();
  let method = "exists_wxw_app";
  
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
  // 可信域名
  if let Some(search) = &search && let Some(domain_id) = &search.domain_id {
    let len = domain_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.domain_id.length > {ids_limit}"));
    }
  }
  // 发送企微消息
  if let Some(search) = &search && let Some(is_send_msg) = &search.is_send_msg {
    let len = is_send_msg.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.is_send_msg.length > {ids_limit}"));
    }
  }
  // 锁定
  if let Some(search) = &search && let Some(is_locked) = &search.is_locked {
    let len = is_locked.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.is_locked.length > {ids_limit}"));
    }
  }
  // 启用
  if let Some(search) = &search && let Some(is_enabled) = &search.is_enabled {
    let len = is_enabled.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.is_enabled.length > {ids_limit}"));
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
  // 所属组织
  if let Some(search) = &search && let Some(org_id) = &search.org_id {
    let len = org_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.org_id.length > {ids_limit}"));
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

// MARK: exists_by_id_wxw_app
/// 根据 id 判断企微应用是否存在
#[allow(dead_code)]
pub async fn exists_by_id_wxw_app(
  id: WxwAppId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wxw_app();
  let method = "exists_by_id_wxw_app";
  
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
  
  let search = WxwAppSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_wxw_app(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_wxw_app
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_wxw_app(
  search: WxwAppSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxwAppModel>> {
  
  let table = get_table_name_wxw_app();
  let method = "find_by_unique_wxw_app";
  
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
    let model = find_by_id_wxw_app(
      id,
      options,
    ).await?;
    return Ok(model.map_or_else(Vec::new, |m| vec![m]));
  }
  
  let mut models: Vec<WxwAppModel> = vec![];
  
  let mut models_tmp = if
    search.lbl.is_none()
  {
    vec![]
  } else {
    let search = WxwAppSearch {
      tenant_id: search.tenant_id,
      lbl: search.lbl.clone(),
      ..Default::default()
    };
    
    find_all_wxw_app(
      search.into(),
      None,
      sort.clone(),
      options,
    ).await?
  };
  models.append(&mut models_tmp);
  
  let mut models_tmp = if
    search.corpid.is_none() ||
    search.agentid.is_none()
  {
    vec![]
  } else {
    let search = WxwAppSearch {
      tenant_id: search.tenant_id,
      corpid: search.corpid.clone(),
      agentid: search.agentid.clone(),
      ..Default::default()
    };
    
    find_all_wxw_app(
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
  input: &WxwAppInput,
  model: &WxwAppModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  
  if
    input.lbl.as_ref().is_some() && input.lbl.as_ref().unwrap() == &model.lbl
  {
    return true;
  }
  
  if
    input.corpid.as_ref().is_some() && input.corpid.as_ref().unwrap() == &model.corpid &&
    input.agentid.as_ref().is_some() && input.agentid.as_ref().unwrap() == &model.agentid
  {
    return true;
  }
  false
}

// MARK: check_by_unique_wxw_app
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_wxw_app(
  input: WxwAppInput,
  model: WxwAppModel,
  options: Option<Options>,
) -> Result<Option<WxwAppId>> {
  
  let table = get_table_name_wxw_app();
  let method = "check_by_unique_wxw_app";
  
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
    let id = update_by_id_wxw_app(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "企微应用 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_wxw_app
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_wxw_app(
  input: WxwAppInput,
) -> Result<WxwAppInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  let dict_vec = get_dict(&[
    "yes_no",
    "is_locked",
    "is_enabled",
  ]).await?;
  
  // 发送企微消息
  if input.is_send_msg.is_none() {
    let is_send_msg_dict = &dict_vec[0];
    if let Some(is_send_msg_lbl) = input.is_send_msg_lbl.clone() {
      input.is_send_msg = is_send_msg_dict
        .iter()
        .find(|item| {
          item.lbl == is_send_msg_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }
  
  // 锁定
  if input.is_locked.is_none() {
    let is_locked_dict = &dict_vec[1];
    if let Some(is_locked_lbl) = input.is_locked_lbl.clone() {
      input.is_locked = is_locked_dict
        .iter()
        .find(|item| {
          item.lbl == is_locked_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }
  
  // 启用
  if input.is_enabled.is_none() {
    let is_enabled_dict = &dict_vec[2];
    if let Some(is_enabled_lbl) = input.is_enabled_lbl.clone() {
      input.is_enabled = is_enabled_dict
        .iter()
        .find(|item| {
          item.lbl == is_enabled_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }
  
  // 可信域名
  if input.domain_id_lbl.is_some()
    && !input.domain_id_lbl.as_ref().unwrap().is_empty()
    && input.domain_id.is_none()
  {
    input.domain_id_lbl = input.domain_id_lbl.map(|item| 
      String::from(item.trim())
    );
    let model = crate::base::domain::domain_dao::find_one_domain(
      crate::base::domain::domain_model::DomainSearch {
        lbl: input.domain_id_lbl.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(model) = model {
      input.domain_id = model.id.into();
    }
  } else if
    (input.domain_id_lbl.is_none() || input.domain_id_lbl.as_ref().unwrap().is_empty())
    && input.domain_id.is_some()
  {
    let domain_model = crate::base::domain::domain_dao::find_one_domain(
      crate::base::domain::domain_model::DomainSearch {
        id: input.domain_id.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(domain_model) = domain_model {
      input.domain_id_lbl = domain_model.lbl.into();
    }
  }
  
  // 发送企微消息
  if
    input.is_send_msg_lbl.is_some() && !input.is_send_msg_lbl.as_ref().unwrap().is_empty()
    && input.is_send_msg.is_none()
  {
    let is_send_msg_dict = &dict_vec[0];
    let dict_model = is_send_msg_dict.iter().find(|item| {
      item.lbl == input.is_send_msg_lbl.clone().unwrap_or_default()
    });
    let val = dict_model.map(|item| item.val.to_string());
    if let Some(val) = val {
      input.is_send_msg = val.parse::<u8>()?.into();
    }
  } else if
    (input.is_send_msg_lbl.is_none() || input.is_send_msg_lbl.as_ref().unwrap().is_empty())
    && input.is_send_msg.is_some()
  {
    let is_send_msg_dict = &dict_vec[0];
    let dict_model = is_send_msg_dict.iter().find(|item| {
      item.val == input.is_send_msg.unwrap_or_default().to_string()
    });
    let lbl = dict_model.map(|item| item.lbl.to_string());
    input.is_send_msg_lbl = lbl;
  }
  
  // 锁定
  if
    input.is_locked_lbl.is_some() && !input.is_locked_lbl.as_ref().unwrap().is_empty()
    && input.is_locked.is_none()
  {
    let is_locked_dict = &dict_vec[1];
    let dict_model = is_locked_dict.iter().find(|item| {
      item.lbl == input.is_locked_lbl.clone().unwrap_or_default()
    });
    let val = dict_model.map(|item| item.val.to_string());
    if let Some(val) = val {
      input.is_locked = val.parse::<u8>()?.into();
    }
  } else if
    (input.is_locked_lbl.is_none() || input.is_locked_lbl.as_ref().unwrap().is_empty())
    && input.is_locked.is_some()
  {
    let is_locked_dict = &dict_vec[1];
    let dict_model = is_locked_dict.iter().find(|item| {
      item.val == input.is_locked.unwrap_or_default().to_string()
    });
    let lbl = dict_model.map(|item| item.lbl.to_string());
    input.is_locked_lbl = lbl;
  }
  
  // 启用
  if
    input.is_enabled_lbl.is_some() && !input.is_enabled_lbl.as_ref().unwrap().is_empty()
    && input.is_enabled.is_none()
  {
    let is_enabled_dict = &dict_vec[2];
    let dict_model = is_enabled_dict.iter().find(|item| {
      item.lbl == input.is_enabled_lbl.clone().unwrap_or_default()
    });
    let val = dict_model.map(|item| item.val.to_string());
    if let Some(val) = val {
      input.is_enabled = val.parse::<u8>()?.into();
    }
  } else if
    (input.is_enabled_lbl.is_none() || input.is_enabled_lbl.as_ref().unwrap().is_empty())
    && input.is_enabled.is_some()
  {
    let is_enabled_dict = &dict_vec[2];
    let dict_model = is_enabled_dict.iter().find(|item| {
      item.val == input.is_enabled.unwrap_or_default().to_string()
    });
    let lbl = dict_model.map(|item| item.lbl.to_string());
    input.is_enabled_lbl = lbl;
  }
  
  // 所属组织
  if input.org_id_lbl.is_some()
    && !input.org_id_lbl.as_ref().unwrap().is_empty()
    && input.org_id.is_none()
  {
    input.org_id_lbl = input.org_id_lbl.map(|item| 
      String::from(item.trim())
    );
    let model = crate::base::org::org_dao::find_one_org(
      crate::base::org::org_model::OrgSearch {
        lbl: input.org_id_lbl.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(model) = model {
      input.org_id = model.id.into();
    }
  } else if
    (input.org_id_lbl.is_none() || input.org_id_lbl.as_ref().unwrap().is_empty())
    && input.org_id.is_some()
  {
    let org_model = crate::base::org::org_dao::find_one_org(
      crate::base::org::org_model::OrgSearch {
        id: input.org_id.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(org_model) = org_model {
      input.org_id_lbl = org_model.lbl.into();
    }
  }
  
  Ok(input)
}

// MARK: creates_return_wxw_app
/// 批量创建企微应用并返回
#[allow(dead_code)]
pub async fn creates_return_wxw_app(
  inputs: Vec<WxwAppInput>,
  options: Option<Options>,
) -> Result<Vec<WxwAppModel>> {
  
  let table = get_table_name_wxw_app();
  let method = "creates_return_wxw_app";
  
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
  
  let models_wxw_app = find_by_ids_wxw_app(
    ids,
    options,
  ).await?;
  
  Ok(models_wxw_app)
}

// MARK: creates_wxw_app
/// 批量创建企微应用
pub async fn creates_wxw_app(
  inputs: Vec<WxwAppInput>,
  options: Option<Options>,
) -> Result<Vec<WxwAppId>> {
  
  let table = get_table_name_wxw_app();
  let method = "creates_wxw_app";
  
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
pub fn get_unique_keys_wxw_app(
  input: &WxwAppInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(2);
  
  let tenant_id: Option<TenantId> = input.tenant_id.or_else(get_auth_tenant_id);
  let tenant_id = tenant_id
    .map(|item| item.as_str().to_owned())
    .unwrap_or_default();
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(2);
    parts.push(format!("tenant_id={tenant_id}"));
    if let Some(lbl) = input.lbl.as_ref() {
      parts.push(format!("lbl={:?}", lbl));
    }
    if parts.len() == 2 {
      keys.push(parts.join("\u{1}"));
    }
  }
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(3);
    parts.push(format!("tenant_id={tenant_id}"));
    if let Some(corpid) = input.corpid.as_ref() {
      parts.push(format!("corpid={:?}", corpid));
    }
    if let Some(agentid) = input.agentid.as_ref() {
      parts.push(format!("agentid={:?}", agentid));
    }
    if parts.len() == 3 {
      keys.push(parts.join("\u{1}"));
    }
  }
  
  keys
}

/// 批量创建企微应用
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<WxwAppInput>,
  options: Option<Options>,
) -> Result<Vec<WxwAppId>> {
  
  let table = get_table_name_wxw_app();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();

  let auth_org_id = get_auth_org_id();
  let mut auth_org_id_lbl = String::from("");
  if let Some(auth_org_id) = auth_org_id {
    let org_model = crate::base::org::org_dao::find_by_id_org(
      auth_org_id,
      options,
    ).await?;
    if let Some(org_model) = org_model {
      auth_org_id_lbl = org_model.lbl;
    }
  }
  let mut inputs = inputs;
  for input in &mut inputs {
    if input.org_id.is_none_or(|x| x.is_empty()) {
      input.org_id = auth_org_id;
      input.org_id_lbl = Some(auth_org_id_lbl.clone());
    }
  }
  
  let mut ids2: Vec<WxwAppId> = vec![];
  let mut inputs2: Vec<WxwAppInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<WxwAppId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, WxwAppId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(WxwAppId, WxwAppInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;

    // 所属组织
    if (input.org_id_lbl.is_none() || input.org_id_lbl.as_ref().unwrap().is_empty())
      && input.org_id.is_some()
      && !input.org_id.as_ref().unwrap().is_empty()
    {
      let org_model = crate::base::org::org_dao::find_by_id_org(
        input.org_id.clone().unwrap(),
        Some(Options::new().set_is_debug(Some(false))),
      ).await?;
      if let Some(org_model) = org_model {
        input.org_id_lbl = org_model.lbl.into();
      }
    }
    let input = input;
    
    let new_id: WxwAppId = get_short_uuid().into();
    let unique_keys = get_unique_keys_wxw_app(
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
          let err_msg = "企微应用 重复";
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
    
    let old_models = find_by_unique_wxw_app(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<WxwAppId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_wxw_app(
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
      update_by_id_wxw_app(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * 23 * 3 + 60);
  
  sql_fields += "id";
  sql_fields += ",create_time";
  sql_fields += ",update_time";
  sql_fields += ",create_usr_id";
  sql_fields += ",create_usr_id_lbl";
  sql_fields += ",update_usr_id";
  sql_fields += ",update_usr_id_lbl";
  sql_fields += ",tenant_id";
  // 应用名称
  sql_fields += ",lbl";
  // 企业ID
  sql_fields += ",corpid";
  // 应用ID
  sql_fields += ",agentid";
  // 可信域名
  sql_fields += ",domain_id";
  // 应用密钥
  sql_fields += ",corpsecret";
  // 应用回调Token
  sql_fields += ",notify_token";
  // 应用回调AESKey
  sql_fields += ",notify_aeskey";
  // 通讯录密钥
  sql_fields += ",contactsecret";
  // 通讯录回调Token
  sql_fields += ",contact_notify_token";
  // 通讯录回调AESKey
  sql_fields += ",contact_notify_aeskey";
  // 发送企微消息
  sql_fields += ",is_send_msg";
  // 锁定
  sql_fields += ",is_locked";
  // 启用
  sql_fields += ",is_enabled";
  // 排序
  sql_fields += ",order_by";
  // 备注
  sql_fields += ",rem";
  // 所属组织
  sql_fields += ",org_id_lbl";
  // 所属组织
  sql_fields += ",org_id";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 23 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: WxwAppId = inputs2_ids[i];
    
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
    // 应用名称
    if let Some(lbl) = input.lbl {
      sql_values += ",?";
      args.push(lbl.into());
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
    // 应用ID
    if let Some(agentid) = input.agentid {
      sql_values += ",?";
      args.push(agentid.into());
    } else {
      sql_values += ",default";
    }
    // 可信域名
    if let Some(domain_id) = input.domain_id {
      sql_values += ",?";
      args.push(domain_id.into());
    } else {
      sql_values += ",default";
    }
    // 应用密钥
    if let Some(corpsecret) = input.corpsecret {
      sql_values += ",?";
      args.push(encrypt(&corpsecret).into());
    } else {
      sql_values += ",default";
    }
    // 应用回调Token
    if let Some(notify_token) = input.notify_token {
      sql_values += ",?";
      args.push(encrypt(&notify_token).into());
    } else {
      sql_values += ",default";
    }
    // 应用回调AESKey
    if let Some(notify_aeskey) = input.notify_aeskey {
      sql_values += ",?";
      args.push(encrypt(&notify_aeskey).into());
    } else {
      sql_values += ",default";
    }
    // 通讯录密钥
    if let Some(contactsecret) = input.contactsecret {
      sql_values += ",?";
      args.push(encrypt(&contactsecret).into());
    } else {
      sql_values += ",default";
    }
    // 通讯录回调Token
    if let Some(contact_notify_token) = input.contact_notify_token {
      sql_values += ",?";
      args.push(encrypt(&contact_notify_token).into());
    } else {
      sql_values += ",default";
    }
    // 通讯录回调AESKey
    if let Some(contact_notify_aeskey) = input.contact_notify_aeskey {
      sql_values += ",?";
      args.push(encrypt(&contact_notify_aeskey).into());
    } else {
      sql_values += ",default";
    }
    // 发送企微消息
    if let Some(is_send_msg) = input.is_send_msg {
      sql_values += ",?";
      args.push(is_send_msg.into());
    } else {
      sql_values += ",default";
    }
    // 锁定
    if let Some(is_locked) = input.is_locked {
      sql_values += ",?";
      args.push(is_locked.into());
    } else {
      sql_values += ",default";
    }
    // 启用
    if let Some(is_enabled) = input.is_enabled {
      sql_values += ",?";
      args.push(is_enabled.into());
    } else {
      sql_values += ",default";
    }
    // 排序
    if let Some(order_by) = input.order_by {
      sql_values += ",?";
      args.push(order_by.into());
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
    // 所属组织
    if let Some(org_id_lbl) = input.org_id_lbl {
      sql_values += ",?";
      args.push(org_id_lbl.into());
    } else {
      sql_values += ",default";
    }
    // 所属组织
    if let Some(org_id) = input.org_id {
      sql_values += ",?";
      args.push(org_id.into());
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
  
  del_cache_wxw_app().await?;
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;
  
  del_cache_wxw_app().await?;
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_wxw_app(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_wxw_app
/// 创建企微应用并返回
#[allow(dead_code)]
pub async fn create_return_wxw_app(
  #[allow(unused_mut)]
  mut input: WxwAppInput,
  options: Option<Options>,
) -> Result<WxwAppModel> {
  
  let id = create_wxw_app(
    input.clone(),
    options,
  ).await?;
  
  let model_wxw_app = find_by_id_wxw_app(
    id,
    options,
  ).await?;
  
  let model_wxw_app = match model_wxw_app {
    Some(model) => model,
    None => {
      let err_msg = "create_return_wxw_app: model_wxw_app.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_wxw_app)
}

// MARK: create_wxw_app
/// 创建企微应用
#[allow(dead_code)]
pub async fn create_wxw_app(
  #[allow(unused_mut)]
  mut input: WxwAppInput,
  options: Option<Options>,
) -> Result<WxwAppId> {
  
  let table = get_table_name_wxw_app();
  let method = "create_wxw_app";
  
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

// MARK: update_tenant_by_id_wxw_app
/// 企微应用根据id修改租户id
pub async fn update_tenant_by_id_wxw_app(
  id: WxwAppId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wxw_app();
  let method = "update_tenant_by_id_wxw_app";
  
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

// MARK: sync_usr_lbl_by_usr_id_wxw_app
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_wxw_app(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wxw_app();
  let method = "sync_usr_lbl_by_usr_id_wxw_app";
  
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
    del_cache_wxw_app().await?;
  }
  
  Ok(num)
}

// MARK: update_by_id_wxw_app
/// 根据 id 修改企微应用
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_wxw_app(
  id: WxwAppId,
  mut input: WxwAppInput,
  options: Option<Options>,
) -> Result<WxwAppId> {
  
  let table = get_table_name_wxw_app();
  let method = "update_by_id_wxw_app";
  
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

  // 所属组织
  if (input.org_id_lbl.is_none() || input.org_id_lbl.as_ref().unwrap().is_empty())
    && input.org_id.is_some()
    && !input.org_id.as_ref().unwrap().is_empty()
  {
    let org_model = crate::base::org::org_dao::find_by_id_org(
      input.org_id.clone().unwrap(),
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(org_model) = org_model {
      input.org_id_lbl = org_model.lbl.into();
    }
  }
  
  let old_model = find_by_id_wxw_app(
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
    
    let models = find_by_unique_wxw_app(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<WxwAppModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "企微应用 重复";
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * 23 + 20) * 3);
  
  let mut field_num: usize = 0;
  
  if let Some(tenant_id) = input.tenant_id {
    field_num += 1;
    sql_fields += "tenant_id=?,";
    args.push(tenant_id.into());
  }
  // 应用名称
  if let Some(lbl) = input.lbl.clone() {
    field_num += 1;
    sql_fields += "lbl=?,";
    args.push(lbl.into());
  }
  // 企业ID
  if let Some(corpid) = input.corpid.clone() {
    field_num += 1;
    sql_fields += "corpid=?,";
    args.push(corpid.into());
  }
  // 应用ID
  if let Some(agentid) = input.agentid.clone() {
    field_num += 1;
    sql_fields += "agentid=?,";
    args.push(agentid.into());
  }
  // 可信域名
  if let Some(domain_id) = input.domain_id {
    field_num += 1;
    sql_fields += "domain_id=?,";
    args.push(domain_id.into());
  }
  // 应用密钥
  if let Some(corpsecret) = input.corpsecret.clone() {
    field_num += 1;
    sql_fields += "corpsecret=?,";
    args.push(encrypt(&corpsecret).into());
  }
  // 应用回调Token
  if let Some(notify_token) = input.notify_token.clone() {
    field_num += 1;
    sql_fields += "notify_token=?,";
    args.push(encrypt(&notify_token).into());
  }
  // 应用回调AESKey
  if let Some(notify_aeskey) = input.notify_aeskey.clone() {
    field_num += 1;
    sql_fields += "notify_aeskey=?,";
    args.push(encrypt(&notify_aeskey).into());
  }
  // 通讯录密钥
  if let Some(contactsecret) = input.contactsecret.clone() {
    field_num += 1;
    sql_fields += "contactsecret=?,";
    args.push(encrypt(&contactsecret).into());
  }
  // 通讯录回调Token
  if let Some(contact_notify_token) = input.contact_notify_token.clone() {
    field_num += 1;
    sql_fields += "contact_notify_token=?,";
    args.push(encrypt(&contact_notify_token).into());
  }
  // 通讯录回调AESKey
  if let Some(contact_notify_aeskey) = input.contact_notify_aeskey.clone() {
    field_num += 1;
    sql_fields += "contact_notify_aeskey=?,";
    args.push(encrypt(&contact_notify_aeskey).into());
  }
  // 发送企微消息
  if let Some(is_send_msg) = input.is_send_msg {
    field_num += 1;
    sql_fields += "is_send_msg=?,";
    args.push(is_send_msg.into());
  }
  // 锁定
  if let Some(is_locked) = input.is_locked {
    field_num += 1;
    sql_fields += "is_locked=?,";
    args.push(is_locked.into());
  }
  // 启用
  if let Some(is_enabled) = input.is_enabled {
    field_num += 1;
    sql_fields += "is_enabled=?,";
    args.push(is_enabled.into());
  }
  // 排序
  if let Some(order_by) = input.order_by {
    field_num += 1;
    sql_fields += "order_by=?,";
    args.push(order_by.into());
  }
  // 备注
  if let Some(rem) = input.rem.clone() {
    field_num += 1;
    sql_fields += "rem=?,";
    args.push(rem.into());
  }
  // 所属组织
  if let Some(org_id_lbl) = input.org_id_lbl {
    field_num += 1;
    sql_fields += "org_id_lbl=?,";
    args.push(org_id_lbl.into());
  }
  // 所属组织
  if let Some(org_id) = input.org_id {
    field_num += 1;
    sql_fields += "org_id=?,";
    args.push(org_id.into());
  }
  
  if field_num > 0 {
    del_cache_wxw_app().await?;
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
    
    del_cache_wxw_app().await?;
    
  }
  
  Ok(id)
}

// MARK: update_by_id_return_wxw_app
/// 根据 id 更新企微应用, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_wxw_app(
  id: WxwAppId,
  input: WxwAppInput,
  options: Option<Options>,
) -> Result<WxwAppModel> {
  
  update_by_id_wxw_app(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_wxw_app(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "企微应用 update_by_id_return_wxw_app id: {id}",
    )),
  }
}

/// 获取需要清空缓存的表名
#[allow(dead_code)]
fn get_cache_tables() -> Vec<&'static str> {
  let table = get_table_name_wxw_app();
  vec![
    table,
    "base_domain",
    "base_org",
  ]
}

// MARK: del_cache_wxw_app
/// 清空缓存
#[allow(dead_code)]
pub async fn del_cache_wxw_app() -> Result<()> {
  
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

// MARK: delete_by_ids_wxw_app
/// 根据 ids 删除企微应用
#[allow(unused_variables)]
pub async fn delete_by_ids_wxw_app(
  ids: Vec<WxwAppId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app();
  let method = "delete_by_ids_wxw_app";
  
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
  
  del_cache_wxw_app().await?;
  
  let old_models = find_by_ids_wxw_app(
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
  
  del_cache_wxw_app().await?;
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}

// MARK: get_is_enabled_by_id_wxw_app
/// 根据 id 查找企微应用是否已启用
/// 记录不存在则返回 false
pub async fn get_is_enabled_by_id_wxw_app(
  id: WxwAppId,
  options: Option<Options>,
) -> Result<bool> {
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let model = find_by_id_wxw_app(
    id,
    options,
  ).await?;
  
  let is_enabled = {
    if let Some(model) = model {
      model.is_enabled == 1
    } else {
      false
    }
  };
  
  Ok(is_enabled)
}

// MARK: enable_by_ids_wxw_app
/// 根据 ids 启用或者禁用企微应用
pub async fn enable_by_ids_wxw_app(
  ids: Vec<WxwAppId>,
  is_enabled: u8,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app();
  let method = "enable_by_ids_wxw_app";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    msg += &format!(" is_enabled: {is_enabled:?}");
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
  
  del_cache_wxw_app().await?;
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_enabled=? where id=? limit 1");
    
    args.push(is_enabled.into());
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
  }
  
  del_cache_wxw_app().await?;
  
  Ok(num)
}

// MARK: get_is_locked_by_id_wxw_app
/// 根据 id 查找企微应用是否已锁定
/// 已锁定的记录不能修改和删除
/// 记录不存在则返回 false
pub async fn get_is_locked_by_id_wxw_app(
  id: WxwAppId,
  options: Option<Options>,
) -> Result<bool> {
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let model = find_by_id_wxw_app(
    id,
    options,
  ).await?;
  
  let is_locked = {
    if let Some(model) = model {
      model.is_locked == 1
    } else {
      false
    }
  };
  
  Ok(is_locked)
}

// MARK: lock_by_ids_wxw_app
/// 根据 ids 锁定或者解锁企微应用
pub async fn lock_by_ids_wxw_app(
  ids: Vec<WxwAppId>,
  is_locked: u8,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app();
  let method = "lock_by_ids_wxw_app";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    msg += &format!(" is_locked: {is_locked:?}");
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
  
  del_cache_wxw_app().await?;
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_locked=? where id=? limit 1");
    
    args.push(is_locked.into());
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
  }
  
  del_cache_wxw_app().await?;
  
  Ok(num)
}

// MARK: revert_by_ids_wxw_app
/// 根据 ids 还原企微应用
pub async fn revert_by_ids_wxw_app(
  ids: Vec<WxwAppId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app();
  let method = "revert_by_ids_wxw_app";
  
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
  
  del_cache_wxw_app().await?;
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_deleted=0 where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    let mut old_model = find_one_wxw_app(
      WxwAppSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_wxw_app(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: WxwAppInput = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_wxw_app(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<WxwAppModel> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {
        let err_msg = "企微应用 重复";
        return Err(eyre!(err_msg));
      }
    }
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
    
  }
  
  del_cache_wxw_app().await?;
  
  Ok(num)
}

// MARK: force_delete_by_ids_wxw_app
/// 根据 ids 彻底删除企微应用
#[allow(unused_variables)]
pub async fn force_delete_by_ids_wxw_app(
  ids: Vec<WxwAppId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wxw_app();
  let method = "force_delete_by_ids_wxw_app";
  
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
  
  del_cache_wxw_app().await?;
  
  let mut num = 0;
  for id in ids.clone() {
    
    let old_model = find_one_wxw_app(
      Some(WxwAppSearch {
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
  
  del_cache_wxw_app().await?;
  
  Ok(num)
}

// MARK: find_last_order_by_wxw_app
/// 查找 企微应用 order_by 字段的最大值
pub async fn find_last_order_by_wxw_app(
  search: Option<WxwAppSearch>,
  options: Option<Options>,
) -> Result<u32> {
  
  let table = get_table_name_wxw_app();
  let method = "find_last_order_by_wxw_app";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let msg = format!("{table}.{method}:");
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())?;
  
  let sql = format!(r#"select f.order_by from (select t.order_by
  from {from_query} where {where_query} group by t.id order by t.order_by desc limit 1) f"#);
  
  let args: Vec<_> = args.into();
  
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
  
  let order_by = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: u32;
      let res = serde_json::from_str::<u32>(&str);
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
  
  let order_by: u32 = if let Some(order_by) = order_by {
    order_by
  } else {
    let model = query_one::<OrderByModel>(
      sql,
      args,
      options,
    ).await?;
    let order_by = {
      if let Some(model) = model {
        model.order_by
      } else {
        0
      }
    };
    if cache_enabled {
      let str = serde_json::to_string(&order_by)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    order_by
  };
  
  Ok(order_by)
}

// MARK: validate_is_enabled_wxw_app
/// 校验企微应用是否启用
#[allow(dead_code)]
pub async fn validate_is_enabled_wxw_app(
  model: &WxwAppModel,
) -> Result<()> {
  if model.is_enabled == 0 {
    let err_msg = String::from("企微应用已禁用");
    return Err(eyre!(err_msg));
  }
  Ok(())
}

// MARK: validate_option_wxw_app
/// 校验企微应用是否存在
#[allow(dead_code)]
pub async fn validate_option_wxw_app(
  model: Option<WxwAppModel>,
) -> Result<WxwAppModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("企微应用不存在");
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

// MARK: validate_wxw_app
/// 校验企微应用增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_wxw_app(
  input: &WxwAppInput,
  mode: ValidateMode,
) -> Result<()> {
  
  use crate::common::validators::required::required;
  use crate::common::validators::chars_max_length::chars_max_length;
  
  // 新增时校验必填
  if mode == ValidateMode::Create {
  
    // 应用名称
    required(
      input.lbl.as_ref().filter(|s| !s.is_empty()).is_none(),
      "应用名称",
    )?;
  
    // 企业ID
    required(
      input.corpid.as_ref().filter(|s| !s.is_empty()).is_none(),
      "企业ID",
    )?;
  
    // 应用ID
    required(
      input.agentid.as_ref().filter(|s| !s.is_empty()).is_none(),
      "应用ID",
    )?;
  
    // 可信域名
    required(
      input.domain_id.filter(|v| !v.is_empty()).is_none(),
      "可信域名",
    )?;
  
    // 应用密钥
    required(
      input.corpsecret.as_ref().filter(|s| !s.is_empty()).is_none(),
      "应用密钥",
    )?;
  }
  
  // 应用名称
  chars_max_length(
    input.lbl.clone(),
    45,
    "应用名称",
  )?;
  
  // 企业ID
  chars_max_length(
    input.corpid.clone(),
    18,
    "企业ID",
  )?;
  
  // 应用ID
  chars_max_length(
    input.agentid.clone(),
    7,
    "应用ID",
  )?;
  
  // 应用密钥
  chars_max_length(
    input.corpsecret.clone(),
    120,
    "应用密钥",
  )?;
  
  // 应用回调Token
  chars_max_length(
    input.notify_token.clone(),
    512,
    "应用回调Token",
  )?;
  
  // 应用回调AESKey
  chars_max_length(
    input.notify_aeskey.clone(),
    512,
    "应用回调AESKey",
  )?;
  
  // 通讯录密钥
  chars_max_length(
    input.contactsecret.clone(),
    120,
    "通讯录密钥",
  )?;
  
  // 通讯录回调Token
  chars_max_length(
    input.contact_notify_token.clone(),
    512,
    "通讯录回调Token",
  )?;
  
  // 通讯录回调AESKey
  chars_max_length(
    input.contact_notify_aeskey.clone(),
    512,
    "通讯录回调AESKey",
  )?;
  
  // 备注
  chars_max_length(
    input.rem.clone(),
    100,
    "备注",
  )?;
  
  Ok(())
}
