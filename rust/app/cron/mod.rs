pub mod cron_job;
pub mod job;

/// 定时任务执行 span, 日志层据此静默 info/debug/trace
pub const CRON_QUIET_LOG_SPAN: &str = "cron_quiet_log";

/// 创建定时任务执行 span
pub fn cron_quiet_log_span() -> tracing::Span {
  tracing::info_span!(CRON_QUIET_LOG_SPAN)
}
