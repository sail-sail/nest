use async_graphql::{
  SimpleObject,
  InputObject,
  Enum,
};
use serde::{Deserialize, Serialize};

#[derive(SimpleObject, InputObject, Copy, Clone, Deserialize, Serialize)]
pub struct PageInput {
  pub pg_offset: Option<i64>,
  pub pg_size: Option<i64>,
  pub is_result_limit: Option<bool>,
}

impl Default for PageInput {
  fn default() -> Self {
    PageInput {
      pg_offset: None,
      pg_size: None,
      is_result_limit: Some(true),
    }
  }
}

impl std::fmt::Debug for PageInput {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let mut item = &mut f.debug_struct("PageInput");
    if let Some(ref pg_offset) = self.pg_offset {
      item = item.field("pg_offset", pg_offset);
    }
    if let Some(ref pg_size) = self.pg_size {
      item = item.field("pg_size", pg_size);
    }
    if let Some(ref is_result_limit) = self.is_result_limit {
      item = item.field("is_result_limit", is_result_limit);
    }
    item.finish()
  }
}

#[derive(SimpleObject, InputObject, Clone, Debug, Serialize, Deserialize)]
pub struct SortInput {
  #[graphql(default)]
  pub prop: String,
  #[graphql(default)]
  pub order: SortOrderEnum,
}

// 大小写两套写法都收: MCP/AI 常凭猜测传 ASC/DESC
// 但 asc 和 ASC 转成前端 TS 枚举成员名后都会变成 Asc, 同名会重复声明,
// 所以 codegen 侧用 generated/common/script/enum_value_naming.js 把全大写的那对改成 AscUpper/DescUpper
#[derive(Enum, Default, Copy, Clone, Eq, PartialEq, Debug, Serialize, Deserialize)]
pub enum SortOrderEnum {
  #[graphql(name = "asc")]
  #[serde(rename = "asc")]
  #[default]
  Asc,
  #[graphql(name = "ascending")]
  #[serde(rename = "ascending")]
  Ascending,
  #[graphql(name = "ASC")]
  #[serde(rename = "ASC")]
  AscUpper,
  #[graphql(name = "desc")]
  #[serde(rename = "desc")]
  Desc,
  #[graphql(name = "descending")]
  #[serde(rename = "descending")]
  Descending,
  #[graphql(name = "DESC")]
  #[serde(rename = "DESC")]
  DescUpper,
}

impl SortOrderEnum {
  /// 是否升序; asc/ascending/ASC 三种写法都算升序, 其余一律降序
  pub fn is_asc(self) -> bool {
    matches!(
      self,
      SortOrderEnum::Asc | SortOrderEnum::Ascending | SortOrderEnum::AscUpper
    )
  }
}

impl std::fmt::Display for SortOrderEnum {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", if self.is_asc() { "asc" } else { "desc" })
  }
}

#[derive(Enum, Default, Copy, Clone, Eq, PartialEq, Debug)]
pub enum UniqueType {
  #[graphql(name = "throw")]
  #[default]
  Throw,
  #[graphql(name = "update")]
  Update,
  #[graphql(name = "ignore")]
  Ignore,
}

#[derive(Clone, Debug)]
pub struct Ip(pub String);

pub use crate::common::gql::json_object::JSONObject;
