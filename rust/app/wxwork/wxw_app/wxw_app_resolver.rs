use poem::{
  IntoResponse,
  Response,
  http::StatusCode,
};
use tracing::error;

use generated::common::context::{
  get_req_id,
  Options,
};

use super::wxw_app_model::NotifyQuery;
use super::wxw_app_service;

/// 企业微信应用回调通知
pub async fn wxwork_app_notify_get(
  notify_query: NotifyQuery,
  options: Option<Options>,
) -> Response {
  match wxw_app_service::wxwork_app_notify_get(
    notify_query,
    options,
  ).await {
    Ok(res) => res,
    Err(err) => {
      error!(
        "{req_id} wxwork_app_notify_get: {err:?}",
        req_id = get_req_id(),
      );
      Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .body(err.to_string())
        .into_response()
    }
  }
}

/// 企业微信应用回调通知 POST
pub async fn wxwork_app_notify_post(
  notify_query: NotifyQuery,
  body: String,
  options: Option<Options>,
) -> Response {
  match wxw_app_service::wxwork_app_notify_post(
    notify_query,
    body,
    options,
  ).await {
    Ok(res) => res,
    Err(err) => {
      // 500 的 body 只有企微看到, 日志必须留一份, 否则只剩空 body 的 500
      error!(
        "{req_id} wxwork_app_notify_post: {err:?}",
        req_id = get_req_id(),
      );
      Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .body(err.to_string())
        .into_response()
    }
  }
}
