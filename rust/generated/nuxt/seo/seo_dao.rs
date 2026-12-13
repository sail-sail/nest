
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

use super::seo_model::*;

use crate::base::tenant::tenant_model::TenantId;
#[allow(unused_imports)]
use crate::base::usr::usr_model::UsrId;

use crate::base::usr::usr_dao::find_by_id_usr;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&SeoSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);
  
  let mut where_query = String::with_capacity(80 * 15 * 6);
  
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
  // 图标
  {
    let ico = match search {
      Some(item) => item.ico.clone(),
      None => None,
    };
    if let Some(ico) = ico {
      where_query.push_str(" and t.ico=?");
      args.push(ico.into());
    }
    let ico_like = match search {
      Some(item) => item.ico_like.clone(),
      None => None,
    };
    if let Some(ico_like) = ico_like && !ico_like.is_empty() {
      where_query.push_str(" and t.ico like ?");
      args.push(format!("%{}%", sql_like(&ico_like)).into());
    }
  }
  // 标题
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
  // 分享图片
  {
    let og_image = match search {
      Some(item) => item.og_image.clone(),
      None => None,
    };
    if let Some(og_image) = og_image {
      where_query.push_str(" and t.og_image=?");
      args.push(og_image.into());
    }
    let og_image_like = match search {
      Some(item) => item.og_image_like.clone(),
      None => None,
    };
    if let Some(og_image_like) = og_image_like && !og_image_like.is_empty() {
      where_query.push_str(" and t.og_image like ?");
      args.push(format!("%{}%", sql_like(&og_image_like)).into());
    }
  }
  // 分享标题
  {
    let og_title = match search {
      Some(item) => item.og_title.clone(),
      None => None,
    };
    if let Some(og_title) = og_title {
      where_query.push_str(" and t.og_title=?");
      args.push(og_title.into());
    }
    let og_title_like = match search {
      Some(item) => item.og_title_like.clone(),
      None => None,
    };
    if let Some(og_title_like) = og_title_like && !og_title_like.is_empty() {
      where_query.push_str(" and t.og_title like ?");
      args.push(format!("%{}%", sql_like(&og_title_like)).into());
    }
  }
  // 分享描述
  {
    let og_description = match search {
      Some(item) => item.og_description.clone(),
      None => None,
    };
    if let Some(og_description) = og_description {
      where_query.push_str(" and t.og_description=?");
      args.push(og_description.into());
    }
    let og_description_like = match search {
      Some(item) => item.og_description_like.clone(),
      None => None,
    };
    if let Some(og_description_like) = og_description_like && !og_description_like.is_empty() {
      where_query.push_str(" and t.og_description like ?");
      args.push(format!("%{}%", sql_like(&og_description_like)).into());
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
  Ok(where_query)
}

#[allow(unused_variables)]
fn get_from_query(
  args: &mut QueryArgs,
  search: Option<&SeoSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"nuxt_seo t"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_seo
/// 根据搜索条件和分页查找SEO优化列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_seo(
  search: Option<SeoSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<SeoModel>> {
  
  let table = get_table_name_seo();
  let method = "find_all_seo";
  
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
      let res2: Vec<SeoModel>;
      let res = serde_json::from_str::<Vec<SeoModel>>(&str);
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
  
  let mut res: Vec<SeoModel> = if let Some(res) = res {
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

// MARK: find_count_seo
/// 根据条件查找SEO优化总数
pub async fn find_count_seo(
  search: Option<SeoSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_seo();
  let method = "find_count_seo";
  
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

// MARK: get_field_comments_seo
/// 获取SEO优化字段注释
#[allow(unused_mut)]
pub fn get_field_comments_seo(
  _options: Option<Options>,
) -> Result<SeoFieldComment> {
  
  let mut field_comments = SeoFieldComment {
    id: "ID".into(),
    ico: "图标".into(),
    lbl: "标题".into(),
    description: "描述".into(),
    og_image: "分享图片".into(),
    og_title: "分享标题".into(),
    og_description: "分享描述".into(),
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
  };
  Ok(field_comments)
}

// MARK: find_one_ok_seo
/// 根据条件查找第一个SEO优化, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_seo(
  search: Option<SeoSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<SeoModel> {
  
  let table = get_table_name_seo();
  let method = "find_one_ok_seo";
  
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
  
  let seo_model = find_one_seo(
    search,
    sort,
    options,
  ).await?;
  
  let Some(seo_model) = seo_model else {
    let err_msg = "此 SEO优化 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(seo_model)
}

// MARK: find_one_seo
/// 根据条件查找第一个SEO优化
#[allow(dead_code)]
pub async fn find_one_seo(
  search: Option<SeoSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<SeoModel>> {
  
  let table = get_table_name_seo();
  let method = "find_one_seo";
  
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
  
  let res = find_all_seo(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<SeoModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_seo
/// 根据 id 查找SEO优化, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_seo(
  id: SeoId,
  options: Option<Options>,
) -> Result<SeoModel> {
  
  let table = get_table_name_seo();
  let method = "find_by_id_ok_seo";
  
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
  
  let seo_model = find_by_id_seo(
    id,
    options,
  ).await?;
  
  let Some(seo_model) = seo_model else {
    let err_msg = String::from("此 SEO优化 已被删除");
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
  
  Ok(seo_model)
}

// MARK: find_by_id_seo
/// 根据 id 查找SEO优化
pub async fn find_by_id_seo(
  id: SeoId,
  options: Option<Options>,
) -> Result<Option<SeoModel>> {
  
  let table = get_table_name_seo();
  let method = "find_by_id_seo";
  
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
  
  let search = SeoSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let seo_model = find_one_seo(
    search,
    None,
    options,
  ).await?;
  
  Ok(seo_model)
}

// MARK: find_by_ids_ok_seo
/// 根据 ids 查找SEO优化, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_seo(
  ids: Vec<SeoId>,
  options: Option<Options>,
) -> Result<Vec<SeoModel>> {
  
  let table = get_table_name_seo();
  let method = "find_by_ids_ok_seo";
  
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
  
  let seo_models = find_by_ids_seo(
    ids.clone(),
    options,
  ).await?;
  
  if seo_models.len() != len {
    let err_msg = String::from("此 SEO优化 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut seo_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = seo_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      seo_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 SEO优化 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(seo_models_res)
}

// MARK: find_by_ids_seo
/// 根据 ids 查找SEO优化
#[allow(dead_code)]
pub async fn find_by_ids_seo(
  ids: Vec<SeoId>,
  options: Option<Options>,
) -> Result<Vec<SeoModel>> {
  
  let table = get_table_name_seo();
  let method = "find_by_ids_seo";
  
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
  
  let search = SeoSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let seo_models = find_all_seo(
    search,
    None,
    None,
    options,
  ).await?;
  
  let seo_models = ids
    .into_iter()
    .filter_map(|id| {
      seo_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<SeoModel>>();
  
  Ok(seo_models)
}

// MARK: exists_seo
/// 根据搜索条件判断SEO优化是否存在
#[allow(dead_code)]
pub async fn exists_seo(
  search: Option<SeoSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_seo();
  let method = "exists_seo";
  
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

// MARK: exists_by_id_seo
/// 根据 id 判断SEO优化是否存在
#[allow(dead_code)]
pub async fn exists_by_id_seo(
  id: SeoId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_seo();
  let method = "exists_by_id_seo";
  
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
  
  let search = SeoSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_seo(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_seo
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_seo(
  search: SeoSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<SeoModel>> {
  
  let table = get_table_name_seo();
  let method = "find_by_unique_seo";
  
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
    let model = find_by_id_seo(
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
  input: &SeoInput,
  model: &SeoModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  false
}

// MARK: check_by_unique_seo
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_seo(
  input: SeoInput,
  model: SeoModel,
  options: Option<Options>,
) -> Result<Option<SeoId>> {
  
  let table = get_table_name_seo();
  let method = "check_by_unique_seo";
  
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
    let id = update_by_id_seo(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "SEO优化 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_seo
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_seo(
  input: SeoInput,
) -> Result<SeoInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  Ok(input)
}

// MARK: creates_return_seo
/// 批量创建SEO优化并返回
#[allow(dead_code)]
pub async fn creates_return_seo(
  inputs: Vec<SeoInput>,
  options: Option<Options>,
) -> Result<Vec<SeoModel>> {
  
  let table = get_table_name_seo();
  let method = "creates_return_seo";
  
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
  
  let models_seo = find_by_ids_seo(
    ids,
    options,
  ).await?;
  
  Ok(models_seo)
}

// MARK: creates_seo
/// 批量创建SEO优化
pub async fn creates_seo(
  inputs: Vec<SeoInput>,
  options: Option<Options>,
) -> Result<Vec<SeoId>> {
  
  let table = get_table_name_seo();
  let method = "creates_seo";
  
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
pub fn get_unique_keys_seo(
  input: &SeoInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(0);
  
  let tenant_id: Option<TenantId> = input.tenant_id.or_else(get_auth_tenant_id);
  let tenant_id = tenant_id
    .map(|item| item.as_str().to_owned())
    .unwrap_or_default();
  
  keys
}

/// 批量创建SEO优化
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<SeoInput>,
  options: Option<Options>,
) -> Result<Vec<SeoId>> {
  
  let table = get_table_name_seo();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();
  
  let mut ids2: Vec<SeoId> = vec![];
  let mut inputs2: Vec<SeoInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<SeoId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, SeoId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(SeoId, SeoInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;
    let input = input;
    
    let new_id: SeoId = get_short_uuid().into();
    let unique_keys = get_unique_keys_seo(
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
          let err_msg = "SEO优化 重复";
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
    
    let old_models = find_by_unique_seo(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<SeoId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_seo(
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
      update_by_id_seo(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * 15 * 3 + 60);
  
  sql_fields += "id";
  sql_fields += ",create_time";
  sql_fields += ",update_time";
  sql_fields += ",create_usr_id";
  sql_fields += ",create_usr_id_lbl";
  sql_fields += ",update_usr_id";
  sql_fields += ",update_usr_id_lbl";
  sql_fields += ",tenant_id";
  // 图标
  sql_fields += ",ico";
  // 标题
  sql_fields += ",lbl";
  // 描述
  sql_fields += ",description";
  // 分享图片
  sql_fields += ",og_image";
  // 分享标题
  sql_fields += ",og_title";
  // 分享描述
  sql_fields += ",og_description";
  // 排序
  sql_fields += ",order_by";
  // 备注
  sql_fields += ",rem";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 15 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: SeoId = inputs2_ids[i];
    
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
    // 图标
    if let Some(ico) = input.ico {
      sql_values += ",?";
      args.push(ico.into());
    } else {
      sql_values += ",default";
    }
    // 标题
    if let Some(lbl) = input.lbl {
      sql_values += ",?";
      args.push(lbl.into());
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
    // 分享图片
    if let Some(og_image) = input.og_image {
      sql_values += ",?";
      args.push(og_image.into());
    } else {
      sql_values += ",default";
    }
    // 分享标题
    if let Some(og_title) = input.og_title {
      sql_values += ",?";
      args.push(og_title.into());
    } else {
      sql_values += ",default";
    }
    // 分享描述
    if let Some(og_description) = input.og_description {
      sql_values += ",?";
      args.push(og_description.into());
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
    
    sql_values.push(')');
    if i < inputs2_len - 1 {
      sql_values.push(',');
    }
    
  }
  
  let sql = format!("insert into {table} ({sql_fields}) values {sql_values}");
  
  let args: Vec<_> = args.into();
  
  del_cache_seo().await?;
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;
  
  del_cache_seo().await?;
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_seo(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_seo
/// 创建SEO优化并返回
#[allow(dead_code)]
pub async fn create_return_seo(
  #[allow(unused_mut)]
  mut input: SeoInput,
  options: Option<Options>,
) -> Result<SeoModel> {
  
  let id = create_seo(
    input.clone(),
    options,
  ).await?;
  
  let model_seo = find_by_id_seo(
    id,
    options,
  ).await?;
  
  let model_seo = match model_seo {
    Some(model) => model,
    None => {
      let err_msg = "create_return_seo: model_seo.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_seo)
}

// MARK: create_seo
/// 创建SEO优化
#[allow(dead_code)]
pub async fn create_seo(
  #[allow(unused_mut)]
  mut input: SeoInput,
  options: Option<Options>,
) -> Result<SeoId> {
  
  let table = get_table_name_seo();
  let method = "create_seo";
  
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

// MARK: update_tenant_by_id_seo
/// SEO优化根据id修改租户id
pub async fn update_tenant_by_id_seo(
  id: SeoId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_seo();
  let method = "update_tenant_by_id_seo";
  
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

// MARK: sync_usr_lbl_by_usr_id_seo
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_seo(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_seo();
  let method = "sync_usr_lbl_by_usr_id_seo";
  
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
    del_cache_seo().await?;
  }
  
  Ok(num)
}

// MARK: update_by_id_seo
/// 根据 id 修改SEO优化
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_seo(
  id: SeoId,
  mut input: SeoInput,
  options: Option<Options>,
) -> Result<SeoId> {
  
  let table = get_table_name_seo();
  let method = "update_by_id_seo";
  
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
  
  let old_model = find_by_id_seo(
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
    
    let models = find_by_unique_seo(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<SeoModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "SEO优化 重复";
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * 15 + 20) * 3);
  
  let mut field_num: usize = 0;
  
  if let Some(tenant_id) = input.tenant_id {
    field_num += 1;
    sql_fields += "tenant_id=?,";
    args.push(tenant_id.into());
  }
  // 图标
  if let Some(ico) = input.ico.clone() {
    field_num += 1;
    sql_fields += "ico=?,";
    args.push(ico.into());
  }
  // 标题
  if let Some(lbl) = input.lbl.clone() {
    field_num += 1;
    sql_fields += "lbl=?,";
    args.push(lbl.into());
  }
  // 描述
  if let Some(description) = input.description.clone() {
    field_num += 1;
    sql_fields += "description=?,";
    args.push(description.into());
  }
  // 分享图片
  if let Some(og_image) = input.og_image.clone() {
    field_num += 1;
    sql_fields += "og_image=?,";
    args.push(og_image.into());
  }
  // 分享标题
  if let Some(og_title) = input.og_title.clone() {
    field_num += 1;
    sql_fields += "og_title=?,";
    args.push(og_title.into());
  }
  // 分享描述
  if let Some(og_description) = input.og_description.clone() {
    field_num += 1;
    sql_fields += "og_description=?,";
    args.push(og_description.into());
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
  
  if field_num > 0 {
    del_cache_seo().await?;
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
    
    del_cache_seo().await?;
    
  }
  
  Ok(id)
}

// MARK: update_by_id_return_seo
/// 根据 id 更新SEO优化, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_seo(
  id: SeoId,
  input: SeoInput,
  options: Option<Options>,
) -> Result<SeoModel> {
  
  update_by_id_seo(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_seo(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "SEO优化 update_by_id_return_seo id: {id}",
    )),
  }
}

/// 获取需要清空缓存的表名
#[allow(dead_code)]
fn get_cache_tables() -> Vec<&'static str> {
  let table = get_table_name_seo();
  vec![
    table,
  ]
}

// MARK: del_cache_seo
/// 清空缓存
#[allow(dead_code)]
pub async fn del_cache_seo() -> Result<()> {
  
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

// MARK: delete_by_ids_seo
/// 根据 ids 删除SEO优化
#[allow(unused_variables)]
pub async fn delete_by_ids_seo(
  ids: Vec<SeoId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_seo();
  let method = "delete_by_ids_seo";
  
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
  
  del_cache_seo().await?;
  
  let old_models = find_by_ids_seo(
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
  
  del_cache_seo().await?;
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}

// MARK: revert_by_ids_seo
/// 根据 ids 还原SEO优化
pub async fn revert_by_ids_seo(
  ids: Vec<SeoId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_seo();
  let method = "revert_by_ids_seo";
  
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
  
  del_cache_seo().await?;
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_deleted=0 where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    let mut old_model = find_one_seo(
      SeoSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_seo(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: SeoInput = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_seo(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<SeoModel> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {
        let err_msg = "SEO优化 重复";
        return Err(eyre!(err_msg));
      }
    }
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
    
  }
  
  del_cache_seo().await?;
  
  Ok(num)
}

// MARK: force_delete_by_ids_seo
/// 根据 ids 彻底删除SEO优化
#[allow(unused_variables)]
pub async fn force_delete_by_ids_seo(
  ids: Vec<SeoId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_seo();
  let method = "force_delete_by_ids_seo";
  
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
  
  del_cache_seo().await?;
  
  let mut num = 0;
  for id in ids.clone() {
    
    let old_model = find_one_seo(
      Some(SeoSearch {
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
  
  del_cache_seo().await?;
  
  Ok(num)
}

// MARK: find_last_order_by_seo
/// 查找 SEO优化 order_by 字段的最大值
pub async fn find_last_order_by_seo(
  search: Option<SeoSearch>,
  options: Option<Options>,
) -> Result<u32> {
  
  let table = get_table_name_seo();
  let method = "find_last_order_by_seo";
  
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

// MARK: validate_option_seo
/// 校验SEO优化是否存在
#[allow(dead_code)]
pub async fn validate_option_seo(
  model: Option<SeoModel>,
) -> Result<SeoModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("SEO优化不存在");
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

// MARK: validate_seo
/// 校验SEO优化增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_seo(
  input: &SeoInput,
  mode: ValidateMode,
) -> Result<()> {
  
  use crate::common::validators::required::required;
  use crate::common::validators::chars_max_length::chars_max_length;
  
  // 新增时校验必填
  if mode == ValidateMode::Create {
  
    // 标题
    required(
      input.lbl.as_ref().filter(|s| !s.is_empty()).is_none(),
      "标题",
    )?;
  
    // 描述
    required(
      input.description.as_ref().filter(|s| !s.is_empty()).is_none(),
      "描述",
    )?;
  }
  
  // 图标
  chars_max_length(
    input.ico.clone(),
    22,
    "图标",
  )?;
  
  // 标题
  chars_max_length(
    input.lbl.clone(),
    100,
    "标题",
  )?;
  
  // 描述
  chars_max_length(
    input.description.clone(),
    120,
    "描述",
  )?;
  
  // 分享图片
  chars_max_length(
    input.og_image.clone(),
    22,
    "分享图片",
  )?;
  
  // 分享标题
  chars_max_length(
    input.og_title.clone(),
    45,
    "分享标题",
  )?;
  
  // 分享描述
  chars_max_length(
    input.og_description.clone(),
    120,
    "分享描述",
  )?;
  
  // 备注
  chars_max_length(
    input.rem.clone(),
    100,
    "备注",
  )?;
  
  Ok(())
}
