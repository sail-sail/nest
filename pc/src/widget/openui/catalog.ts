import type { z } from "zod/v4";

import {
  CardSchema,
  ChartSchema,
  DateFieldSchema,
  DictFieldSchema,
  EntityFieldSchema,
  FormSchema,
  KeyValueSchema,
  NumberFieldSchema,
  PageSchema,
  RowSchema,
  SelectFieldSchema,
  StatSchema,
  TableSchema,
  TagSchema,
  TextFieldSchema,
  TextSchema,
} from "./schemas.ts";

/**
 * 模型可见的组件清单, 只有这份数据。
 *
 * 渲染器(library.ts)按 name 映射到 .vue, prompt 生成脚本(scripts/gen-openui-prompt.ts)
 * 按同一份数据生成工具描述, 所以两边不会漂。
 */
export type CatalogEntry = {
  name: string;
  description: string;
  props: z.ZodObject;
};

export const ROOT = "Page";

export const CATALOG: CatalogEntry[] = [
  {
    name: "Page",
    description: "整块对话内界面的根节点, 标题 + 竖排内容",
    props: PageSchema,
  },
  {
    name: "Card",
    description: "带标题的分组容器, 把相关内容收在一起",
    props: CardSchema,
  },
  {
    name: "Row",
    description: "把子组件横向并排, 指标卡这类短块用它",
    props: RowSchema,
  },
  {
    name: "Text",
    description: "一段说明文字",
    props: TextSchema,
  },
  {
    name: "DataTable",
    description: "带表头的数据表格, 列定义与行数据都内联在参数里",
    props: TableSchema,
  },
  {
    name: "KeyValue",
    description: "单条记录的两列详情",
    props: KeyValueSchema,
  },
  {
    name: "Tag",
    description: "状态标签, 用于等级、审批状态这类短词",
    props: TagSchema,
  },
  {
    name: "Stat",
    description: "单个指标卡, 一行并排多个用来做概览",
    props: StatSchema,
  },
  {
    name: "DictField",
    description: "字典下拉字段, 选项来自真实字典, 和正式表单一致",
    props: DictFieldSchema,
  },
  {
    name: "EntityField",
    description: "业务单据/客户的选择框, 打开后能搜真实数据",
    props: EntityFieldSchema,
  },
  {
    name: "DateField",
    description: "日期字段, type 支持 date/datetime/daterange/month",
    props: DateFieldSchema,
  },
  {
    name: "Chart",
    description: "ECharts 图表, option 直接写成对象, 用于趋势和占比",
    props: ChartSchema,
  },
  {
    name: "TextField",
    description: "文本输入字段",
    props: TextFieldSchema,
  },
  {
    name: "SelectField",
    description: "枚举下拉字段, 选项直接内联(不用字典时用它, 例如性别)",
    props: SelectFieldSchema,
  },
  {
    name: "Form",
    description: "可提交的表单容器, 收集字段值并执行 mutation",
    props: FormSchema,
  },
  {
    name: "NumberField",
    description: "数字字段, 金额用 precision 2",
    props: NumberFieldSchema,
  },
];
