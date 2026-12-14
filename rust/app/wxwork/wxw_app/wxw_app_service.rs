use color_eyre::eyre::Result;
use poem::{IntoResponse, Response, http::StatusCode};
use serde::Deserialize;
use tracing::{error, info};

use generated::base::tenant::tenant_model::TenantId;
use generated::common::context::{
  get_req_id,
  Options,
};
use generated::wxwork::wxw_app::wxw_app_dao::find_one_ok_wxw_app;
use generated::wxwork::wxw_app::wxw_app_model::{
  WxwAppModel,
  WxwAppSearch,
};
use generated::wxwork::wxw_oa_approval_detail::wxw_oa_approval_detail_model::WxwOaApprovalDetailInput;

use super::wxw_app_model::NotifyQuery;

use crate::wxwork::wxw_oa_approval_detail::wxw_oa_approval_detail_service::{
  parse_approval_apply_time,
  upsert_wxw_oa_approval_detail,
};

#[derive(Debug, Default, Deserialize)]
#[serde(rename = "xml")]
#[allow(dead_code)]
struct WxworkAppNotifyEnvelopeXml {
  #[serde(rename = "ToUserName", default)]
  to_user_name: String,
  #[serde(rename = "AgentID", default)]
  agent_id: String,
  #[serde(rename = "Encrypt", default)]
  encrypt: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename = "xml")]
#[allow(dead_code)]
struct WxworkAppNotifyXml {
  #[serde(rename = "MsgType", default)]
  msg_type: String,
  #[serde(rename = "Event", default)]
  event: String,
  #[serde(rename = "ApprovalInfo", default)]
  approval_info: Option<WxworkApprovalInfo>,
}

#[derive(Debug, Default, Deserialize)]
struct WxworkApprovalInfo {
  #[serde(rename = "SpNo", default)]
  sp_no: String,
  #[serde(rename = "SpName", default)]
  sp_name: String,
  #[serde(rename = "SpStatus", default)]
  sp_status: String,
  #[serde(rename = "TemplateId", default)]
  template_id: String,
  #[serde(rename = "ApplyTime", default)]
  apply_time: String,
  #[serde(rename = "Applyer", default)]
  applyer: Option<WxworkApprovalUserObj>,
  #[serde(rename = "BatchApplyer", default)]
  batch_applyer: Option<WxworkApprovalUserObj>,
}

#[derive(Debug, Default, Deserialize, Clone)]
struct WxworkApprovalUserObj {
  #[serde(rename = "UserId", default)]
  user_id: String,
}

fn parse_applyer_userid(value: Option<&WxworkApprovalUserObj>) -> String {
  value.map(|item| item.user_id.clone()).unwrap_or_default()
}

/// 企业微信应用回调通知
pub async fn wxwork_app_notify_get(
  notify_query: NotifyQuery,
  options: Option<Options>,
) -> Result<Response> {
  
  let NotifyQuery {
    msg_signature: _,
    timestamp: _,
    nonce: _,
    echostr,
    lbl,
  } = notify_query;
  
  let wxw_app_model = find_one_ok_wxw_app(
    Some(WxwAppSearch {
      lbl: Some(lbl),
      is_enabled: Some(vec![1]),
      ..Default::default()
    }),
    None,
    options,
  ).await?;
  
  let notify_token = wxw_app_model.notify_token;
  let notify_aeskey = wxw_app_model.notify_aeskey;
  
  let agent = wecom_crypto::Agent::new(
    notify_token.as_str(),
    notify_aeskey.as_str(),
  );
  let dec = agent.decrypt(echostr.as_str());
  let dec = match dec {
    Ok(d) => d,
    Err(e) => {
      error!("wxwork_app_notify_get: {e:#?}");
      return Ok(
        Response::builder()
          .status(StatusCode::INTERNAL_SERVER_ERROR)
          .body(e.to_string())
          .into_response()
      );
    }
  };

  let str = dec.text;

  Ok(
    Response::builder()
      .status(StatusCode::OK)
      .body(str)
      .into_response()
  )
}

/// 企业微信应用回调通知 POST
pub async fn wxwork_app_notify_post(
  notify_query: NotifyQuery,
  body: String,
  options: Option<Options>,
) -> Result<Response> {
  
  info!("wxwork_app_notify_post: notify_query: {notify_query:?}, body: {body:?}");
  
  let NotifyQuery {
    msg_signature: _,
    timestamp: _,
    nonce: _,
    echostr: _,
    lbl,
  } = notify_query;

  let notify_body: WxworkAppNotifyEnvelopeXml = match serde_xml_rs::from_str(body.trim()) {
    Ok(item) => item,
    Err(e) => {
      error!("wxwork_app_notify_post body xml parse: {e:#?}");
      return Ok(
        Response::builder()
          .status(StatusCode::BAD_REQUEST)
          .body(e.to_string())
          .into_response(),
      );
    }
  };

  // let corpid = notify_body.to_user_name.trim().to_string();
  // let agentid = notify_body.agent_id.trim().to_string();
  let encrypt = notify_body.encrypt.trim().to_string();
  
  let wxw_app_model = find_one_ok_wxw_app(
    Some(WxwAppSearch {
      lbl: Some(lbl),
      is_enabled: Some(vec![1]),
      ..Default::default()
    }),
    None,
    options,
  ).await?;

  let notify_token = wxw_app_model.notify_token.clone();
  let notify_aeskey = wxw_app_model.notify_aeskey.clone();

  let agent = wecom_crypto::Agent::new(
    notify_token.as_str(),
    notify_aeskey.as_str(),
  );
  let dec = agent.decrypt(encrypt.as_str());
  let dec = match dec {
    Ok(d) => d,
    Err(e) => {
      error!("wxwork_app_notify_post decrypt: {e:#?}");
      return Ok(
        Response::builder()
          .status(StatusCode::INTERNAL_SERVER_ERROR)
          .body(e.to_string())
          .into_response(),
      );
    }
  };

  let decrypted_xml = dec.text;
  info!("wxwork_app_notify_post: decrypted_xml: {decrypted_xml}");

  let notify_xml: WxworkAppNotifyXml = match serde_xml_rs::from_str(&decrypted_xml) {
    Ok(item) => item,
    Err(e) => {
      error!("wxwork_app_notify_post xml parse: {e:#?}");
      return Ok(
        Response::builder()
          .status(StatusCode::BAD_REQUEST)
          .body(e.to_string())
          .into_response(),
      );
    }
  };
  
  info!("wxwork_app_notify_post: notify_xml: {notify_xml:?}");

  if notify_xml.event.eq_ignore_ascii_case("sys_approval_change") {
    
    info!("wxwork_app_notify_post: sys_approval_change event received");
    
    let Some(approval_info) = notify_xml.approval_info else {
      error!("wxwork_app_notify_post: sys_approval_change without ApprovalInfo");
      return Ok(
        Response::builder()
          .status(StatusCode::OK)
          .body("success")
          .into_response(),
      );
    };
  
    let sp_no = approval_info.sp_no.trim().to_string();

    if let Err(err) = handle_approval_change(
      &approval_info,
      decrypted_xml.as_str(),
      &wxw_app_model,
      options,
    ).await {
      // 这里必须打全链路原因: 直接 `?` 出去会被 resful_scope 折成空 body 的 500,
      // 日志里只剩一行 `Response { status: 500, headers: {} }`, 无从排查
      error!(
        "{req_id} wxwork_app_notify_post: 处理审批回调失败 sp_no={sp_no}: {err:?}",
        req_id = get_req_id(),
      );
      return Err(err);
    }
  }
  
  Ok(
    Response::builder()
      .status(StatusCode::OK)
      .body("success")
      .into_response(),
  )
}

/// 处理一次 `sys_approval_change` 回调: 先按 sp_no 幂等落审批详情, 再分发到业务单据
async fn handle_approval_change(
  approval_info: &WxworkApprovalInfo,
  decrypted_xml: &str,
  wxw_app_model: &WxwAppModel,
  options: Option<Options>,
) -> Result<()> {
  let sp_no = approval_info.sp_no.trim().to_string();
  let sp_name = approval_info.sp_name.trim().to_string();
  let sp_status = approval_info.sp_status.trim().parse::<u8>().unwrap_or_default();
  let template_id = approval_info.template_id.trim().to_string();
  let apply_time = parse_approval_apply_time(&approval_info.apply_time);
  let applyer_userid = parse_applyer_userid(approval_info.applyer.as_ref());
  let batch_applyer_userid = parse_applyer_userid(approval_info.batch_applyer.as_ref());

  let input = WxwOaApprovalDetailInput {
    id: None,
    tenant_id: Some(wxw_app_model.tenant_id),
    sp_no: Some(sp_no.clone()),
    sp_name: Some(sp_name.clone()),
    sp_status: Some(sp_status),
    sp_status_lbl: Some(sp_status.to_string()),
    template_id: Some(template_id.clone()),
    apply_time,
    apply_time_lbl: apply_time.map(|item| item.format("%Y-%m-%d %H:%M:%S").to_string()),
    apply_time_save_null: None,
    applyer_userid: Some(applyer_userid.clone()),
    batch_applyer_userid: Some(batch_applyer_userid.clone()),
    raw_data: Some(decrypted_xml.to_string()),
    org_id: Some(wxw_app_model.org_id),
    org_id_lbl: Some(wxw_app_model.org_id_lbl.clone()),
  };

  // 同一 sp_no 可能已有(提交时落的)记录, 也可能被回调先建出来,
  // 统一走幂等写入, 不再在这里判重复/直接 update 失败
  upsert_wxw_oa_approval_detail(
    input,
    options,
  ).await?;

  sys_approval_change_callback(
    sp_no.as_str(),
    sp_status,
    template_id.as_str(),
    Some(wxw_app_model.tenant_id),
    options,
  ).await
}

/// 基础分支的审批状态回写钩子。
///
/// 业务分支(如 pms)在这里按 `template_id` 反查业务类型并回写自己的单据;
/// 基础分支没有任何业务单据, 只负责把回调事件落进 `wxw_oa_approval_detail`。
///
/// 回调请求没有登录态, 生成的查询不会自动带租户条件, 所以 `tenant_id` 必须由调用方
/// 显式传入, 避免不同租户的同一 `sp_no` 互相串改。
pub async fn sys_approval_change_callback(
  sp_no: &str,
  _sp_status: u8,
  _template_id: &str,
  _tenant_id: Option<TenantId>,
  _options: Option<Options>,
) -> Result<()> {
  let sp_no = sp_no.trim();
  if sp_no.is_empty() {
    return Ok(());
  }

  Ok(())
}
