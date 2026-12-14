use chrono::{Local, NaiveDateTime};
use color_eyre::eyre::Result;
use tracing::{info, warn};

use generated::common::context::{
  get_req_id,
  Options,
  UniqueType,
};
use generated::wxwork::wxw_oa_approval_detail::wxw_oa_approval_detail_dao::{
  create_wxw_oa_approval_detail,
  find_all_wxw_oa_approval_detail,
  update_by_id_wxw_oa_approval_detail,
};
use generated::wxwork::wxw_oa_approval_detail::wxw_oa_approval_detail_model::{
  WxwOaApprovalDetailId,
  WxwOaApprovalDetailInput,
  WxwOaApprovalDetailSearch,
};

/// 企微回调里的审批提交时间(秒级时间戳)转本地墙钟时间。
///
/// 提交路径写入的是 `get_now()`(本地墙钟), 回调必须对齐;
/// 直接取 `naive_utc()` 在东八区会整体早 8 小时。
pub fn parse_approval_apply_time(value: &str) -> Option<NaiveDateTime> {
  let ts = value.trim().parse::<i64>().ok()?;
  chrono::DateTime::from_timestamp(ts, 0).map(|dt| dt.with_timezone(&Local).naive_local())
}

/// 唯一冲突时按更新处理(而不是报错)的 options。
///
/// 审批详情表在数据库层没有唯一索引, 历史上同一 `sp_no` 会存在多条(提交与回调并发插入);
/// 默认的 `Throw` 会让回调因为「审批申请详情 重复」直接 500。
///
/// 注意不能用 `Ignore`: 生成的 `update_by_id_*` 在 Ignore 下查到同唯一键的其它记录会
/// **直接返回 id 而不执行 update**, 状态就写不进去了; `Update` 才会继续落库。
fn options_unique_update(options: Option<Options>) -> Option<Options> {
  Some(
    Options::from(options)
      .set_unique_type(UniqueType::Update)
  )
}

/// 迟到的「审批中」回调不能把已到终态的单据改回去。
fn is_status_backward(current: u8, incoming: Option<u8>) -> bool {
  let Some(incoming) = incoming else {
    return false;
  };
  matches!(current, 2 | 3 | 4 | 6 | 10) && incoming == 1
}

/// 幂等写入企微审批详情。
///
/// 企微审批详情有两条写入链路:
/// - 提交审批后落表单快照(`raw_data` 是提交表单 JSON);
/// - 企微 `sys_approval_change` 回调按 `sp_no` 回写状态(`raw_data` 是回调 XML)。
///
/// 企微的回调可能先于提交事务提交, 因此同一 `sp_no` 在库里会留下两条记录。
/// 这里统一按 `sp_no` 处理: 没有记录才新建; 已有记录则逐条回写状态,
/// 且不覆盖 `raw_data`, 避免提交时的表单快照被回调 XML 冲掉。
pub async fn upsert_wxw_oa_approval_detail(
  input: WxwOaApprovalDetailInput,
  options: Option<Options>,
) -> Result<WxwOaApprovalDetailId> {
  let req_id = get_req_id();

  let sp_no = input.sp_no.clone().unwrap_or_default();
  let search = WxwOaApprovalDetailSearch {
    tenant_id: input.tenant_id,
    sp_no: Some(sp_no.clone()),
    ..Default::default()
  };

  let models = find_all_wxw_oa_approval_detail(
    search.into(),
    None,
    None,
    options_unique_update(options),
  ).await?;

  if models.is_empty() {
    let input = WxwOaApprovalDetailInput {
      id: None,
      ..input
    };
    return create_wxw_oa_approval_detail(
      input,
      options_unique_update(options),
    ).await;
  }

  if models.len() > 1 {
    warn!(
      "{req_id} 审批详情 sp_no={sp_no} 存在 {} 条重复记录, 全部按 sp_no 回写",
      models.len()
    );
  }

  let mut ids = Vec::with_capacity(models.len());
  for model in models {
    if is_status_backward(model.sp_status, input.sp_status) {
      info!(
        "{req_id} 审批详情 sp_no={sp_no} 已是终态 {}, 忽略迟到的审批中回调",
        model.sp_status
      );
      ids.push(model.id);
      continue;
    }

    let patch = WxwOaApprovalDetailInput {
      id: Some(model.id),
      raw_data: None,
      ..input.clone()
    };

    update_by_id_wxw_oa_approval_detail(
      model.id,
      patch,
      options_unique_update(options),
    ).await?;

    ids.push(model.id);
  }

  Ok(ids[0])
}

#[cfg(test)]
mod tests {
  use chrono::{
    Local,
    Offset,
    TimeDelta,
    TimeZone,
  };

  use generated::common::context::naive_local_timestamp;

  use super::{
    is_status_backward,
    parse_approval_apply_time,
  };

  #[test]
  fn parse_apply_time_uses_local_wall_clock() {
    // 2026-12-11 12:21:06 +08:00
    let ts = 1796962866i64;
    let utc = chrono::DateTime::from_timestamp(ts, 0)
      .unwrap()
      .naive_utc();
    let offset = Local.offset_from_utc_datetime(&utc).fix().local_minus_utc();

    let value = parse_approval_apply_time(&ts.to_string()).unwrap();
    // 本地墙钟 = UTC 墙钟 + 时区偏移, 不是 UTC 墙钟
    assert_eq!(value, utc + TimeDelta::seconds(offset as i64));
    assert_eq!(naive_local_timestamp(value), ts);
  }

  #[test]
  fn parse_apply_time_returns_none_on_invalid() {
    assert!(parse_approval_apply_time("").is_none());
    assert!(parse_approval_apply_time("not-a-timestamp").is_none());
  }

  #[test]
  fn late_pending_callback_does_not_regress_terminal_status() {
    for terminal in [2u8, 3, 4, 6, 10] {
      assert!(is_status_backward(terminal, Some(1)));
    }
    assert!(!is_status_backward(1, Some(1)));
    assert!(!is_status_backward(1, Some(2)));
    assert!(!is_status_backward(2, Some(3)));
    assert!(!is_status_backward(2, None));
  }
}
