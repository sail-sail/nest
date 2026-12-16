use std::collections::HashMap;
use std::env;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use color_eyre::eyre::{Result, eyre};
use deadpool_redis::{Config, Pool, Runtime, redis};
use generated::common::auth::auth_model::AuthModel;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tracing::info;
use uuid::Uuid;

use super::mcp_model::OAuthRegisterInput;

pub const ACCESS_TOKEN_PREFIX: &str = "mcp_at_";
pub const REFRESH_TOKEN_PREFIX: &str = "mcp_rt_";

/// 内存模式下过期 authorization code 的清理间隔。
///
/// Redis 模式靠 key TTL 自动过期，不需要清理；内存模式没有后台清理任务，
/// 而未被兑换的 code 不会走 `take_authorization_code` 的删除分支，
/// 只增不减，会一直堆在 HashMap 里。这里改为写入时按间隔顺带回收。
const MEMORY_CODE_SWEEP_INTERVAL_SEC: i64 = 60;

/// 内存模式下过期 OAuth session 的清理间隔。
///
/// session 只在 revoke / rotate 时被移除，从不按 `refresh_expires_at` 回收，
/// 而默认 access token 有效期远长于 refresh token，
/// 于是一条成功授权会留下一条几乎永久的记录。这里同样改为写入时按间隔回收。
const MEMORY_SESSION_SWEEP_INTERVAL_SEC: i64 = 300;

/// 轮换后被替换掉的旧 access token 在内存里的宽限期索引。
///
/// 并发请求里有的请求已经读到旧 access token 并发出，此时轮换会把它从有效索引里删掉；
/// 留一个短宽限期，旧请求仍能解析到同一会话，不会因为令牌刚好轮换而 401。
#[derive(Debug, Clone)]
struct RetiredTokenEntry {
  session_id: String,
  expires_at: i64,
}

/// 一次 refresh_token 轮换的结果。
///
/// `AlreadyRotated` 表示这张 refresh token 已经被并发请求（或刚刚）轮换过，
/// 调用方应直接返回当前会话的令牌组，而不是再轮换一次把对方刚拿到的令牌作废。
pub enum RotateSessionOutcome {
  Rotated(OAuthSession),
  AlreadyRotated(OAuthSession),
  Invalid,
}

static OAUTH_STORE: OnceLock<OAuthStore> = OnceLock::new();

pub fn oauth_store() -> &'static OAuthStore {
  OAUTH_STORE.get_or_init(OAuthStore::new)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OAuthStoreType {
  Memory,
  Redis,
}

pub struct OAuthStore {
  store_type: OAuthStoreType,
  memory: Mutex<OAuthMemoryStore>,
  redis_pool: Option<Pool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthClient {
  pub client_id: String,
  pub client_id_issued_at: i64,
  pub client_name: Option<String>,
  pub redirect_uris: Vec<String>,
  pub grant_types: Vec<String>,
  pub response_types: Vec<String>,
  pub token_endpoint_auth_method: String,
  pub scope: Option<String>,
  pub client_uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthAuthorizationCode {
  pub code: String,
  pub client_id: String,
  pub redirect_uri: String,
  pub code_challenge: String,
  pub scopes: Vec<String>,
  pub resource: String,
  pub auth_model: AuthModel,
  pub expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthSession {
  pub session_id: String,
  pub client_id: String,
  pub scopes: Vec<String>,
  pub resource: String,
  pub auth_model: AuthModel,
  pub access_token: String,
  pub refresh_token: String,
  pub access_expires_at: i64,
  pub refresh_expires_at: i64,
}

#[derive(Default)]
struct OAuthMemoryStore {
  clients: HashMap<String, OAuthClient>,
  authorization_codes: HashMap<String, OAuthAuthorizationCode>,
  sessions_by_id: HashMap<String, OAuthSession>,
  sessions_by_access_token: HashMap<String, String>,
  sessions_by_refresh_token: HashMap<String, String>,
  /// 刚被轮换掉的旧 access token → 会话（access 宽限期）
  retired_access_tokens: HashMap<String, RetiredTokenEntry>,
  /// 刚被轮换掉的旧 refresh token → 会话（refresh 宽限期）
  retired_refresh_tokens: HashMap<String, RetiredTokenEntry>,
  /// 下一次允许清理过期 authorization code 的时间戳，0 表示可以立即清理
  next_code_sweep_at: i64,
  /// 下一次允许清理过期 session 的时间戳，0 表示可以立即清理
  next_session_sweep_at: i64,
}

impl OAuthStore {
  fn new() -> Self {
    let store_type = oauth_store_type();
    let redis_pool = match store_type {
      OAuthStoreType::Memory => None,
      OAuthStoreType::Redis => Some(init_redis_pool()),
    };
    info!(
      mcp_token_type = match store_type {
        OAuthStoreType::Memory => "memory",
        OAuthStoreType::Redis => "redis",
      },
      "mcp oauth token store initialized"
    );
    Self {
      store_type,
      memory: Mutex::new(OAuthMemoryStore::default()),
      redis_pool,
    }
  }

  pub async fn register_client(
    &self,
    input: OAuthRegisterInput,
  ) -> Result<OAuthClient> {
    let client = build_client(input);
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        memory.clients.insert(client.client_id.clone(), client.clone());
        Ok(client)
      },
      OAuthStoreType::Redis => {
        self.redis_set_json(
          &client_key(&client.client_id),
          &client,
          None,
        ).await?;
        Ok(client)
      },
    }
  }

  pub async fn get_client(
    &self,
    client_id: &str,
  ) -> Result<Option<OAuthClient>> {
    match self.store_type {
      OAuthStoreType::Memory => {
        let memory = self.memory.lock().await;
        Ok(memory.clients.get(client_id).cloned())
      },
      OAuthStoreType::Redis => {
        self.redis_get_json(&client_key(client_id)).await
      },
    }
  }

  pub async fn ensure_client(
    &self,
    client: OAuthClient,
  ) -> Result<OAuthClient> {
    if let Some(existing) = self.get_client(&client.client_id).await? {
      return Ok(existing);
    }
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        memory.clients.insert(client.client_id.clone(), client.clone());
        Ok(client)
      },
      OAuthStoreType::Redis => {
        self.redis_set_json(
          &client_key(&client.client_id),
          &client,
          None,
        ).await?;
        Ok(client)
      },
    }
  }

  pub async fn create_authorization_code(
    &self,
    client_id: String,
    redirect_uri: String,
    code_challenge: String,
    scopes: Vec<String>,
    resource: String,
    auth_model: AuthModel,
  ) -> Result<OAuthAuthorizationCode> {
    let code = build_authorization_code(
      client_id,
      redirect_uri,
      code_challenge,
      scopes,
      resource,
      auth_model,
    );
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        memory.sweep_authorization_codes_if_due();
        memory.authorization_codes.insert(code.code.clone(), code.clone());
        Ok(code)
      },
      OAuthStoreType::Redis => {
        let ttl = (code.expires_at - now_sec()).max(1);
        self.redis_set_json(
          &authorization_code_key(&code.code),
          &code,
          Some(ttl),
        ).await?;
        Ok(code)
      },
    }
  }

  pub async fn take_authorization_code(
    &self,
    code: &str,
  ) -> Result<Option<OAuthAuthorizationCode>> {
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        let record = memory.authorization_codes.remove(code);
        Ok(record.filter(|record| now_sec() < record.expires_at))
      },
      OAuthStoreType::Redis => {
        let mut conn = self.redis_conn().await?;
        let key = authorization_code_key(code);
        let (value, _): (Option<String>, i64) = redis::pipe()
          .atomic()
          .cmd("GET")
          .arg(&key)
          .cmd("DEL")
          .arg(&key)
          .query_async(&mut conn)
          .await?;
        let Some(value) = value else {
          return Ok(None);
        };
        let record = serde_json::from_str::<OAuthAuthorizationCode>(&value)?;
        if now_sec() >= record.expires_at {
          return Ok(None);
        }
        Ok(Some(record))
      },
    }
  }

  pub async fn create_session(
    &self,
    client_id: String,
    scopes: Vec<String>,
    resource: String,
    auth_model: AuthModel,
  ) -> Result<OAuthSession> {
    let session = build_session(
      client_id,
      scopes,
      resource,
      auth_model,
    );
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        memory.sweep_sessions_if_due();
        memory.attach_session(session.clone());
        Ok(session)
      },
      OAuthStoreType::Redis => {
        self.redis_write_session(&session).await?;
        Ok(session)
      },
    }
  }

  pub async fn find_session_by_access_token(
    &self,
    token: &str,
  ) -> Result<Option<OAuthSession>> {
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        Ok(memory.find_session_by_access_token(token))
      },
      OAuthStoreType::Redis => {
        self.redis_find_session_by_access_token(token).await
      },
    }
  }

  pub async fn find_session_by_refresh_token(
    &self,
    token: &str,
  ) -> Result<Option<OAuthSession>> {
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        Ok(memory.find_session_by_refresh_token(token))
      },
      OAuthStoreType::Redis => {
        self.redis_find_session_by_refresh_token(token).await
      },
    }
  }

  /// 原子地按「presented_refresh_token 仍是当前 refresh token」做轮换。
  ///
  /// - 仍是当前票：轮换出新 access/refresh token，旧票进入宽限期索引；
  /// - 已被并发请求轮换（旧票仍在宽限期）：不再二次轮换，返回当前会话；
  /// - 票无效/会话过期：`Invalid`。
  pub async fn rotate_session_if_current(
    &self,
    session_id: &str,
    presented_refresh_token: &str,
    scopes: Vec<String>,
    resource: String,
  ) -> Result<RotateSessionOutcome> {
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        Ok(memory.rotate_session_if_current(
          session_id,
          presented_refresh_token,
          scopes,
          resource,
        ))
      },
      OAuthStoreType::Redis => {
        self.redis_rotate_session_if_current(
          session_id,
          presented_refresh_token,
          scopes,
          resource,
        ).await
      },
    }
  }

  pub async fn revoke_token(
    &self,
    token: &str,
    client_id: Option<&str>,
  ) -> Result<bool> {
    match self.store_type {
      OAuthStoreType::Memory => {
        let mut memory = self.memory.lock().await;
        Ok(memory.revoke_token(token, client_id))
      },
      OAuthStoreType::Redis => {
        self.redis_revoke_token(token, client_id).await
      },
    }
  }

  async fn redis_find_session_by_access_token(
    &self,
    token: &str,
  ) -> Result<Option<OAuthSession>> {
    let Some(session_id) = self.redis_get_string(&access_index_key(token)).await? else {
      return Ok(None);
    };
    let Some(session) = self.redis_get_json::<OAuthSession>(&session_key(&session_id)).await? else {
      let _ = self.redis_delete_key(&access_index_key(token)).await;
      return Ok(None);
    };
    if now_sec() >= session.access_expires_at {
      self.redis_delete_key(&access_index_key(token)).await?;
      return Ok(None);
    }
    if now_sec() >= session.refresh_expires_at {
      self.redis_revoke_session(&session.session_id).await?;
      return Ok(None);
    }
    Ok(Some(session))
  }

  async fn redis_find_session_by_refresh_token(
    &self,
    token: &str,
  ) -> Result<Option<OAuthSession>> {
    let Some(session_id) = self.redis_get_string(&refresh_index_key(token)).await? else {
      return Ok(None);
    };
    let Some(session) = self.redis_get_json::<OAuthSession>(&session_key(&session_id)).await? else {
      let _ = self.redis_delete_key(&refresh_index_key(token)).await;
      return Ok(None);
    };
    if now_sec() >= session.refresh_expires_at {
      self.redis_revoke_session(&session.session_id).await?;
      return Ok(None);
    }
    Ok(Some(session))
  }

  /// Redis：用 Lua 脚本原子完成「校验仍是当前 refresh token → 写新会话/索引 →
  /// 旧 access/refresh 索引保留宽限 TTL」。并发请求只有一个会真正轮换，
  /// 其余拿到当前会话（不再二次轮换），避免第一份刚返回的新令牌立刻失效。
  async fn redis_rotate_session_if_current(
    &self,
    session_id: &str,
    presented_refresh_token: &str,
    scopes: Vec<String>,
    resource: String,
  ) -> Result<RotateSessionOutcome> {
    let Some(mut session) = self.redis_get_json::<OAuthSession>(&session_key(session_id)).await? else {
      return Ok(RotateSessionOutcome::Invalid);
    };
    let now = now_sec();
    if now >= session.refresh_expires_at {
      self.redis_revoke_session(session_id).await?;
      return Ok(RotateSessionOutcome::Invalid);
    }
    if session.refresh_token != presented_refresh_token {
      // 旧票在宽限期内：索引还指向当前会话，直接返回当前会话
      return match self.redis_find_session_by_refresh_token(presented_refresh_token).await? {
        Some(current) if current.session_id == session_id => Ok(RotateSessionOutcome::AlreadyRotated(current)),
        _ => Ok(RotateSessionOutcome::Invalid),
      };
    }

    let new_access_token = issue_id("mcp_at");
    let new_refresh_token = issue_id("mcp_rt");
    let new_access_expires_at = now + access_token_ttl_sec();
    let new_refresh_expires_at = now + refresh_token_ttl_sec();
    session.scopes = scopes;
    session.resource = resource;
    session.access_token = new_access_token.clone();
    session.refresh_token = new_refresh_token.clone();
    session.access_expires_at = new_access_expires_at;
    session.refresh_expires_at = new_refresh_expires_at;
    let new_session_json = serde_json::to_string(&session)?;
    let session_ttl = (new_refresh_expires_at - now).max(1);
    let access_ttl = (new_access_expires_at - now).max(1);
    let refresh_ttl = (new_refresh_expires_at - now).max(1);
    let access_grace = access_token_grace_sec();
    let refresh_grace = refresh_token_grace_sec();

    let mut conn = self.redis_conn().await?;
    // 工程里 redis 只开了 tokio-comp（未开 script feature），直接 EVAL（刷新频率低，脚本很小）
    let result: (i64, String) = redis::cmd("EVAL")
      .arg(REDIS_ROTATE_SESSION_SCRIPT)
      .arg(1)
      .arg(refresh_index_key(presented_refresh_token))
      .arg(refresh_index_key(""))
      .arg(session_key(""))
      .arg(access_index_key(""))
      .arg(presented_refresh_token)
      .arg(&new_session_json)
      .arg(&new_access_token)
      .arg(&new_refresh_token)
      .arg(session_ttl)
      .arg(access_ttl)
      .arg(refresh_ttl)
      .arg(access_grace)
      .arg(refresh_grace)
      .query_async(&mut conn)
      .await?;

    match result.0 {
      1 => Ok(RotateSessionOutcome::Rotated(session)),
      2 => match serde_json::from_str::<OAuthSession>(&result.1) {
        Ok(current) if current.session_id == session_id => Ok(RotateSessionOutcome::AlreadyRotated(current)),
        _ => Ok(RotateSessionOutcome::Invalid),
      },
      _ => Ok(RotateSessionOutcome::Invalid),
    }
  }

  async fn redis_revoke_token(
    &self,
    token: &str,
    client_id: Option<&str>,
  ) -> Result<bool> {
    if let Some(session) = self.redis_find_session_by_access_token(token).await? {
      if client_id.is_none() || client_id == Some(session.client_id.as_str()) {
        return self.redis_revoke_session(&session.session_id).await;
      }
      return Ok(false);
    }
    if let Some(session) = self.redis_find_session_by_refresh_token(token).await? {
      if client_id.is_none() || client_id == Some(session.client_id.as_str()) {
        return self.redis_revoke_session(&session.session_id).await;
      }
      return Ok(false);
    }
    Ok(false)
  }

  async fn redis_revoke_session(
    &self,
    session_id: &str,
  ) -> Result<bool> {
    let Some(session) = self.redis_get_json::<OAuthSession>(&session_key(session_id)).await? else {
      return Ok(false);
    };
    let mut conn = self.redis_conn().await?;
    redis::pipe()
      .atomic()
      .cmd("DEL")
      .arg(session_key(session_id))
      .ignore()
      .cmd("DEL")
      .arg(access_index_key(&session.access_token))
      .ignore()
      .cmd("DEL")
      .arg(refresh_index_key(&session.refresh_token))
      .ignore()
      .query_async::<()>(&mut conn)
      .await?;
    Ok(true)
  }

  async fn redis_write_session(
    &self,
    session: &OAuthSession,
  ) -> Result<()> {
    let session_json = serde_json::to_string(session)?;
    let access_ttl = (session.access_expires_at - now_sec()).max(1);
    let refresh_ttl = (session.refresh_expires_at - now_sec()).max(1);
    let mut conn = self.redis_conn().await?;
    redis::pipe()
      .atomic()
      .cmd("SETEX")
      .arg(session_key(&session.session_id))
      .arg(refresh_ttl)
      .arg(session_json)
      .ignore()
      .cmd("SETEX")
      .arg(access_index_key(&session.access_token))
      .arg(access_ttl)
      .arg(&session.session_id)
      .ignore()
      .cmd("SETEX")
      .arg(refresh_index_key(&session.refresh_token))
      .arg(refresh_ttl)
      .arg(&session.session_id)
      .ignore()
      .query_async::<()>(&mut conn)
      .await?;
    Ok(())
  }

  async fn redis_set_json<T>(
    &self,
    key: &str,
    value: &T,
    ttl_sec: Option<i64>,
  ) -> Result<()>
  where
    T: Serialize,
  {
    let value = serde_json::to_string(value)?;
    let mut conn = self.redis_conn().await?;
    if let Some(ttl_sec) = ttl_sec {
      let _res: String = redis::cmd("SETEX")
        .arg(key)
        .arg(ttl_sec.max(1))
        .arg(value)
        .query_async(&mut conn)
        .await?;
    } else {
      let _res: String = redis::cmd("SET")
        .arg(key)
        .arg(value)
        .query_async(&mut conn)
        .await?;
    }
    Ok(())
  }

  async fn redis_get_json<T>(
    &self,
    key: &str,
  ) -> Result<Option<T>>
  where
    T: for<'de> Deserialize<'de>,
  {
    let Some(value) = self.redis_get_string(key).await? else {
      return Ok(None);
    };
    Ok(Some(serde_json::from_str(&value)?))
  }

  async fn redis_get_string(
    &self,
    key: &str,
  ) -> Result<Option<String>> {
    let mut conn = self.redis_conn().await?;
    let value: Option<String> = redis::cmd("GET")
      .arg(key)
      .query_async(&mut conn)
      .await?;
    Ok(value)
  }

  async fn redis_delete_key(
    &self,
    key: &str,
  ) -> Result<()> {
    let mut conn = self.redis_conn().await?;
    let _res: i64 = redis::cmd("DEL")
      .arg(key)
      .query_async(&mut conn)
      .await?;
    Ok(())
  }

  async fn redis_conn(&self) -> Result<deadpool_redis::Connection> {
    let pool = self.redis_pool.as_ref()
      .ok_or_else(|| eyre!("mcp oauth redis pool 未初始化"))?;
    Ok(pool.get().await?)
  }
}

impl OAuthMemoryStore {
  /// 按间隔顺带清理过期的 authorization code。
  ///
  /// 未被兑换的 code 不会走 `take_authorization_code` 的删除分支，
  /// 只能靠这里的定期回收，避免内存模式下无限增长。
  /// 只剔除已过期的记录，未过期的 code 不受影响。
  fn sweep_authorization_codes_if_due(
    &mut self,
  ) {
    let now = now_sec();
    if self.next_code_sweep_at > now {
      return;
    }
    self.next_code_sweep_at = now + MEMORY_CODE_SWEEP_INTERVAL_SEC;
    self.authorization_codes.retain(|_, code| now < code.expires_at);
  }

  /// 按间隔顺带清理 refresh token 已过期的 session。
  ///
  /// 判定条件与 `find_session_by_access_token` / `find_session_by_refresh_token`
  /// 已有的过期处理保持一致：refresh 过期后 session 无法再续期，等同失效，
  /// 因此这里整条移除(连带两个 token 索引)，而不是只删索引项。
  /// access 过期但 refresh 仍有效的 session 会保留，它还能被续期。
  fn sweep_sessions_if_due(
    &mut self,
  ) {
    let now = now_sec();
    if self.next_session_sweep_at > now {
      return;
    }
    self.next_session_sweep_at = now + MEMORY_SESSION_SWEEP_INTERVAL_SEC;
    self.clean_retired_tokens(now);
    let expired_session_ids = self.sessions_by_id.values()
      .filter(|session| now >= session.refresh_expires_at)
      .map(|session| session.session_id.clone())
      .collect::<Vec<_>>();
    for session_id in expired_session_ids {
      self.revoke_session(&session_id);
    }
  }

  fn attach_session(
    &mut self,
    session: OAuthSession,
  ) {
    self.sessions_by_access_token.insert(session.access_token.clone(), session.session_id.clone());
    self.sessions_by_refresh_token.insert(session.refresh_token.clone(), session.session_id.clone());
    self.sessions_by_id.insert(session.session_id.clone(), session);
  }

  fn find_session_by_access_token(
    &mut self,
    token: &str,
  ) -> Option<OAuthSession> {
    if let Some(session_id) = self.sessions_by_access_token.get(token).cloned() {
      if let Some(session) = self.sessions_by_id.get(&session_id).cloned() {
        let now = now_sec();
        if now >= session.access_expires_at {
          self.sessions_by_access_token.remove(token);
          return None;
        }
        if now >= session.refresh_expires_at {
          self.revoke_session(&session.session_id);
          return None;
        }
        return Some(session);
      }
      self.sessions_by_access_token.remove(token);
    }
    self.find_retired_session(token, true)
  }

  fn find_session_by_refresh_token(
    &mut self,
    token: &str,
  ) -> Option<OAuthSession> {
    if let Some(session_id) = self.sessions_by_refresh_token.get(token).cloned() {
      if let Some(session) = self.sessions_by_id.get(&session_id).cloned() {
        if now_sec() >= session.refresh_expires_at {
          self.revoke_session(&session.session_id);
          return None;
        }
        return Some(session);
      }
      self.sessions_by_refresh_token.remove(token);
    }
    // 宽限期内刚被轮换掉的旧 refresh token 仍能解析到同一会话
    self.find_retired_session(token, false)
  }

  /// 查宽限期索引里的旧令牌；`access` 为 true 查旧 access，否则查旧 refresh。
  fn find_retired_session(
    &mut self,
    token: &str,
    access: bool,
  ) -> Option<OAuthSession> {
    let now = now_sec();
    let entry = if access {
      self.retired_access_tokens.get(token).cloned()
    } else {
      self.retired_refresh_tokens.get(token).cloned()
    }?;
    if now >= entry.expires_at {
      if access {
        self.retired_access_tokens.remove(token);
      } else {
        self.retired_refresh_tokens.remove(token);
      }
      return None;
    }
    let Some(session) = self.sessions_by_id.get(&entry.session_id).cloned() else {
      return None;
    };
    if now >= session.refresh_expires_at {
      self.revoke_session(&session.session_id);
      return None;
    }
    if access && now >= session.access_expires_at {
      self.retired_access_tokens.remove(token);
      return None;
    }
    Some(session)
  }

  fn clean_retired_tokens(
    &mut self,
    now: i64,
  ) {
    self.retired_access_tokens.retain(|_, entry| entry.expires_at > now);
    self.retired_refresh_tokens.retain(|_, entry| entry.expires_at > now);
  }

  fn rotate_session_if_current(
    &mut self,
    session_id: &str,
    presented_refresh_token: &str,
    scopes: Vec<String>,
    resource: String,
  ) -> RotateSessionOutcome {
    let Some(session) = self.sessions_by_id.get(session_id).cloned() else {
      return RotateSessionOutcome::Invalid;
    };
    let now = now_sec();
    if now >= session.refresh_expires_at {
      self.revoke_session(session_id);
      return RotateSessionOutcome::Invalid;
    }
    if session.refresh_token != presented_refresh_token {
      // 并发请求里别的调用已经轮换过：旧票若仍在宽限期，返回当前会话，不再二次轮换
      return match self.find_retired_session(presented_refresh_token, false) {
        Some(current) if current.session_id == session_id => RotateSessionOutcome::AlreadyRotated(current),
        _ => RotateSessionOutcome::Invalid,
      };
    }

    let old_access_token = session.access_token.clone();
    let old_refresh_token = session.refresh_token.clone();
    self.sessions_by_access_token.remove(&old_access_token);
    self.sessions_by_refresh_token.remove(&old_refresh_token);
    let access_grace = access_token_grace_sec();
    if access_grace > 0 {
      self.retired_access_tokens.insert(old_access_token, RetiredTokenEntry {
        session_id: session_id.to_owned(),
        expires_at: now + access_grace,
      });
    }
    let refresh_grace = refresh_token_grace_sec();
    if refresh_grace > 0 {
      self.retired_refresh_tokens.insert(old_refresh_token, RetiredTokenEntry {
        session_id: session_id.to_owned(),
        expires_at: now + refresh_grace,
      });
    }
    self.clean_retired_tokens(now);

    let Some(session) = self.sessions_by_id.get_mut(session_id) else {
      return RotateSessionOutcome::Invalid;
    };
    session.scopes = scopes;
    session.resource = resource;
    session.access_token = issue_id("mcp_at");
    session.refresh_token = issue_id("mcp_rt");
    session.access_expires_at = now + access_token_ttl_sec();
    session.refresh_expires_at = now + refresh_token_ttl_sec();
    let rotated = session.clone();
    self.sessions_by_access_token.insert(rotated.access_token.clone(), session_id.to_owned());
    self.sessions_by_refresh_token.insert(rotated.refresh_token.clone(), session_id.to_owned());
    RotateSessionOutcome::Rotated(rotated)
  }

  fn revoke_token(
    &mut self,
    token: &str,
    client_id: Option<&str>,
  ) -> bool {
    if let Some(session) = self.find_session_by_access_token(token) {
      if client_id.is_none() || client_id == Some(session.client_id.as_str()) {
        return self.revoke_session(&session.session_id);
      }
      return false;
    }
    if let Some(session) = self.find_session_by_refresh_token(token) {
      if client_id.is_none() || client_id == Some(session.client_id.as_str()) {
        return self.revoke_session(&session.session_id);
      }
      return false;
    }
    false
  }

  fn revoke_session(
    &mut self,
    session_id: &str,
  ) -> bool {
    let Some(session) = self.sessions_by_id.remove(session_id) else {
      return false;
    };
    self.sessions_by_access_token.remove(&session.access_token);
    self.sessions_by_refresh_token.remove(&session.refresh_token);
    self.retired_access_tokens.retain(|_, entry| entry.session_id != session_id);
    self.retired_refresh_tokens.retain(|_, entry| entry.session_id != session_id);
    true
  }
}

pub fn is_oauth_access_token(token: &str) -> bool {
  token.starts_with(ACCESS_TOKEN_PREFIX)
}

fn oauth_store_type() -> OAuthStoreType {
  match env::var("mcp_token_type")
    .unwrap_or_else(|_| "memory".to_owned())
    .trim()
    .to_ascii_lowercase()
    .as_str() {
      "redis" => OAuthStoreType::Redis,
      _ => OAuthStoreType::Memory,
    }
}

fn init_redis_pool() -> Pool {
  let hostname = env::var("mcp_token_redis_hostname")
    .unwrap_or_else(|_| "127.0.0.1".to_owned());
  let username = env::var("mcp_token_redis_username")
    .unwrap_or_default();
  let password = env::var("mcp_token_redis_password")
    .unwrap_or_default();
  let port = env::var("mcp_token_redis_port")
    .unwrap_or_else(|_| "6379".to_owned());
  let db = env::var("mcp_token_redis_db")
    .unwrap_or_else(|_| "0".to_owned());
  let auth_part = if username.is_empty() {
    if password.is_empty() {
      String::new()
    } else {
      format!(":{password}@")
    }
  } else {
    format!("{username}:{password}@")
  };
  let url = format!("redis://{auth_part}{hostname}:{port}/{db}");
  let cfg = Config::from_url(url);
  cfg.create_pool(Some(Runtime::Tokio1))
    .unwrap_or_else(|err| panic!("mcp oauth redis pool init failed: {err}"))
}

fn client_key(client_id: &str) -> String {
  format!("mcp:oauth:client:{client_id}")
}

fn authorization_code_key(code: &str) -> String {
  format!("mcp:oauth:code:{code}")
}

fn session_key(session_id: &str) -> String {
  format!("mcp:oauth:session:{session_id}")
}

fn access_index_key(token: &str) -> String {
  format!("mcp:oauth:access:{token}")
}

fn refresh_index_key(token: &str) -> String {
  format!("mcp:oauth:refresh:{token}")
}

fn build_client(input: OAuthRegisterInput) -> OAuthClient {
  OAuthClient {
    client_id: issue_id("mcp_client"),
    client_id_issued_at: now_sec(),
    client_name: input.client_name.filter(|item| !item.trim().is_empty()),
    redirect_uris: input.redirect_uris,
    grant_types: input.grant_types
      .filter(|items| !items.is_empty())
      .unwrap_or_else(|| vec!["authorization_code".to_owned(), "refresh_token".to_owned()]),
    response_types: input.response_types
      .filter(|items| !items.is_empty())
      .unwrap_or_else(|| vec!["code".to_owned()]),
    token_endpoint_auth_method: input.token_endpoint_auth_method
      .filter(|item| !item.trim().is_empty())
      .unwrap_or_else(|| "none".to_owned()),
    scope: input.scope.filter(|item| !item.trim().is_empty()),
    client_uri: input.client_uri.filter(|item| !item.trim().is_empty()),
  }
}

fn build_authorization_code(
  client_id: String,
  redirect_uri: String,
  code_challenge: String,
  scopes: Vec<String>,
  resource: String,
  auth_model: AuthModel,
) -> OAuthAuthorizationCode {
  OAuthAuthorizationCode {
    code: issue_id("mcp_code"),
    client_id,
    redirect_uri,
    code_challenge,
    scopes,
    resource,
    auth_model,
    expires_at: now_sec() + authorization_code_ttl_sec(),
  }
}

fn build_session(
  client_id: String,
  scopes: Vec<String>,
  resource: String,
  auth_model: AuthModel,
) -> OAuthSession {
  let now = now_sec();
  OAuthSession {
    session_id: issue_id("mcp_session"),
    client_id,
    scopes,
    resource,
    auth_model,
    access_token: issue_id("mcp_at"),
    refresh_token: issue_id("mcp_rt"),
    access_expires_at: now + access_token_ttl_sec(),
    refresh_expires_at: now + refresh_token_ttl_sec(),
  }
}

fn issue_id(prefix: &str) -> String {
  let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Uuid::new_v4().as_bytes());
  format!("{prefix}_{encoded}")
}

fn now_sec() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_secs() as i64
}

/// Redis 原子刷新脚本。
///
/// 以 `KEYS[1] = refresh_index_key(presented_refresh_token)` 定位会话：
/// - 索引或会话不存在 → {0, ''}
/// - 会话里的 refresh_token 已不是 presented（并发请求刚轮换过）→ {2, 当前会话 JSON}，不二次轮换
/// - 仍是当前票 → 写新会话/新索引，旧 access/refresh 索引改成宽限 TTL（grace=0 则删除），返回 {1, 新会话 JSON}
const REDIS_ROTATE_SESSION_SCRIPT: &str = r#"
local refresh_prefix = ARGV[1]
local session_prefix = ARGV[2]
local access_prefix = ARGV[3]
local presented = ARGV[4]
local new_session_json = ARGV[5]
local new_access_token = ARGV[6]
local new_refresh_token = ARGV[7]
local session_ttl = tonumber(ARGV[8])
local access_ttl = tonumber(ARGV[9])
local refresh_ttl = tonumber(ARGV[10])
local access_grace = tonumber(ARGV[11])
local refresh_grace = tonumber(ARGV[12])

local session_id = redis.call('GET', KEYS[1])
if not session_id then
  return {0, ''}
end
local session_key = session_prefix .. session_id
local raw = redis.call('GET', session_key)
if not raw then
  return {0, ''}
end
local current = cjson.decode(raw)
if current['refresh_token'] ~= presented then
  return {2, raw}
end

redis.call('SETEX', session_key, session_ttl, new_session_json)
redis.call('SETEX', access_prefix .. new_access_token, access_ttl, session_id)
redis.call('SETEX', refresh_prefix .. new_refresh_token, refresh_ttl, session_id)

local old_access = current['access_token']
local old_refresh = current['refresh_token']
if access_grace > 0 then
  redis.call('EXPIRE', access_prefix .. old_access, access_grace)
else
  redis.call('DEL', access_prefix .. old_access)
end
if refresh_grace > 0 then
  redis.call('EXPIRE', refresh_prefix .. old_refresh, refresh_grace)
else
  redis.call('DEL', refresh_prefix .. old_refresh)
end
return {1, new_session_json}
"#;

fn access_token_ttl_sec() -> i64 {
  env_ttl("mcp_oauth_access_token_timeout", 10 * 365 * 24 * 60 * 60)
}

fn refresh_token_ttl_sec() -> i64 {
  env_ttl("mcp_oauth_refresh_token_timeout", 30 * 24 * 60 * 60)
}

/// 轮换后旧 access token 的宽限期（秒），0 表示不保留宽限。
fn access_token_grace_sec() -> i64 {
  env_non_negative("mcp_oauth_access_token_grace_seconds", 120)
}

/// 轮换后旧 refresh token 的宽限期（秒），0 表示不保留宽限。
fn refresh_token_grace_sec() -> i64 {
  env_non_negative("mcp_oauth_refresh_token_grace_seconds", 300)
}

fn env_non_negative(
  key: &str,
  default_value: i64,
) -> i64 {
  env::var(key)
    .ok()
    .and_then(|value| value.trim().parse::<i64>().ok())
    .filter(|value| *value >= 0)
    .unwrap_or(default_value)
}

fn authorization_code_ttl_sec() -> i64 {
  env_ttl("mcp_oauth_authorization_code_timeout", 5 * 60)
}

fn env_ttl(
  key: &str,
  default_value: i64,
) -> i64 {
  env::var(key)
    .ok()
    .and_then(|value| value.trim().parse::<i64>().ok())
    .filter(|value| *value > 0)
    .unwrap_or(default_value)
}
#[cfg(test)]
mod tests {
  use super::*;

  fn memory_store() -> OAuthStore {
    OAuthStore {
      store_type: OAuthStoreType::Memory,
      memory: Mutex::new(OAuthMemoryStore::default()),
      redis_pool: None,
    }
  }

  fn insert_session(store: &mut OAuthStore) -> OAuthSession {
    let session = build_session(
      "client-1".to_owned(),
      vec!["mcp:tools".to_owned()],
      "http://localhost/mcp".to_owned(),
      AuthModel::default(),
    );
    store.memory.get_mut().attach_session(session.clone());
    session
  }

  fn scopes() -> Vec<String> {
    vec!["mcp:tools".to_owned()]
  }

  #[tokio::test]
  async fn rotate_keeps_old_tokens_in_grace_and_reused_refresh_returns_current_tokens() {
    let mut store = memory_store();
    let session = insert_session(&mut store);
    let old_access = session.access_token.clone();
    let old_refresh = session.refresh_token.clone();

    let rotated = store.rotate_session_if_current(
      &session.session_id,
      &old_refresh,
      scopes(),
      session.resource.clone(),
    ).await.unwrap();
    let RotateSessionOutcome::Rotated(next) = rotated else {
      panic!("expected Rotated");
    };
    assert_ne!(next.access_token, old_access);
    assert_ne!(next.refresh_token, old_refresh);

    // 新令牌有效；宽限期内旧 access token 仍解析到同一会话，旧 refresh token 可查到当前会话
    assert_eq!(
      store.find_session_by_access_token(&next.access_token).await.unwrap().unwrap().session_id,
      session.session_id,
    );
    assert_eq!(
      store.find_session_by_access_token(&old_access).await.unwrap().unwrap().session_id,
      session.session_id,
    );
    assert_eq!(
      store.find_session_by_refresh_token(&old_refresh).await.unwrap().unwrap().session_id,
      session.session_id,
    );

    // 再拿旧 refresh token 轮换：不二次轮换，返回当前同一组令牌
    let again = store.rotate_session_if_current(
      &session.session_id,
      &old_refresh,
      scopes(),
      session.resource.clone(),
    ).await.unwrap();
    let RotateSessionOutcome::AlreadyRotated(current) = again else {
      panic!("expected AlreadyRotated");
    };
    assert_eq!(current.access_token, next.access_token);
    assert_eq!(current.refresh_token, next.refresh_token);
    let active = store.find_session_by_access_token(&next.access_token).await.unwrap().unwrap();
    assert_eq!(active.access_token, next.access_token);
    assert_eq!(active.refresh_token, next.refresh_token);
  }

  #[tokio::test]
  async fn concurrent_refresh_only_rotates_once_and_both_get_same_tokens() {
    let mut store = memory_store();
    let session = insert_session(&mut store);
    let old_refresh = session.refresh_token.clone();

    let (first, second) = tokio::join!(
      store.rotate_session_if_current(&session.session_id, &old_refresh, scopes(), session.resource.clone()),
      store.rotate_session_if_current(&session.session_id, &old_refresh, scopes(), session.resource.clone()),
    );

    let mut rotated_count = 0;
    let mut tokens = Vec::new();
    for outcome in [ first.unwrap(), second.unwrap() ] {
      match outcome {
        RotateSessionOutcome::Rotated(next) => {
          rotated_count += 1;
          tokens.push((next.access_token, next.refresh_token));
        },
        RotateSessionOutcome::AlreadyRotated(current) => {
          tokens.push((current.access_token, current.refresh_token));
        },
        RotateSessionOutcome::Invalid => panic!("expected rotated/already-rotated"),
      }
    }
    assert_eq!(rotated_count, 1, "并发刷新只能真正轮换一次");
    assert_eq!(tokens[0], tokens[1], "并发请求必须拿到同一组新令牌");
    assert_ne!(tokens[0].0, session.access_token);
    assert_ne!(tokens[0].1, old_refresh);
  }

  #[tokio::test]
  async fn expired_grace_or_revoked_session_drops_old_tokens() {
    let mut store = memory_store();
    let session = insert_session(&mut store);
    let old_access = session.access_token.clone();
    let old_refresh = session.refresh_token.clone();
    let rotated = store.rotate_session_if_current(
      &session.session_id,
      &old_refresh,
      scopes(),
      session.resource.clone(),
    ).await.unwrap();
    let RotateSessionOutcome::Rotated(next) = rotated else {
      panic!("expected Rotated");
    };

    {
      let memory = store.memory.get_mut();
      memory.retired_access_tokens.get_mut(&old_access).unwrap().expires_at = now_sec() - 1;
      memory.retired_refresh_tokens.get_mut(&old_refresh).unwrap().expires_at = now_sec() - 1;
    }
    assert!(store.find_session_by_access_token(&old_access).await.unwrap().is_none());
    assert!(store.find_session_by_refresh_token(&old_refresh).await.unwrap().is_none());

    // 再轮换一次，让 next 那组令牌进入宽限期；撤销会话后新旧令牌都应立即失效
    let second = store.rotate_session_if_current(
      &session.session_id,
      &next.refresh_token,
      scopes(),
      session.resource.clone(),
    ).await.unwrap();
    let RotateSessionOutcome::Rotated(third) = second else {
      panic!("expected Rotated");
    };
    assert!(store.find_session_by_access_token(&next.access_token).await.unwrap().is_some());
    assert!(store.revoke_token(&third.access_token, Some("client-1")).await.unwrap());
    assert!(store.find_session_by_access_token(&next.access_token).await.unwrap().is_none());
    assert!(store.find_session_by_access_token(&third.access_token).await.unwrap().is_none());
    assert!(store.find_session_by_refresh_token(&next.refresh_token).await.unwrap().is_none());
    assert!(store.find_session_by_refresh_token(&third.refresh_token).await.unwrap().is_none());
    assert!(matches!(
      store.rotate_session_if_current(
        &session.session_id,
        &third.refresh_token,
        scopes(),
        session.resource.clone(),
      ).await.unwrap(),
      RotateSessionOutcome::Invalid
    ));
  }
}
