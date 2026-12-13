<script setup lang="ts">
import { useStateField, type ComponentRenderProps } from "@openuidev/vue-lang";
import {
  computed,
  defineAsyncComponent,
  onMounted,
  shallowRef,
  type Component,
} from "vue";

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
 * ComponentMap **必须动态 import**: 它是静态表, 会把几十个 *SelectInput 连同它们的
 * Api、乃至 router/layout 整棵树带进产物(实测首包 20MB, 且 layout 里的图片路径在
 * iframe 产物里根本解析不了)。动态 import 之后, 这些只在真要渲染选择器时才拉。
 *
 * 这些组件内部自己发请求, 靠 widget 入口的 fetch 桥落到 graphql_execute,
 * 所以这里不需要给它们传任何数据。
 */
type Loader = () => Promise<Component>;

const loaders = shallowRef<Record<string, Loader> | null>(null);

onMounted(async () => {
  const module = await import("@/components/ComponentMap.ts");
  loaders.value = module.default as Record<string, Loader>;
});

const view = computed(() => {
  const loader = loaders.value?.[p.props.component];
  return loader ? defineAsyncComponent(loader) : null;
});

const missing = computed(() => loaders.value !== null && !loaders.value[p.props.component]);
</script>

<template>
  <div class="oi-field">
    <label class="oi-field-label">{{ p.props.label }}</label>
    <p v-if="missing" class="oi-field-error">
      没有名为 {{ p.props.component }} 的选择器
    </p>
    <component
      :is="view"
      v-else-if="view"
      v-model="field.value"
      :multiple="p.props.multiple ?? false"
    />
    <span v-else class="oi-field-hint">加载取数组件…</span>
  </div>
</template>

<style scoped>
.oi-field { display: flex; flex-direction: column; gap: 4px; }
.oi-field-label { font-size: 12px; color: var(--el-text-color-secondary); }
.oi-field-error { margin: 0; font-size: 12px; color: var(--el-color-danger); }
.oi-field-hint { font-size: 12px; color: var(--el-text-color-placeholder); }
</style>
