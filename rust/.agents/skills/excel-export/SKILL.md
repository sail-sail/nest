---
name: excel-export
description: 列表或单据模板导出 Excel 时使用；同时覆盖浏览器下载与 MCP 可发现的 OAI 接口
---

# Excel 导出

实现前确认 `{mod}`、`{table}`、搜索类型、模板字段和模板形态（列表模板 / 单据模板）。

## 固定约定

- 手写代码放 `app/{mod}/{table}/`，不绕过 generated 查询服务
- 模板放同一目录，`rust-embed` 的 folder 写 `{mod}/{table}/`
- 浏览器下载走 RESTful 附件接口：`/api/{mod}/export_excel_{table}`
- MCP / AI 调用走 OAI JSON 接口：`/api/oai/{mod}/{table}/export-excel`
- 导出必须显式设置 `is_result_limit: false`
- 文件响应只保留 RESTful；OAI 不直接吐二进制，返回 `R<Option<T>>` JSON，里面放 base64 内容

## 模板上下文

- **列表模板**：根上下文用 `{ "{table}_models": models }`，模板里 `{{#each {table}_models}}`
- **单据模板**（表头 + 明细行）：根上下文平铺表头字段，明细数组用业务字段名（如 `quotation_item`），不能用 `{table}_models`
- 所有 `_lbl` 字段传显示值而不是 ID；日期传格式化字符串；金额/数量保证是数字
- 人民币大写等派生字段由后端算好写入上下文，例如 `total_amount_upper`
- 顶层备注与明细备注同名（如 `rem`）时，确保根上下文有单据级备注
- `{{#each}}` 跨表头行和明细行时，xlsx-handlebars 会把后续行多下移 1 行；在循环结束的同一单元格里追加 `{{row_offset_reset}}{{row_offset_plus (sub (len items) 1)}}` 修正偏移

## 前端

对应表配置开启，并按现有 codegen 流程重新生成：

```ts
opts: {
  isUniPage: {
    list_page: {
      is_export_excel: true,
    },
  },
}
```

生成器已处理登录态、租户、`uni.downloadFile`、状态检查和 `uni.openDocument`，不要另写下载 URL。

PC 单据打印可直接拼接 RESTful 地址（含 `authorization` 查询参数）后用 `window.open` 下载。

## 后端

在现有 `{table}_model.rs`、`{table}_service.rs`、`{table}_resful.rs`、`{table}_router.rs` 中追加逻辑；模板命名为 `export_excel_{table}.xlsx`，新模块同时更新 `mod.rs`。

需要 MCP 发现时，再新增模块级 `app/{mod}/{mod}_oai.rs`（如 `scrm/scrm_oai.rs`），不要在 `#[oai]` 上混挂原生 `#[handler]`。

### Model

```rust
#[derive(Debug, serde::Deserialize)]
pub struct ExportExcel{Table}Query {
  pub id: Option<{Table}Id>,
  pub search: Option<String>,
  pub page: Option<String>,
  pub sort: Option<String>,
}

#[derive(rust_embed::Embed)]
#[folder = "{mod}/{table}/"]
#[include = "export_excel_{table}.xlsx"]
pub struct ExportExcel{Table}Asset;
```

### Service

```rust
pub async fn export_excel_{table}(
  query: ExportExcel{Table}Query,
  options: Option<Options>,
) -> Result<(Vec<u8>, String)> {
  let models = find_all_{table}(
    search,
    Some(PageInput {
      is_result_limit: Some(false),
      ..page.unwrap_or_default()
    }),
    sort,
    options,
  ).await?;

  let template_name = "export_excel_{table}.xlsx";
  let template = ExportExcel{Table}Asset::get(template_name)
    .ok_or_else(|| {
      error!(template_name, "excel 模板不存在");
      eyre!("导出失败，请检查模板配置")
    })?;

  // 列表模板用 {table}_models；单据模板见上文「模板上下文」
  let buf = xlsx_handlebars::render_template(
    template.data.into_owned(),
    &serde_json::json!({ "{table}_models": models }),
  ).map_err(|err| {
    error!(template_name, error = %err, "excel 模板渲染失败");
    eyre!("导出失败，请稍后重试")
  })?;

  Ok((buf, "{Table}.xlsx".to_string()))
}
```

查询必须调用 generated service，保留权限、租户和数据过滤；底层异常只记录日志。

### Resful

- `search`、`page`、`sort` 无效 JSON 返回 400
- 读取、查询或渲染失败返回安全提示
- 文件响应：

```rust
Response::builder()
  .header("Content-Type", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
  .header(
    "Content-Disposition",
    format!("attachment; filename=\"{}\"", urlencoding::encode(&filename)),
  )
  .body(buf)
```

### Router

```rust
#[handler]
pub async fn export_excel_{table}(
  req: &Request,
  Query(query): Query<ExportExcel{Table}Query>,
) -> Result<Response> {
  Ctx::resful_builder(Some(req))
    .with_auth()?
    .build()
    .resful_scope({
      {table}_resful::export_excel_{table}(query, None)
    })
    .await
}
```

在 `app/lib.rs::register_routes` 注册：

```rust
app = app.at(
  "/api/{mod}/export_excel_{table}",
  get({mod}::{table}::{table}_router::export_excel_{table}),
);
```

### OAI（MCP 可发现）

OAI 接口返回 JSON，不直接返回附件。DTO 用 base64 承载文件内容：

```rust
use base64::Engine;
use poem_openapi::Object;
use poem_openapi::OpenApi;
use poem_openapi::OpenApiService;
use poem_openapi::param::{Header, Query};
use poem_openapi::payload::{Json, Response as OaiResponse};

use crate::base::oai::types::{OaiAuth, R, scope_auth};

pub struct {Mod}Api;

#[derive(Object, Debug)]
struct ExportExcel{Table}Data {
  /// 建议保存的文件名
  filename: String,
  /// Excel 文件内容的 base64 编码
  content_base64: String,
  /// 文件 MIME 类型
  content_type: String,
}

#[OpenApi]
impl {Mod}Api {
  /// 导出 {表注释} Excel
  #[oai(path = "/{table}/export-excel", method = "get")]
  async fn export_excel_{table}(
    &self,
    #[oai(name = "Authorization")] auth: Header<Option<String>>,
    #[oai(name = "TenantId")] tenant: Header<Option<String>>,
    id: Query<Option<String>>,
    search: Query<Option<String>>,
    page: Query<Option<String>>,
    sort: Query<Option<String>>,
  ) -> OaiResponse<Json<R<Option<ExportExcel{Table}Data>>>> {
    let query = ExportExcel{Table}Query {
      id: id.0.filter(|value| !value.is_empty()).map({Table}Id::from),
      search: search.0,
      page: page.0,
      sort: sort.0,
    };

    scope_auth(
      OaiAuth::new(auth.0, tenant.0),
      async move {
        let (buf, filename) = {table}_service::export_excel_{table}(query, None).await?;
        Ok(ExportExcel{Table}Data {
          filename,
          content_base64: base64::engine::general_purpose::STANDARD.encode(&buf),
          content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_owned(),
        })
      },
    ).await.into_json()
  }
}

pub fn service() -> OpenApiService<{Mod}Api, ()> {
  OpenApiService::new({Mod}Api, "pms-{mod}", "1.0")
}
```

注册必须两处，缺第二处 MCP 搜不到：

```rust
// app/lib.rs::register_oai_routes
app = app.nest(
  "/api/oai/{mod}",
  {mod}::{mod}_oai::service(),
);

// app/lib.rs::oai_modules
base::oai::OaiModule::new(
  "{mod}",
  {mod}::{mod}_oai::service().spec(),
),
```

## 验证

- `cargo check -p app`
- 访问 `/openapi.json`，确认完整 path 和 schema 存在
- 用 `schema_search(source=rest)` 能搜到该 OAI 接口
- `uni` 下运行 `pnpm run typecheck`（如改动前端）
- 文件可下载打开且包含全部匹配数据
- 三种 JSON 参数分别传非法值，RESTful 与 OAI 均返回明确业务错误
