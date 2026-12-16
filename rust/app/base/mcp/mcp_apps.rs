//! MCP Apps 呈现资源
//!
//! 外部呈现方向: 工具在定义里用 `_meta.ui.resourceUri` 声明 widget, host 通过
//! `resources/read` 取回 HTML, 在沙箱 iframe 里渲染, 数据仍然走工具结果本身。
//! 服务端因此只需要多声明一个 `resources` 能力, 不新造业务接口。
use rmcp::model::{MetaObject, ReadResourceResult, Resource, ResourceContents};
use serde_json::{Value, json};

/// widget 的 MIME 类型, 只有这个值 host 才当成 widget 源码
pub const UI_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// widget 运行时(ext-apps 浏览器包)的对外路径
pub const WIDGET_SCRIPT_PATH: &str = "/mcp/ui/ext-apps.js";

/// `graphql_execute` 结果可视化资源
pub const GRAPHQL_RESULT_URI: &str = "ui://rust/graphql-result";

/// 前端入口地址的环境变量
///
/// 配了就用 pc 里的 Vue 入口渲染(外壳只负责协议), 没配就用内置的零依赖 HTML
pub const WIDGET_ENTRY_ENV: &str = "mcp_widget_entry";

/// HTML 里待替换成对外基地址的占位符
const ORIGIN_PLACEHOLDER: &str = "__RUST_ORIGIN__";
/// 外壳 HTML 里待替换成前端入口地址的占位符
const ENTRY_PLACEHOLDER: &str = "__RUST_ENTRY__";
/// 外壳 HTML 里待替换成 CSP 域名白名单的占位符
const CSP_DOMAINS_PLACEHOLDER: &str = "__RUST_CSP_DOMAINS__";

const GRAPHQL_RESULT_HTML: &str = include_str!("ui/graphql_result.html");
const WIDGET_LOADER_HTML: &str = include_str!("ui/widget_loader.html");

/// 取自 `@modelcontextprotocol/ext-apps@1.7.5` 的 esm.sh `app-with-deps` 浏览器包,
/// 只裁掉末尾的 sourceMappingURL 注释, 避免浏览器多打一次 404
const EXT_APPS_SCRIPT: &str = include_str!("ui/ext-apps-1.7.5.mjs");

pub fn ext_apps_script() -> &'static str {
  EXT_APPS_SCRIPT
}

/// 前端入口地址
pub fn widget_entry() -> Option<String> {
  let value = std::env::var(WIDGET_ENTRY_ENV).ok()?;
  let value = value.trim().to_owned();
  if value.is_empty() {
    None
  } else {
    Some(value)
  }
}

/// 工具名 -> widget 资源 URI
///
/// 两个工具共用一个 widget: `graphql_execute` 出查询结果, `ui_render` 出 OpenUI
/// Lang 描述的界面, 由同一个前端入口按载荷形状分流。挂在这里不需要新增业务接口,
/// 也不会改变任何工具签名。
pub fn tool_resource_uri(tool_name: &str) -> Option<&'static str> {
  match tool_name {
    "graphql_execute" | "ui_render" => Some(GRAPHQL_RESULT_URI),
    _ => None,
  }
}

/// 工具定义和工具结果里的 `_meta`
pub fn tool_meta(tool_name: &str) -> Option<MetaObject> {
  tool_resource_uri(tool_name).map(|uri| meta_object(json!({
    "ui": {
      "resourceUri": uri,
    },
  })))
}

/// `resources/list` 返回的 UI 资源
///
/// widget 主要由工具元数据发现, 这里列出来只为调试和第三方 host 兜底
pub fn ui_resources() -> Vec<Resource> {
  let mut resource = Resource::new(GRAPHQL_RESULT_URI, "graphql_result");
  resource.title = Some("查询结果与界面".to_owned());
  resource.description = Some(
    "把 graphql_execute 的返回渲染成可筛选排序的表格, 或把 ui_render 的 OpenUI Lang 渲染成系统界面"
      .to_owned(),
  );
  resource.mime_type = Some(UI_MIME_TYPE.to_owned());
  vec![resource]
}

/// `resources/read` 返回的 UI 资源
///
/// `origin` 是对外基地址, 既写进 CSP 白名单, 也用来拼 widget 运行时的绝对地址
/// (iframe 是异源的, 相对路径指向 host 的沙箱代理而不是本服务)
pub fn read_ui_resource(
  uri: &str,
  origin: &str,
) -> Option<ReadResourceResult> {
  build_ui_resource(uri, origin, widget_entry().as_deref())
}

fn build_ui_resource(
  uri: &str,
  origin: &str,
  entry: Option<&str>,
) -> Option<ReadResourceResult> {
  let mut domains = vec![origin.to_owned()];

  let html = match uri {
    GRAPHQL_RESULT_URI => match entry {
      Some(entry) => {
        let entry = resolve_entry(entry, origin);
        if let Some(entry_origin) = entry_origin(&entry)
          && !domains.iter().any(|item| item == &entry_origin)
        {
          domains.push(entry_origin);
        }
        WIDGET_LOADER_HTML
          .replace(ORIGIN_PLACEHOLDER, origin)
          .replace(ENTRY_PLACEHOLDER, &entry)
          .replace(CSP_DOMAINS_PLACEHOLDER, &domains.join(" "))
      },
      None => GRAPHQL_RESULT_HTML.replace(ORIGIN_PLACEHOLDER, origin),
    },
    _ => return None,
  };

  let contents = ResourceContents::text(html, uri)
    .with_mime_type(UI_MIME_TYPE)
    .with_meta(resource_meta(&domains));
  Some(ReadResourceResult::new(vec![contents]))
}

/// 相对路径按对外基地址补全
///
/// iframe 的文档 origin 是 host 的沙箱代理, 相对路径不会指向本服务, 所以入口
/// 必须落成绝对地址
fn resolve_entry(
  entry: &str,
  origin: &str,
) -> String {
  if entry.starts_with("http://") || entry.starts_with("https://") {
    return entry.to_owned();
  }
  let path = entry.trim_start_matches('/');
  format!("{origin}/{path}")
}

/// 取 `scheme://host[:port]`, 用于补 CSP 白名单
fn entry_origin(url: &str) -> Option<String> {
  let (scheme, rest) = url.split_once("://")?;
  let host = rest.split('/').next()?;
  if scheme.is_empty() || host.is_empty() {
    return None;
  }
  Some(format!("{scheme}://{host}"))
}

/// UI 资源的 `_meta.ui`
///
/// `csp.resourceDomains` 决定 widget 能加载哪些外部脚本; 前端入口可能落在另一个
/// origin(本地 dev server), 所以按实际情况追加。同源的 websocket 也一并放行,
/// 否则 dev 模式的 HMR 连接会在控制台刷错误
fn resource_meta(domains: &[String]) -> MetaObject {
  let mut list = Vec::with_capacity(domains.len() * 2);
  for domain in domains {
    list.push(Value::String(domain.clone()));
    if let Some(rest) = domain.strip_prefix("http://") {
      list.push(Value::String(format!("ws://{rest}")));
    } else if let Some(rest) = domain.strip_prefix("https://") {
      list.push(Value::String(format!("wss://{rest}")));
    }
  }
  let list = Value::Array(list);
  meta_object(json!({
    "ui": {
      "csp": {
        "resourceDomains": list.clone(),
        "connectDomains": list,
      },
      "prefersBorder": false,
    },
  }))
}

fn meta_object(value: Value) -> MetaObject {
  match value {
    Value::Object(map) => MetaObject(map),
    _ => MetaObject::new(),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn read_text(
    uri: &str,
    origin: &str,
    entry: Option<&str>,
  ) -> (String, Value) {
    let result = build_ui_resource(uri, origin, entry).expect("html");
    let contents = result.contents.first().expect("contents");
    let value = serde_json::to_value(contents).expect("json");
    let ResourceContents::TextResourceContents { text, mime_type, .. } = contents else {
      panic!("expected text contents");
    };
    assert_eq!(mime_type.as_deref(), Some(UI_MIME_TYPE));
    (text.clone(), value)
  }

  #[test]
  fn graphql_execute_has_widget() {
    assert_eq!(tool_resource_uri("graphql_execute"), Some(GRAPHQL_RESULT_URI));
    assert_eq!(tool_resource_uri("ui_render"), Some(GRAPHQL_RESULT_URI));
    assert!(tool_resource_uri("schema_search").is_none());
    let meta = tool_meta("graphql_execute").expect("meta");
    assert_eq!(
      meta.0.get("ui").and_then(|ui| ui.get("resourceUri")).and_then(|uri| uri.as_str()),
      Some(GRAPHQL_RESULT_URI)
    );
  }

  #[test]
  fn unknown_uri_is_none() {
    assert!(build_ui_resource("ui://rust/nope", "https://rust.example.com", None).is_none());
  }

  /// 线上格式必须正好是 spec 要求的 `_meta.ui.resourceUri`, 别名写错 host 就不认
  #[test]
  fn tool_meta_wire_format() {
    let meta = tool_meta("graphql_execute").expect("meta");
    assert_eq!(
      Value::Object(meta.0),
      json!({ "ui": { "resourceUri": GRAPHQL_RESULT_URI } })
    );
  }

  /// 内置 HTML: 注入对外基地址, CSP 只放行本服务
  #[test]
  fn builtin_widget_replaces_origin() {
    let (text, value) = read_text(GRAPHQL_RESULT_URI, "https://rust.example.com", None);
    assert!(text.contains(r#"const ORIGIN = "https://rust.example.com";"#));
    assert!(text.contains(r#""/mcp/ui/ext-apps.js""#));
    assert!(!text.contains(ORIGIN_PLACEHOLDER));
    assert_eq!(value["mimeType"], json!(UI_MIME_TYPE));
    assert_eq!(value["uri"], json!(GRAPHQL_RESULT_URI));
    assert_eq!(
      value["_meta"]["ui"]["csp"]["resourceDomains"],
      json!(["https://rust.example.com", "wss://rust.example.com"])
    );
  }

  /// 配了入口就走外壳, CSP 要同时放行本服务和入口 origin
  #[test]
  fn loader_widget_allows_entry_origin() {
    let (text, value) = read_text(
      GRAPHQL_RESULT_URI,
      "http://localhost:4001",
      Some("http://localhost:4000/src/widget/main.ts"),
    );
    assert!(text.contains(r#""http://localhost:4000/src/widget/main.ts""#));
    assert!(text.contains(r#"const ORIGIN = "http://localhost:4001";"#));
    assert!(!text.contains(ENTRY_PLACEHOLDER));
    assert!(!text.contains(CSP_DOMAINS_PLACEHOLDER));
    assert_eq!(
      value["_meta"]["ui"]["csp"]["resourceDomains"],
      json!([
        "http://localhost:4001",
        "ws://localhost:4001",
        "http://localhost:4000",
        "ws://localhost:4000",
      ])
    );
  }

  /// 相对入口按对外基地址补全, 不额外放开域名
  #[test]
  fn relative_entry_uses_public_origin() {
    let (text, value) = read_text(GRAPHQL_RESULT_URI, "https://rust.example.com", Some("/widget/main.js"));
    assert!(text.contains(r#""https://rust.example.com/widget/main.js""#));
    assert_eq!(
      value["_meta"]["ui"]["csp"]["resourceDomains"],
      json!(["https://rust.example.com", "wss://rust.example.com"])
    );
  }
}
