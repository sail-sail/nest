//! 开发期控制端点（只在 debug 构建注册，release 里整块被编译掉）。
//!
//! 起服务用 `npm run start`（母进程 `generated/common/script/mother.mjs`），它负责
//! `cargo run`、把输出写进 `.dev/server.log`、进程退出后自动拉起。
//!
//! AI 改完 Rust 代码之后：
//!   1. `POST /dev/restart` —— 请求重启（先写触发文件，再退出自己）；
//!   2. 轮询 `GET /dev/info`，`pid` 变了就是新进程起来了；
//!   3. 起不来就看 `.dev/server.log` 里的编译错误。
//!
//! 为什么还要写触发文件：进程已经崩了 / 编译失败没起来时，HTTP 端点根本不存在，
//! 只有文件这条通道还能用（`npm run restart`，或直接往 `.dev/restart` 写点内容）。

use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::{
  Duration,
  SystemTime,
  UNIX_EPOCH,
};

use poem::http::StatusCode;
use poem::{
  Request,
  Response,
  Route,
  get,
  handler,
  post,
};
use serde_json::{
  Value,
  json,
};

/// 触发文件：母进程按内容变化判定（见 `mother.mjs` 的 `triggerFile`）。
///
/// 母进程会通过 `DEV_RESTART_FILE` 把绝对路径传下来（cargo run 会把它带给二进制）；
/// 单独 `cargo run` 时没有这个变量，就按 `app` crate 的上级（workspace 根 `rust/`）推断。
const TRIGGER_FILE: &str = ".dev/restart";

/// 重启用的退出码。母进程不依赖它（任何退出都会拉起），只用来在日志里区分"主动重启"。
const EXIT_CODE_RESTART: i32 = 75;

/// 进程启动时间，`/dev/info` 用它算 uptime，也方便判断"这是不是新进程"。
static STARTED_AT: LazyLock<SystemTime> = LazyLock::new(SystemTime::now);

fn now_millis() -> u64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map(|elapsed| elapsed.as_millis() as u64)
    .unwrap_or(0)
}

/// 触发文件的绝对路径。
///
/// 优先用母进程传下来的 `DEV_RESTART_FILE`：`CARGO_MANIFEST_DIR` 指的是 **`app` 这个
/// crate 的目录**（`rust/app`），不是 workspace 根，直接拼路径会写到 `rust/app/.dev/`
/// 里去，母进程根本看不到。
fn trigger_path() -> PathBuf {
  if let Ok(raw) = std::env::var("DEV_RESTART_FILE") {
    let raw = raw.trim();
    if !raw.is_empty() {
      return PathBuf::from(raw);
    }
  }
  PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(TRIGGER_FILE)
}

fn json_response(
  status: StatusCode,
  value: Value,
) -> Response {
  Response::builder()
    .status(status)
    .header("content-type", "application/json; charset=utf-8")
    .header("cache-control", "no-store")
    .body(value.to_string())
}

/// 只服务本机：这些端点会直接结束进程，不能被局域网里的机器碰到。
fn reject_non_loopback(req: &Request) -> Option<Response> {
  let loopback = req
    .remote_addr()
    .as_socket_addr()
    .is_some_and(|addr| addr.ip().is_loopback());
  if loopback {
    return None;
  }
  Some(json_response(
    StatusCode::FORBIDDEN,
    json!({ "ok": false, "message": "只允许本机访问" }),
  ))
}

fn server_port() -> String {
  std::env::var("server_port").unwrap_or_else(|_| "4001".to_owned())
}

/// 当前进程信息。AI 重启后拿它比对 `pid`，就知道服务是不是已经起来了。
#[handler]
pub async fn info(
  req: &Request,
) -> Response {
  if let Some(response) = reject_non_loopback(req) {
    return response;
  }
  let started_at = STARTED_AT
    .duration_since(UNIX_EPOCH)
    .map(|elapsed| elapsed.as_millis() as u64)
    .unwrap_or(0);
  json_response(
    StatusCode::OK,
    json!({
      "ok": true,
      "pid": std::process::id(),
      "port": server_port(),
      "startedAtMs": started_at,
      "uptimeMs": now_millis().saturating_sub(started_at),
      "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
    }),
  )
}

/// 请求重启：写触发文件 → 回响应 → 稍等再退出，让响应先写完。
#[handler]
pub async fn restart(
  req: &Request,
) -> Response {
  if let Some(response) = reject_non_loopback(req) {
    return response;
  }

  let path = trigger_path();
  let written = path
    .parent()
    .map(|dir| fs::create_dir_all(dir))
    .transpose()
    .and_then(|_| fs::write(&path, now_millis().to_string()));
  if let Err(err) = written {
    // 写不了文件不算致命：下面照样退出，母进程看到退出也会重启。
    tracing::warn!("写重启触发文件失败: {err}");
  }

  let pid = std::process::id();
  tracing::warn!("dev restart requested, pid={pid}, exiting with {EXIT_CODE_RESTART}");
  tokio::spawn(async {
    tokio::time::sleep(Duration::from_millis(300)).await;
    std::process::exit(EXIT_CODE_RESTART);
  });

  json_response(
    StatusCode::OK,
    json!({
      "ok": true,
      "pid": pid,
      "message": "已请求重启，母进程会重新编译并启动",
      "info": "/dev/info",
    }),
  )
}

/// 注册开发期路由。只在 debug 构建里被 `app::register_routes` 调用。
pub fn register(app: Route) -> Route {
  app
    .at("/dev/info", get(info))
    .at("/dev/restart", post(restart))
}
