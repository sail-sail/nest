<script setup lang="ts">
import { useStateField, type ComponentRenderProps } from "@openuidev/vue-lang";
import { computed, ref } from "vue";
import DictSelect from "@/components/DictSelect.vue";

import { registerFormField } from "./form-fields";
import type { DictFieldSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof DictFieldSchema>>();

registerFormField(p.props.name);

/** 绑到 OpenUI 的表单状态; 不在表单里时退化为本地字段 */
const field = useStateField(
  () => p.props.name,
  () => p.props.value,
);

/** DictSelect 只认 modelLabel, 拿不到就显示原始 val; 这里用它回传的字典自己映射 */
type DictRow = { lbl: string; val: unknown };

const dict = ref<DictRow[]>([]);

function onDict(next?: { lbl: string; val: unknown }[]) {
  dict.value = (next ?? []) as DictRow[];
}

const modelLabel = computed(() => {
  const current = field.value;
  if (current === null || current === undefined || current === "") return undefined;
  const values = Array.isArray(current) ? current : [current];
  const labels = values
    .map((value) => dict.value.find((item) => String(item.val) === String(value))?.lbl)
    .filter((label): label is string => Boolean(label));
  return labels.length ? labels.join(",") : undefined;
});
</script>

<template>
  <div class="oi-field">
    <label class="oi-field-label">{{ p.props.label }}</label>
    <DictSelect
      v-model="field.value"
      :model-label="modelLabel ?? null"
      :code="p.props.code"
      :multiple="p.props.multiple ?? false"
      @data="onDict"
    />
  </div>
</template>

<style scoped>
.oi-field { display: flex; flex-direction: column; gap: 4px; }
.oi-field-label { font-size: 12px; color: var(--el-text-color-secondary); }
</style>
