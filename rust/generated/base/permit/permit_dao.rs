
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
  OrderByModel,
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

use super::permit_model::*;
#[allow(unused_imports)]
use crate::base::menu::menu_model::MenuId;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&PermitSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let mut where_query = String::with_capacity(80 * 7 * 6);
  
  where_query.push_str(" 1=1");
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
  // 菜单
  {
    if let Some(menu_id) = search.and_then(|item| item.menu_id.as_deref()) {
      let arg = {
        if menu_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(menu_id.len());
          for item in menu_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.menu_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let menu_id_is_null: bool = match search {
      Some(item) => item.menu_id_is_null.unwrap_or(false),
      None => false,
    };
    if menu_id_is_null {
      where_query.push_str(" and t.menu_id is null");
    }
  }
  {
    let menu_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.menu_id_lbl.clone(),
      None => None,
    };
    if let Some(menu_id_lbl) = menu_id_lbl {
      let arg = {
        if menu_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(menu_id_lbl.len());
          for item in menu_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and menu_id_lbl.lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let menu_id_lbl_like = match search {
      Some(item) => item.menu_id_lbl_like.clone(),
      None => None,
    };
    if let Some(menu_id_lbl_like) = menu_id_lbl_like {
      where_query.push_str(" and menu_id_lbl.lbl like ?");
      args.push(format!("%{}%", sql_like(&menu_id_lbl_like)).into());
    }
  }
  // 编码
  {
    let code = match search {
      Some(item) => item.code.clone(),
      None => None,
    };
    if let Some(code) = code {
      where_query.push_str(" and t.code=?");
      args.push(code.into());
    }
    let code_like = match search {
      Some(item) => item.code_like.clone(),
      None => None,
    };
    if let Some(code_like) = code_like && !code_like.is_empty() {
      where_query.push_str(" and t.code like ?");
      args.push(format!("%{}%", sql_like(&code_like)).into());
    }
  }
  // 名称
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
  Ok(where_query)
}

#[allow(unused_variables)]
fn get_from_query(
  args: &mut QueryArgs,
  search: Option<&PermitSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"base_permit t
  left join base_menu menu_id_lbl on menu_id_lbl.id=t.menu_id"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_permit
/// 根据搜索条件和分页查找按钮权限列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_permit(
  search: Option<PermitSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let table = get_table_name_permit();
  let method = "find_all_permit";
  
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
  // 菜单
  if let Some(search) = &search && let Some(menu_id) = &search.menu_id {
    let len = menu_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.menu_id.length > {ids_limit}"));
    }
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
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
  ,menu_id_lbl.lbl menu_id_lbl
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
      let res2: Vec<PermitModel>;
      let res = serde_json::from_str::<Vec<PermitModel>>(&str);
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
  
  let mut res: Vec<PermitModel> = if let Some(res) = res {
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

// MARK: find_count_permit
/// 根据条件查找按钮权限总数
pub async fn find_count_permit(
  search: Option<PermitSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_permit();
  let method = "find_count_permit";
  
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
  // 菜单
  if let Some(search) = &search && search.menu_id.is_some() {
    let len = search.menu_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.menu_id.length > {ids_limit}"));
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

// MARK: get_field_comments_permit
/// 获取按钮权限字段注释
#[allow(unused_mut)]
pub fn get_field_comments_permit(
  _options: Option<Options>,
) -> Result<PermitFieldComment> {
  
  let mut field_comments = PermitFieldComment {
    id: "ID".into(),
    menu_id: "菜单".into(),
    menu_id_lbl: "菜单".into(),
    code: "编码".into(),
    lbl: "名称".into(),
    order_by: "排序".into(),
    rem: "备注".into(),
  };
  Ok(field_comments)
}

// MARK: find_one_ok_permit
/// 根据条件查找第一个按钮权限, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_permit(
  search: Option<PermitSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<PermitModel> {
  
  let table = get_table_name_permit();
  let method = "find_one_ok_permit";
  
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
  
  let permit_model = find_one_permit(
    search,
    sort,
    options,
  ).await?;
  
  let Some(permit_model) = permit_model else {
    let err_msg = "此 按钮权限 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(permit_model)
}

// MARK: find_one_permit
/// 根据条件查找第一个按钮权限
#[allow(dead_code)]
pub async fn find_one_permit(
  search: Option<PermitSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<PermitModel>> {
  
  let table = get_table_name_permit();
  let method = "find_one_permit";
  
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
  
  let res = find_all_permit(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<PermitModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_permit
/// 根据 id 查找按钮权限, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_permit(
  id: PermitId,
  options: Option<Options>,
) -> Result<PermitModel> {
  
  let table = get_table_name_permit();
  let method = "find_by_id_ok_permit";
  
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
  
  let permit_model = find_by_id_permit(
    id,
    options,
  ).await?;
  
  let Some(permit_model) = permit_model else {
    let err_msg = String::from("此 按钮权限 已被删除");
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
  
  Ok(permit_model)
}

// MARK: find_by_id_permit
/// 根据 id 查找按钮权限
pub async fn find_by_id_permit(
  id: PermitId,
  options: Option<Options>,
) -> Result<Option<PermitModel>> {
  
  let table = get_table_name_permit();
  let method = "find_by_id_permit";
  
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
  
  let search = PermitSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let permit_model = find_one_permit(
    search,
    None,
    options,
  ).await?;
  
  Ok(permit_model)
}

// MARK: find_by_ids_ok_permit
/// 根据 ids 查找按钮权限, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_permit(
  ids: Vec<PermitId>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let table = get_table_name_permit();
  let method = "find_by_ids_ok_permit";
  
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
  
  let permit_models = find_by_ids_permit(
    ids.clone(),
    options,
  ).await?;
  
  if permit_models.len() != len {
    let err_msg = String::from("此 按钮权限 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut permit_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = permit_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      permit_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 按钮权限 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(permit_models_res)
}

// MARK: find_by_ids_permit
/// 根据 ids 查找按钮权限
#[allow(dead_code)]
pub async fn find_by_ids_permit(
  ids: Vec<PermitId>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let table = get_table_name_permit();
  let method = "find_by_ids_permit";
  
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
  
  let search = PermitSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let permit_models = find_all_permit(
    search,
    None,
    None,
    options,
  ).await?;
  
  let permit_models = ids
    .into_iter()
    .filter_map(|id| {
      permit_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<PermitModel>>();
  
  Ok(permit_models)
}

// MARK: exists_permit
/// 根据搜索条件判断按钮权限是否存在
#[allow(dead_code)]
pub async fn exists_permit(
  search: Option<PermitSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_permit();
  let method = "exists_permit";
  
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
  // 菜单
  if let Some(search) = &search && let Some(menu_id) = &search.menu_id {
    let len = menu_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.menu_id.length > {ids_limit}"));
    }
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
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

// MARK: exists_by_id_permit
/// 根据 id 判断按钮权限是否存在
#[allow(dead_code)]
pub async fn exists_by_id_permit(
  id: PermitId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_permit();
  let method = "exists_by_id_permit";
  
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
  
  let search = PermitSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_permit(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_permit
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_permit(
  search: PermitSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let table = get_table_name_permit();
  let method = "find_by_unique_permit";
  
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
    let model = find_by_id_permit(
      id,
      options,
    ).await?;
    return Ok(model.map_or_else(Vec::new, |m| vec![m]));
  }
  
  let mut models: Vec<PermitModel> = vec![];
  
  let mut models_tmp = if
    search.menu_id.is_none() ||
    search.code.is_none()
  {
    vec![]
  } else {
    let search = PermitSearch {
      menu_id: search.menu_id.clone(),
      code: search.code.clone(),
      ..Default::default()
    };
    
    find_all_permit(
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
  input: &PermitInput,
  model: &PermitModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  
  if
    input.menu_id.as_ref().is_some() && input.menu_id.as_ref().unwrap() == &model.menu_id &&
    input.code.as_ref().is_some() && input.code.as_ref().unwrap() == &model.code
  {
    return true;
  }
  false
}

// MARK: check_by_unique_permit
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_permit(
  input: PermitInput,
  model: PermitModel,
  options: Option<Options>,
) -> Result<Option<PermitId>> {
  
  let table = get_table_name_permit();
  let method = "check_by_unique_permit";
  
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
    let id = update_by_id_permit(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "按钮权限 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_permit
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_permit(
  input: PermitInput,
) -> Result<PermitInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  // 菜单
  if input.menu_id_lbl.is_some()
    && !input.menu_id_lbl.as_ref().unwrap().is_empty()
    && input.menu_id.is_none()
  {
    input.menu_id_lbl = input.menu_id_lbl.map(|item| 
      String::from(item.trim())
    );
    let model = crate::base::menu::menu_dao::find_one_menu(
      crate::base::menu::menu_model::MenuSearch {
        lbl: input.menu_id_lbl.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(model) = model {
      input.menu_id = model.id.into();
    }
  } else if
    (input.menu_id_lbl.is_none() || input.menu_id_lbl.as_ref().unwrap().is_empty())
    && input.menu_id.is_some()
  {
    let menu_model = crate::base::menu::menu_dao::find_one_menu(
      crate::base::menu::menu_model::MenuSearch {
        id: input.menu_id.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(menu_model) = menu_model {
      input.menu_id_lbl = menu_model.lbl.into();
    }
  }
  
  Ok(input)
}

// MARK: creates_return_permit
/// 批量创建按钮权限并返回
#[allow(dead_code)]
pub async fn creates_return_permit(
  inputs: Vec<PermitInput>,
  options: Option<Options>,
) -> Result<Vec<PermitModel>> {
  
  let table = get_table_name_permit();
  let method = "creates_return_permit";
  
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
  
  let models_permit = find_by_ids_permit(
    ids,
    options,
  ).await?;
  
  Ok(models_permit)
}

// MARK: creates_permit
/// 批量创建按钮权限
pub async fn creates_permit(
  inputs: Vec<PermitInput>,
  options: Option<Options>,
) -> Result<Vec<PermitId>> {
  
  let table = get_table_name_permit();
  let method = "creates_permit";
  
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
pub fn get_unique_keys_permit(
  input: &PermitInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(1);
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(2);
    if let Some(menu_id) = input.menu_id.as_ref() {
      parts.push(format!("menu_id={:?}", menu_id));
    }
    if let Some(code) = input.code.as_ref() {
      parts.push(format!("code={:?}", code));
    }
    if parts.len() == 2 {
      keys.push(parts.join("\u{1}"));
    }
  }
  
  keys
}

/// 批量创建按钮权限
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<PermitInput>,
  options: Option<Options>,
) -> Result<Vec<PermitId>> {
  
  let table = get_table_name_permit();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();
  
  let mut ids2: Vec<PermitId> = vec![];
  let mut inputs2: Vec<PermitInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<PermitId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, PermitId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(PermitId, PermitInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;
    let input = input;
    
    let new_id: PermitId = get_short_uuid().into();
    let unique_keys = get_unique_keys_permit(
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
          let err_msg = "按钮权限 重复";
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
    
    let old_models = find_by_unique_permit(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<PermitId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_permit(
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
      update_by_id_permit(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * 7 * 3 + 60);
  
  sql_fields += "id";
  // 菜单
  sql_fields += ",menu_id";
  // 编码
  sql_fields += ",code";
  // 名称
  sql_fields += ",lbl";
  // 排序
  sql_fields += ",order_by";
  // 备注
  sql_fields += ",rem";
  // 系统字段
  sql_fields += ",is_sys";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 7 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: PermitId = inputs2_ids[i];
    
    sql_values += "(?";
    args.push(id.into());
    // 菜单
    if let Some(menu_id) = input.menu_id {
      sql_values += ",?";
      args.push(menu_id.into());
    } else {
      sql_values += ",default";
    }
    // 编码
    if let Some(code) = input.code {
      sql_values += ",?";
      args.push(code.into());
    } else {
      sql_values += ",default";
    }
    // 名称
    if let Some(lbl) = input.lbl {
      sql_values += ",?";
      args.push(lbl.into());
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
    // 系统字段
    if let Some(is_sys) = input.is_sys {
      sql_values += ",?";
      args.push(is_sys.into());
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
  
  del_cache_permit().await?;
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;
  
  del_cache_permit().await?;
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_permit(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_permit
/// 创建按钮权限并返回
#[allow(dead_code)]
pub async fn create_return_permit(
  #[allow(unused_mut)]
  mut input: PermitInput,
  options: Option<Options>,
) -> Result<PermitModel> {
  
  let id = create_permit(
    input.clone(),
    options,
  ).await?;
  
  let model_permit = find_by_id_permit(
    id,
    options,
  ).await?;
  
  let model_permit = match model_permit {
    Some(model) => model,
    None => {
      let err_msg = "create_return_permit: model_permit.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_permit)
}

// MARK: create_permit
/// 创建按钮权限
#[allow(dead_code)]
pub async fn create_permit(
  #[allow(unused_mut)]
  mut input: PermitInput,
  options: Option<Options>,
) -> Result<PermitId> {
  
  let table = get_table_name_permit();
  let method = "create_permit";
  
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

// MARK: update_by_id_permit
/// 根据 id 修改按钮权限
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_permit(
  id: PermitId,
  mut input: PermitInput,
  options: Option<Options>,
) -> Result<PermitId> {
  
  let table = get_table_name_permit();
  let method = "update_by_id_permit";
  
  let is_debug = get_is_debug(options.as_ref());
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
  
  let old_model = find_by_id_permit(
    id,
    options,
  ).await?;
  
  let old_model = match old_model {
    Some(model) => model,
    None => {
      return Ok(id);
    }
  };
  
  // 不能修改系统记录的系统字段
  if old_model.is_sys == 1 {
    // 菜单
    input.menu_id = None;
    input.menu_id_lbl = None;
    // 编码
    input.code = None;
  }
  
  {
    let mut input = input.clone();
    input.id = None;
    
    let models = find_by_unique_permit(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<PermitModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "按钮权限 重复";
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * 7 + 20) * 3);
  
  let mut field_num: usize = 0;
  // 菜单
  if let Some(menu_id) = input.menu_id {
    field_num += 1;
    sql_fields += "menu_id=?,";
    args.push(menu_id.into());
  }
  // 编码
  if let Some(code) = input.code.clone() {
    field_num += 1;
    sql_fields += "code=?,";
    args.push(code.into());
  }
  // 名称
  if let Some(lbl) = input.lbl.clone() {
    field_num += 1;
    sql_fields += "lbl=?,";
    args.push(lbl.into());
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
  // 系统字段
  if let Some(is_sys) = input.is_sys {
    field_num += 1;
    sql_fields += "is_sys=?,";
    args.push(is_sys.into());
  }
  
  if field_num > 0 {
    del_cache_permit().await?;
  }
  
  if field_num > 0 {
    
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
    
    del_cache_permit().await?;
    
  }
  
  Ok(id)
}

// MARK: update_by_id_return_permit
/// 根据 id 更新按钮权限, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_permit(
  id: PermitId,
  input: PermitInput,
  options: Option<Options>,
) -> Result<PermitModel> {
  
  update_by_id_permit(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_permit(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "按钮权限 update_by_id_return_permit id: {id}",
    )),
  }
}

/// 获取需要清空缓存的表名
#[allow(dead_code)]
fn get_cache_tables() -> Vec<&'static str> {
  let table = get_table_name_permit();
  vec![
    table,
    "base_menu",
  ]
}

// MARK: del_cache_permit
/// 清空缓存
#[allow(dead_code)]
pub async fn del_cache_permit() -> Result<()> {
  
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

// MARK: delete_by_ids_permit
/// 根据 ids 删除按钮权限
#[allow(unused_variables)]
pub async fn delete_by_ids_permit(
  ids: Vec<PermitId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_permit();
  let method = "delete_by_ids_permit";
  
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
  
  del_cache_permit().await?;
  
  let old_models = find_by_ids_permit(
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
    
    if old_model.is_sys == 1 {
      let err_msg = "不能删除系统记录";
      return Err(eyre!(err_msg));
    }
    
    let mut args = QueryArgs::new();
    
    let sql = format!("delete from {table} where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
    {
      let mut args = QueryArgs::new();
      let sql = "update base_role_permit set is_deleted=1 where permit_id=? and is_deleted=0".to_owned();
      args.push(id.into());
      let args: Vec<_> = args.into();
      execute(
        sql,
        args,
        options,
      ).await?;
    }
  }
  
  del_cache_permit().await?;
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}

// MARK: find_last_order_by_permit
/// 查找 按钮权限 order_by 字段的最大值
pub async fn find_last_order_by_permit(
  search: Option<PermitSearch>,
  options: Option<Options>,
) -> Result<u32> {
  
  let table = get_table_name_permit();
  let method = "find_last_order_by_permit";
  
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

// MARK: validate_option_permit
/// 校验按钮权限是否存在
#[allow(dead_code)]
pub async fn validate_option_permit(
  model: Option<PermitModel>,
) -> Result<PermitModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("按钮权限不存在");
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

// MARK: validate_permit
/// 校验按钮权限增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_permit(
  input: &PermitInput,
  mode: ValidateMode,
) -> Result<()> {
  
  use crate::common::validators::required::required;
  use crate::common::validators::chars_max_length::chars_max_length;
  
  // 新增时校验必填
  if mode == ValidateMode::Create {
  
    // 名称
    required(
      input.lbl.as_ref().filter(|s| !s.is_empty()).is_none(),
      "名称",
    )?;
  }
  
  // 编码
  chars_max_length(
    input.code.clone(),
    45,
    "编码",
  )?;
  
  // 名称
  chars_max_length(
    input.lbl.clone(),
    100,
    "名称",
  )?;
  
  // 备注
  chars_max_length(
    input.rem.clone(),
    100,
    "备注",
  )?;
  
  Ok(())
}
