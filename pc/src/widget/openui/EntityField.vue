<script setup lang="ts">
import { useStateField, type ComponentRenderProps } from "@openuidev/vue-lang";
import { computed, defineAsyncComponent } from "vue";

import componentMap from "@/components/ComponentMap.ts";

import { registerFormField } from "./form-fields";
import type { EntityFieldSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof EntityFieldSchema>>();

registerFormField(p.props.name);

const field = useStateField(
  () => p.props.name,
  () => p.props.value,
);

/**
 * 业务选择器按名字从 pc 的 ComponentMap 里懒加载。
 *
 * 这些组件内部自己发请求, 靠 widget 入口的 fetch 桥落到 graphql_execute,
 * 所以这里不需要给它们传任何数据。
 */
const view = computed(() => {
  const loader = componentMap[p.props.component];
  return loader ? defineAsyncComponent(loader) : null;
});

const unknown = computed(() => !componentMap[p.props.component]);
</script>

<template>
  <div class="oi-field">
    <label class="oi-field-label">{{ p.props.label }}</label>
    <p v-if="unknown" class="oi-field-error">
      没有名为 {{ p.props.component }} 的选择器
    </p>
    <component :is="view" v-else v-model="field.value" :multiple="p.props.multiple ?? false" />
  </div>
</template>

<style scoped>
.oi-field { display: flex; flex-direction: column; gap: 4px; }
.oi-field-label { font-size: 12px; color: var(--el-text-color-secondary); }
.oi-field-error { margin: 0; font-size: 12px; color: var(--el-color-danger); }
</style>
