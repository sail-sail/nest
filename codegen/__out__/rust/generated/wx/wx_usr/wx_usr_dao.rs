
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

use crate::common::dict_detail::dict_detail_dao::get_dict;

use super::wx_usr_model::*;

use crate::base::tenant::tenant_model::TenantId;
#[allow(unused_imports)]
use crate::base::usr::usr_model::UsrId;

use crate::base::usr::usr_dao::find_by_id_usr;

#[allow(unused_variables)]
fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&WxUsrSearch>,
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
  // 用户
  {
    if let Some(usr_id) = search.and_then(|item| item.usr_id.as_deref()) {
      let arg = {
        if usr_id.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(usr_id.len());
          for item in usr_id {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.usr_id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let usr_id_is_null: bool = match search {
      Some(item) => item.usr_id_is_null.unwrap_or(false),
      None => false,
    };
    if usr_id_is_null {
      where_query.push_str(" and t.usr_id is null");
    }
  }
  {
    let usr_id_lbl: Option<Vec<String>> = match search {
      Some(item) => item.usr_id_lbl.clone(),
      None => None,
    };
    if let Some(usr_id_lbl) = usr_id_lbl {
      let arg = {
        if usr_id_lbl.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(usr_id_lbl.len());
          for item in usr_id_lbl {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and usr_id_lbl.lbl in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let usr_id_lbl_like = match search {
      Some(item) => item.usr_id_lbl_like.clone(),
      None => None,
    };
    if let Some(usr_id_lbl_like) = usr_id_lbl_like {
      where_query.push_str(" and usr_id_lbl.lbl like ?");
      args.push(format!("%{}%", sql_like(&usr_id_lbl_like)).into());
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
  // 昵称
  {
    let nick_name = match search {
      Some(item) => item.nick_name.clone(),
      None => None,
    };
    if let Some(nick_name) = nick_name {
      where_query.push_str(" and t.nick_name=?");
      args.push(nick_name.into());
    }
    let nick_name_like = match search {
      Some(item) => item.nick_name_like.clone(),
      None => None,
    };
    if let Some(nick_name_like) = nick_name_like && !nick_name_like.is_empty() {
      where_query.push_str(" and t.nick_name like ?");
      args.push(format!("%{}%", sql_like(&nick_name_like)).into());
    }
  }
  // 头像
  {
    let avatar_img = match search {
      Some(item) => item.avatar_img.clone(),
      None => None,
    };
    if let Some(avatar_img) = avatar_img {
      where_query.push_str(" and t.avatar_img=?");
      args.push(avatar_img.into());
    }
    let avatar_img_like = match search {
      Some(item) => item.avatar_img_like.clone(),
      None => None,
    };
    if let Some(avatar_img_like) = avatar_img_like && !avatar_img_like.is_empty() {
      where_query.push_str(" and t.avatar_img like ?");
      args.push(format!("%{}%", sql_like(&avatar_img_like)).into());
    }
  }
  // 手机
  {
    let mobile = match search {
      Some(item) => item.mobile.clone(),
      None => None,
    };
    if let Some(mobile) = mobile {
      where_query.push_str(" and t.mobile=?");
      args.push(mobile.into());
    }
    let mobile_like = match search {
      Some(item) => item.mobile_like.clone(),
      None => None,
    };
    if let Some(mobile_like) = mobile_like && !mobile_like.is_empty() {
      where_query.push_str(" and t.mobile like ?");
      args.push(format!("%{}%", sql_like(&mobile_like)).into());
    }
  }
  // 小程序用户唯一标识
  {
    let openid = match search {
      Some(item) => item.openid.clone(),
      None => None,
    };
    if let Some(openid) = openid {
      where_query.push_str(" and t.openid=?");
      args.push(openid.into());
    }
    let openid_like = match search {
      Some(item) => item.openid_like.clone(),
      None => None,
    };
    if let Some(openid_like) = openid_like && !openid_like.is_empty() {
      where_query.push_str(" and t.openid like ?");
      args.push(format!("%{}%", sql_like(&openid_like)).into());
    }
  }
  // 用户统一标识
  {
    let unionid = match search {
      Some(item) => item.unionid.clone(),
      None => None,
    };
    if let Some(unionid) = unionid {
      where_query.push_str(" and t.unionid=?");
      args.push(unionid.into());
    }
    let unionid_like = match search {
      Some(item) => item.unionid_like.clone(),
      None => None,
    };
    if let Some(unionid_like) = unionid_like && !unionid_like.is_empty() {
      where_query.push_str(" and t.unionid like ?");
      args.push(format!("%{}%", sql_like(&unionid_like)).into());
    }
  }
  // 性别
  {
    let gender: Option<Vec<i32>> = match search {
      Some(item) => item.gender.clone(),
      None => None,
    };
    if let Some(gender) = gender {
      let arg = {
        if gender.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(gender.len());
          for item in gender {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.gender in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  // 城市
  {
    let city = match search {
      Some(item) => item.city.clone(),
      None => None,
    };
    if let Some(city) = city {
      where_query.push_str(" and t.city=?");
      args.push(city.into());
    }
    let city_like = match search {
      Some(item) => item.city_like.clone(),
      None => None,
    };
    if let Some(city_like) = city_like && !city_like.is_empty() {
      where_query.push_str(" and t.city like ?");
      args.push(format!("%{}%", sql_like(&city_like)).into());
    }
  }
  // 省份
  {
    let province = match search {
      Some(item) => item.province.clone(),
      None => None,
    };
    if let Some(province) = province {
      where_query.push_str(" and t.province=?");
      args.push(province.into());
    }
    let province_like = match search {
      Some(item) => item.province_like.clone(),
      None => None,
    };
    if let Some(province_like) = province_like && !province_like.is_empty() {
      where_query.push_str(" and t.province like ?");
      args.push(format!("%{}%", sql_like(&province_like)).into());
    }
  }
  // 国家
  {
    let country = match search {
      Some(item) => item.country.clone(),
      None => None,
    };
    if let Some(country) = country {
      where_query.push_str(" and t.country=?");
      args.push(country.into());
    }
    let country_like = match search {
      Some(item) => item.country_like.clone(),
      None => None,
    };
    if let Some(country_like) = country_like && !country_like.is_empty() {
      where_query.push_str(" and t.country like ?");
      args.push(format!("%{}%", sql_like(&country_like)).into());
    }
  }
  // 语言
  {
    let language = match search {
      Some(item) => item.language.clone(),
      None => None,
    };
    if let Some(language) = language {
      where_query.push_str(" and t.language=?");
      args.push(language.into());
    }
    let language_like = match search {
      Some(item) => item.language_like.clone(),
      None => None,
    };
    if let Some(language_like) = language_like && !language_like.is_empty() {
      where_query.push_str(" and t.language like ?");
      args.push(format!("%{}%", sql_like(&language_like)).into());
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
  search: Option<&WxUsrSearch>,
  options: Option<&Options>,
) -> Result<String> {
  
  let from_query = r#"wx_wx_usr t
  left join base_usr usr_id_lbl on usr_id_lbl.id=t.usr_id"#.to_owned();
  Ok(from_query)
}

// MARK: find_all_wx_usr
/// 根据搜索条件和分页查找小程序用户列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_wx_usr(
  search: Option<WxUsrSearch>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxUsrModel>> {
  
  let table = get_table_name_wx_usr();
  let method = "find_all_wx_usr";
  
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
  // 用户
  if let Some(search) = &search && let Some(usr_id) = &search.usr_id {
    let len = usr_id.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.usr_id.length > {ids_limit}"));
    }
  }
  // 性别
  if let Some(search) = &search && let Some(gender) = &search.gender {
    let len = gender.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.gender.length > {ids_limit}"));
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
  ,usr_id_lbl.lbl usr_id_lbl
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
      let res2: Vec<WxUsrModel>;
      let res = serde_json::from_str::<Vec<WxUsrModel>>(&str);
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
  
  let mut res: Vec<WxUsrModel> = if let Some(res) = res {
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
    "wx_usr_gender",
  ]).await?;
  let [
    gender_dict,
  ]: [Vec<_>; 1] = dict_vec
    .try_into()
    .map_err(|err| eyre!("{:#?}", err))?;
  
  #[allow(unused_variables)]
  for model in &mut res {
    
    // 性别
    model.gender_lbl = {
      gender_dict
        .iter()
        .find(|item| item.val == model.gender.to_string())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.gender.to_string())
    };
    
  }
  
  Ok(res)
}

// MARK: find_count_wx_usr
/// 根据条件查找小程序用户总数
pub async fn find_count_wx_usr(
  search: Option<WxUsrSearch>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wx_usr();
  let method = "find_count_wx_usr";
  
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
  // 用户
  if let Some(search) = &search && search.usr_id.is_some() {
    let len = search.usr_id.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.usr_id.length > {ids_limit}"));
    }
  }
  // 性别
  if let Some(search) = &search && search.gender.is_some() {
    let len = search.gender.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.gender.length > {ids_limit}"));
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

// MARK: get_field_comments_wx_usr
/// 获取小程序用户字段注释
#[allow(unused_mut)]
pub fn get_field_comments_wx_usr(
  _options: Option<Options>,
) -> Result<WxUsrFieldComment> {
  
  let mut field_comments = WxUsrFieldComment {
    id: "ID".into(),
    lbl: "名称".into(),
    usr_id: "用户".into(),
    usr_id_lbl: "用户".into(),
    appid: "开发者ID".into(),
    nick_name: "昵称".into(),
    avatar_img: "头像".into(),
    mobile: "手机".into(),
    openid: "小程序用户唯一标识".into(),
    unionid: "用户统一标识".into(),
    gender: "性别".into(),
    gender_lbl: "性别".into(),
    city: "城市".into(),
    province: "省份".into(),
    country: "国家".into(),
    language: "语言".into(),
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

// MARK: find_one_ok_wx_usr
/// 根据条件查找第一个小程序用户, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_wx_usr(
  search: Option<WxUsrSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<WxUsrModel> {
  
  let table = get_table_name_wx_usr();
  let method = "find_one_ok_wx_usr";
  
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
  
  let wx_usr_model = find_one_wx_usr(
    search,
    sort,
    options,
  ).await?;
  
  let Some(wx_usr_model) = wx_usr_model else {
    let err_msg = "此 小程序用户 已被删除";
    return Err(eyre!(err_msg));
  };
  
  Ok(wx_usr_model)
}

// MARK: find_one_wx_usr
/// 根据条件查找第一个小程序用户
#[allow(dead_code)]
pub async fn find_one_wx_usr(
  search: Option<WxUsrSearch>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<WxUsrModel>> {
  
  let table = get_table_name_wx_usr();
  let method = "find_one_wx_usr";
  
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
  
  let res = find_all_wx_usr(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<WxUsrModel> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_wx_usr
/// 根据 id 查找小程序用户, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_wx_usr(
  id: WxUsrId,
  options: Option<Options>,
) -> Result<WxUsrModel> {
  
  let table = get_table_name_wx_usr();
  let method = "find_by_id_ok_wx_usr";
  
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
  
  let wx_usr_model = find_by_id_wx_usr(
    id,
    options,
  ).await?;
  
  let Some(wx_usr_model) = wx_usr_model else {
    let err_msg = String::from("此 小程序用户 已被删除");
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
  
  Ok(wx_usr_model)
}

// MARK: find_by_id_wx_usr
/// 根据 id 查找小程序用户
pub async fn find_by_id_wx_usr(
  id: WxUsrId,
  options: Option<Options>,
) -> Result<Option<WxUsrModel>> {
  
  let table = get_table_name_wx_usr();
  let method = "find_by_id_wx_usr";
  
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
  
  let search = WxUsrSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let wx_usr_model = find_one_wx_usr(
    search,
    None,
    options,
  ).await?;
  
  Ok(wx_usr_model)
}

// MARK: find_by_ids_ok_wx_usr
/// 根据 ids 查找小程序用户, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_wx_usr(
  ids: Vec<WxUsrId>,
  options: Option<Options>,
) -> Result<Vec<WxUsrModel>> {
  
  let table = get_table_name_wx_usr();
  let method = "find_by_ids_ok_wx_usr";
  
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
  
  let wx_usr_models = find_by_ids_wx_usr(
    ids.clone(),
    options,
  ).await?;
  
  if wx_usr_models.len() != len {
    let err_msg = String::from("此 小程序用户 已被删除");
    return Err(eyre!(err_msg));
  }
  
  let mut wx_usr_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = wx_usr_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      wx_usr_models_res.push(model.clone());
      continue;
    }
    let err_msg = String::from("此 小程序用户 已经被删除");
    return Err(eyre!(err_msg));
  }
  
  Ok(wx_usr_models_res)
}

// MARK: find_by_ids_wx_usr
/// 根据 ids 查找小程序用户
#[allow(dead_code)]
pub async fn find_by_ids_wx_usr(
  ids: Vec<WxUsrId>,
  options: Option<Options>,
) -> Result<Vec<WxUsrModel>> {
  
  let table = get_table_name_wx_usr();
  let method = "find_by_ids_wx_usr";
  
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
  
  let search = WxUsrSearch {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let wx_usr_models = find_all_wx_usr(
    search,
    None,
    None,
    options,
  ).await?;
  
  let wx_usr_models = ids
    .into_iter()
    .filter_map(|id| {
      wx_usr_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<WxUsrModel>>();
  
  Ok(wx_usr_models)
}

// MARK: exists_wx_usr
/// 根据搜索条件判断小程序用户是否存在
#[allow(dead_code)]
pub async fn exists_wx_usr(
  search: Option<WxUsrSearch>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wx_usr();
  let method = "exists_wx_usr";
  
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
  // 用户
  if let Some(search) = &search && let Some(usr_id) = &search.usr_id {
    let len = usr_id.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.usr_id.length > {ids_limit}"));
    }
  }
  // 性别
  if let Some(search) = &search && let Some(gender) = &search.gender {
    let len = gender.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.gender.length > {ids_limit}"));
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

// MARK: exists_by_id_wx_usr
/// 根据 id 判断小程序用户是否存在
#[allow(dead_code)]
pub async fn exists_by_id_wx_usr(
  id: WxUsrId,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_wx_usr();
  let method = "exists_by_id_wx_usr";
  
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
  
  let search = WxUsrSearch {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_wx_usr(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_wx_usr
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_wx_usr(
  search: WxUsrSearch,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<WxUsrModel>> {
  
  let table = get_table_name_wx_usr();
  let method = "find_by_unique_wx_usr";
  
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
    let model = find_by_id_wx_usr(
      id,
      options,
    ).await?;
    return Ok(model.map_or_else(Vec::new, |m| vec![m]));
  }
  
  let mut models: Vec<WxUsrModel> = vec![];
  
  let mut models_tmp = if
    search.openid.is_none()
  {
    vec![]
  } else {
    let search = WxUsrSearch {
      tenant_id: search.tenant_id,
      openid: search.openid.clone(),
      ..Default::default()
    };
    
    find_all_wx_usr(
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
  input: &WxUsrInput,
  model: &WxUsrModel,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);
  
  if
    input.openid.as_ref().is_some() && input.openid.as_ref().unwrap() == &model.openid
  {
    return true;
  }
  false
}

// MARK: check_by_unique_wx_usr
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_wx_usr(
  input: WxUsrInput,
  model: WxUsrModel,
  options: Option<Options>,
) -> Result<Option<WxUsrId>> {
  
  let table = get_table_name_wx_usr();
  let method = "check_by_unique_wx_usr";
  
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
    let id = update_by_id_wx_usr(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {
    let err_msg = "小程序用户 重复";
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_wx_usr
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_wx_usr(
  input: WxUsrInput,
) -> Result<WxUsrInput> {
  
  #[allow(unused_mut)]
  let mut input = input;
  
  let dict_vec = get_dict(&[
    "wx_usr_gender",
  ]).await?;
  
  // 性别
  if input.gender.is_none() {
    let gender_dict = &dict_vec[0];
    if let Some(gender_lbl) = input.gender_lbl.clone() {
      input.gender = gender_dict
        .iter()
        .find(|item| {
          item.lbl == gender_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }
  
  // 用户
  if input.usr_id_lbl.is_some()
    && !input.usr_id_lbl.as_ref().unwrap().is_empty()
    && input.usr_id.is_none()
  {
    input.usr_id_lbl = input.usr_id_lbl.map(|item| 
      String::from(item.trim())
    );
    let model = crate::base::usr::usr_dao::find_one_usr(
      crate::base::usr::usr_model::UsrSearch {
        lbl: input.usr_id_lbl.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(model) = model {
      input.usr_id = model.id.into();
    }
  } else if
    (input.usr_id_lbl.is_none() || input.usr_id_lbl.as_ref().unwrap().is_empty())
    && input.usr_id.is_some()
  {
    let usr_model = crate::base::usr::usr_dao::find_one_usr(
      crate::base::usr::usr_model::UsrSearch {
        id: input.usr_id.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(usr_model) = usr_model {
      input.usr_id_lbl = usr_model.lbl.into();
    }
  }
  
  // 性别
  if
    input.gender_lbl.is_some() && !input.gender_lbl.as_ref().unwrap().is_empty()
    && input.gender.is_none()
  {
    let gender_dict = &dict_vec[0];
    let dict_model = gender_dict.iter().find(|item| {
      item.lbl == input.gender_lbl.clone().unwrap_or_default()
    });
    let val = dict_model.map(|item| item.val.to_string());
    if let Some(val) = val {
      input.gender = val.parse::<i32>()?.into();
    }
  } else if
    (input.gender_lbl.is_none() || input.gender_lbl.as_ref().unwrap().is_empty())
    && input.gender.is_some()
  {
    let gender_dict = &dict_vec[0];
    let dict_model = gender_dict.iter().find(|item| {
      item.val == input.gender.unwrap_or_default().to_string()
    });
    let lbl = dict_model.map(|item| item.lbl.to_string());
    input.gender_lbl = lbl;
  }
  
  Ok(input)
}

// MARK: creates_return_wx_usr
/// 批量创建小程序用户并返回
#[allow(dead_code)]
pub async fn creates_return_wx_usr(
  inputs: Vec<WxUsrInput>,
  options: Option<Options>,
) -> Result<Vec<WxUsrModel>> {
  
  let table = get_table_name_wx_usr();
  let method = "creates_return_wx_usr";
  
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
  
  let models_wx_usr = find_by_ids_wx_usr(
    ids,
    options,
  ).await?;
  
  Ok(models_wx_usr)
}

// MARK: creates_wx_usr
/// 批量创建小程序用户
pub async fn creates_wx_usr(
  inputs: Vec<WxUsrInput>,
  options: Option<Options>,
) -> Result<Vec<WxUsrId>> {
  
  let table = get_table_name_wx_usr();
  let method = "creates_wx_usr";
  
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
pub fn get_unique_keys_wx_usr(
  input: &WxUsrInput,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(1);
  
  let tenant_id: Option<TenantId> = input.tenant_id.or_else(get_auth_tenant_id);
  let tenant_id = tenant_id
    .map(|item| item.as_str().to_owned())
    .unwrap_or_default();
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(2);
    parts.push(format!("tenant_id={tenant_id}"));
    if let Some(openid) = input.openid.as_ref() {
      parts.push(format!("openid={:?}", openid));
    }
    if parts.len() == 2 {
      keys.push(parts.join("\u{1}"));
    }
  }
  
  keys
}

/// 批量创建小程序用户
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<WxUsrInput>,
  options: Option<Options>,
) -> Result<Vec<WxUsrId>> {
  
  let table = get_table_name_wx_usr();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();
  
  let mut ids2: Vec<WxUsrId> = vec![];
  let mut inputs2: Vec<WxUsrInput> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<WxUsrId> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, WxUsrId> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(WxUsrId, WxUsrInput)> = vec![];
  
  for input in inputs {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }

    let mut input = input;
    let input = input;
    
    let new_id: WxUsrId = get_short_uuid().into();
    let unique_keys = get_unique_keys_wx_usr(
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
          let err_msg = "小程序用户 重复";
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
    
    let old_models = find_by_unique_wx_usr(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<WxUsrId> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_wx_usr(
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
      update_by_id_wx_usr(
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
  // 名称
  sql_fields += ",lbl";
  // 用户
  sql_fields += ",usr_id";
  // 开发者ID
  sql_fields += ",appid";
  // 昵称
  sql_fields += ",nick_name";
  // 头像
  sql_fields += ",avatar_img";
  // 手机
  sql_fields += ",mobile";
  // 小程序用户唯一标识
  sql_fields += ",openid";
  // 用户统一标识
  sql_fields += ",unionid";
  // 性别
  sql_fields += ",gender";
  // 城市
  sql_fields += ",city";
  // 省份
  sql_fields += ",province";
  // 国家
  sql_fields += ",country";
  // 语言
  sql_fields += ",language";
  // 备注
  sql_fields += ",rem";
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * 21 + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: WxUsrId = inputs2_ids[i];
    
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
    // 名称
    if let Some(lbl) = input.lbl {
      sql_values += ",?";
      args.push(lbl.into());
    } else {
      sql_values += ",default";
    }
    // 用户
    if let Some(usr_id) = input.usr_id {
      sql_values += ",?";
      args.push(usr_id.into());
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
    // 昵称
    if let Some(nick_name) = input.nick_name {
      sql_values += ",?";
      args.push(nick_name.into());
    } else {
      sql_values += ",default";
    }
    // 头像
    if let Some(avatar_img) = input.avatar_img {
      sql_values += ",?";
      args.push(avatar_img.into());
    } else {
      sql_values += ",default";
    }
    // 手机
    if let Some(mobile) = input.mobile {
      sql_values += ",?";
      args.push(mobile.into());
    } else {
      sql_values += ",default";
    }
    // 小程序用户唯一标识
    if let Some(openid) = input.openid {
      sql_values += ",?";
      args.push(openid.into());
    } else {
      sql_values += ",default";
    }
    // 用户统一标识
    if let Some(unionid) = input.unionid {
      sql_values += ",?";
      args.push(unionid.into());
    } else {
      sql_values += ",default";
    }
    // 性别
    if let Some(gender) = input.gender {
      sql_values += ",?";
      args.push(gender.into());
    } else {
      sql_values += ",default";
    }
    // 城市
    if let Some(city) = input.city {
      sql_values += ",?";
      args.push(city.into());
    } else {
      sql_values += ",default";
    }
    // 省份
    if let Some(province) = input.province {
      sql_values += ",?";
      args.push(province.into());
    } else {
      sql_values += ",default";
    }
    // 国家
    if let Some(country) = input.country {
      sql_values += ",?";
      args.push(country.into());
    } else {
      sql_values += ",default";
    }
    // 语言
    if let Some(language) = input.language {
      sql_values += ",?";
      args.push(language.into());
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
  
  del_cache_wx_usr().await?;
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;
  
  del_cache_wx_usr().await?;
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_wx_usr(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}

// MARK: create_return_wx_usr
/// 创建小程序用户并返回
#[allow(dead_code)]
pub async fn create_return_wx_usr(
  #[allow(unused_mut)]
  mut input: WxUsrInput,
  options: Option<Options>,
) -> Result<WxUsrModel> {
  
  let id = create_wx_usr(
    input.clone(),
    options,
  ).await?;
  
  let model_wx_usr = find_by_id_wx_usr(
    id,
    options,
  ).await?;
  
  let model_wx_usr = match model_wx_usr {
    Some(model) => model,
    None => {
      let err_msg = "create_return_wx_usr: model_wx_usr.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_wx_usr)
}

// MARK: create_wx_usr
/// 创建小程序用户
#[allow(dead_code)]
pub async fn create_wx_usr(
  #[allow(unused_mut)]
  mut input: WxUsrInput,
  options: Option<Options>,
) -> Result<WxUsrId> {
  
  let table = get_table_name_wx_usr();
  let method = "create_wx_usr";
  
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

// MARK: update_tenant_by_id_wx_usr
/// 小程序用户根据id修改租户id
pub async fn update_tenant_by_id_wx_usr(
  id: WxUsrId,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wx_usr();
  let method = "update_tenant_by_id_wx_usr";
  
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

// MARK: sync_usr_lbl_by_usr_id_wx_usr
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_wx_usr(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_wx_usr();
  let method = "sync_usr_lbl_by_usr_id_wx_usr";
  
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
    del_cache_wx_usr().await?;
  }
  
  Ok(num)
}

// MARK: update_by_id_wx_usr
/// 根据 id 修改小程序用户
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_wx_usr(
  id: WxUsrId,
  mut input: WxUsrInput,
  options: Option<Options>,
) -> Result<WxUsrId> {
  
  let table = get_table_name_wx_usr();
  let method = "update_by_id_wx_usr";
  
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
  
  let old_model = find_by_id_wx_usr(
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
    
    let models = find_by_unique_wx_usr(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<WxUsrModel>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {
        let err_msg = "小程序用户 重复";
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
  // 名称
  if let Some(lbl) = input.lbl.clone() {
    field_num += 1;
    sql_fields += "lbl=?,";
    args.push(lbl.into());
  }
  // 用户
  if let Some(usr_id) = input.usr_id {
    field_num += 1;
    sql_fields += "usr_id=?,";
    args.push(usr_id.into());
  }
  // 开发者ID
  if let Some(appid) = input.appid.clone() {
    field_num += 1;
    sql_fields += "appid=?,";
    args.push(appid.into());
  }
  // 昵称
  if let Some(nick_name) = input.nick_name.clone() {
    field_num += 1;
    sql_fields += "nick_name=?,";
    args.push(nick_name.into());
  }
  // 头像
  if let Some(avatar_img) = input.avatar_img.clone() {
    field_num += 1;
    sql_fields += "avatar_img=?,";
    args.push(avatar_img.into());
  }
  // 手机
  if let Some(mobile) = input.mobile.clone() {
    field_num += 1;
    sql_fields += "mobile=?,";
    args.push(mobile.into());
  }
  // 小程序用户唯一标识
  if let Some(openid) = input.openid.clone() {
    field_num += 1;
    sql_fields += "openid=?,";
    args.push(openid.into());
  }
  // 用户统一标识
  if let Some(unionid) = input.unionid.clone() {
    field_num += 1;
    sql_fields += "unionid=?,";
    args.push(unionid.into());
  }
  // 性别
  if let Some(gender) = input.gender {
    field_num += 1;
    sql_fields += "gender=?,";
    args.push(gender.into());
  }
  // 城市
  if let Some(city) = input.city.clone() {
    field_num += 1;
    sql_fields += "city=?,";
    args.push(city.into());
  }
  // 省份
  if let Some(province) = input.province.clone() {
    field_num += 1;
    sql_fields += "province=?,";
    args.push(province.into());
  }
  // 国家
  if let Some(country) = input.country.clone() {
    field_num += 1;
    sql_fields += "country=?,";
    args.push(country.into());
  }
  // 语言
  if let Some(language) = input.language.clone() {
    field_num += 1;
    sql_fields += "language=?,";
    args.push(language.into());
  }
  // 备注
  if let Some(rem) = input.rem.clone() {
    field_num += 1;
    sql_fields += "rem=?,";
    args.push(rem.into());
  }
  
  if field_num > 0 {
    del_cache_wx_usr().await?;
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
    
    del_cache_wx_usr().await?;
    
  }
  
  Ok(id)
}

// MARK: update_by_id_return_wx_usr
/// 根据 id 更新小程序用户, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_wx_usr(
  id: WxUsrId,
  input: WxUsrInput,
  options: Option<Options>,
) -> Result<WxUsrModel> {
  
  update_by_id_wx_usr(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_wx_usr(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "小程序用户 update_by_id_return_wx_usr id: {id}",
    )),
  }
}

/// 获取需要清空缓存的表名
#[allow(dead_code)]
fn get_cache_tables() -> Vec<&'static str> {
  let table = get_table_name_wx_usr();
  vec![
    table,
  ]
}

// MARK: del_cache_wx_usr
/// 清空缓存
#[allow(dead_code)]
pub async fn del_cache_wx_usr() -> Result<()> {
  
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

// MARK: delete_by_ids_wx_usr
/// 根据 ids 删除小程序用户
#[allow(unused_variables)]
pub async fn delete_by_ids_wx_usr(
  ids: Vec<WxUsrId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wx_usr();
  let method = "delete_by_ids_wx_usr";
  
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
  
  del_cache_wx_usr().await?;
  
  let old_models = find_by_ids_wx_usr(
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
  
  del_cache_wx_usr().await?;
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}

// MARK: revert_by_ids_wx_usr
/// 根据 ids 还原小程序用户
pub async fn revert_by_ids_wx_usr(
  ids: Vec<WxUsrId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wx_usr();
  let method = "revert_by_ids_wx_usr";
  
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
  
  del_cache_wx_usr().await?;
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_deleted=0 where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    let mut old_model = find_one_wx_usr(
      WxUsrSearch {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_wx_usr(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: WxUsrInput = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_wx_usr(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<WxUsrModel> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {
        let err_msg = "小程序用户 重复";
        return Err(eyre!(err_msg));
      }
    }
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
    
  }
  
  del_cache_wx_usr().await?;
  
  Ok(num)
}

// MARK: force_delete_by_ids_wx_usr
/// 根据 ids 彻底删除小程序用户
#[allow(unused_variables)]
pub async fn force_delete_by_ids_wx_usr(
  ids: Vec<WxUsrId>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_wx_usr();
  let method = "force_delete_by_ids_wx_usr";
  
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
  
  del_cache_wx_usr().await?;
  
  let mut num = 0;
  for id in ids.clone() {
    
    let old_model = find_one_wx_usr(
      Some(WxUsrSearch {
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
  
  del_cache_wx_usr().await?;
  
  Ok(num)
}

// MARK: validate_option_wx_usr
/// 校验小程序用户是否存在
#[allow(dead_code)]
pub async fn validate_option_wx_usr(
  model: Option<WxUsrModel>,
) -> Result<WxUsrModel> {
  
  let model = match model {
    Some(model) => model,
    None => {
      let err_msg = String::from("小程序用户不存在");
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

// MARK: validate_wx_usr
/// 校验小程序用户增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_wx_usr(
  input: &WxUsrInput,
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
  
    // 用户
    required(
      input.usr_id.filter(|v| !v.is_empty()).is_none(),
      "用户",
    )?;
  
    // 开发者ID
    required(
      input.appid.as_ref().filter(|s| !s.is_empty()).is_none(),
      "开发者ID",
    )?;
  
    // 性别
    required(
      input.gender.is_none(),
      "性别",
    )?;
  }
  
  // 名称
  chars_max_length(
    input.lbl.clone(),
    100,
    "名称",
  )?;
  
  // 开发者ID
  chars_max_length(
    input.appid.clone(),
    22,
    "开发者ID",
  )?;
  
  // 昵称
  chars_max_length(
    input.nick_name.clone(),
    100,
    "昵称",
  )?;
  
  // 头像
  chars_max_length(
    input.avatar_img.clone(),
    22,
    "头像",
  )?;
  
  // 手机
  chars_max_length(
    input.mobile.clone(),
    30,
    "手机",
  )?;
  
  // 小程序用户唯一标识
  chars_max_length(
    input.openid.clone(),
    100,
    "小程序用户唯一标识",
  )?;
  
  // 用户统一标识
  chars_max_length(
    input.unionid.clone(),
    100,
    "用户统一标识",
  )?;
  
  // 城市
  chars_max_length(
    input.city.clone(),
    100,
    "城市",
  )?;
  
  // 省份
  chars_max_length(
    input.province.clone(),
    100,
    "省份",
  )?;
  
  // 国家
  chars_max_length(
    input.country.clone(),
    100,
    "国家",
  )?;
  
  // 语言
  chars_max_length(
    input.language.clone(),
    100,
    "语言",
  )?;
  
  // 备注
  chars_max_length(
    input.rem.clone(),
    100,
    "备注",
  )?;
  
  Ok(())
}
