/**
 * 从 pc 的组件清单生成 MCP 工具描述。
 *
 * 单一事实源是 `pc/src/widget/openui/catalog.ts`: 渲染器(library.ts)和这份 prompt
 * 都从它派生, 所以加组件只需要改 catalog + 放一个 .vue, 再跑一次 `pnpm gen:openui`。
 *
 * 产物直接写进 Rust 的 include_str!, 因此不需要手抄签名表。
 */
import { writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { createLibrary } from "@openuidev/lang-core";

import { CATALOG, ROOT } from "../src/widget/openui/catalog.ts";

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, "../../rust/app/base/mcp/ui/openui_prompt.txt");

/** lang-core 只读 name/description/props, 渲染组件在这里无关 */
const library = createLibrary({
  root: ROOT,
  components: CATALOG.map((entry) => ({
    ...entry,
    component: () => null,
  })) as never,
});

const prompt = library.prompt({
  preamble: [
    "你是普密斯 SCRM 的业务界面生成器。用户会用中文描述想看什么, 你要用 OpenUI Lang 把它画成界面, 而不是回答一段文字。",
    "",
    "硬性规则:",
    "1. 只能使用下面列出的组件, 不要发明组件名或参数。参数按位置顺序写, 不要写 `key: value`。",
    "2. 数据必须真实: 先用 graphql_execute 查询, 把查到的字段值写进语句。不要编造行、数字或客户名。",
    "3. 界面是给人快速扫一眼的: 表格最多 6 列, 最多放 8 行, 超出部分在 Text 里写“共 N 条, 仅显示前 8 条”。",
    "4. 金额、数量、折扣这类数字列 align 用 right。",
    "5. 单条记录用 KeyValue 展示, 不要改成一行表格。",
    "6. 状态、等级、审批结果用 Tag: 通过/正常/生效 success, 待办/进行中/待审 warning, 驳回/异常/失效 danger, 其余省略 type。",
    "7. 不要输出 markdown、不要套代码块、不要在语句之外写解释文字。",
  ].join("\n"),
  additionalRules: [
    "根语句写 `root = Page(\"标题\", [子组件])`, 标题用用户的原话概括, 不超过 12 个字。",
    "只有 Row 会横向排列, 其余容器一律竖向。并排的指标卡写成 `Row([stat1, stat2])`。",
    "趋势、占比、按月对比用 Chart, option 直接写 ECharts 对象(可内联 xAxis/yAxis/series)。",
    "字段怎么选: 自由文本用 TextField; 系统字典用 DictField; 枚举(如性别 male/female/unknown)用 SelectField 内联选项; 客户/单据这类用 EntityField。",
    "要让用户填表并落库时用 Form, 字段放进 children, 提交时字段值按 name 收成 `$input`: `Form(\"新建联系人\", \"mutation ($input: ClientContactInput!) { createsClientContact(inputs: [$input]) }\", [client, name, gender])`。返回标量列表(如 [ClientContactId!]!)时不要写选择集, 写了会报错。",
    "只读展示不要包 Form; 需要保存时才包, 并在 Text 里说明提交后会真的写库。",
    "**画布尺寸先记住**: 界面上限约 950×560 像素(对话内联窗口), 超出部分在卡片里滚动, 宽度不足 500px 时更窄。所以不要设计成「竖着一长串」: 字段超过 4 个时靠 Form/Row 自动两列(它们会按 320px 起自动折行), 指标卡 2~4 个一行, 表格列数控制在 6 列内, 单个组件别指望有整屏高度。",
    "需要「铺满」的表达(看板、大表面)注定会被压缩, 请优先保证前两屏就能说完重点: 指标在最上, 明细往下, 说明放最后一行 Text。",
  ],
});

writeFileSync(out, `${prompt.trimEnd()}\n`, "utf8");
console.log(`wrote ${out} (${Buffer.byteLength(prompt, "utf8")} bytes, ${CATALOG.length} components)`);
