import { z } from "zod/v4";

/** 一列: 模型只写 key + 中文表头, 渲染时按 key 取 row 的值 */
export const ColumnSchema = z.object({
  key: z.string().describe("行数据里的字段名"),
  label: z.string().describe("表头文字"),
  align: z.enum(["left", "center", "right"]).optional().describe("对齐方式, 数字列用 right"),
});

export const PageSchema = z.object({
  title: z.string().describe("整块界面的标题"),
  children: z.array(z.unknown()).describe("界面里的组件, 按顺序竖排"),
});

export const CardSchema = z.object({
  title: z.string().describe("卡片标题"),
  children: z.array(z.unknown()).describe("卡片里的内容"),
});

export const RowSchema = z.object({
  children: z.array(z.unknown()).describe("横向并排的内容, 用于指标卡这类短块"),
});

export const TextSchema = z.object({
  text: z.string().describe("一句话说明, 不要写 markdown"),
});

export const KeyValueSchema = z.object({
  items: z.array(z.object({
    label: z.string(),
    value: z.union([z.string(), z.number()]),
  })).describe("键值对, 用于单条记录的详情"),
});

export const TagSchema = z.object({
  text: z.string(),
  type: z.enum(["info", "success", "warning", "danger"]).optional().describe("颜色语义, 省略为默认灰"),
});

export const StatSchema = z.object({
  label: z.string().describe("指标名"),
  value: z.union([z.string(), z.number()]).describe("指标值"),
});

export const TableSchema = z.object({
  columns: z.array(ColumnSchema),
  rows: z.array(z.record(z.string(), z.unknown())),
});

/* ---------- 可编辑字段: 都用 pc 现有的业务组件 ---------- */

const FieldBase = {
  name: z.string().describe("字段名, 同一界面内唯一, 用于表单状态"),
  label: z.string().describe("字段标题"),
};

export const DictFieldSchema = z.object({
  ...FieldBase,
  code: z.string().describe("字典编码, 如 client_type"),
  value: z.union([z.string(), z.number()]).optional().describe("初始值"),
  multiple: z.boolean().optional().describe("是否多选"),
});

export const EntityFieldSchema = z.object({
  ...FieldBase,
  component: z.string().describe(
    "业务选择器组件名, 取自 pc 的 ComponentMapSelectInput; 常用 ClientSelectInput / MerchandiseSelectInput / UsrSelectInput / DeptSelectInput / ContractSelectInput / QuotationSelectInput",
  ),
  value: z.union([z.string(), z.number()]).optional().describe("初始值"),
  multiple: z.boolean().optional(),
});

export const DateFieldSchema = z.object({
  ...FieldBase,
  value: z.string().optional().describe("初始值, 如 2026-12-13"),
  type: z.enum(["date", "datetime", "daterange", "month"]).optional().describe("默认 date"),
});

export const TextFieldSchema = z.object({
  ...FieldBase,
  value: z.string().optional().describe("初始值"),
  placeholder: z.string().optional(),
});

export const SelectFieldSchema = z.object({
  ...FieldBase,
  options: z.array(z.object({
    label: z.string(),
    value: z.union([z.string(), z.number()]),
  })).describe("选项, 枚举字段直接内联; 不用字典场景用它"),
  value: z.union([z.string(), z.number()]).optional().describe("初始值"),
  placeholder: z.string().optional(),
});

export const NumberFieldSchema = z.object({
  ...FieldBase,
  value: z.number().optional().describe("初始值"),
  precision: z.number().optional().describe("小数位, 金额用 2"),
});

export const ChartSchema = z.object({
  option: z.record(z.string(), z.unknown()).describe("ECharts option 对象, 直接内联"),
  height: z.string().optional().describe("图表高度, 默认 240px"),
});

/**
 * 可提交的表单。
 *
 * `mutation` 由模型按 schema 拼, 约定输入变量名是 `$input`; 提交时把各字段的值收成
 * 一个对象塞进去。`unique_type` 之类枚举参数不必写引号, 省略即可。
 */
export const FormSchema = z.object({
  name: z.string().describe("表单名, 同一界面内唯一"),
  title: z.string().describe("表单标题"),
  mutation: z.string().describe(
    "提交执行的 GraphQL mutation, 用 $input 作变量名; 返回标量列表时不要写选择集, 例如 mutation ($input: ClientContactInput!) { createsClientContact(inputs: [$input]) }",
  ),
  children: z.array(z.unknown()).describe("表单字段, 用 TextField / DictField / SelectField / EntityField / DateField / NumberField"),
  submitLabel: z.string().optional().describe("按钮文字, 默认 保存"),
});
