use color_eyre::eyre::{Result, eyre};
use std::sync::LazyLock;

use sha2::Digest;

use jsonwebtoken::{
  Algorithm,
  DecodingKey,
  EncodingKey,
  Header,
  Validation,
  decode,
  encode,
};

use super::auth_model::{AuthModel, SECRET_KEY};

use base64::{engine::general_purpose, Engine};

use crate::common::exceptions::service_exception::ServiceException;

static JWT_ENCODING_KEY: LazyLock<EncodingKey> =
  LazyLock::new(|| EncodingKey::from_secret(SECRET_KEY.as_bytes()).expect("server_secret_key 不能为空"));

static JWT_DECODING_KEY: LazyLock<DecodingKey> =
  LazyLock::new(|| DecodingKey::from_secret(SECRET_KEY.as_bytes()).expect("server_secret_key 不能为空"));

static JWT_VALIDATION: LazyLock<Validation> = LazyLock::new(|| {
  let mut validation = Validation::new(Algorithm::HS256);
  validation.validate_exp = false;
  validation
});

fn strip_bearer_prefix(token: &str) -> &str {
  let token = token.trim();
  let Some((scheme, rest)) = token.split_once(char::is_whitespace) else {
    return token;
  };
  if scheme.eq_ignore_ascii_case("Bearer") {
    return rest.trim();
  }
  token
}

pub fn get_auth_model_by_token(
  token: impl AsRef<str>,
) -> Result<AuthModel> {
  let token = strip_bearer_prefix(token.as_ref());
  let token = token.trim();
  if token.starts_with("mcp_at_") || token.starts_with("mcp_rt_") {
    return Err(eyre!(ServiceException {
      message: format!("token解析失败: oauth token 无效或已过期: {token}"),
      ..Default::default()
    }));
  }
  let decoded = decode::<AuthModel>(
    token,
    &JWT_DECODING_KEY,
    &JWT_VALIDATION,
  ).map_err(|e| eyre!(ServiceException {
    message: format!("token解析失败: {e}: {token}"),
    ..Default::default()
  }))?;
  let auth_model = decoded.claims;
  Ok(auth_model)
}

pub fn get_token_by_auth_model(
  auth_model: &AuthModel,
)-> Result<String> {
  if auth_model.exp <= 0 {
    return Err(eyre!("token过期时间不能为空"));
  }
  Ok(encode(
    &Header::default(),
    auth_model,
    &JWT_ENCODING_KEY,
  )?)
}

pub fn get_password(str: String) -> Result<String> {
  let secret = SECRET_KEY.as_str();
  let str = {
    let mut hasher = sha2::Sha256::new();
    hasher.update(str.to_string() + secret);
    let result = hasher.finalize();
    general_purpose::STANDARD.encode(result)
  };
  let str = {
    let mut hasher = sha2::Sha256::new();
    hasher.update(str);
    let result = hasher.finalize();
    general_purpose::STANDARD.encode(result)
  };
  let str = utf8_slice::slice(&str, 0, 43);
  Ok(str.into())
}



#[cfg(test)]
mod test {
  
  use jsonwebtoken::{
    DecodingKey,
    EncodingKey,
    Header,
    Validation,
    decode,
    encode,
  };

  use crate::common::auth::auth_dao::get_auth_model_by_token;

  use crate::common::auth::auth_model::AuthModel;
  use super::{get_password, get_token_by_auth_model};
  
  #[derive(serde::Deserialize, serde::Serialize)]
  struct Claims {
    id: String,
    wx_usr_id: Option<String>,
    exp: i64,
  }
  
  #[test]
  fn test_jwt() {
    let encoding_key = EncodingKey::from_secret(b"38e52379-9e94-467c-8e63-17ad318fc845").unwrap();
    let decoding_key = DecodingKey::from_secret(b"38e52379-9e94-467c-8e63-17ad318fc845").unwrap();
    let validation = Validation {
      validate_exp: false,
      ..Default::default()
    };

    // let token: &str = "eyJhbGciOiJIUzI1NiJ9.eyJpZCI6IjlMbW5xaExJVHpLc2tGTy9sY1hScUEiLCJkZXB0X2lkIjoiUi9WSFcwa3pSeEs5dEc4bUlITWRiUSIsImxhbmciOiJ6aC1jbiIsImV4cCI6MTY4MDYyNTA5N30.BDbu_mJXsECJnnRiOmf10fEniE8RZ0E_77lZYXL5X8Q";
    let token2 = encode(
      &Header::default(),
      &Claims {
        id: "9LmnqhLITzKskFO/lcXRqA".to_owned(),
        wx_usr_id: None,
        exp: 1680625097,
      },
      &encoding_key,
    ).unwrap();

    let _claims = decode::<Claims>(
      &token2,
      &decoding_key,
      &validation,
    ).unwrap().claims;

    // Claims { id: "9LmnqhLITzKskFO/lcXRqA", wx_usr_id: None, exp: 1680625097 }
    // println!("{:?}", claims);
  }

  #[test]
  fn test_lowercase_bearer_scheme() {
    let auth_model = AuthModel {
      exp: 2_000_000_000,
      ..Default::default()
    };

    let token = get_token_by_auth_model(&auth_model).unwrap();
    let round_trip = get_auth_model_by_token(format!("bearer {token}")).unwrap();

    assert_eq!(round_trip.id, auth_model.id);
    assert_eq!(round_trip.tenant_id, auth_model.tenant_id);
    assert_eq!(round_trip.exp, auth_model.exp);
  }
  
  #[test]
  fn test_jwt_lbl_round_trip_and_legacy_compatibility() {
    let auth_model = AuthModel {
      exp: 2_000_000_000,
      lbl: Some("张三".into()),
      username: Some("zhangsan".into()),
      ..Default::default()
    };

    let token = get_token_by_auth_model(&auth_model).unwrap();
    let round_trip = get_auth_model_by_token(&token).unwrap();
    assert_eq!(round_trip.lbl, auth_model.lbl);
    assert_eq!(round_trip.username, auth_model.username);

    // 历史 token 没有 lbl 字段, 仍能正常解析
    let legacy_claims = serde_json::json!({
      "id": auth_model.id,
      "tenant_id": auth_model.tenant_id,
      "exp": auth_model.exp,
    });
    let legacy_token = encode(
      &Header::default(),
      &legacy_claims,
      &*super::JWT_ENCODING_KEY,
    ).unwrap();
    let legacy_auth_model = get_auth_model_by_token(&legacy_token).unwrap();
    assert_eq!(legacy_auth_model.lbl, None);
    assert_eq!(legacy_auth_model.username, None);
  }

  #[test]
  fn test_get_password() {
    let str = get_password("a".to_string()).unwrap();
    assert!(str == "RoZMvtNCRmGuZCdQ2FoRdhfYFQ0GBNu/JDaKdRx5o7A");
  }
  
  #[test]
  fn test_get_auth_model_by_token() {
    let test_authorization = "Bearer eyJhbGciOiJIUzI1NiJ9.eyJpZCI6IjlMbW5xaExJVHpLc2tGTy9sY1hScUEiLCJkZXB0X2lkIjoiUi9WSFcwa3pSeEs5dEc4bUlITWRiUSIsImxhbmciOiJ6aC1jbiIsImV4cCI6MTY4MTAwMDE5OX0.V3LQksf-D50OzvlFO5r-xZ-FwFxah-tSvJ0abN6Vl0E";
    let _auth_model = get_auth_model_by_token(test_authorization);
    // println!("{:?}", auth_model);
  }
  
}
