<template>
  <div class="rust-widget" :class="{ 'is-fullscreen': isFullscreen }">
    <button
      v-if="canFullscreen"
      type="button"
      class="rust-display"
      :title="isFullscreen ? '退出全屏' : '全屏'"
      @click="toggleDisplayMode"
    >
      <svg v-if="!isFullscreen" viewBox="0 0 16 16" width="13" height="13" aria-hidden="true">
        <path d="M6 2H2v4M10 2h4v4M10 14h4v-4M6 14H2v-4" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
      </svg>
      <svg v-else viewBox="0 0 16 16" width="13" height="13" aria-hidden="true">
        <path d="M2 6h4V2M14 6h-4V2M14 10h-4v4M2 10h4v4" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
      </svg>
      <span>{{ isFullscreen ? "退出全屏" : "全屏" }}</span>
    </button>
    <div v-if="openuiLang" class="rust-openui">
      <Renderer :response="openuiLang" :library="library" @error="onOpenUiError" />
      <p v-if="openuiErrorText" class="rust-state is-error">{{ openuiErrorText }}</p>
    </div>

    <template v-else>
    <div class="rust-head">
      <span class="rust-title">{{ title }}</span>
      <span v-if="kind === 'rows'" class="rust-badge">{{ rows.length }} 行</span>
      <span v-else-if="kind === 'object'" class="rust-badge">{{ objectEntries.length }} 个字段</span>
      <span v-if="errorCount" class="rust-badge is-danger">{{ errorCount }} 个错误</span>
    </div>

    <div v-if="kind === 'rows'" class="rust-tools">
      <input v-model="keyword" class="rust-search" type="search" placeholder="筛选" />
      <span class="rust-hint">{{ hint }}</span>
    </div>

    <div v-if="kind === 'rows' && visibleRows.length" class="rust-table-wrap">
      <table class="rust-table">
        <thead>
          <tr>
            <th v-for="column in columns" :key="column" @click="toggleSort(column)">
              {{ column }}<em v-if="sort?.column === column">{{ sort.desc ? ' ↓' : ' ↑' }}</em>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(row, index) in visibleRows"
            :key="index"
            :class="{ 'is-clickable': canOpenDetail(row) }"
            @click="openDetail(row)"
          >
            <td v-for="column in columns" :key="column" :class="{ 'is-num': typeof row[column] === 'number' }">
              {{ cell(row[column]) }}
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <p v-else-if="kind === 'rows'" class="rust-empty">没有可展示的数据行</p>

    <div v-else-if="kind === 'object'" class="rust-object">
      <div class="rust-kv">
        <template v-for="[key, text] in objectEntries" :key="key">
          <div>{{ key }}</div>
          <div>{{ text }}</div>
        </template>
      </div>
    </div>

    <pre v-else-if="hasResult" class="rust-raw">{{ rawText }}</pre>
    <p v-else class="rust-empty">等待工具结果…</p>

    <section v-if="detailVisible" class="rust-detail">
      <header class="rust-detail-head">
        <span class="rust-detail-title">{{ detailTitle }}</span>
        <button class="rust-close" type="button" @click="closeDetail">关闭</button>
      </header>
      <p v-if="detailLoading" class="rust-state">正在向 MCP 请求详情…（第一次会弹授权框）</p>
      <p v-else-if="detailError" class="rust-state is-error">{{ detailError }}</p>
      <div v-else class="rust-kv">
        <template v-for="[key, text] in detailEntries" :key="key">
          <div>{{ key }}</div>
          <div>{{ text }}</div>
        </template>
      </div>
    </section>
    </template>
  </div>
</template>

<script setup lang="ts">
import { Renderer, type OpenUIError } from "@openuidev/vue-lang";
import { computed, inject, onBeforeUnmount, ref, type Ref } from "vue";

import { library } from "./openui/library";

type CallTool = (name: string, args?: Record<string, unknown>) => Promise<unknown>;
type Resource = {
  result: Ref<unknown>;
  theme: Ref<string | undefined>;
  callTool?: CallTool;
  displayMode?: Ref<string>;
  availableDisplayModes?: Ref<string[]>;
  requestDisplayMode?: (mode: "inline" | "fullscreen" | "pip") => Promise<unknown>;
};

/** 详情走反向 tools/call；客户是本轮唯一接了 widget 的列表, 先按客户实现 */
const DETAIL_QUERY = `query ClientDetail($id: ClientId!) {
  findByIdClient(id: $id) {
    code
    lbl
    type_lbl
    grade_lbl
    status_lbl
    contact_name
    phone
    region_lbl
    industry_lbl
    enterprise_nature_lbl
    intention_category_lbl
    decision_maker
    decision_maker_contact
    budget_range
    competitor_company
    usci
    is_pool_lbl
    business_usr_id_lbl
    owner_usr_id_lbl
    country_lbl
    province_lbl
    city_lbl
    address
    org_id_lbl
    rem
    create_time_lbl
    last_follow_time_lbl
  }
}`;

const injected = inject<Resource>("rustWidget");
const result = injected?.result;
const callTool = injected?.callTool;

/**
 * 全屏。
 *
 * 不自己去改 iframe 高度——iframe 尺寸在宿主手里, 我们只发协议请求
 * (ui/request-display-mode), 由宿主决定铺满。宿主不支持时按钮就不出现。
 */
const displayMode = injected?.displayMode as Ref<string> | undefined;
const availableDisplayModes = injected?.availableDisplayModes as Ref<string[]> | undefined;
const requestDisplayMode = injected?.requestDisplayMode as
  | ((mode: "inline" | "fullscreen" | "pip") => Promise<unknown>)
  | undefined;

const isFullscreen = computed(() => displayMode?.value === "fullscreen" || localFullscreen.value);
/**
 * 全屏按钮总开关。
 *
 * 2026-12-13 实测: WorkBuddy 在对话内联位置对 `ui/request-display-mode` 返回
 * `{ mode: "inline" }` —— 协议通、宿主也回包, 但拒绝铺满。所以按钮先隐藏,
 * 代码全部保留(协议调用 + 浏览器全屏兜底 + 拒绝提示 + 全屏态布局),
 * 等宿主放开或换到允许全屏的位置时, 把这里改成 true 即可。
 */
const SHOW_DISPLAY_BUTTON = false;

/**
 * 宿主没声明协议时也保留按钮: WorkBuddy 现在没实现 ui/request-display-mode,
 * 但升级后可能就支持了, 点不动时至少会给出提示而不是消失。
 */
const canFullscreen = computed(() => {
  if (!SHOW_DISPLAY_BUTTON) return false;
  const modes = availableDisplayModes?.value ?? [];
  return modes.length === 0 || modes.includes("fullscreen") || Boolean(requestDisplayMode);
});
const switching = ref(false);

/** 浏览器 Fullscreen API 兜底(协议不通时), 能否成功取决于宿主给 iframe 的权限 */
const localFullscreen = ref(false);

function syncLocalFullscreen() {
  localFullscreen.value = document.fullscreenElement != null;
}

/** 协议请求可能既不成功也不返回, 不能让它把按钮锁死 */
function withTimeout<T>(promise: Promise<T> | undefined, ms: number): Promise<T | null> {
  if (!promise) return Promise.resolve(null);
  return Promise.race([
    promise.catch(() => null),
    new Promise<null>((resolve) => {
      setTimeout(() => resolve(null), ms);
    }),
  ]);
}

/**
 * 切换显示模式。
 *
 * 协议约定 `ui/request-display-mode` 返回"最终生效的模式"。宿主收到请求但
 * 认为当前位置不能全屏时, 会原样返回 inline —— 这不是失败, 是明确的拒绝,
 * 所以必须把这个结果告诉用户, 否则看起来就是"点了没反应"。
 */
async function toggleDisplayMode() {
  if (switching.value) return;
  switching.value = true;
  try {
    if (isFullscreen.value) {
      if (localFullscreen.value) {
        await document.exitFullscreen().catch(() => undefined);
        syncLocalFullscreen();
        return;
      }
      await withTimeout(requestDisplayMode?.("inline"), 2000);
      return;
    }

    const granted = await withTimeout(requestDisplayMode?.("fullscreen"), 2500);
    const mode = readMode(granted);
    if (mode === "fullscreen") return;
    if (mode) {
      ElMessage.warning("宿主没有切到全屏: 当前这个位置可能不允许, 可试右侧结果区的全屏按钮");
      return;
    }

    // 宿主完全没应答, 退到浏览器全屏
    try {
      await document.documentElement.requestFullscreen();
      syncLocalFullscreen();
    } catch {
      ElMessage.warning("当前宿主还不支持全屏, 可以先把对话窗口拖大");
    }
  } finally {
    switching.value = false;
  }
}

/** 从响应里取出生效的模式; 拿不到就返回 undefined */
function readMode(result: unknown): string | undefined {
  if (typeof result === "string") return result;
  if (result && typeof result === "object") {
    const mode = (result as { mode?: unknown }).mode;
    if (typeof mode === "string") return mode;
  }
  return undefined;
}

const keyword = ref("");
const sort = ref<{ column: string; desc: boolean } | null>(null);
const limit = ref(50);

const detailLoading = ref(false);
const detailError = ref("");
const detailTitle = ref("");
const detail = ref<Record<string, any> | null>(null);
const detailVisible = computed(() => detailLoading.value || Boolean(detail.value) || Boolean(detailError.value));

const payload = computed<Record<string, any> | null>(() => {
  const value = result?.value as any;
  if (!value) return null;
  if (value.structuredContent && typeof value.structuredContent === "object") {
    return value.structuredContent;
  }
  const text = Array.isArray(value.content)
    ? value.content.find((block: any) => block?.type === "text")?.text
    : null;
  if (typeof text !== "string") return null;
  try {
    return JSON.parse(text);
  } catch {
    return { text };
  }
});

const errorCount = computed(() => {
  const errors = payload.value?.errors;
  return Array.isArray(errors) ? errors.length : 0;
});

/* ---------- OpenUI Lang 通道 ---------- */

/** `ui_render` 的 structuredContent 是 { lang }, 有它就画界面, 否则回落到表格 */
const openuiLang = computed<string | null>(() => {
  const lang = (payload.value as any)?.lang;
  return typeof lang === "string" && lang.trim() ? lang : null;
});

const openuiErrorText = ref("");

/** 解析错误直接摆出来: 完整结果已返回, 没有再回传模型纠正的机会 */
function onOpenUiError(errors: OpenUIError[]) {
  const list = errors.filter((item) => item.severity !== "warning");
  openuiErrorText.value = list.length
    ? `界面有 ${list.length} 处问题, 已跳过: ${list.slice(0, 2).map((item) => item.message).join("; ")}`
    : "";
}

const extracted = computed(() => {
  const data = payload.value?.data;
  if (Array.isArray(data)) return { kind: "rows" as const, field: "", rows: data };
  if (data && typeof data === "object") {
    for (const [field, value] of Object.entries(data)) {
      if (Array.isArray(value)) return { kind: "rows" as const, field, rows: value };
    }
    const entries = Object.entries(data);
    if (entries.length === 1) {
      return { kind: "object" as const, field: entries[0][0], object: entries[0][1] as Record<string, any> };
    }
  }
  return { kind: "raw" as const, field: "", rows: [] as any[] };
});

const kind = computed(() => extracted.value.kind);
const field = computed(() => extracted.value.field);
const title = computed(() => {
  if (kind.value === "object") return field.value || "单条记录";
  return "查询结果";
});

const rows = computed<any[]>(() => {
  if (kind.value !== "rows") return [];
  return (extracted.value.rows as any[]).map((row) =>
    row && typeof row === "object" && !Array.isArray(row) ? row : { value: row },
  );
});

const object = computed<Record<string, any> | null>(() =>
  kind.value === "object" ? ((extracted.value as any).object ?? null) : null,
);

const objectEntries = computed<[string, string][]>(() =>
  Object.entries(object.value ?? {}).map(([key, value]) => [key, cell(value)]),
);

const hasResult = computed(() => result?.value !== null && result?.value !== undefined);

const rawText = computed(() => {
  if (kind.value !== "raw") return "";
  const text = JSON.stringify(payload.value ?? {}, null, 2) ?? "";
  return text.length > 4000 ? `${text.slice(0, 4000)}\n…(已截断)` : text;
});

const columns = computed(() => {
  const seen = new Set<string>();
  for (const row of rows.value.slice(0, 60)) {
    for (const key of Object.keys(row)) {
      seen.add(key);
      if (seen.size >= 24) return [...seen];
    }
  }
  return [...seen];
});

const filteredRows = computed(() => {
  const needle = keyword.value.trim().toLowerCase();
  const base = needle
    ? rows.value.filter((row) => JSON.stringify(row).toLowerCase().includes(needle))
    : rows.value;
  if (!sort.value) return base;
  const { column, desc } = sort.value;
  return [...base].sort((a, b) => {
    const left = a[column];
    const right = b[column];
    const compared =
      typeof left === "number" && typeof right === "number"
        ? left - right
        : String(left ?? "").localeCompare(String(right ?? ""), "zh-CN");
    return desc ? -compared : compared;
  });
});

const visibleRows = computed(() => filteredRows.value.slice(0, limit.value));

const hasDetail = computed(() =>
  field.value === "findAllClient"
  && Boolean(callTool)
  && rows.value.some((row) => typeof row.id === "string" && row.id),
);

const hint = computed(() => {
  const base = `来自 pc 的 Vue 组件 · ${field.value || "data"}`;
  return hasDetail.value ? `${base} · 点击行看详情` : base;
});

const detailEntries = computed<[string, string][]>(() =>
  Object.entries(detail.value ?? {}).map(([key, value]) => [key, cell(value)]),
);

function toggleSort(column: string) {
  sort.value = sort.value?.column === column
    ? { column, desc: !sort.value.desc }
    : { column, desc: false };
}

function cell(value: unknown) {
  if (value === null || value === undefined || value === "") return "—";
  if (typeof value === "boolean") return value ? "是" : "否";
  if (typeof value === "object") {
    const text = JSON.stringify(value);
    return text.length > 60 ? `${text.slice(0, 57)}…` : text;
  }
  return String(value);
}

/* ---------- 反向 tools/call ---------- */

function canOpenDetail(row: Record<string, any> | null | undefined) {
  return hasDetail.value && typeof row?.id === "string" && row.id.length > 0;
}

/** 工具结果可能是 structuredContent, 也可能只有一段 JSON 文本 */
function readPayload(response: any) {
  if (response && typeof response === "object" && response.structuredContent) {
    return response.structuredContent;
  }
  const text = Array.isArray(response?.content)
    ? response.content.find((block: any) => block?.type === "text")?.text
    : "";
  if (typeof text !== "string") return null;
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/** host 拒绝授权时回的是 isError, 正文里带原因 */
function readErrorText(response: any) {
  const text = Array.isArray(response?.content)
    ? response.content.find((block: any) => block?.type === "text")?.text
    : "";
  return typeof text === "string" && text ? text : "调用失败";
}

async function openDetail(row: Record<string, any>) {
  if (!canOpenDetail(row) || !callTool) return;
  detailTitle.value = String(row.lbl ?? row.id);
  detailLoading.value = true;
  detailError.value = "";
  detail.value = null;

  try {
    const response = await callTool("graphql_execute", {
      query: DETAIL_QUERY,
      operationName: "ClientDetail",
      variables: { id: row.id },
    });
    if ((response as any)?.isError) throw new Error(readErrorText(response));
    const payload = readPayload(response);
    const model = payload?.data?.findByIdClient;
    if (!model) {
      const first = Array.isArray(payload?.errors) ? payload.errors[0] : null;
      throw new Error(first?.message ? String(first.message) : "没有返回详情数据");
    }
    detail.value = model;
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    detailError.value = message.includes("isError") || message.includes("reject")
      ? "已取消授权或被拒绝"
      : message;
  } finally {
    detailLoading.value = false;
  }
}

function closeDetail() {
  detail.value = null;
  detailError.value = "";
  detailLoading.value = false;
}
</script>

<style scoped>
.rust-widget {
  position: relative;
  /* 内容少时不要缩成一条: 660 是在本机实测刚好看全的下限 */
  min-height: 660px;
  /* 不要写 color-scheme: light dark — 那会让 light-dark() 跟系统偏好而不是宿主主题 */
  --bg: light-dark(#ffffff, #1b1b1f);
  --bg-soft: light-dark(#f6f7f9, #23232a);
  --border: light-dark(#e3e5e9, #34343d);
  --fg: light-dark(#1f2328, #e6e6ec);
  --fg-dim: light-dark(#656d76, #9aa0aa);
  font: 13px/1.5 -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 10px;
  overflow: hidden;
}

/* 全屏时宿主已经把 iframe 铺满, 这里的上限要去掉, 否则内容还是挤在 560px 里 */
.rust-widget.is-fullscreen { border-radius: 0; border: 0; height: 100%; }
.rust-widget.is-fullscreen .rust-openui { max-height: none; height: 100%; box-sizing: border-box; }

.rust-display {
  position: absolute;
  top: 6px;
  right: 6px;
  z-index: 5;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 24px;
  padding: 0 8px;
  font: 12px/1 inherit;
  color: var(--fg-dim);
  background: var(--bg-soft);
  border: 1px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}
.rust-display:hover { color: var(--fg); border-color: var(--fg-dim); }

.rust-debug {
  margin: 0;
  padding: 4px 8px;
  font-size: 11px;
  line-height: 1.4;
  color: var(--fg-dim);
  background: var(--bg-soft);
  border-bottom: 1px solid var(--border);
  word-break: break-all;
}

.rust-openui {
  padding: 12px;
  /* 不再自己限高: 高度交给宿主决定(它按内容 autoResize, 有上限就自动滚动) */
  max-height: none;
  overflow: auto;
  /* 文字颜色跟 Element Plus 主题走, 不要继承宿主页面 */
  color: var(--el-text-color-primary);
  font-size: 13px;
}

.rust-head {
  display: flex;
  align-items: baseline;
  gap: 8px;
  padding: 10px 12px 6px;
}

.rust-title { font-weight: 600; }

.rust-badge {
  font-size: 11px;
  padding: 1px 6px;
  border: 1px solid var(--border);
  border-radius: 999px;
  color: var(--fg-dim);
}
.rust-badge.is-danger { color: light-dark(#c0392b, #ff8177); border-color: currentColor; }

.rust-tools {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0 12px 8px;
}

.rust-search {
  font: inherit;
  font-size: 12px;
  width: 130px;
  padding: 3px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--bg);
  color: var(--fg);
}

.rust-hint { font-size: 11px; color: var(--fg-dim); margin-left: auto; }

.rust-table-wrap { max-height: 360px; overflow: auto; }

.rust-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12px;
}

.rust-table th,
.rust-table td {
  text-align: left;
  padding: 6px 10px;
  border-bottom: 1px solid var(--border);
  white-space: nowrap;
  max-width: 320px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.rust-table thead th {
  position: sticky;
  top: 0;
  background: var(--bg-soft);
  color: var(--fg-dim);
  font-weight: 600;
  cursor: pointer;
  user-select: none;
}

.rust-table td.is-num { text-align: right; font-variant-numeric: tabular-nums; }
.rust-table tbody tr:hover { background: var(--bg-soft); }
.rust-table tbody tr.is-clickable { cursor: pointer; }

.rust-detail {
  border-top: 1px solid var(--border);
  background: var(--bg-soft);
  max-height: 260px;
  overflow: auto;
}

.rust-detail-head {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  position: sticky;
  top: 0;
  background: var(--bg-soft);
  border-bottom: 1px solid var(--border);
}

.rust-detail-title { font-weight: 600; font-size: 12px; }

.rust-close {
  margin-left: auto;
  font: inherit;
  font-size: 11px;
  padding: 1px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--bg);
  color: var(--fg-dim);
  cursor: pointer;
}

.rust-state { margin: 0; padding: 10px 12px; font-size: 12px; color: var(--fg-dim); }
.rust-state.is-error { color: light-dark(#c0392b, #ff8177); }

.rust-object { max-height: 420px; overflow: auto; }

.rust-raw {
  margin: 0;
  padding: 10px 12px;
  max-height: 420px;
  overflow: auto;
  font: 12px/1.5 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  white-space: pre-wrap;
  word-break: break-all;
  color: var(--fg-dim);
}

.rust-kv {
  display: grid;
  grid-template-columns: minmax(96px, 32%) 1fr;
  font-size: 12px;
}

.rust-kv > div {
  padding: 5px 12px;
  border-bottom: 1px solid var(--border);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.rust-kv > div:nth-child(2n + 1) { color: var(--fg-dim); }

.rust-empty { margin: 0; padding: 14px 12px; color: var(--fg-dim); font-size: 12px; }
</style>
