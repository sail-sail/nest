use std::borrow::Cow;
use std::env;

use tracing::{info, error, event_enabled, Level};
use color_eyre::eyre::{Result, eyre};
use async_graphql::SimpleObject;
use poem::http::{HeaderName, HeaderValue};
use rust_decimal::Decimal;
use serde::{Serialize, Deserialize};
use std::fmt::{Debug, Display};
use std::num::ParseIntError;
use uuid::Uuid;
use sha2::{Digest, Sha256};

use std::sync::OnceLock;
use std::sync::Arc;
use tokio::sync::Mutex;

use chrono::{Local, NaiveDate, NaiveTime, NaiveDateTime};
use base64::{engine::general_purpose, Engine};
use regex::Regex;

use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions, MySqlRow};
use sqlx::{Executor, FromRow, MySql, Pool, Row, Transaction};

use super::auth::auth_dao::{get_auth_model_by_token, get_token_by_auth_model};
use super::auth::auth_model::{AuthModel, AUTHORIZATION};

pub use super::cache::cache_dao::del_caches;

use super::gql::model::{PageInput, SortInput};

pub use super::gql::model::UniqueType;
pub use super::util::string::hash;

use crate::common::exceptions::service_exception::ServiceException;
use crate::base::usr::usr_model::UsrId;
use crate::base::tenant::tenant_model::TenantId;
use crate::base::org::org_model::OrgId;

pub const FIND_ALL_IDS_LIMIT: usize = 5000;
const FIND_ALL_RESULT_LIMIT: usize = 1000;
pub const MAX_SAFE_INTEGER: u64 = 9007199254740991;
pub const PAGE_SIZE_DEFAULT: i64 = 20;
pub const PAGE_SIZE_MAX: i64 = 2000;

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct NormalizedPageQuery {
  pub pg_offset: i64,
  pub pg_size: i64,
  pub pg_size_capped: bool,
  pub pg_size_defaulted: bool,
}

pub fn get_find_all_result_limit() -> usize {
  env::var("server_find_all_result_limit")
    .ok()
    .and_then(|x| x.parse::<usize>().ok())
    .unwrap_or(FIND_ALL_RESULT_LIMIT)
}

#[must_use]
#[allow(dead_code)]
pub fn normalize_page_query_values(
  pg_offset: Option<i64>,
  pg_size: Option<i64>,
) -> NormalizedPageQuery {
  let pg_offset = pg_offset.unwrap_or(0).max(0);
  let requested_pg_size = pg_size.filter(|value| *value > 0);
  let pg_size_defaulted = requested_pg_size.is_none();
  let requested_pg_size = requested_pg_size.unwrap_or(PAGE_SIZE_DEFAULT);
  let pg_size_capped = requested_pg_size > PAGE_SIZE_MAX;
  let pg_size = requested_pg_size.min(PAGE_SIZE_MAX);
  NormalizedPageQuery {
    pg_offset,
    pg_size,
    pg_size_capped,
    pg_size_defaulted,
  }
}

static SERVER_TOKEN_TIMEOUT: OnceLock<i64> = OnceLock::new();
static DB_POOL: OnceLock<Pool<MySql>> = OnceLock::new();
static DB_POOL_DW: OnceLock<Pool<MySql>> = OnceLock::new();
static IS_DEBUG: OnceLock<bool> = OnceLock::new();
static MULTIPLE_SPACE_REGEX: OnceLock<Regex> = OnceLock::new();

type DbTransaction = Transaction<'static, MySql>;

fn server_token_timeout() -> i64 {
  SERVER_TOKEN_TIMEOUT.get_or_init(|| env::var("server_tokentimeout")
    .unwrap_or("3600".to_owned())
    .parse::<i64>().unwrap_or(3600))
    .to_owned()
}

fn db_pool() -> Pool<MySql> {
  DB_POOL.get_or_init(|| init_db_pool("").unwrap_or_else(|err| {
    error!("{err:#?}");
    std::process::exit(1);
  }))
    .clone()
}

fn db_pool_dw() -> Pool<MySql> {
  DB_POOL_DW.get_or_init(|| init_db_pool("_dw").unwrap_or_else(|err| {
    error!("{err:#?}");
    std::process::exit(1);
  }))
    .clone()
}

async fn get_transaction_conn_id(
  tran: &mut DbTransaction,
) -> Result<u64> {
  let row = tran.fetch_one("select connection_id()").await?;
  let connection_id: u64 = row.try_get(0).unwrap_or(0);
  Ok(connection_id)
}

pub fn is_debug() -> bool {
  IS_DEBUG.get_or_init(init_debug)
    .to_owned()
}

pub fn multiple_space_regex() -> Regex {
  MULTIPLE_SPACE_REGEX.get_or_init(|| Regex::new(r"\s+").unwrap_or_else(|err| {
    error!("{err:#?}");
    std::process::exit(1);
  }))
    .clone()
}

tokio::task_local! {
  pub static CTX: Arc<Ctx>;
}

fn init_debug() -> bool {
  let is_debug = event_enabled!(Level::INFO);
  is_debug
}

fn init_db_pool(
  _database_name: &'static str,
) -> Result<Pool<MySql>> {
  
  let database_hostname = env::var(
    format!("database{_database_name}_hostname")
  ).unwrap_or("localhost".to_owned());
  
  let database_port = env::var(
    format!("database{_database_name}_port")
  ).unwrap_or("3306".to_owned());
  let database_port: Result<u16, ParseIntError> = database_port.parse();
  let database_port = database_port.unwrap_or(3306);
  
  let database_username = env::var(
    format!("database{_database_name}_username")
  ).unwrap_or("root".to_owned());
  
  let database_password = env::var(
    format!("database{_database_name}_password")
  ).unwrap_or_default();
  
  let database_database = env::var(
    format!("database{_database_name}_database")
  ).unwrap_or_default();
  
  let database_pool_size = env::var(
    format!("database{_database_name}_pool_size")
  ).unwrap_or("10".to_owned());
  
  let default_pool_size: u32 = 10;
  let database_pool_size: Result<u32, ParseIntError> = database_pool_size.parse();
  let database_pool_size = database_pool_size.unwrap_or(default_pool_size);
  
  if event_enabled!(Level::INFO) {
    let mysql_url = format!("mysql://{database_username}:xxx@{database_hostname}:{database_port}/{database_database}");
    info!("mysql_url: {}", &mysql_url);
  }
  
  let pool = MySqlPoolOptions::new()
    .max_connections(database_pool_size)
    // .after_connect(|conn, _meta| Box::pin(async move {
    //   sqlx::query("SET NAMES utf8mb4_0900_as_cs;").execute(conn).await?;
    //   Ok(())
    // }))
    .connect_lazy_with(
      MySqlConnectOptions::new()
        .host(&database_hostname)
        .port(database_port)
        .username(&database_username)
        .password(&database_password)
        .database(&database_database)
    );
  Ok(pool)
}

pub fn get_server_tokentimeout() -> i64 {
  server_token_timeout()
}

/// 获取当前请求id, 不保证唯一, 仅用于日志
pub fn get_req_id() -> Arc<String> {
  CTX.try_with(|ctx| {
    ctx.req_id.clone()
  }).unwrap_or_else(|_| Arc::new(String::new()))
}

/// 获取当前请求的时间点
///
/// 不在请求上下文里时(如后台任务)退回到当前时间, 不 panic
pub fn get_now() -> NaiveDateTime {
  CTX.try_with(|ctx| {
    ctx.now
  }).unwrap_or_else(|_| Local::now().naive_local())
}

/// 把本地墙钟时间转成 Unix 时间戳(秒)
///
/// `get_now()` 返回的是 `Local::now().naive_local()`, 属于本地墙钟时间;
/// 直接 `.and_utc()` 会把它当成 UTC, 在 UTC+8 下就会多出 28800 秒
pub fn naive_local_timestamp(now: NaiveDateTime) -> i64 {
  match now.and_local_timezone(Local) {
    chrono::LocalResult::Single(time) => time.timestamp(),
    // 夏令时回拨时同一本地时间对应两个时刻, 取较早的一次, 保证结果稳定
    chrono::LocalResult::Ambiguous(earliest, _) => earliest.timestamp(),
    // 夏令时跳变时这个本地时间并不存在; 用当前时区偏移折算,
    // 不要退回按 UTC 解释, 那正好是本函数要修掉的偏移问题
    chrono::LocalResult::None => now.and_utc().timestamp() + local_offset_seconds(),
  }
}

/// 把本地墙钟时间转成 Unix 时间戳(毫秒)
pub fn naive_local_timestamp_millis(now: NaiveDateTime) -> i64 {
  match now.and_local_timezone(Local) {
    chrono::LocalResult::Single(time) => time.timestamp_millis(),
    chrono::LocalResult::Ambiguous(earliest, _) => earliest.timestamp_millis(),
    chrono::LocalResult::None => now.and_utc().timestamp_millis() + local_offset_seconds() * 1000,
  }
}

/// 当前时区相对 UTC 的偏移(秒)
///
/// 只用于兜底本地时间在夏令时跳变中不存在的情况
fn local_offset_seconds() -> i64 {
  Local::now().offset().local_minus_utc() as i64
}

/// 获取当前登录用户
#[allow(dead_code)]
pub fn get_auth_model() -> Option<AuthModel> {
  CTX.with(|ctx| {
    ctx.auth_model.clone()
  })
}

#[allow(dead_code)]
pub fn has_auth_model() -> bool {
  CTX.try_with(|ctx| {
    ctx.auth_model.is_some()
  })
  .unwrap_or(false)
}

/// 获取当前登录用户, 如果不存在则返回错误
#[allow(dead_code)]
pub fn get_auth_model_ok() -> Result<AuthModel> {
  CTX.with(|ctx| {
    if let Some(auth_model) = &ctx.auth_model {
      return Ok(auth_model.clone());
    }
    error!(
      "{req_id} get_auth_model_ok - Not login!",
      req_id = ctx.req_id,
    );
    Err(eyre!("Not login!"))
  })
}

/// 获取当前登录用户的id
pub fn get_auth_id() -> Option<UsrId> {
  CTX.with(|ctx| {
    ctx.auth_model
      .as_ref()
      .map(|item| item.id)
  })
}

/// 获取当前登录用户的id
pub fn get_auth_id_ok() -> Result<UsrId> {
  get_auth_id()
    .ok_or_else(|| {
      error!(
        "{req_id} get_auth_id_ok - Not login!",
        req_id = get_req_id(),
      );
      eyre!("Not login!")
    })
}

/// 获取当前登录用户的租户id
pub fn get_auth_tenant_id() -> Option<TenantId> {
  CTX.with(|ctx| {
    if ctx.auth_model.is_none() && ctx.client_tenant_id.is_some() {
      return ctx.client_tenant_id;
    }
    ctx.auth_model
      .as_ref()
      .map(|item| item.tenant_id)
  })
}

/// 获取当前登录用户的租户id
pub fn get_auth_tenant_id_ok() -> Result<TenantId> {
  get_auth_tenant_id()
    .ok_or_else(|| {
      eyre!(ServiceException {
        message: "get_auth_tenant_id_ok".into(),
        trace: true,
        ..Default::default()
      })
    })
}

/// 获取当前登录用户的组织id
pub fn get_auth_org_id() -> Option<OrgId> {
  CTX.with(|ctx| {
    ctx.auth_model
      .as_ref()
      .and_then(|item| item.org_id)
  })
}

/// 获取当前登录用户的组织id, 如果不存在则返回错误
#[allow(dead_code)]
pub fn get_auth_org_id_ok() -> Result<OrgId> {
  get_auth_org_id()
    .ok_or_else(|| {
      eyre!(ServiceException {
        message: "get_auth_org_id_ok".into(),
        trace: true,
        ..Default::default()
      })
    })
}

/// 获取当前登录用户的语言
pub fn get_auth_lang() -> Option<String> {
  CTX.with(|ctx| {
    ctx.auth_model
      .as_ref()
      .and_then(|item| item.lang.clone())
  })
}

/// 获取当前登录用户的用户名(base_usr.lbl), 旧 token 无该字段时返回 None
pub fn get_auth_lbl() -> Option<String> {
  CTX.with(|ctx| {
    ctx.auth_model
      .as_ref()
      .and_then(|item| item.lbl.clone())
  })
}

/// 查找当前数据库连接的连接ID, 如果数据库事务尚未开启则返回0
#[allow(dead_code)]
pub async fn query_conn_id() -> Result<u64> {
  let ctx = &CTX.with(|ctx| ctx.clone());
  ctx.query_conn_id().await
}

/// 执行sql
pub async fn execute(
  sql: String,
  args: Vec<ArgType>,
  options: Option<Options>,
) -> Result<u64> {
  let ctx = &CTX.with(|ctx| ctx.clone());
  ctx.execute(sql, args, options).await
}

/// 查询数据仓库多条记录
#[allow(dead_code)]
pub async fn query_dw<R>(
  sql: String,
  args: Vec<ArgType>,
  options: Option<Options>,
) -> Result<Vec<R>>
where
  R: for<'r> sqlx::FromRow<'r, <MySql as sqlx::Database>::Row> + Send + Sized + Unpin + Serialize + for<'r> Deserialize<'r>,
{
  let ctx = &CTX.with(|ctx| ctx.clone());
  let mut options = Options::from(options);
  options.database_name = "dw";
  ctx.query(sql, args, options.into()).await
}

/// 查询多条记录
pub async fn query<R>(
  sql: String,
  args: Vec<ArgType>,
  options: Option<Options>,
) -> Result<Vec<R>>
where
  R: for<'r> sqlx::FromRow<'r, <MySql as sqlx::Database>::Row> + Send + Sized + Unpin + Serialize + for<'r> Deserialize<'r>,
{
  let ctx = &CTX.with(|ctx| ctx.clone());
  ctx.query(sql, args, options).await
}

/// 查询数据仓库一条记录
#[allow(dead_code)]
pub async fn query_one_dw<R>(
  sql: String,
  args: Vec<ArgType>,
  options: Option<Options>,
) -> Result<Option<R>>
where
  R: for<'r> sqlx::FromRow<'r, <MySql as sqlx::Database>::Row> + Send + Sized + Unpin + Serialize + for<'r> Deserialize<'r> + Sync,
{
  let ctx = &CTX.with(|ctx| ctx.clone());
  let mut options = Options::from(options);
  options.database_name = "dw";
  ctx.query_one(sql, args, options.into()).await
}

/// 查询一条记录
pub async fn query_one<R>(
  sql: String,
  args: Vec<ArgType>,
  options: Option<Options>,
) -> Result<Option<R>>
where
  R: for<'r> sqlx::FromRow<'r, <MySql as sqlx::Database>::Row> + Send + Sized + Unpin + Serialize + for<'r> Deserialize<'r> + Sync,
{
  let ctx = &CTX.with(|ctx| ctx.clone());
  ctx.query_one(sql, args, options).await
}

impl Ctx {
  
  pub fn builder<'a>(
    ctx: &'a async_graphql::Context<'a>,
  ) -> CtxBuilder<'a> {
    CtxBuilder::new(ctx.into())
  }
  
  pub fn resful_builder(
    req: Option<&poem::Request>,
  ) -> CtxBuilder<'_> {
    if let Some(req) = req {
      CtxBuilder::new(None)
        .with_resful_req(req)
    } else {
      CtxBuilder::new(None)
    }
  }
  
  #[allow(dead_code)]
  pub fn test_builder() -> CtxBuilder<'static> {
    dotenv::dotenv().ok();
    CtxBuilder::new(None)
  }
  
  pub fn set_auth_model(
    &mut self,
    auth_model: AuthModel,
  ) {
    self.auth_model = Some(auth_model);
  }
  
  /// 查找当前数据库连接的连接id, 如果数据库事务尚未开启则返回0
  async fn query_conn_id(&self) -> Result<u64> {
    let mut tran = self.tran.lock().await;
    if let Some(tran) = tran.as_mut() {
      get_transaction_conn_id(tran).await
    } else {
      Ok(0)
    }
  }
  
  /// 开启事务
  async fn begin(&self) -> Result<()> {
    {
      let tran = self.tran.lock().await;
      if (*tran).is_some() {
        return Ok(());
      }
    }
    let mut tran = db_pool().begin().await?;
    let connection_id = get_transaction_conn_id(&mut tran).await?;
    info!(
      "{req_id} begin; -- {connection_id}",
      req_id = self.req_id,
    );
    let mut tran0 = self.tran.lock().await;
    *tran0 = Some(tran);
    Ok(())
  }
  
  pub async fn ok<T>(&self, res: Result<T>) -> Result<T>
  where
    T: Send + Sized + Debug,
  {
    let mut tran = self.tran.lock().await;
    let tran = tran.take();
    if let Some(mut tran) = tran {
      let connection_id = get_transaction_conn_id(&mut tran).await?;
      if let Err(err) = res {
        let exception = err.downcast_ref::<ServiceException>();
        if let Some(exception) = exception {
          if !exception.trace {
            info!(
              "{} {}",
              self.req_id,
              err,
            );
          } else {
            error!(
              "{} {:?}",
              self.req_id,
              err,
            );
          }
        } else if
          err.is::<&str>() || err.is::<String>()
        {
          info!(
            "{} {}",
            self.req_id,
            err,
          );
        } else {
          error!(
            "{} {:?}",
            self.req_id,
            err,
          );
        }
        let rollback = match exception {
          Some(err) => err.rollback,
          None => true,
        };
        if rollback {
          info!(
            "{req_id} rollback; -- {connection_id}",
            req_id = self.req_id,
          );
          tran.rollback().await?;
        } else {
          info!(
            "{req_id} commit; -- {connection_id}",
            req_id = self.req_id,
          );
          tran.commit().await?;
        }
        return Err(err);
      }
      info!(
        "{req_id} commit; -- {connection_id}",
        req_id = self.req_id,
      );
      tran.commit().await?;
      return res;
    }
    if let Err(err) = res {
      let exception = err.downcast_ref::<ServiceException>();
      if let Some(exception) = exception {
        if !exception.trace {
          info!(
            "{} {}",
            self.req_id,
            err,
          );
        } else {
          error!(
            "{} {:?}",
            self.req_id,
            err,
          );
        }
      } else if 
        err.is::<&str>() || err.is::<String>()
      {
        info!(
          "{} {}",
          self.req_id,
          err,
        );
      } else {
        error!(
          "{} {:?}",
          self.req_id,
          err,
        );
      }
      return Err(err);
    }
    res
  }
  
  /// 执行sql
  pub async fn execute(
    &self,
    sql: String,
    args: Vec<ArgType>,
    options: Option<Options>,
  ) -> Result<u64> {
    
    let is_sql_debug = match &options {
      Some(options) => options.is_sql_debug.unwrap_or_default(),
      None => false,
    };
    if is_sql_debug {
      let debug_sql = get_debug_sql(&sql, &args);
      info!(
        "{req_id} {debug_sql}",
        req_id = self.req_id,
      );
    }
    
    let mut is_tran = self.is_tran;
    if let Some(options) = &options &&
      let Some(is_tran0) = options.get_is_tran()
    {
      is_tran = is_tran0;
    }
    
    if is_tran {
      let mut query = sqlx::query(
        sqlx::AssertSqlSafe(sql.as_str())
      );
      for arg in &args {
        match arg {
          ArgType::Bool(s) => {
            query = query.bind(s);
          }
          ArgType::I8(s) => {
            query = query.bind(s);
          }
          ArgType::I16(s) => {
            query = query.bind(s);
          }
          ArgType::I32(s) => {
            query = query.bind(s);
          }
          ArgType::I64(s) => {
            query = query.bind(s);
          }
          ArgType::Decimal(s) => {
            query = query.bind(s);
          }
          ArgType::U8(s) => {
            query = query.bind(s);
          }
          ArgType::U16(s) => {
            query = query.bind(s);
          }
          ArgType::U32(s) => {
            query = query.bind(s);
          }
          ArgType::U64(s) => {
            query = query.bind(s);
          }
          ArgType::F32(s) => {
            query = query.bind(s);
          }
          ArgType::F64(s) => {
            query = query.bind(s);
          }
          ArgType::String(s) => {
            query = query.bind(s);
          }
          ArgType::ArcStr(s) => {
            query = query.bind(s.as_ref());
          }
          ArgType::CowStr(s) => {
            query = query.bind(s);
          }
          ArgType::TimeStamp(s) => {
            query = query.bind(s);
          }
          ArgType::Date(s) => {
            query = query.bind(s);
          }
          ArgType::DateTime(s) => {
            query = query.bind(s);
          }
          ArgType::Time(s) => {
            query = query.bind(s);
          }
          ArgType::Json(s) => {
            query = query.bind(s);
          }
        };
      }
      let res = {
        self.begin().await?;
        let mut tran = self.tran.lock().await;
        let tran = tran.as_mut()
          .ok_or_else(|| {
            eyre!("Transaction not started")
          })?;
        let res = query.execute(tran.as_mut()).await;
        if res.is_err() {
          let debug_sql = get_debug_sql(&sql, &args);
          error!(
            "{req_id} {debug_sql}",
            req_id = self.req_id,
          );
        }
        res?
      };
      let rows_affected = res.rows_affected();
      return Ok(rows_affected);
    }
    let mut query = sqlx::query(
      sqlx::AssertSqlSafe(sql.as_str())
    );
    for arg in &args {
      match arg {
        ArgType::Bool(s) => {
          query = query.bind(s);
        }
        ArgType::I8(s) => {
          query = query.bind(s);
        }
        ArgType::I16(s) => {
          query = query.bind(s);
        }
        ArgType::I32(s) => {
          query = query.bind(s);
        }
        ArgType::I64(s) => {
          query = query.bind(s);
        }
        ArgType::Decimal(s) => {
          query = query.bind(s);
        }
        ArgType::U8(s) => {
          query = query.bind(s);
        }
        ArgType::U16(s) => {
          query = query.bind(s);
        }
        ArgType::U32(s) => {
          query = query.bind(s);
        }
        ArgType::U64(s) => {
          query = query.bind(s);
        }
        ArgType::F32(s) => {
          query = query.bind(s);
        }
        ArgType::F64(s) => {
          query = query.bind(s);
        }
        ArgType::String(s) => {
          query = query.bind(s);
        }
        ArgType::ArcStr(s) => {
          query = query.bind(s.as_ref());
        }
        ArgType::CowStr(s) => {
          query = query.bind(s);
        }
        ArgType::TimeStamp(s) => {
          query = query.bind(s);
        }
        ArgType::Date(s) => {
          query = query.bind(s);
        }
        ArgType::DateTime(s) => {
          query = query.bind(s);
        }
        ArgType::Time(s) => {
          query = query.bind(s);
        }
        ArgType::Json(s) => {
          query = query.bind(s);
        }
      };
    }
    let db_pool = db_pool();
    let res = query.execute(&db_pool).await;
    if res.is_err() {
      let debug_sql = get_debug_sql(&sql, &args);
      error!(
        "{req_id} {debug_sql}",
        req_id = self.req_id,
      );
    }
    let res = res?;
    let rows_affected = res.rows_affected();
    Ok(rows_affected)
  }
  
  /// 查询多条记录
  pub async fn query<R>(
    &self,
    sql: String,
    args: Vec<ArgType>,
    options: Option<Options>,
  ) -> Result<Vec<R>>
  where
    R: for<'r> sqlx::FromRow<'r, <MySql as sqlx::Database>::Row> + Send + Sized + Unpin + Serialize + for<'r> Deserialize<'r>,
  {
    
    let is_sql_debug = match &options {
      Some(options) => options.is_sql_debug.unwrap_or_default(),
      None => false,
    };
    if is_sql_debug {
      let debug_sql = get_debug_sql(&sql, &args);
      info!(
        "{req_id} {debug_sql}",
        req_id = self.req_id,
      );
    }
    
    let mut is_tran = self.is_tran;
    if let Some(options) = options.as_ref() &&
      let Some(is_tran0) = options.get_is_tran()
    {
      is_tran = is_tran0;
    }
    
    if is_tran {
      let mut query = sqlx::query_as::<_, R>(
        sqlx::AssertSqlSafe(sql.as_str())
      );
      for arg in &args {
        match arg {
          ArgType::Bool(s) => {
            query = query.bind(s);
          }
          ArgType::I8(s) => {
            query = query.bind(s);
          }
          ArgType::I16(s) => {
            query = query.bind(s);
          }
          ArgType::I32(s) => {
            query = query.bind(s);
          }
          ArgType::I64(s) => {
            query = query.bind(s);
          }
          ArgType::Decimal(s) => {
            query = query.bind(s);
          }
          ArgType::U8(s) => {
            query = query.bind(s);
          }
          ArgType::U16(s) => {
            query = query.bind(s);
          }
          ArgType::U32(s) => {
            query = query.bind(s);
          }
          ArgType::U64(s) => {
            query = query.bind(s);
          }
          ArgType::F32(s) => {
            query = query.bind(s);
          }
          ArgType::F64(s) => {
            query = query.bind(s);
          }
          ArgType::String(s) => {
            query = query.bind(s);
          }
          ArgType::ArcStr(s) => {
            query = query.bind(s.as_ref());
          }
          ArgType::CowStr(s) => {
            query = query.bind(s);
          }
          ArgType::TimeStamp(s) => {
            query = query.bind(s);
          }
          ArgType::Date(s) => {
            query = query.bind(s);
          }
          ArgType::DateTime(s) => {
            query = query.bind(s);
          }
          ArgType::Time(s) => {
            query = query.bind(s);
          }
          ArgType::Json(s) => {
            query = query.bind(s);
          }
        };
      }
      let res = {
        self.begin().await?;
        let mut tran = self.tran.lock().await;
        let tran = tran.as_mut()
          .ok_or_else(|| {
            eyre!("Transaction not started")
          })?;
        let res = query.fetch_all(tran.as_mut()).await;
        if res.is_err() {
          let debug_sql = get_debug_sql(&sql, &args);
          error!(
            "{req_id} {debug_sql}",
            req_id = self.req_id,
          );
        }
        res?
      };
      
      return Ok(res);
    }
    let mut query = sqlx::query_as::<_, R>(
      sqlx::AssertSqlSafe(sql.as_str())
    );
    for arg in &args {
      match arg {
        ArgType::Bool(s) => {
          query = query.bind(s);
        }
        ArgType::I8(s) => {
          query = query.bind(s);
        }
        ArgType::I16(s) => {
          query = query.bind(s);
        }
        ArgType::I32(s) => {
          query = query.bind(s);
        }
        ArgType::I64(s) => {
          query = query.bind(s);
        }
        ArgType::Decimal(s) => {
          query = query.bind(s);
        }
        ArgType::U8(s) => {
          query = query.bind(s);
        }
        ArgType::U16(s) => {
          query = query.bind(s);
        }
        ArgType::U32(s) => {
          query = query.bind(s);
        }
        ArgType::U64(s) => {
          query = query.bind(s);
        }
        ArgType::F32(s) => {
          query = query.bind(s);
        }
        ArgType::F64(s) => {
          query = query.bind(s);
        }
        ArgType::String(s) => {
          query = query.bind(s);
        }
        ArgType::ArcStr(s) => {
          query = query.bind(s.as_ref());
        }
        ArgType::CowStr(s) => {
          query = query.bind(s);
        }
        ArgType::TimeStamp(s) => {
          query = query.bind(s);
        }
        ArgType::Date(s) => {
          query = query.bind(s);
        }
        ArgType::DateTime(s) => {
          query = query.bind(s);
        }
        ArgType::Time(s) => {
          query = query.bind(s);
        }
        ArgType::Json(s) => {
          query = query.bind(s);
        }
      };
    }
    
    let database_name = options.as_ref().map_or("", |options| {
      options.database_name
    });
    let db_pool = if database_name == "dw" {
      db_pool_dw()
    } else {
      db_pool()
    };
    let res = query.fetch_all(&db_pool).await;
    if res.is_err() {
      let debug_sql = get_debug_sql(&sql, &args);
      error!(
        "{req_id} {debug_sql}",
        req_id = self.req_id,
      );
    }
    
    if let Err(err) = &res {
      // 检测到如果是 code 10065 的错误(套接字连接失败), 则手动抛出更友好的错误提示
      if let sqlx::Error::Io(io_err) = &err
        && let Some(code) = io_err.raw_os_error()
          && code == 10065 {
            return Err(eyre!("数据库连接失败, 请检查数据库是否启动"));
          }
    }
    Ok(res?)
  }
  
  /// 查询一条记录
  async fn query_one<R>(
    &self,
    sql: String,
    args: Vec<ArgType>,
    options: Option<Options>,
  ) -> Result<Option<R>>
  where
    R: for<'r> sqlx::FromRow<'r, <MySql as sqlx::Database>::Row> + Send + Sized + Unpin + Serialize + for<'r> Deserialize<'r> + Sync,
  {
    
    let mut is_tran = self.is_tran;
    if let Some(options) = &options
      && let Some(is_tran0) = options.get_is_tran() {
        is_tran = is_tran0;
      }
    
    if is_tran {
      let mut query = sqlx::query_as::<_, R>(
        sqlx::AssertSqlSafe(sql.as_str())
      );
      for arg in &args {
        match arg {
          ArgType::Bool(s) => {
            query = query.bind(s);
          }
          ArgType::I8(s) => {
            query = query.bind(s);
          }
          ArgType::I16(s) => {
            query = query.bind(s);
          }
          ArgType::I32(s) => {
            query = query.bind(s);
          }
          ArgType::I64(s) => {
            query = query.bind(s);
          }
          ArgType::Decimal(s) => {
            query = query.bind(s);
          }
          ArgType::U8(s) => {
            query = query.bind(s);
          }
          ArgType::U16(s) => {
            query = query.bind(s);
          }
          ArgType::U32(s) => {
            query = query.bind(s);
          }
          ArgType::U64(s) => {
            query = query.bind(s);
          }
          ArgType::F32(s) => {
            query = query.bind(s);
          }
          ArgType::F64(s) => {
            query = query.bind(s);
          }
          ArgType::String(s) => {
            query = query.bind(s);
          }
          ArgType::ArcStr(s) => {
            query = query.bind(s.as_ref());
          }
          ArgType::CowStr(s) => {
            query = query.bind(s);
          }
          ArgType::TimeStamp(s) => {
            query = query.bind(s);
          }
          ArgType::Date(s) => {
            query = query.bind(s);
          }
          ArgType::DateTime(s) => {
            query = query.bind(s);
          }
          ArgType::Time(s) => {
            query = query.bind(s);
          }
          ArgType::Json(s) => {
            query = query.bind(s);
          }
        };
      }
      let res = {
        self.begin().await?;
        let mut tran = self.tran.lock().await;
        let tran = tran.as_mut()
          .ok_or_else(|| {
            eyre!("Transaction not started")
          })?;
        let res = query.fetch_optional(tran.as_mut()).await;
        if res.is_err() {
          let debug_sql = get_debug_sql(&sql, &args);
          error!(
            "{req_id} {debug_sql}",
            req_id = self.req_id,
          );
        }
        res?
      };
      return Ok(res);
    }
    let mut query = sqlx::query_as::<_, R>(
      sqlx::AssertSqlSafe(sql.as_str())
    );
    for arg in &args {
      match arg {
        ArgType::Bool(s) => {
          query = query.bind(s);
        }
        ArgType::I8(s) => {
          query = query.bind(s);
        }
        ArgType::I16(s) => {
          query = query.bind(s);
        }
        ArgType::I32(s) => {
          query = query.bind(s);
        }
        ArgType::I64(s) => {
          query = query.bind(s);
        }
        ArgType::Decimal(s) => {
          query = query.bind(s);
        }
        ArgType::U8(s) => {
          query = query.bind(s);
        }
        ArgType::U16(s) => {
          query = query.bind(s);
        }
        ArgType::U32(s) => {
          query = query.bind(s);
        }
        ArgType::U64(s) => {
          query = query.bind(s);
        }
        ArgType::F32(s) => {
          query = query.bind(s);
        }
        ArgType::F64(s) => {
          query = query.bind(s);
        }
        ArgType::String(s) => {
          query = query.bind(s);
        }
        ArgType::ArcStr(s) => {
          query = query.bind(s.as_ref());
        }
        ArgType::CowStr(s) => {
          query = query.bind(s);
        }
        ArgType::TimeStamp(s) => {
          query = query.bind(s);
        }
        ArgType::Date(s) => {
          query = query.bind(s);
        }
        ArgType::DateTime(s) => {
          query = query.bind(s);
        }
        ArgType::Time(s) => {
          query = query.bind(s);
        }
        ArgType::Json(s) => {
          query = query.bind(s);
        }
      };
    }
    
    let database_name = options.as_ref().map_or("", |options| {
      options.database_name
    });
    let db_pool = if database_name == "dw" {
      db_pool_dw()
    } else {
      db_pool()
    };
    let is_sql_debug = match &options {
      Some(options) => options.is_sql_debug.unwrap_or_default(),
      None => false,
    };
    if is_sql_debug {
      let debug_sql = get_debug_sql(&sql, &args);
      info!(
        "{req_id} {debug_sql}",
        req_id = self.req_id,
      );
    }
    let res = query.fetch_optional(&db_pool).await;
    if res.is_err() {
      let debug_sql = get_debug_sql(&sql, &args);
      error!(
        "{req_id} {debug_sql}",
        req_id = self.req_id,
      );
    }
    
    if let Err(err) = &res {
      // 检测到如果是 code 10065 的错误(套接字连接失败), 则手动抛出更友好的错误提示
      if let sqlx::Error::Io(io_err) = &err
        && let Some(code) = io_err.raw_os_error()
          && code == 10065 {
            return Err(eyre!("数据库连接失败, 请检查数据库是否启动"));
          }
    }
    Ok(res?)
  }
  
}

pub struct Ctx {
  
  is_tran: bool,
  
  req_id: Arc<String>,
  
  tran: Arc<Mutex<Option<DbTransaction>>>,
  
  is_resful: bool,
  
  old_auth_token: Option<String>,
  
  auth_token: Option<String>,
  
  auth_model: Option<AuthModel>,
  
  now: NaiveDateTime,
  
  is_debug: Option<bool>,
  
  /// 静默模式
  is_silent_mode: bool,
  
  /// 是否处于创建模式, 默认为 false
  /// 创建模式 update_by_id 时不自动修改 update_usr_id, update_usr_id_lbl 跟 update_time
  /// 创建模式 delete_by_ids 时不自动修改 delete_usr_id, delete_usr_id_lbl 跟 delete_time
  is_creating: Option<bool>,
  
  /// 无token时的租户id
  client_tenant_id: Option<TenantId>,
  
}

impl Ctx {
  
  pub fn get_req_id(&self) -> Arc<String> {
    self.req_id.clone()
  }
  
  pub fn get_auth_model(&self) -> Option<AuthModel> {
    self.auth_model.clone()
  }
  
  pub fn get_auth_model_as_mut(&mut self) -> Option<&mut AuthModel> {
    self.auth_model.as_mut()
  }
  
  pub async fn scope<F, T>(self, f: F) -> Result<T>
    where
      F: core::future::Future<Output = Result<T>>,
      T: Send + Debug,
  {
    let ctx = Arc::new(self);
    CTX.scope(ctx, async move {
      let res = f.await;
      let ctx = CTX.with(|ctx| ctx.clone());
      if ctx.is_resful {
        return Err(eyre!("must use resful_scope()"));
      }
      // info!("{} {}", ctx.req_id, serde_json::to_string(&res).unwrap_or_default());
      ctx.ok(res).await
    }).await
  }
  
  #[allow(dead_code)]
  pub async fn scope_fn<F, T>(self, f: F) -> Result<T>
    where
      F: AsyncFnOnce() -> Result<T>,
      T: Send + Debug,
  {
    let ctx = Arc::new(self);
    CTX.scope(ctx, async move {
      let res = f().await;
      let ctx = CTX.with(|ctx| ctx.clone());
      if ctx.is_resful {
        return Err(eyre!("must use resful_scope()"));
      }
      ctx.ok(res).await
    }).await
  }
  
  /// openapi 上下文
  ///
  /// 复用 restful 的鉴权链路, 但返回强类型结果而不是 `poem::Response`,
  /// 这样 openapi handler 才能用返回类型推导出响应 schema;
  /// 同时把上下文里的 token 一并返回, 由调用方决定是否回写到响应头
  pub async fn oai_scope<F, T>(self, f: F) -> Result<(T, Option<String>)>
    where
      F: core::future::Future<Output = Result<T>>,
      T: Send + Debug,
  {
    let ctx = Arc::new(self);
    CTX.scope(ctx, async move {
      let res = f.await;
      let ctx = CTX.with(|ctx| ctx.clone());
      let auth_token = ctx.auth_token.clone();
      ctx.ok(res).await.map(|value| (value, auth_token))
    }).await
  }
  
  pub async fn resful_scope<F, R>(self, f: F) -> Result<poem::Response>
    where
      F: core::future::Future<Output = R>,
      R: poem::IntoResponse,
  {
    let ctx = Arc::new(self);
    CTX.scope(ctx, async move {
      let res = f.await;
      let mut res = res.into_response();
      let ctx = CTX.with(|ctx| ctx.clone());
      if !ctx.is_resful {
        return Err(eyre!("must use scope()"));
      }
      if let Some(auth_token) = ctx.auth_token.as_deref() {
        res.headers_mut()
          .insert(
            AUTHORIZATION,
            auth_token.parse()
              .unwrap_or(HeaderValue::from_static(""))
          );
      }
      let status_code = res.status();
      let is_success = !status_code.is_server_error();
      let extensions = res.extensions();
      let mut is_rollback = extensions.get::<bool>().copied().unwrap_or(true);
      
      let exception: Option<&ServiceException> = extensions.get::<ServiceException>();
      
      if let Some(exception) = exception {
        if !exception.rollback {
          is_rollback = false;
        }
        if !exception.trace {
          info!(
            "{} {}",
            ctx.req_id,
            exception,
          );
        } else {
          error!(
            "{} {}",
            ctx.req_id,
            exception.to_string(),
          );
        }
      } else if !is_success {
        error!(
          "{} {:#?}",
          ctx.req_id,
          res,
        );
      }
      let is_rollback = is_rollback;
      {
        let mut tran = ctx.tran.lock().await;
        let tran = tran.take();
        if let Some(mut tran) = tran {
          let connection_id = get_transaction_conn_id(&mut tran).await?;
          if is_rollback {
            if is_success {
              info!(
                "{req_id} commit; -- {connection_id}",
                req_id = ctx.req_id,
              );
              tran.commit().await?;
            } else {
              info!(
                "{req_id} rollback; -- {connection_id}",
                req_id = ctx.req_id,
              );
              tran.rollback().await?;
            }
          } else {
            info!(
              "{req_id} commit; -- {connection_id}",
              req_id = ctx.req_id,
            );
            tran.commit().await?;
          }
        }
      }
      Ok(res)
    }).await
  }
  
}

// pub fn use_ctx() -> Arc<Ctx> {
//   CTX.with(|ctx| ctx.clone())
// }

#[derive(SimpleObject, Default, Serialize, Deserialize)]
pub struct CountModel {
  
  pub total: u64,
  
}

impl FromRow<'_, MySqlRow> for CountModel {
  fn from_row(row: &MySqlRow) -> sqlx::Result<Self> {
    
    let total: i64 = row.try_get("total")?;
    if total < 0 {
      return Err(sqlx::Error::ColumnDecode {
        index: "total".to_owned(),
        source: Box::new(sqlx::Error::Protocol(
          "total < 0".to_owned(),
        )),
      });
    }
    let total = total as u64;
    
    if total > MAX_SAFE_INTEGER {
      return Err(sqlx::Error::ColumnDecode {
        index: "total".to_owned(),
        source: Box::new(sqlx::Error::Protocol(
          "total > MAX_SAFE_INTEGER".to_owned(),
        )),
      });
    }
    
    Ok(CountModel {
      total,
    })
  }
}

#[derive(SimpleObject, FromRow, Default, Serialize, Deserialize)]
pub struct OrderByModel {
  
  pub order_by: u32,
  
}

#[derive(Clone, Debug)]
pub enum ArgType {
  Bool(bool),
  I8(i8),
  I16(i16),
  I32(i32),
  I64(i64),
  Decimal(Decimal),
  U8(u8),
  U16(u16),
  U32(u32),
  U64(u64),
  F32(f32),
  F64(f64),
  String(String),
  ArcStr(Arc<str>),
  CowStr(Cow<'static, str>),
  TimeStamp(NaiveDateTime),
  Date(NaiveDate),
  DateTime(NaiveDateTime),
  Time(NaiveTime),
  Json(serde_json::Value),
}

impl Serialize for ArgType {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: serde::Serializer,
  {
    match self {
      ArgType::Bool(value) => serializer.serialize_bool(*value),
      ArgType::I8(value) => serializer.serialize_i8(*value),
      ArgType::I16(value) => serializer.serialize_i16(*value),
      ArgType::I32(value) => serializer.serialize_i32(*value),
      ArgType::I64(value) => serializer.serialize_i64(*value),
      ArgType::Decimal(value) => serializer.serialize_str(&value.to_string()),
      ArgType::U8(value) => serializer.serialize_u8(*value),
      ArgType::U16(value) => serializer.serialize_u16(*value),
      ArgType::U32(value) => serializer.serialize_u32(*value),
      ArgType::U64(value) => serializer.serialize_u64(*value),
      ArgType::F32(value) => serializer.serialize_f32(*value),
      ArgType::F64(value) => serializer.serialize_f64(*value),
      ArgType::String(value) => serializer.serialize_str(value),
      ArgType::ArcStr(value) => serializer.serialize_str(value),
      ArgType::CowStr(value) => serializer.serialize_str(value),
      ArgType::TimeStamp(value) => serializer.serialize_str(&value.format("%Y-%m-%d %H:%M:%S").to_string()),
      ArgType::Date(value) => serializer.serialize_str(&value.format("%Y-%m-%d").to_string()),
      ArgType::DateTime(value) => serializer.serialize_str(&value.format("%Y-%m-%d %H:%M:%S").to_string()),
      ArgType::Time(value) => serializer.serialize_str(&value.format("%H:%M:%S").to_string()),
      ArgType::Json(value) => serializer.serialize_str(&value.to_string()),
    }
  }
}

impl Display for ArgType {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      ArgType::Bool(value) => write!(f, "{value}"),
      ArgType::I8(value) => write!(f, "{value}"),
      ArgType::I16(value) => write!(f, "{value}"),
      ArgType::I32(value) => write!(f, "{value}"),
      ArgType::I64(value) => write!(f, "{value}"),
      ArgType::Decimal(value) => write!(f, "{value}"),
      ArgType::U8(value) => write!(f, "{value}"),
      ArgType::U16(value) => write!(f, "{value}"),
      ArgType::U32(value) => write!(f, "{value}"),
      ArgType::U64(value) => write!(f, "{value}"),
      ArgType::F32(value) => write!(f, "{value}"),
      ArgType::F64(value) => write!(f, "{value}"),
      ArgType::String(value) => write!(f, "{value}"),
      ArgType::ArcStr(value) => write!(f, "{value}"),
      ArgType::CowStr(value) => write!(f, "{value}"),
      ArgType::TimeStamp(value) => write!(f, "{}", value.format("%Y-%m-%d %H:%M:%S")),
      ArgType::Date(value) => write!(f, "{}", value.format("%Y-%m-%d")),
      ArgType::DateTime(value) => write!(f, "{}", value.format("%Y-%m-%d %H:%M:%S")),
      ArgType::Time(value) => write!(f, "{}", value.format("%H:%M:%S")),
      ArgType::Json(value) => write!(f, "{value}"),
    }
  }
}

#[derive(Default, Clone, Debug)]
pub struct QueryArgs {
  
  pub value: Vec<ArgType>,
  
}

impl QueryArgs {
  
  pub fn new() -> QueryArgs {
    QueryArgs {
      value: Vec::new(),
    }
  }
  
  pub fn push(&mut self, arg: ArgType) -> String {
    let _ = &mut self.value.push(arg);
    String::from("?")
  }
  
}

impl From<QueryArgs> for Vec<ArgType> {
  fn from(args: QueryArgs) -> Self {
    args.value
  }
}

impl From<Vec<ArgType>> for QueryArgs {
  fn from(args: Vec<ArgType>) -> Self {
    QueryArgs {
      value: args,
    }
  }
}

impl From<bool> for ArgType {
  fn from(value: bool) -> Self {
    ArgType::Bool(value)
  }
}

impl From<i8> for ArgType {
  fn from(value: i8) -> Self {
    ArgType::I8(value)
  }
}

impl From<i16> for ArgType {
  fn from(value: i16) -> Self {
    ArgType::I16(value)
  }
}

impl From<i32> for ArgType {
  fn from(value: i32) -> Self {
    ArgType::I32(value)
  }
}

impl From<i64> for ArgType {
  fn from(value: i64) -> Self {
    ArgType::I64(value)
  }
}

impl From<Decimal> for ArgType {
  fn from(value: Decimal) -> Self {
    ArgType::Decimal(value)
  }
}

impl From<u8> for ArgType {
  fn from(value: u8) -> Self {
    ArgType::U8(value)
  }
}

impl From<u16> for ArgType {
  fn from(value: u16) -> Self {
    ArgType::U16(value)
  }
}

impl From<u32> for ArgType {
  fn from(value: u32) -> Self {
    ArgType::U32(value)
  }
}

impl From<u64> for ArgType {
  fn from(value: u64) -> Self {
    ArgType::U64(value)
  }
}

impl From<f32> for ArgType {
  fn from(value: f32) -> Self {
    ArgType::F32(value)
  }
}

impl From<f64> for ArgType {
  fn from(value: f64) -> Self {
    ArgType::F64(value)
  }
}

impl From<String> for ArgType {
  fn from(value: String) -> Self {
    ArgType::String(value)
  }
}

impl From<&str> for ArgType {
  fn from(value: &str) -> Self {
    ArgType::String(value.to_string())
  }
}

impl From<&String> for ArgType {
  fn from(value: &String) -> Self {
    ArgType::String(value.to_string())
  }
}

impl From<Arc<str>> for ArgType {
  fn from(value: Arc<str>) -> Self {
    ArgType::ArcStr(value)
  }
}

impl From<Cow<'static, str>> for ArgType {
  fn from(value: Cow<'static, str>) -> Self {
    ArgType::CowStr(value)
  }
}

impl From<NaiveDate> for ArgType {
  fn from(value: NaiveDate) -> Self {
    ArgType::Date(value)
  }
}

impl From<NaiveDateTime> for ArgType {
  fn from(value: NaiveDateTime) -> Self {
    ArgType::DateTime(value)
  }
}

impl From<crate::common::gql::NaiveDateTime> for ArgType {
  fn from(value: crate::common::gql::NaiveDateTime) -> Self {
    ArgType::DateTime(value.into())
  }
}

impl From<NaiveTime> for ArgType {
  fn from(value: NaiveTime) -> Self {
    ArgType::Time(value)
  }
}

impl From<serde_json::Value> for ArgType {
  fn from(value: serde_json::Value) -> Self {
    ArgType::Json(value)
  }
}

impl From<[u8; 22]> for ArgType {
  fn from(value: [u8; 22]) -> Self {
    let s = std::str::from_utf8(&value).unwrap_or("").to_string();
    ArgType::String(s)
  }
}

impl From<&[u8; 22]> for ArgType {
  fn from(value: &[u8; 22]) -> Self {
    let s = std::str::from_utf8(value).unwrap_or("").to_string();
    ArgType::String(s)
  }
}

#[derive(Default, Copy, Clone)]
pub struct Options {
  
  /// 是否打印函数调用参数
  is_debug: Option<bool>,
  
  /// 是否打印sql调试语句
  is_sql_debug: Option<bool>,
  
  /// 指定当前函数的sql是否开启事务
  is_tran: Option<bool>,
  
  #[allow(dead_code)]
  unique_type: Option<UniqueType>,
  
  #[allow(dead_code)]
  is_encrypt: Option<bool>,
  
  #[allow(dead_code)]
  has_data_permit: Option<bool>,
  
  #[allow(dead_code)]
  database_name: &'static str,
  
  ids_limit: Option<usize>,
  
  /// 静默模式
  is_silent_mode: Option<bool>,
  
  /// 创建状态
  is_creating: Option<bool>,
  
  /// 是否锁定记录, 默认 false
  is_for_update: Option<bool>,
  
}

impl Options {
  
  pub fn new() -> Options {
    Options {
      is_debug: None,
      is_sql_debug: None,
      is_tran: None,
      unique_type: None,
      is_encrypt: None,
      has_data_permit: None,
      database_name: "",
      ids_limit: None,
      is_silent_mode: None,
      is_creating: None,
      is_for_update: None,
    }
  }
  
}

impl Debug for Options {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let mut item = &mut f.debug_struct("Options");
    if let Some(is_debug) = self.is_debug {
      item = item.field("is_debug", &is_debug);
    }
    if let Some(is_sql_debug) = self.is_sql_debug {
      item = item.field("is_sql_debug", &is_sql_debug);
    }
    if let Some(is_tran) = self.is_tran
      && is_tran {
        item = item.field("is_tran", &is_tran);
      }
    if let Some(unique_type) = &self.unique_type {
      item = item.field("unique_type", unique_type);
    }
    if let Some(is_encrypt) = self.is_encrypt
      && is_encrypt {
        item = item.field("is_encrypt", &is_encrypt);
      }
    if let Some(has_data_permit) = self.has_data_permit
      && has_data_permit {
        item = item.field("has_data_permit", &has_data_permit);
      }
    if !self.database_name.is_empty() {
      item = item.field("database_name", &self.database_name);
    }
    if let Some(ids_limit) = self.ids_limit {
      item = item.field("ids_limit", &ids_limit);
    }
    if let Some(is_silent_mode) = self.is_silent_mode
      && is_silent_mode {
        item = item.field("is_silent_mode", &is_silent_mode);
      }
    if let Some(is_creating) = self.is_creating
      && is_creating {
        item = item.field("is_creating", &is_creating);
      }
    if let Some(is_for_update) = self.is_for_update
      && is_for_update {
        item = item.field("is_for_update", &is_for_update);
      }
    item.finish()
  }
}

impl Options {
  
  pub fn from(options: Option<Options>) -> Options {
    options.unwrap_or_default()
  }
  
  #[allow(dead_code)]
  pub fn get_is_debug(&self) -> Option<bool> {
    self.is_debug
  }
  
  pub fn set_is_debug(self, is_debug: Option<bool>) -> Self {
    let mut self_ = self;
    self_.is_debug = is_debug;
    self_
  }
  
  pub fn get_is_sql_debug(&self) -> Option<bool> {
    self.is_sql_debug
  }
  
  pub fn set_is_sql_debug(self, is_sql_debug: Option<bool>) -> Self {
    let mut self_ = self;
    self_.is_sql_debug = is_sql_debug;
    self_
  }
  
  pub fn get_is_tran(&self) -> Option<bool> {
    self.is_tran
  }
  
  pub fn set_unique_type(self, unique_type: UniqueType) -> Self {
    let mut self_ = self;
    self_.unique_type = Some(unique_type);
    self_
  }
  
  pub fn get_unique_type(&self) -> Option<UniqueType> {
    self.unique_type
  }
  
  #[allow(dead_code)]
  pub fn set_is_encrypt(self, is_encrypt: bool) -> Self {
    let mut self_ = self;
    self_.is_encrypt = is_encrypt.into();
    self_
  }
  
  #[allow(dead_code)]
  pub fn get_is_encrypt(&self) -> Option<bool> {
    self.is_encrypt
  }
  
  #[allow(dead_code)]
  pub fn set_has_data_permit(self, has_data_permit: bool) -> Self {
    let mut self_ = self;
    self_.has_data_permit = has_data_permit.into();
    self_
  }
  
  #[allow(dead_code)]
  pub fn get_has_data_permit(&self) -> Option<bool> {
    self.has_data_permit
  }
  
  pub fn get_ids_limit(&self) -> Option<usize> {
    self.ids_limit
  }
  
  pub fn set_ids_limit(self, ids_limit: Option<usize>) -> Self {
    let mut self_ = self;
    self_.ids_limit = ids_limit;
    self_
  }
  
  #[allow(dead_code)]
  pub fn set_is_silent_mode(self, is_silent_mode: Option<bool>) -> Self {
    let mut self_ = self;
    self_.is_silent_mode = is_silent_mode;
    self_
  }
  
  #[allow(dead_code)]
  pub fn get_is_silent_mode(&self) -> Option<bool> {
    self.is_silent_mode
  }
  
  #[allow(dead_code)]
  pub fn set_is_creating(self, is_creating: Option<bool>) -> Self {
    let mut self_ = self;
    self_.is_creating = is_creating;
    self_
  }
  
  #[allow(dead_code)]
  pub fn get_is_creating(&self) -> Option<bool> {
    self.is_creating
  }
  
  #[allow(dead_code)]
  pub fn set_is_for_update(self, is_for_update: Option<bool>) -> Self {
    let mut self_ = self;
    self_.is_for_update = is_for_update;
    self_
  }
  
  #[allow(dead_code)]
  pub fn get_is_for_update(&self) -> Option<bool> {
    self.is_for_update
  }
  
}

// impl Drop for Ctx {
  
//   fn drop(&mut self) {
//     if (&(self.tran)).is_some() {
//       error!("{} drop; tran is not none", self.req_id);
//     }
//   }
  
// }

pub struct CtxBuilder<'a> {
  
  gql_ctx: Option<&'a async_graphql::Context<'a>>,
  
  resful_req: Option<&'a poem::Request>,
  
  is_tran: Option<bool>,
  
  old_auth_token: Option<String>,
  
  /// 调用方显式传入的 token(openapi handler 拿不到 `poem::Request` 时用)
  ///
  /// 只作为鉴权输入, 不参与响应头回写; 回写只看 `auth_token`
  input_auth_token: Option<String>,
  
  auth_token: Option<String>,
  
  auth_model: Option<AuthModel>,
  
  req_id: String,
  
  now: NaiveDateTime,
  
  is_debug: Option<bool>,
  
  is_silent_mode: bool,
  
  is_creating: Option<bool>,
  
  client_tenant_id: Option<TenantId>,
  
  /// 是否 restful 上下文
  ///
  /// 原生 poem handler 能拿到 `poem::Request`, 由 `with_resful_req` 隐式置位;
  /// openapi handler 拿不到 `poem::Request`, 需要 `with_resful_token` 显式置位
  is_resful: bool,
  
}

impl <'a> CtxBuilder<'a> {
  
  pub fn new(
    gql_ctx: Option<&'a async_graphql::Context<'a>>,
  ) -> CtxBuilder<'a> {
    let now = Local::now().naive_local();
    let req_id = naive_local_timestamp_millis(now).to_string();
    
    let client_tenant_id = if let Some(gql_ctx) = gql_ctx {
      gql_ctx.data_opt::<super::auth::auth_model::ClientTenantId>().cloned()
    } else {
      None
    };
    
    CtxBuilder {
      gql_ctx,
      resful_req: None,
      is_tran: None,
      old_auth_token: None,
      auth_token: None,
      auth_model: None,
      req_id,
      now,
      is_debug: None,
      is_silent_mode: false,
      is_creating: None,
      client_tenant_id,
      is_resful: false,
      input_auth_token: None,
    }
  }
  
  /// 设置restful请求, 从而获取token
  fn with_resful_req(mut self, resful_req: &'a poem::Request) -> CtxBuilder<'a> {
    
    // client_tenant_id
    let client_tenant_id = resful_req
      .header("TenantId")
      .map(TenantId::from);
    
    self.client_tenant_id = client_tenant_id;
    
    self.resful_req = Some(resful_req);
    self.is_resful = true;
    self
  }
  
  /// 不使用 `poem::Request` 构建 restful 上下文
  ///
  /// openapi handler 只能拿到 header 等零散参数, 拿不到完整的 `poem::Request`,
  /// 因此在这里显式传入 token 和租户, 由调用方负责提取
  pub fn with_resful_token(
    mut self,
    auth_token: Option<String>,
    client_tenant_id: Option<TenantId>,
  ) -> CtxBuilder<'a> {
    self.input_auth_token = auth_token;
    self.client_tenant_id = client_tenant_id;
    self.is_resful = true;
    self
  }
  
  /// 开启事务
  pub fn with_tran(mut self) -> CtxBuilder<'a> {
    self.is_tran = Some(true);
    self
  }
  
  /// 获取token, graphql跟restful的获取方式不一样
  fn get_auth_token(&self) -> Option<String> {
    if let Some(auth_token) = &self.input_auth_token {
      return Some(auth_token.clone());
    }
    if let Some(gql_ctx) = self.gql_ctx {
      gql_ctx.data_opt
        ::<super::auth::auth_model::AuthToken>()
        .cloned()
    } else if let Some(resful_req) = self.resful_req {
      let auth_token = resful_req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(|s| s.to_string());
      if auth_token.is_some()  {
        return auth_token;
      }
      resful_req.uri()
        .query()
        .and_then(|q| {
          url::form_urlencoded::parse(q.as_bytes())
            .find(|(key, _)| key == AUTHORIZATION)
            .map(|(_, value)| value.into_owned())
        })
    } else {
      None
    }
  }
  
  /// 设置token, graphql跟restful的设置方式不一样
  fn set_auth_token(&mut self, auth_token: String) -> Result<()> {
    if let Some(gql_ctx) = self.gql_ctx {
      gql_ctx.insert_http_header(
        AUTHORIZATION.parse::<HeaderName>()?,
        auth_token.parse::<HeaderValue>()?,
      );
    } else {
      self.auth_token = Some(auth_token);
    }
    Ok(())
  }
  
  /// 校验token是否已经过期
  pub fn with_auth(mut self) -> Result<CtxBuilder<'a>> {
    if self.auth_model.is_some() {
      return Err(eyre!("auth_model_not_none"));
    }
    let auth_token = self.get_auth_token();
    if auth_token.is_none() {
      return Err(eyre!("token_empty"));
    }
    let auth_token = auth_token
      .ok_or_else(|| eyre!("token_empty"))?;
    if auth_token.starts_with("mcp_at_") || auth_token.starts_with("mcp_rt_") {
      return Err(eyre!("oauth_token_invalid"));
    }
    self.old_auth_token = Some(auth_token.clone());
    let mut auth_model = match get_auth_model_by_token(auth_token) {
      Ok(item) => item,
      Err(err) => {
        error!("{:?}", err);
        return Err(eyre!("refresh_token_expired"));
      },
    };
    let now = self.now;
    let server_tokentimeout = server_token_timeout();
    let now_sec = naive_local_timestamp(now);
    if now_sec - server_tokentimeout > auth_model.exp {
      if now_sec - server_tokentimeout * 2 > auth_model.exp {
        return Err(eyre!("refresh_token_expired"));
      }
      auth_model.exp = now_sec + server_tokentimeout;
      let auth_token = get_token_by_auth_model(&auth_model)?;
      self.set_auth_token(auth_token)?;
    }
    self.auth_model = Some(auth_model);
    Ok(self)
  }
  
  pub fn with_auth_model(mut self, auth_model: AuthModel) -> Result<CtxBuilder<'a>> {
    if self.auth_model.is_some() {
      return Err(eyre!("auth_model_not_none"));
    }
    self.auth_model = Some(auth_model);
    Ok(self)
  }
  
  /// 如果auth_model能获取, 则获取, 否则不抛出异常
  #[allow(dead_code)]
  pub fn with_auth_optional(mut self) -> Result<CtxBuilder<'a>> {
    if self.auth_model.is_some() {
      return Err(eyre!("auth_model_not_none"));
    }
    let auth_token = self.get_auth_token();
    if auth_token.is_none() {
      return Ok(self);
    }
    let auth_token = auth_token
      .ok_or_else(|| eyre!("token_empty"))?;
    if auth_token.starts_with("mcp_at_") || auth_token.starts_with("mcp_rt_") {
      return Ok(self);
    }
    self.old_auth_token = Some(auth_token.clone());
    self.auth_model = get_auth_model_by_token(auth_token).ok();
    Ok(self)
  }
  
  /// 静默模式
  #[allow(dead_code)]
  pub fn with_silent_mode(mut self) -> CtxBuilder<'a> {
    self.is_silent_mode = true;
    self
  }
  
  #[allow(dead_code)]
  pub fn with_debug(
    mut self,
    is_debug: Option<bool>,
  ) -> CtxBuilder<'a> {
    self.is_debug = is_debug;
    self
  }
  
  #[allow(dead_code)]
  pub fn with_creating(
    mut self,
    is_creating: Option<bool>,
  ) -> CtxBuilder<'a> {
    self.is_creating = is_creating;
    self
  }
  
  pub fn build(self) -> Ctx {
    Ctx {
      is_tran: self.is_tran.unwrap_or_default(),
      req_id: Arc::new(self.req_id),
      tran: Arc::new(Mutex::new(None)),
      is_resful: self.is_resful || self.resful_req.is_some(),
      old_auth_token: self.old_auth_token,
      auth_token: self.auth_token,
      auth_model: self.auth_model,
      now: self.now,
      is_debug: self.is_debug,
      is_silent_mode: self.is_silent_mode,
      is_creating: self.is_creating,
      client_tenant_id: self.client_tenant_id,
    }
  }
  
}

/**
 * 转义sql语句中的字段
 */
#[must_use]
pub fn escape_id(val: impl AsRef<str>) -> String {
  let mut val = val.as_ref().to_owned();
  val = val.replace('`', "``");
  val = val.replace('.', "`.`");
  val = val.trim().lines().map(|part| {
    part.trim().split_inclusive(char::is_whitespace)
      .filter(|part| !part.trim().is_empty())
      .map(|item| item.trim())
      .collect()
  }).collect::<Vec<String>>().join("");
  format!("`{val}`")
}

/**
 * 转义sql语句中的值
 */
#[must_use]
#[allow(dead_code)]
pub fn escape(val: impl AsRef<str>) -> String {
  let mut val = val.as_ref().to_owned();
  val = val.replace('`', "``");
  val = val.replace('\'', "''");
  val = val.trim().lines().map(|part| {
    part.trim().split_inclusive(char::is_whitespace)
      .filter(|part| !part.trim().is_empty())
      .map(|item| item.trim())
      .collect()
  }).collect::<Vec<String>>().join("");
  val
}

/**
 * 获取 sql 语句中 limit 的部分
 */
#[must_use]
pub fn get_page_query(page: Option<PageInput>) -> String {
  let mut page_query = String::with_capacity(32);
  if let Some(page) = page {
    let pg_size = page.pg_size;
    if let Some(pg_size) = pg_size {
      let pg_offset = page.pg_offset.unwrap_or(0);
      page_query.push_str(" limit ");
      page_query.push_str(&pg_offset.to_string());
      page_query.push(',');
      page_query.push_str(&pg_size.to_string());
    }
  }
  page_query
}

/**
 * 获取 sql 语句中 order by 的部分
 */
#[must_use]
pub fn get_order_by_query(
  sort: Option<Vec<SortInput>>,
) -> String {
  if sort.is_none() {
    return String::new();
  }
  // 同一个 prop 只保留第一次出现的排序方向, 避免拼出重复的 order by 项
  let mut used_props = Vec::<String>::new();
  let sort = sort.unwrap_or_default().into_iter()
    .filter(|item| {
      if item.prop.is_empty() {
        return false;
      }
      if used_props.iter().any(|prop| prop == &item.prop) {
        return false;
      }
      used_props.push(item.prop.clone());
      true
    })
    .collect::<Vec<SortInput>>();
  let mut order_by_query = String::with_capacity(128);
  for item in sort {
    let prop = item.prop;
    if !order_by_query.is_empty() {
      order_by_query += ",";
    }
    order_by_query += &format!(" {} {}", escape_id(prop), item.order);
  }
  if !order_by_query.is_empty() {
    order_by_query = " order by".to_owned() + order_by_query.as_ref();
  }
  order_by_query
}

fn encode_short_bytes(bytes: &[u8]) -> [u8; 22] {
  // 短 ID 会直接当作 OSS 对象名, 也常出现在 URL 查询串里, 所以必须用 URL-safe 字母表:
  // 标准 Base64 的 '/' 会被 OSS 当成目录分隔符, 出现 '//' 时 MinIO 报 XMinioInvalidObjectName;
  // '+' 在查询串里会被解码成空格
  let encoded = general_purpose::URL_SAFE_NO_PAD.encode(bytes);
  let mut arr: [u8; 22] = [0u8; 22];
  let encoded_bytes = encoded.as_bytes();
  let len = encoded_bytes.len().min(arr.len());
  if len > 0 {
    arr[..len].copy_from_slice(&encoded_bytes[..len]);
  }
  arr
}

#[must_use]
pub fn get_short_uuid() -> [u8; 22] {
  let uuid: Uuid = Uuid::now_v7();
  // 16字节UUID编码为22字符的短ID，避免标准Base64的填充符号导致长度不一致
  encode_short_bytes(uuid.as_bytes())
}

#[must_use]
pub fn get_short_uuid_v4() -> [u8; 22] {
  let uuid: Uuid = Uuid::new_v4();
  // 16字节UUID编码为22字符的短ID，避免标准Base64的填充符号导致长度不一致
  encode_short_bytes(uuid.as_bytes())
}

#[must_use]
pub fn id_to_string(id: &[u8; 22]) -> String {
  let s = std::str::from_utf8(id).unwrap_or("");
  s.to_string()
}

#[must_use]
pub fn to_short_uuid(s: &[u8]) -> [u8; 22] {
  let mut hasher = Sha256::new();
  hasher.update(s);
  let hash = hasher.finalize();
  // 只取前16字节后做22字符Base64编码，保证输出长度固定且不依赖填充符号
  encode_short_bytes(&hash[..16])
}

#[must_use]
pub fn get_is_debug(
  options: Option<&Options>,
) -> bool {
  if let Some(Some(is_debug)) = options.map(|options| options.get_is_debug()) {
    return is_debug;
  }
  let ctx = CTX.try_with(|ctx| ctx.clone());
  let ctx = match ctx {
    Ok(context) => context,
    Err(_) => return is_debug(),
  };
  if let Some(is_debug) = ctx.is_debug {
    return is_debug;
  }
  is_debug()
}

#[must_use]
pub fn get_is_silent_mode(
  options: Option<&Options>,
) -> bool {
  if let Some(options) = options
    && let Some(is_silent_mode) = options.is_silent_mode {
      return is_silent_mode;
    }
  let ctx = CTX.with(|ctx| ctx.clone());
  ctx.is_silent_mode
}

#[must_use]
pub fn get_is_creating(
  options: Option<&Options>,
) -> bool {
  if let Some(options) = options
    && let Some(is_creating) = options.is_creating {
      return is_creating;
    }
  let ctx = CTX.with(|ctx| ctx.clone());
  ctx.is_creating.unwrap_or_default()
}

#[must_use]
pub fn get_auth_token() -> Option<String> {
  let ctx = CTX.with(|ctx| ctx.clone());
  if let Some(auth_token) = ctx.old_auth_token.as_ref() {
    return Some(auth_token.to_string());
  }
  if let Some(auth_token) = ctx.auth_token.as_ref() {
    return Some(auth_token.to_string());
  }
  None
}

pub fn get_auth_token_ok() -> Result<String> {
  let ctx = CTX.with(|ctx| ctx.clone());
  if let Some(auth_token) = ctx.old_auth_token.as_ref() {
    return Ok(auth_token.to_string());
  }
  if let Some(auth_token) = ctx.auth_token.as_ref() {
    return Ok(auth_token.to_string());
  }
  Err(eyre!(
    ServiceException {
      message: "未登录".into(),
      trace: true,
      ..Default::default()
    }
  ))
}

#[must_use]
pub fn get_debug_sql(
  sql: &str,
  args: &Vec<ArgType>,
) -> String {
  let mut debug_sql = sql.to_owned();
  debug_sql = multiple_space_regex().replace_all(&debug_sql, " ").to_string();
  for arg in args {
    debug_sql = debug_sql.replacen('?', &format!("'{}'", arg.to_string().replace('\'', "''")), 1);
  }
  debug_sql
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn short_uuid_helpers_return_22_bytes() {
    let id = get_short_uuid();
    assert_eq!(id.len(), 22);

    let id_v4 = get_short_uuid_v4();
    assert_eq!(id_v4.len(), 22);

    let hashed = to_short_uuid(b"hello");
    assert_eq!(hashed.len(), 22);
  }

  #[test]
  fn short_uuid_is_url_safe() {
    // 16 字节全是 0xff 时, 标准 Base64 会编出 20 个 '/' + "ww", 能稳定覆盖到非法字符
    let id = encode_short_bytes(&[0xffu8; 16]);
    let id = std::str::from_utf8(&id).unwrap();
    assert!(!id.contains('/'));
    assert!(!id.contains('+'));
    assert_eq!(id.len(), 22);
  }

  #[test]
  fn test_escape_id() {
    let val = "a.b.c";
    let val = escape_id(val);
    println!("{}", val);
  }

  #[test]
  fn test_debug_sql() {
    let debug_args = vec!["a", "b"];
    let sql = r#"
      select
        *
      from
        `a`.`b`
      where 
        a = ?
        and b = ?
    "#;
    let mut debug_sql = sql.to_owned();
    debug_sql = multiple_space_regex().replace_all(&debug_sql, " ").to_string();
    for arg in debug_args {
      debug_sql = debug_sql.replacen('?', &format!("'{}'", arg.replace('\'', "''")), 1);
    }
    println!("{}", debug_sql);
  }
}
