#![forbid(unsafe_code)]
#![recursion_limit="512"]

use aliyun_sdk as _;
use wx_pay_sdk as _;

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use std::time::Duration;
use std::time::Instant;

use futures_util::io::AllowStdIo;
use tracing::error;

use poem::{
  Body, handler, Response,
  web::{Data, Query},
};

use poem::http::{StatusCode, header};

use async_graphql::{
  http::{MultipartOptions, receive_batch_body},
  Request, Variables,
};

use generated::common::auth::auth_model::{AUTHORIZATION, AuthToken};
use generated::common::gql::request_id::handle_request_id;

use std::env;
use poem::{
  get, post,
  listener::TcpListener,
  middleware::{CatchPanic, /*TokioMetrics,*/ Tracing},
  EndpointExt, Route, Server,
};
use generated::common::gql::server_timing::{
  build_server_timing_header,
  ServerTiming,
};

use dotenv::dotenv;
use tracing::{
  subscriber::Interest,
  info, Level, Metadata, Subscriber,
};
use tracing_subscriber::{
  layer::{Context, Layer, SubscriberExt},
  registry::LookupSpan,
  util::SubscriberInitExt,
};

use generated::common::oss::oss_dao;
use generated::common::tmpfile::tmpfile_dao;

const TOKIO_THREAD_STACK_SIZE: usize = 31_457_280;
const GRACEFUL_SHUTDOWN_TIMEOUT_SECS: u64 = 5;

/// 使用本地时间的每日日志滚动写入器
/// (tracing_appender::rolling::daily 内部使用 UTC, 导致文件名日期在东八区不正确)
struct LocalDailyAppender {
  directory: std::path::PathBuf,
  prefix: String,
  current_date: time::Date,
  file: std::fs::File,
}

impl LocalDailyAppender {
  fn new(
    directory: impl AsRef<std::path::Path>,
    prefix: impl Into<String>,
  ) -> Self {
    let directory = directory.as_ref().to_path_buf();
    let prefix = prefix.into();
    let now = time::OffsetDateTime::now_local()
      .unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    let date = now.date();
    let file = Self::open_file(&directory, &prefix, date);
    Self { directory, prefix, current_date: date, file }
  }

  fn open_file(
    directory: &std::path::Path,
    prefix: &str,
    date: time::Date,
  ) -> std::fs::File {
    std::fs::create_dir_all(directory).ok();
    let filename = format!("{prefix}.{date}");
    std::fs::OpenOptions::new()
      .create(true)
      .append(true)
      .open(directory.join(filename))
      .expect("Failed to open log file")
  }
}

impl std::io::Write for LocalDailyAppender {
  fn write(
    &mut self,
    buf: &[u8],
  ) -> std::io::Result<usize> {
    let now = time::OffsetDateTime::now_local()
      .unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    if now.date() != self.current_date {
      self.current_date = now.date();
      self.file = Self::open_file(
        &self.directory,
        &self.prefix,
        self.current_date,
      );
    }
    self.file.write(buf)
  }

  fn flush(&mut self) -> std::io::Result<()> {
    self.file.flush()
  }
}

/// 定时任务执行期间静默 info/debug/trace, warn/error 仍正常输出
struct QuietCronLogLayer;

fn in_quiet_cron_span<S>(ctx: &Context<'_, S>) -> bool
where S: Subscriber + for<'lookup> LookupSpan<'lookup>,
{
  let Some(mut span) = ctx.lookup_current() else {
    return false;
  };
  loop {
    if span.metadata().name() == app::cron::CRON_QUIET_LOG_SPAN {
      return true;
    }
    let Some(parent) = span.parent() else {
      return false;
    };
    span = parent;
  }
}

impl<S> Layer<S> for QuietCronLogLayer
where S: Subscriber + for<'lookup> LookupSpan<'lookup>,
{
  fn register_callsite(
    &self,
    metadata: &'static Metadata<'static>,
  ) -> Interest {
    // 依赖当前 span 的动态过滤必须返回 sometimes,
    // 否则 tracing 会把 callsite 缓存为 always/never,
    // 后续每次事件不会重新调用 enabled(), 过滤就不会生效。
    if *metadata.level() >= Level::INFO {
      Interest::sometimes()
    } else {
      Interest::always()
    }
  }

  fn enabled(
    &self,
    metadata: &Metadata<'_>,
    ctx: Context<'_, S>,
  ) -> bool {
    !(*metadata.level() >= Level::INFO && in_quiet_cron_span(&ctx))
  }
}

async fn wait_for_shutdown_signal() {
  #[cfg(unix)]
  {
    use tokio::signal::unix::{SignalKind, signal};

    let mut sigterm = signal(SignalKind::terminate())
      .expect("Failed to register SIGTERM handler");
    tokio::select! {
      _ = tokio::signal::ctrl_c() => {}
      _ = sigterm.recv() => {}
    }
  }

  #[cfg(not(unix))]
  {
    let _ = tokio::signal::ctrl_c().await;
  }
}

async fn graceful_shutdown() {
  wait_for_shutdown_signal().await;
  info!(
    timeout_secs = GRACEFUL_SHUTDOWN_TIMEOUT_SECS,
    "shutdown signal received, draining websocket connections"
  );
  generated::common::websocket::websocket_dao::shutdown_all_connections().await;
}

#[derive(serde::Deserialize)]
#[allow(non_snake_case)]
pub struct AuthTokenParam {
  pub Authorization: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(non_snake_case)]
pub struct GglParams {
  pub query: String,
  pub variables: Option<String>,
  pub Authorization: Option<String>,
}

#[handler]
pub async fn graphql_handler_get(
  schema: Data<&app::QuerySchema>,
  Query(gql_params): Query<GglParams>,
  req: &poem::Request,
) -> Response {
  // x-request-id
  let request_id = req.header("x-request-id")
    .map(|s| s.to_string());
  if let Some(res) = handle_request_id(request_id).await {
    return res;
  }
  // IP地址
  let ip = match req.header("x-real-ip") {
    Some(ip) => ip.to_string(),
    None => "127.0.0.1".to_string(),
  };
  let ip = generated::common::gql::model::Ip(ip);
  let now0 = Instant::now();
  
  let query = gql_params.query.replace("\\n", " ");
  let mut gql_req = Request::new(query);
  match req.header(AUTHORIZATION).map(|s| s.to_string()) {
    None => {
      if let Some(auth_token) = gql_params.Authorization {
        gql_req = gql_req.data::<AuthToken>(auth_token);
      }
    },
    Some(auth_token) => {
      gql_req = gql_req.data::<AuthToken>(auth_token);
    },
  }
  gql_req = gql_req.data::<generated::common::gql::model::Ip>(ip);
  
  // client_tenant_id
  let client_tenant_id = req.header("TenantId")
    .map(generated::common::auth::auth_model::ClientTenantId::from);
  if let Some(client_tenant_id) = client_tenant_id {
    gql_req = gql_req.data::<generated::common::auth::auth_model::ClientTenantId>(client_tenant_id);
  }
  
  if let Some(variables) = gql_params.variables {
    let variables = match serde_json::from_str::<Variables>(&variables) {
      Ok(variables) => variables,
      Err(err) => {
        error!("{}", err);
        return Response::builder()
          .status(StatusCode::INTERNAL_SERVER_ERROR)
          .body(err.to_string())
      }
    };
    gql_req = gql_req.variables(variables);
  }
  let gql_response = schema.execute(gql_req).await;
  let data = match serde_json::to_vec(&gql_response) {
    Ok(data) => data,
    Err(err) => {
      error!("{}", err);
      return Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .body(err.to_string())
    }
  };
  let mut response = Response::builder()
    .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
    .body(data);
  response
    .headers_mut()
    .append(
      "Server-Timing",
      build_server_timing_header(
        "graphql",
        Instant::now().saturating_duration_since(now0),
      ),
    );
  response
}

#[handler]
pub async fn graphql_handler(
  schema: Data<&app::QuerySchema>,
  Query(token_param): Query<AuthTokenParam>,
  req: &poem::Request,
  body: Body,
) -> Response {
  // x-request-id
  let request_id = req.header("x-request-id")
    .map(|s| s.to_string());
  if let Some(res) = handle_request_id(request_id).await {
    return res;
  }
  // IP地址
  let ip = match req.header("x-real-ip") {
    Some(ip) => ip.to_string(),
    None => "127.0.0.1".to_string(),
  };
  let ip = generated::common::gql::model::Ip(ip);
  
  let now0 = Instant::now();
  let body = match body.into_vec().await {
    Ok(body) => body,
    Err(err) => {
      error!("{}", err);
      return Response::builder()
        .status(StatusCode::BAD_REQUEST)
        .body(err.to_string());
    },
  };
  let batch_req = match receive_batch_body(
    req.header(header::CONTENT_TYPE)
      .map(|content_type| content_type.to_owned()),
    AllowStdIo::new(std::io::Cursor::new(body)),
    MultipartOptions::default(),
  ).await {
    Ok(batch_req) => batch_req,
    Err(err) => {
      error!("{}", err);
      return Response::builder()
        .status(StatusCode::BAD_REQUEST)
        .body(err.to_string());
    },
  };
  let mut gql_req = match batch_req.into_single() {
    Ok(gql_req) => gql_req,
    Err(err) => {
      error!("{}", err);
      return Response::builder()
        .status(StatusCode::BAD_REQUEST)
        .body(err.to_string());
    },
  };
  match req.header(AUTHORIZATION).map(|s| s.to_string()) {
    None => {
      if let Some(auth_token) = token_param.Authorization {
        gql_req = gql_req.data::<AuthToken>(auth_token);
      }
    },
    Some(auth_token) => {
      gql_req = gql_req.data::<AuthToken>(auth_token);
    },
  }
  gql_req = gql_req.data::<generated::common::gql::model::Ip>(ip);
  
  // client_tenant_id
  let client_tenant_id = req.header("TenantId")
    .map(generated::common::auth::auth_model::ClientTenantId::from);
  if let Some(client_tenant_id) = client_tenant_id {
    gql_req = gql_req.data::<generated::common::auth::auth_model::ClientTenantId>(client_tenant_id);
  }
  
  // info!(
  //   "{query}",
  //   query = gql_req.query,
  // );
  // let query = gql_req.query.clone();
  let gql_response = schema.execute(gql_req).await;
  // if gql_response.is_err() {
  //   for err in &gql_response.errors {
  //     error!("{}: {}", query, err);
  //   }
  // }
  let data = match serde_json::to_vec(&gql_response) {
    Ok(data) => data,
    Err(err) => {
      error!("{}", err);
      return Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .body(err.to_string())
    }
  };
  let mut response = Response::builder()
    .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
    .body(data);
  let headers = response.headers_mut();
  for (key, value) in &gql_response.http_headers {
    headers.insert(key, value.to_owned());
  }
  headers.append(
    "Server-Timing",
    build_server_timing_header(
      "graphql",
      Instant::now().saturating_duration_since(now0),
    ),
  );
  response
}

// #[cfg(debug_assertions)]
// #[handler]
// pub fn graphql_playground(
// ) -> impl poem::IntoResponse {
//   poem::web::Html(
//     async_graphql::http::playground_source(
//       async_graphql::http::GraphQLPlaygroundConfig::new("/graphql")
//     )
//   )
// }

fn get_log_retention_days() -> usize {
  std::env::var("log_retention_days")
    .ok()
    .and_then(|value| value.trim().parse::<usize>().ok())
    .unwrap_or(90)
}

fn cleanup_old_log_files(
  directory: impl AsRef<std::path::Path>,
  prefix: &str,
  retention_days: usize,
) {
  if retention_days == 0 {
    return;
  }

  let directory = directory.as_ref();
  if !directory.exists() {
    return;
  }

  let current_date = time::OffsetDateTime::now_local()
    .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
    .date();
  let cutoff_date = current_date - time::Duration::days(retention_days as i64);

  let Ok(entries) = std::fs::read_dir(directory) else {
    return;
  };

  for entry in entries.flatten() {
    let path = entry.path();
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
      continue;
    };
    if !file_name.starts_with(prefix) || !file_name.starts_with(&format!("{prefix}.")) {
      continue;
    }

    let suffix = &file_name[prefix.len() + 1..];
    let mut parts = suffix.split('-');
    let Some(year) = parts.next().and_then(|value| value.parse::<i32>().ok()) else {
      continue;
    };
    let Some(month) = parts.next().and_then(|value| value.parse::<u8>().ok()) else {
      continue;
    };
    let Some(day) = parts.next().and_then(|value| value.parse::<u8>().ok()) else {
      continue;
    };
    if parts.next().is_some() {
      continue;
    }

    let Ok(month) = time::Month::try_from(month) else {
      continue;
    };
    let Ok(date) = time::Date::from_calendar_date(year, month, day) else {
      continue;
    };
    if date < cutoff_date {
      let _ = std::fs::remove_file(path);
    }
  }
}

/// 输出合并后的 openapi 文档
#[handler]
fn oai_spec_handler() -> Response {
  match app::oai_spec() {
    Ok(spec) => Response::builder()
      .content_type("application/json; charset=utf-8")
      .body(spec.to_owned()),
    Err(err) => Response::builder()
      .status(StatusCode::INTERNAL_SERVER_ERROR)
      .content_type("application/json; charset=utf-8")
      .body(serde_json::json!({ "error": err }).to_string()),
  }
}

fn main() -> Result<(), std::io::Error> {
  let runtime = tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .thread_stack_size(TOKIO_THREAD_STACK_SIZE)
    .build()
    .expect("Failed to build tokio runtime");
  runtime.block_on(async_main())
}

#[allow(clippy::too_many_lines)]
async fn async_main() -> Result<(), std::io::Error> {
  
  dotenv().ok();
  
  let server_title = std::env::var("server_title").expect("server_title not found in .env");
  let git_hash = std::env::var("GIT_HASH").ok();
  let log_path = std::env::var("log_path").ok();
  let retention_days = get_log_retention_days();
  
  #[cfg(debug_assertions)]
  let _guard = {
    color_eyre::config::HookBuilder::default()
      .theme(color_eyre::config::Theme::new())
      .add_frame_filter(Box::new(move |frames| {
        frames.retain(|frame| {
          let name = if let Some(name) = frame.name.as_ref() {
            name.as_str()
          } else {
            return true;
          };
          (
            name.starts_with("app::") &&
            !name.starts_with("app::impl$") &&
            !name.contains("::_::impl$")
          ) ||
          (
            name.starts_with("generated::") &&
            !name.starts_with("generated::base::permit::") &&
            !name.starts_with("generated::common::") &&
            !name.starts_with("generated::impl$") &&
            !name.contains("::_::impl$")
          )
        });
      }))
      .install()
      .expect("Failed to install color_eyre hook");
    if let Some(log_path) = log_path.as_deref() {
      let file_appender = LocalDailyAppender::new(
        log_path,
        format!("{server_title}.log"),
      );
      let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
      tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(QuietCronLogLayer)
        .with(tracing_subscriber::fmt::layer()
          .with_writer(non_blocking)
          .with_ansi(false)
          .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339()))
        .init();
      Some(guard)
    } else {
      tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(QuietCronLogLayer)
        .with(tracing_subscriber::fmt::layer()
          .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339()))
        .init();
      None
    }
  };
  
  #[cfg(not(debug_assertions))]
  let _guard = {
    color_eyre::config::HookBuilder::default()
      .theme(color_eyre::config::Theme::new())
      .add_frame_filter(Box::new(move |frames| {
        frames.retain(|frame| {
          let name = if let Some(name) = frame.name.as_ref() {
            name.as_str()
          } else {
            return true;
          };
          (
            name.starts_with("app::") &&
            !name.starts_with("app::impl$") &&
            !name.contains("::_::impl$")
          ) ||
          (
            name.starts_with("generated::") &&
            !name.starts_with("generated::base::permit::") &&
            !name.starts_with("generated::common::") &&
            !name.starts_with("generated::impl$") &&
            !name.contains("::_::impl$")
          )
        });
      }))
      .install()
      .expect("Failed to install color_eyre hook");
    if log_path.is_none() {
      tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(QuietCronLogLayer)
        .with(tracing_subscriber::fmt::layer()
          .with_ansi(false)
          .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339()))
        .init();
      None
    } else {
      let log_path = log_path.as_deref().expect("log_path is none");
      let file_appender = LocalDailyAppender::new(
        log_path,
        format!("{}.log", server_title),
      );
      let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
      tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(QuietCronLogLayer)
        .with(tracing_subscriber::fmt::layer()
          .with_writer(non_blocking)
          .with_ansi(false)
          .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339()))
        .init();
      Some(guard)
    }
  };

  if let Some(git_hash) = git_hash {
    info!("git_hash: {git_hash}");
  }
  if let Some(log_path) = log_path.as_deref() {
    cleanup_old_log_files(log_path, &format!("{server_title}.log"), retention_days);
  }
  
  // oss, tmpfile
  tokio::spawn(async move {
    if let Err(_err) = oss_dao::init().await {
      // println!("oss_dao::init() error: {}", err);
    }
    if let Err(_err) = tmpfile_dao::init().await {
      // println!("tmpfile_dao::init() error: {}", err);
    }
  });
  
  // 定时任务
  let cron_startup = std::env::var_os("cron_startup");
  if let Some(cron_startup) = cron_startup {
    let cron_startup = cron_startup.to_str().unwrap();
    if cron_startup == "true" {
      tokio::spawn(async move {
        generated::common::context::CtxBuilder::new(None)
          .build()
          .scope({
            app::cron::cron_job::cron_job_dao::init_cron_jobs()
          }).await.unwrap();
      });
    }
  }
  
  let schema: app::QuerySchema = async_graphql::Schema::build(
    app::Query::default(),
    app::Mutation::default(),
    async_graphql::EmptySubscription,
  ).finish();
  
  #[cfg(debug_assertions)]
  {
    let file_path = "generated/common/gql/schema.graphql";
    let schema = schema.sdl();
    let mut is_equal = true;
    let file = std::fs::File::open(file_path).ok();
    let size = {
      if let Some(file) = file {
        if let Ok(metadata) = file.metadata() {
          metadata.len()
        } else {
          0
        }
      } else {
        0
      }
    };
    if size == schema.len() as u64 {
      let old_schema = {
        if std::path::Path::new(file_path).exists() {
          std::fs::read_to_string(file_path).expect("Failed to read schema file")
        } else {
          String::new()
        }
      };
      if old_schema != schema {
        is_equal = false;
      }
    } else {
      is_equal = false;
    }
    if !is_equal {
      use std::io::Write;
      let mut writer = std::io::BufWriter::new(std::fs::File::create(file_path).expect("Failed to create schema file"));
      writer.write_all(schema.as_bytes()).expect("Failed to write schema file");
    }
    let status = std::process::Command::new("node")
      .arg("node_modules/@graphql-codegen/cli/cjs/bin.js")
      .arg("--config")
      .arg("generated/common/script/graphql_codegen_config.ts")
      // .arg("--watch")
      .spawn();

    match status {
      Ok(_) => (),
      Err(err) => eprintln!("Failed to run process: {err:#?}"),
    }
  }
  
  generated::init();
  app::init();
  
  // let metrics_graphql = TokioMetrics::new();
  
  let app = {
    let mut app = Route::new();
    // #[cfg(debug_assertions)]
    // {
    //   app = app.at("/graphiql", get(graphql_playground));
    // }
    
    // app = app.at("/metrics/graphql", metrics_graphql.exporter());
    
    app = app.at(
      "/graphql",
      post(graphql_handler)
      .get(graphql_handler_get)
      // .with(metrics_graphql)
    );
    
    // 上传附件
    app = app.at(
      "/api/oss/upload",
      post(generated::common::oss::oss_router::upload),
    );
    
    app = app.at(
      "/api/oss/uploadPublic",
      post(generated::common::oss::oss_router::upload_public),
    );
    
    // 删除附件
    app = app.at(
      "/api/oss/delete",
      post(generated::common::oss::oss_router::delete),
    );
    
    // 下载附件带文件名
    app = app.at(
      "/api/oss/download/:filename",
      get(generated::common::oss::oss_router::download_filename),
    );
    
    // 下载附件
    app = app.at(
      "/api/oss/download/", 
      get(generated::common::oss::oss_router::download),
    );
    
    // 下载图片
    app = app.at(
      "/api/oss/img",
      get(generated::common::oss::oss_router::img),
    );
    
    // 上传临时文件
    // app = app.at(
    //   "/api/tmpfile/upload", 
    //   post(generated::common::tmpfile::tmpfile_router::upload),
    // );
    
    // 删除临时文件
    // app = app.at(
    //   "/api/tmpfile/delete",
    //   post(generated::common::tmpfile::tmpfile_router::delete),
    // );
    
    // 下载临时文件带文件名
    // app = app.at(
    //   "/api/tmpfile/download/:filename",
    //   get(generated::common::tmpfile::tmpfile_router::download_filename),
    // );
    
    // 下载临时文件
    // app = app.at(
    //   "/api/tmpfile/download/",
    //   get(generated::common::tmpfile::tmpfile_router::download),
    // );
    
    // 统一跳转: 按 User-Agent 区分电脑端与手机端, 不需要登录校验
    app = app.at(
      "/api/app/redirect",
      get(generated::common::app::app_router::redirect),
    );
    
    // websocket
    app = app.at(
      "/api/websocket/upgrade",
      get(generated::common::websocket::websocket_router::ws_upgrade),
    );
    
    // 心跳检测
    app = app.at(
      "/api/health",
      get(generated::common::health::health_router::health),
    );
    
    // 注册 业务路由
    app = app::register_routes(app);
    
    // 注册 openapi 业务路由
    app = app::register_oai_routes(app);
    
    // openapi 文档, 标准规范入口
    app = app.at("/openapi.json", get(oai_spec_handler));
    
    app
  };
  let app = app
    .with(Tracing)
    .with(ServerTiming)
    .with(CatchPanic::new())
    .data(schema);
  
  let server_port = env::var("server_port").unwrap_or("4001".to_owned());
  let server_host = env::var("server_host").unwrap_or("localhost".to_owned());
  
  info!("app started: {}", server_port);
  
  Server::new(TcpListener::bind(format!("{server_host}:{server_port}")))
    .run_with_graceful_shutdown(
      app,
      graceful_shutdown(),
      Some(Duration::from_secs(GRACEFUL_SHUTDOWN_TIMEOUT_SECS)),
    ).await
}
