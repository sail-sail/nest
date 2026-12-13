import { createLibrary, defineComponent } from "@openuidev/vue-lang";

import { CATALOG, ROOT } from "./catalog";
import Card from "./Card.vue";
import Chart from "./Chart.vue";
import DataTable from "./DataTable.vue";
import DateField from "./DateField.vue";
import DictField from "./DictField.vue";
import EntityField from "./EntityField.vue";
import Form from "./Form.vue";
import KeyValue from "./KeyValue.vue";
import NumberField from "./NumberField.vue";
import SelectField from "./SelectField.vue";
import TextField from "./TextField.vue";
import Page from "./Page.vue";
import Row from "./Row.vue";
import Stat from "./Stat.vue";
import Tag from "./Tag.vue";
import Text from "./Text.vue";

/** name -> 真实渲染组件, 与 catalog.ts 一一对应 */
const VIEWS = {
  Page,
  Card,
  Row,
  Text,
  DataTable,
  KeyValue,
  Tag,
  Stat,
  Chart,
  DictField,
  EntityField,
  Form,
  DateField,
  NumberField,
  TextField,
  SelectField,
};

/**
 * 模型可调用的组件库, 模块级只建一次。
 *
 * 每次新建 library 都会重置状态和查询, 所以不要在组件里重建。
 */
export const library = createLibrary({
  root: ROOT,
  components: CATALOG.map((entry) => defineComponent({
    ...entry,
    component: VIEWS[entry.name as keyof typeof VIEWS],
  })),
});
