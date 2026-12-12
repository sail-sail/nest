use color_eyre::eyre::Result;
use generated::common::context::Ctx;
use generated::common::usr::usr_model::LoginInput;
use poem::{Request, Response};

use super::mcp_model::{
  OAuthAuthorizeForm,
  OAuthAuthorizeQuery,
  OAuthRegisterInput,
  OAuthRevokeForm,
  OAuthTokenForm,
  SsoQuery,
};
use super::mcp_service;

pub async fn login(
  req: &Request,
  input: LoginInput,
) -> Result<Response> {
  let ip = req.header("x-real-ip")
    .map(|value| value.to_owned())
    .unwrap_or_else(|| "127.0.0.1".to_owned());
  Ctx::resful_builder(Some(req))
    .with_tran()
    .build()
    .resful_scope({
      mcp_service::login(input, ip)
    }).await
}

pub async fn oauth_protected_resource_metadata(
  req: &Request,
) -> Result<Response> {
  Ok(mcp_service::oauth_protected_resource_metadata(req))
}

pub async fn oauth_authorization_server_metadata(
  req: &Request,
) -> Result<Response> {
  Ok(mcp_service::oauth_authorization_server_metadata(req))
}

pub async fn oauth_authorize_get(
  req: &Request,
  query: OAuthAuthorizeQuery,
) -> Result<Response> {
  Ok(mcp_service::oauth_authorize_get(req, query).await)
}

pub async fn oauth_authorize_post(
  req: &Request,
  query: OAuthAuthorizeQuery,
  form: OAuthAuthorizeForm,
) -> Result<Response> {
  Ok(mcp_service::oauth_authorize_post(req, query, form).await)
}

pub async fn oauth_token(
  req: &Request,
  form: OAuthTokenForm,
) -> Result<Response> {
  Ok(mcp_service::oauth_token(req, form).await)
}

pub async fn oauth_register(
  req: &Request,
  input: OAuthRegisterInput,
) -> Result<Response> {
  Ok(mcp_service::oauth_register(req, input).await)
}

pub async fn oauth_revoke(
  req: &Request,
  form: OAuthRevokeForm,
) -> Result<Response> {
  Ok(mcp_service::oauth_revoke(req, form).await)
}

/// 工作台票据：Header 里带 MCP access_token（`mcp_at_...`）。
///
/// 不包 `resful_scope`：这里只查 oauth session + 签 JWT，不碰数据库事务，
/// 也就不会有事务上下文/审计上下文需要建立。
pub async fn sso_ticket(
  req: &Request,
) -> Result<Response> {
  Ok(mcp_service::sso_ticket(req).await)
}

/// 工作台落地页：`GET /sso?ticket=...&to=/`，同样不碰数据库。
pub async fn sso_page(
  query: SsoQuery,
) -> Result<Response> {
  Ok(mcp_service::sso_page(query).await)
}