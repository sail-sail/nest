import type {
  Redis,
  RedisConnectOptions,
} from "redis";

import {
  getEnv,
} from "/lib/env.ts";

import type {
  AuthModel,
} from "/lib/auth/auth.constants.ts";

export interface OAuthClientRegistrationInput {
  redirect_uris: string[];
  token_endpoint_auth_method?: string;
  grant_types?: string[];
  response_types?: string[];
  client_name?: string;
  scope?: string;
  client_uri?: string;
  logo_uri?: string;
  contacts?: string[];
  tos_uri?: string;
  policy_uri?: string;
  software_id?: string;
  software_version?: string;
}

export interface RegisteredOAuthClient extends OAuthClientRegistrationInput {
  client_id: string;
  client_id_issued_at: number;
}

export interface StoredAuthorizationCode {
  code: string;
  clientId: string;
  redirectUri: string;
  codeChallenge: string;
  scopes: string[];
  resource: string;
  authModel: AuthModel;
  expiresAt: number;
}

export interface StoredOAuthSession {
  id: string;
  clientId: string;
  scopes: string[];
  resource: string;
  accessToken: string;
  refreshToken: string;
  accessExpiresAt: number;
  refreshExpiresAt: number;
  authModel: AuthModel;
  createdAt: string;
  updatedAt: string;
}

interface StoreConfig {
  mode: "memory" | "redis";
  accessTokenTtlSeconds: number;
  refreshTokenTtlSeconds: number;
  accessTokenGraceSeconds: number;
  refreshTokenGraceSeconds: number;
  authorizationCodeTtlSeconds: number;
}

interface RetiredTokenEntry {
  sessionId: string;
  expiresAt: number;
}

/** 一次 refresh_token 轮换的结果 */
export type RotateSessionOutcome =
  | { type: "rotated"; session: StoredOAuthSession }
  | { type: "already_rotated"; session: StoredOAuthSession }
  | { type: "invalid" };

const ACCESS_TOKEN_PREFIX = "mcp_at_";
const REFRESH_TOKEN_PREFIX = "mcp_rt_";
const AUTHORIZATION_CODE_PREFIX = "mcp_code_";
const DEFAULT_MCP_ACCESS_TOKEN_TTL_SECONDS = 10 * 365 * 24 * 60 * 60;
const MEMORY_AUTHORIZATION_CODE_SWEEP_INTERVAL_MS = 60 * 1000;
const MEMORY_SESSION_SWEEP_INTERVAL_MS = 5 * 60 * 1000;

/**
 * Redis 原子刷新脚本。
 *
 * 以 KEYS[1] = refreshTokenKey(presented_refresh_token) 定位会话:
 * - 索引或会话不存在 -> {0, ''}
 * - 会话里的 refreshToken 已不是 presented(并发请求刚轮换过) -> {2, 当前会话 JSON}, 不二次轮换
 * - 仍是当前票 -> 写新会话/新索引, 旧 access/refresh 索引改成宽限 TTL(grace<=0 则删除), 返回 {1, 新会话 JSON}
 */
const REDIS_ROTATE_SESSION_SCRIPT = `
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
if current['refreshToken'] ~= presented then
  return {2, raw}
end

redis.call('SETEX', session_key, session_ttl, new_session_json)
redis.call('SETEX', access_prefix .. new_access_token, access_ttl, session_id)
redis.call('SETEX', refresh_prefix .. new_refresh_token, refresh_ttl, session_id)

local old_access = current['accessToken']
local old_refresh = current['refreshToken']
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
`;

export class McpOAuthStore {
  private readonly clientsById = new Map<string, RegisteredOAuthClient>();
  private readonly authorizationCodes = new Map<string, StoredAuthorizationCode>();
  private readonly sessionsById = new Map<string, StoredOAuthSession>();
  private readonly sessionsByAccessToken = new Map<string, StoredOAuthSession>();
  private readonly sessionsByRefreshToken = new Map<string, StoredOAuthSession>();
  /** 刚被轮换掉的旧 access token -> 会话（access 宽限期） */
  private readonly retiredAccessTokens = new Map<string, RetiredTokenEntry>();
  /** 刚被轮换掉的旧 refresh token -> 会话（refresh 宽限期） */
  private readonly retiredRefreshTokens = new Map<string, RetiredTokenEntry>();
  private nextAuthorizationCodeSweepAt = 0;
  private nextSessionSweepAt = 0;

  private configPromise?: Promise<StoreConfig>;
  private redisPromise?: Promise<Redis | undefined>;

  async registerClient(
    input: OAuthClientRegistrationInput,
  ) {
    const now = Math.floor(Date.now() / 1000);
    const client: RegisteredOAuthClient = {
      ...input,
      client_id: crypto.randomUUID(),
      client_id_issued_at: now,
      token_endpoint_auth_method: input.token_endpoint_auth_method || "none",
      grant_types: input.grant_types && input.grant_types.length > 0
        ? [ ...input.grant_types ]
        : [ "authorization_code", "refresh_token" ],
      response_types: input.response_types && input.response_types.length > 0
        ? [ ...input.response_types ]
        : [ "code" ],
    };

    const redis = await this.getRedisClient();
    if (redis) {
      await this.setJson(
        redis,
        this.clientKey(client.client_id),
        client,
      );
      return client;
    }

    this.clientsById.set(client.client_id, client);
    return client;
  }

  async getClient(
    clientId: string,
  ) {
    const redis = await this.getRedisClient();
    if (redis) {
      return await this.getJson<RegisteredOAuthClient>(
        redis,
        this.clientKey(clientId),
      );
    }
    return this.clientsById.get(clientId);
  }

  /**
   * 惰性登记: client_id 未注册时, 沿用客户端带来的 client_id 立即补登记。
   *
   * MCP 场景下 client 都是公共客户端(token_endpoint_auth_method=none),
   * 安全边界由 PKCE 提供, 而不是由"服务端预先认识这个 client_id"提供。
   * 因此允许客户端自选 client_id, 服务端无需预先有状态,
   * 这样即便注册记录被清理(内存重启 / redis 清库)也不会让连接永久死锁。
   */
  async ensureClient(
    clientId: string,
    input: OAuthClientRegistrationInput,
  ) {
    const existingClient = await this.getClient(clientId);
    if (existingClient) {
      return existingClient;
    }
    const now = Math.floor(Date.now() / 1000);
    const client: RegisteredOAuthClient = {
      ...input,
      client_id: clientId,
      client_id_issued_at: now,
      token_endpoint_auth_method: "none",
      grant_types: [ "authorization_code", "refresh_token" ],
      response_types: [ "code" ],
    };

    const redis = await this.getRedisClient();
    if (redis) {
      await this.setJson(
        redis,
        this.clientKey(client.client_id),
        client,
      );
      return client;
    }

    this.clientsById.set(client.client_id, client);
    return client;
  }

  async issueAuthorizationCode(
    input: Omit<StoredAuthorizationCode, "code" | "expiresAt">,
  ) {
    const config = await this.getConfig();
    const expiresAt = Date.now() + (config.authorizationCodeTtlSeconds * 1000);
    const record: StoredAuthorizationCode = {
      ...input,
      code: this.issueToken(AUTHORIZATION_CODE_PREFIX),
      authModel: sanitizeAuthModel(input.authModel),
      expiresAt,
    };

    const redis = await this.getRedisClient();
    if (redis) {
      await this.setJson(
        redis,
        this.authorizationCodeKey(record.code),
        record,
        config.authorizationCodeTtlSeconds,
      );
      return record.code;
    }

    this.sweepExpiredAuthorizationCodesIfDue();
    this.authorizationCodes.set(record.code, record);
    return record.code;
  }

  async consumeAuthorizationCode(
    code: string,
  ) {
    const redis = await this.getRedisClient();
    if (redis) {
      const record = await this.getJson<StoredAuthorizationCode>(
        redis,
        this.authorizationCodeKey(code),
      );
      if (!record) {
        return undefined;
      }
      await this.del(redis, this.authorizationCodeKey(code));
      if (record.expiresAt <= Date.now()) {
        return undefined;
      }
      return record;
    }

    const record = this.authorizationCodes.get(code);
    if (!record) {
      return undefined;
    }
    this.authorizationCodes.delete(code);
    if (record.expiresAt <= Date.now()) {
      return undefined;
    }
    return record;
  }

  async createSession(
    input: Pick<StoredOAuthSession, "clientId" | "scopes" | "resource" | "authModel">,
  ) {
    const config = await this.getConfig();
    const now = Date.now();
    const session: StoredOAuthSession = {
      id: crypto.randomUUID(),
      clientId: input.clientId,
      scopes: [ ...input.scopes ],
      resource: input.resource,
      accessToken: this.issueToken(ACCESS_TOKEN_PREFIX),
      refreshToken: this.issueToken(REFRESH_TOKEN_PREFIX),
      accessExpiresAt: now + (config.accessTokenTtlSeconds * 1000),
      refreshExpiresAt: now + (config.refreshTokenTtlSeconds * 1000),
      authModel: sanitizeAuthModel(input.authModel),
      createdAt: new Date(now).toISOString(),
      updatedAt: new Date(now).toISOString(),
    };
    await this.persistSession(session);
    return session;
  }

  async getSessionById(
    sessionId: string,
  ) {
    const redis = await this.getRedisClient();
    if (redis) {
      const session = await this.getJson<StoredOAuthSession>(
        redis,
        this.sessionKey(sessionId),
      );
      return await this.normalizeSession(redis, session);
    }
    const session = this.sessionsById.get(sessionId);
    return await this.normalizeSession(undefined, session);
  }

  async findSessionByAccessToken(
    accessToken: string,
  ) {
    const redis = await this.getRedisClient();
    if (redis) {
      const sessionId = await this.getString(
        redis,
        this.accessTokenKey(accessToken),
      );
      if (!sessionId) {
        return undefined;
      }
      const session = await this.getJson<StoredOAuthSession>(
        redis,
        this.sessionKey(sessionId),
      );
      const nextSession = await this.normalizeSession(redis, session);
      if (!nextSession) {
        await this.del(redis, this.accessTokenKey(accessToken));
        return undefined;
      }
      if (nextSession.accessExpiresAt <= Date.now()) {
        await this.del(redis, this.accessTokenKey(accessToken));
        return undefined;
      }
      return nextSession;
    }

    const session = this.sessionsByAccessToken.get(accessToken);
    if (session) {
      const nextSession = await this.normalizeSession(undefined, session);
      if (!nextSession) {
        this.sessionsByAccessToken.delete(accessToken);
        return undefined;
      }
      if (nextSession.accessExpiresAt <= Date.now()) {
        this.sessionsByAccessToken.delete(accessToken);
        return undefined;
      }
      return nextSession;
    }
    // 宽限期内刚被轮换掉的旧 access token 仍能解析到同一会话
    return await this.findRetiredSession(accessToken, true);
  }

  async findSessionByRefreshToken(
    refreshToken: string,
  ) {
    const redis = await this.getRedisClient();
    if (redis) {
      const sessionId = await this.getString(
        redis,
        this.refreshTokenKey(refreshToken),
      );
      if (!sessionId) {
        return undefined;
      }
      const session = await this.getJson<StoredOAuthSession>(
        redis,
        this.sessionKey(sessionId),
      );
      const nextSession = await this.normalizeSession(redis, session);
      if (!nextSession) {
        await this.del(redis, this.refreshTokenKey(refreshToken));
        return undefined;
      }
      return nextSession;
    }

    const session = this.sessionsByRefreshToken.get(refreshToken);
    if (session) {
      const nextSession = await this.normalizeSession(undefined, session);
      if (!nextSession) {
        this.sessionsByRefreshToken.delete(refreshToken);
        return undefined;
      }
      return nextSession;
    }
    // 宽限期内刚被轮换掉的旧 refresh token 仍能解析到同一会话
    return await this.findRetiredSession(refreshToken, false);
  }

  /**
   * 原子地按「presentedRefreshToken 仍是当前 refresh token」做轮换。
   *
   * - 仍是当前票: 轮换出新 access/refresh token, 旧票进入宽限期索引;
   * - 已被并发请求轮换(旧票仍在宽限期): 不再二次轮换, 返回当前会话;
   * - 票无效/会话过期: invalid。
   */
  async rotateSessionIfCurrent(
    sessionId: string,
    presentedRefreshToken: string,
    scopes: string[],
    resource: string,
  ): Promise<RotateSessionOutcome> {
    const redis = await this.getRedisClient();
    if (redis) {
      return await this.redisRotateSessionIfCurrent(
        redis,
        sessionId,
        presentedRefreshToken,
        scopes,
        resource,
      );
    }
    const config = await this.getConfig();
    return this.memoryRotateSessionIfCurrent(
      sessionId,
      presentedRefreshToken,
      scopes,
      resource,
      config,
    );
  }

  /** 查宽限期索引里的旧令牌；access 为 true 查旧 access，否则查旧 refresh */
  private async findRetiredSession(
    token: string,
    access: boolean,
  ) {
    const redis = await this.getRedisClient();
    if (redis) {
      return undefined;
    }
    const now = Date.now();
    const index = access ? this.retiredAccessTokens : this.retiredRefreshTokens;
    const entry = index.get(token);
    if (!entry) {
      return undefined;
    }
    if (entry.expiresAt <= now) {
      index.delete(token);
      return undefined;
    }
    const session = this.sessionsById.get(entry.sessionId);
    if (!session) {
      index.delete(token);
      return undefined;
    }
    if (session.refreshExpiresAt <= now) {
      await this.revokeSession(session.id);
      return undefined;
    }
    if (access && session.accessExpiresAt <= now) {
      index.delete(token);
      return undefined;
    }
    return session;
  }

  private cleanRetiredTokens(
    now: number,
  ) {
    for (const [ token, entry ] of this.retiredAccessTokens.entries()) {
      if (entry.expiresAt <= now) {
        this.retiredAccessTokens.delete(token);
      }
    }
    for (const [ token, entry ] of this.retiredRefreshTokens.entries()) {
      if (entry.expiresAt <= now) {
        this.retiredRefreshTokens.delete(token);
      }
    }
  }

  private memoryRotateSessionIfCurrent(
    sessionId: string,
    presentedRefreshToken: string,
    scopes: string[],
    resource: string,
    config: StoreConfig,
  ): RotateSessionOutcome {
    const existing = this.sessionsById.get(sessionId);
    if (!existing) {
      return { type: "invalid" };
    }
    const now = Date.now();
    if (existing.refreshExpiresAt <= now) {
      this.revokeMemorySession(sessionId);
      return { type: "invalid" };
    }
    if (existing.refreshToken !== presentedRefreshToken) {
      // 并发请求里别的调用已经轮换过：旧票若仍在宽限期，返回当前会话，不再二次轮换
      const retired = this.retiredRefreshTokens.get(presentedRefreshToken);
      if (retired && retired.expiresAt > now && retired.sessionId === sessionId) {
        return { type: "already_rotated", session: existing };
      }
      return { type: "invalid" };
    }

    const oldAccessToken = existing.accessToken;
    const oldRefreshToken = existing.refreshToken;
    this.sessionsByAccessToken.delete(oldAccessToken);
    this.sessionsByRefreshToken.delete(oldRefreshToken);
    const accessGraceMs = config.accessTokenGraceSeconds * 1000;
    if (accessGraceMs > 0) {
      this.retiredAccessTokens.set(oldAccessToken, {
        sessionId,
        expiresAt: now + accessGraceMs,
      });
    }
    const refreshGraceMs = config.refreshTokenGraceSeconds * 1000;
    if (refreshGraceMs > 0) {
      this.retiredRefreshTokens.set(oldRefreshToken, {
        sessionId,
        expiresAt: now + refreshGraceMs,
      });
    }
    this.cleanRetiredTokens(now);

    const next: StoredOAuthSession = {
      ...existing,
      scopes: [ ...scopes ],
      resource,
      accessToken: this.issueToken(ACCESS_TOKEN_PREFIX),
      refreshToken: this.issueToken(REFRESH_TOKEN_PREFIX),
      accessExpiresAt: now + (config.accessTokenTtlSeconds * 1000),
      refreshExpiresAt: now + (config.refreshTokenTtlSeconds * 1000),
      updatedAt: new Date(now).toISOString(),
    };
    this.sessionsById.set(sessionId, next);
    this.sessionsByAccessToken.set(next.accessToken, next);
    this.sessionsByRefreshToken.set(next.refreshToken, next);
    return { type: "rotated", session: next };
  }

  private async redisRotateSessionIfCurrent(
    redis: Redis,
    sessionId: string,
    presentedRefreshToken: string,
    scopes: string[],
    resource: string,
  ): Promise<RotateSessionOutcome> {
    const existing = await this.getJson<StoredOAuthSession>(
      redis,
      this.sessionKey(sessionId),
    );
    if (!existing) {
      return { type: "invalid" };
    }
    const now = Date.now();
    if (now >= existing.refreshExpiresAt) {
      await this.revokeSession(sessionId);
      return { type: "invalid" };
    }
    if (existing.refreshToken !== presentedRefreshToken) {
      // 旧票在宽限期内：索引还指向当前会话，直接返回当前会话
      const indexedSessionId = await this.getString(
        redis,
        this.refreshTokenKey(presentedRefreshToken),
      );
      if (!indexedSessionId || indexedSessionId !== sessionId) {
        return { type: "invalid" };
      }
      const current = await this.getJson<StoredOAuthSession>(
        redis,
        this.sessionKey(sessionId),
      );
      if (!current || current.id !== sessionId || Date.now() >= current.refreshExpiresAt) {
        return { type: "invalid" };
      }
      return { type: "already_rotated", session: current };
    }

    const config = await this.getConfig();
    const next: StoredOAuthSession = {
      ...existing,
      scopes: [ ...scopes ],
      resource,
      accessToken: this.issueToken(ACCESS_TOKEN_PREFIX),
      refreshToken: this.issueToken(REFRESH_TOKEN_PREFIX),
      accessExpiresAt: now + (config.accessTokenTtlSeconds * 1000),
      refreshExpiresAt: now + (config.refreshTokenTtlSeconds * 1000),
      updatedAt: new Date(now).toISOString(),
    };
    const newSessionJson = JSON.stringify(next);
    const sessionTtl = Math.max(1, Math.ceil((next.refreshExpiresAt - now) / 1000));
    const accessTtl = Math.max(1, Math.ceil((next.accessExpiresAt - now) / 1000));
    const refreshTtl = sessionTtl;
    const result = await redis.sendCommand("EVAL", [
      REDIS_ROTATE_SESSION_SCRIPT,
      "1",
      this.refreshTokenKey(presentedRefreshToken),
      this.refreshTokenKey(""),
      this.sessionKey(""),
      this.accessTokenKey(""),
      presentedRefreshToken,
      newSessionJson,
      next.accessToken,
      next.refreshToken,
      String(sessionTtl),
      String(accessTtl),
      String(refreshTtl),
      String(config.accessTokenGraceSeconds),
      String(config.refreshTokenGraceSeconds),
    ]);
    const parts = Array.isArray(result) ? result : [];
    const status = Number(parts[0]);
    if (status === 1) {
      return { type: "rotated", session: next };
    }
    if (status === 2) {
      const raw = parts[1] === undefined || parts[1] === null ? "" : String(parts[1]);
      try {
        const current = JSON.parse(raw) as StoredOAuthSession;
        if (current && current.id === sessionId) {
          return { type: "already_rotated", session: current };
        }
      } catch {
        return { type: "invalid" };
      }
    }
    return { type: "invalid" };
  }

  async revokeSession(
    sessionId: string,
  ) {
    const redis = await this.getRedisClient();
    if (redis) {
      const session = await this.getJson<StoredOAuthSession>(
        redis,
        this.sessionKey(sessionId),
      );
      if (!session) {
        return false;
      }
      await this.del(redis, this.sessionKey(session.id));
      await this.del(redis, this.accessTokenKey(session.accessToken));
      await this.del(redis, this.refreshTokenKey(session.refreshToken));
      return true;
    }

    return this.revokeMemorySession(sessionId);
  }

  private revokeMemorySession(
    sessionId: string,
  ) {
    const session = this.sessionsById.get(sessionId);
    if (!session) {
      return false;
    }
    this.sessionsById.delete(session.id);
    this.sessionsByAccessToken.delete(session.accessToken);
    this.sessionsByRefreshToken.delete(session.refreshToken);
    for (const [ token, entry ] of this.retiredAccessTokens.entries()) {
      if (entry.sessionId === sessionId) {
        this.retiredAccessTokens.delete(token);
      }
    }
    for (const [ token, entry ] of this.retiredRefreshTokens.entries()) {
      if (entry.sessionId === sessionId) {
        this.retiredRefreshTokens.delete(token);
      }
    }
    return true;
  }

  toOAuthTokens(
    session: StoredOAuthSession,
  ) {
    return {
      access_token: session.accessToken,
      refresh_token: session.refreshToken,
      token_type: "bearer",
      expires_in: Math.max(0, Math.floor((session.accessExpiresAt - Date.now()) / 1000)),
      scope: session.scopes.join(" "),
    };
  }

  private async persistSession(
    session: StoredOAuthSession,
  ) {
    const redis = await this.getRedisClient();
    const sessionTtlSeconds = Math.max(1, Math.ceil((session.refreshExpiresAt - Date.now()) / 1000));
    const accessTtlSeconds = Math.max(1, Math.ceil((session.accessExpiresAt - Date.now()) / 1000));
    const refreshTtlSeconds = Math.max(1, Math.ceil((session.refreshExpiresAt - Date.now()) / 1000));

    if (redis) {
      await this.setJson(
        redis,
        this.sessionKey(session.id),
        session,
        sessionTtlSeconds,
      );
      await this.setString(
        redis,
        this.accessTokenKey(session.accessToken),
        session.id,
        accessTtlSeconds,
      );
      await this.setString(
        redis,
        this.refreshTokenKey(session.refreshToken),
        session.id,
        refreshTtlSeconds,
      );
      return;
    }

    this.sweepExpiredSessionsIfDue();
    this.sessionsById.set(session.id, session);
    this.sessionsByAccessToken.set(session.accessToken, session);
    this.sessionsByRefreshToken.set(session.refreshToken, session);
  }

  private sweepExpiredAuthorizationCodesIfDue() {
    const now = Date.now();
    if (this.nextAuthorizationCodeSweepAt > now) {
      return;
    }
    this.nextAuthorizationCodeSweepAt = now + MEMORY_AUTHORIZATION_CODE_SWEEP_INTERVAL_MS;
    for (const [code, record] of this.authorizationCodes.entries()) {
      if (record.expiresAt <= now) {
        this.authorizationCodes.delete(code);
      }
    }
  }

  private sweepExpiredSessionsIfDue() {
    const now = Date.now();
    if (this.nextSessionSweepAt > now) {
      return;
    }
    this.nextSessionSweepAt = now + MEMORY_SESSION_SWEEP_INTERVAL_MS;
    this.cleanRetiredTokens(now);
    for (const [sessionId, session] of this.sessionsById.entries()) {
      if (session.refreshExpiresAt <= now) {
        this.sessionsById.delete(sessionId);
        this.sessionsByAccessToken.delete(session.accessToken);
        this.sessionsByRefreshToken.delete(session.refreshToken);
      }
    }
  }

  private async normalizeSession(
    redis: Redis | undefined,
    session: StoredOAuthSession | undefined,
  ) {
    if (!session) {
      return undefined;
    }
    if (session.refreshExpiresAt <= Date.now()) {
      await this.revokeSession(session.id);
      return undefined;
    }
    if (!redis && !this.sessionsById.has(session.id)) {
      return undefined;
    }
    return session;
  }

  private async getConfig() {
    if (!this.configPromise) {
      this.configPromise = (async () => {
        const tokenType = ((await getEnv("mcp_token_type")) || "memory").trim().toLowerCase();
        const accessTokenTtlSeconds = toPositiveInt(
          await getEnv("mcp_oauth_access_token_timeout"),
          DEFAULT_MCP_ACCESS_TOKEN_TTL_SECONDS,
        );
        const refreshTokenTtlSeconds = toPositiveInt(
          await getEnv("mcp_oauth_refresh_token_timeout"),
          30 * 24 * 60 * 60,
        );
        const authorizationCodeTtlSeconds = toPositiveInt(
          await getEnv("mcp_oauth_authorization_code_timeout"),
          5 * 60,
        );
        const accessTokenGraceSeconds = toPositiveInt(
          await getEnv("mcp_oauth_access_token_grace_seconds"),
          120,
        );
        const refreshTokenGraceSeconds = toPositiveInt(
          await getEnv("mcp_oauth_refresh_token_grace_seconds"),
          300,
        );
        return {
          mode: tokenType === "redis" ? "redis" : "memory",
          accessTokenTtlSeconds,
          refreshTokenTtlSeconds,
          accessTokenGraceSeconds,
          refreshTokenGraceSeconds,
          authorizationCodeTtlSeconds,
        } satisfies StoreConfig;
      })();
    }
    return await this.configPromise;
  }

  private async getRedisClient() {
    const config = await this.getConfig();
    if (config.mode !== "redis") {
      return undefined;
    }
    if (!this.redisPromise) {
      this.redisPromise = (async () => {
        const option: RedisConnectOptions = {
          hostname: (await getEnv("mcp_token_redis_hostname")) || "127.0.0.1",
          port: toPositiveInt(await getEnv("mcp_token_redis_port"), 6379),
          db: toPositiveInt(await getEnv("mcp_token_redis_db"), 0),
        };
        const username = (await getEnv("mcp_token_redis_username")) || "";
        const password = (await getEnv("mcp_token_redis_password")) || "";
        if (username) {
          option.username = username;
          option.password = password;
        }
        const {
          connect,
        } = await import("redis");
        return await connect(option);
      })();
    }
    return await this.redisPromise;
  }

  private async getJson<T>(
    redis: Redis,
    key: string,
  ) {
    const val = await redis.sendCommand("GET", [ key ]);
    if (!val) {
      return undefined;
    }
    return JSON.parse(String(val)) as T;
  }

  private async getString(
    redis: Redis,
    key: string,
  ) {
    const val = await redis.sendCommand("GET", [ key ]);
    if (!val) {
      return undefined;
    }
    return String(val);
  }

  private async setJson(
    redis: Redis,
    key: string,
    value: unknown,
    ttlSeconds?: number,
  ) {
    await this.setString(
      redis,
      key,
      JSON.stringify(value),
      ttlSeconds,
    );
  }

  private async setString(
    redis: Redis,
    key: string,
    value: string,
    ttlSeconds?: number,
  ) {
    if (ttlSeconds && ttlSeconds > 0) {
      await redis.sendCommand("SET", [ key, value, "EX", ttlSeconds.toString() ]);
      return;
    }
    await redis.sendCommand("SET", [ key, value ]);
  }

  private async del(
    redis: Redis,
    key: string,
  ) {
    await redis.sendCommand("DEL", [ key ]);
  }

  private clientKey(
    clientId: string,
  ) {
    return `mcp:oauth:client:${ clientId }`;
  }

  private authorizationCodeKey(
    code: string,
  ) {
    return `mcp:oauth:code:${ code }`;
  }

  private sessionKey(
    sessionId: string,
  ) {
    return `mcp:oauth:session:${ sessionId }`;
  }

  private accessTokenKey(
    accessToken: string,
  ) {
    return `mcp:oauth:access:${ accessToken }`;
  }

  private refreshTokenKey(
    refreshToken: string,
  ) {
    return `mcp:oauth:refresh:${ refreshToken }`;
  }

  private issueToken(
    prefix: string,
  ) {
    return `${ prefix }${ crypto.randomUUID().replaceAll("-", "") }${ crypto.randomUUID().replaceAll("-", "") }`;
  }
}

function sanitizeAuthModel(
  authModel: AuthModel,
) {
  const nextAuthModel = {
    ...authModel,
  };
  delete nextAuthModel.exp;
  delete nextAuthModel.iat;
  delete nextAuthModel.nbf;
  delete nextAuthModel.jti;
  delete nextAuthModel.iss;
  delete nextAuthModel.aud;
  delete nextAuthModel.sub;
  return nextAuthModel;
}

function toPositiveInt(
  value: string | undefined,
  fallback: number,
) {
  const num = Number(value);
  if (!Number.isFinite(num) || num < 0) {
    return fallback;
  }
  return Math.trunc(num);
}

/** 全局唯一的 oauth 存储（memory / redis 由配置决定），router 与 sso 共用 */
export const oauthStore = new McpOAuthStore();