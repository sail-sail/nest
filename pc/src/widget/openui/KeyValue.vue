<script setup lang="ts">
import type { ComponentRenderProps } from "@openuidev/vue-lang";
import type { KeyValueSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof KeyValueSchema>>();

function text(value: unknown) {
  if (value === null || value === undefined || value === "") return "—";
  return String(value);
}
</script>

<template>
  <div class="oi-kv">
    <template v-for="(item, index) in p.props.items" :key="index">
      <div class="oi-kv-label">{{ item.label }}</div>
      <div class="oi-kv-value">{{ text(item.value) }}</div>
    </template>
  </div>
</template>

<style scoped>
.oi-kv {
  display: grid;
  grid-template-columns: minmax(88px, 28%) 1fr;
  font-size: 12px;
}
.oi-kv > div {
  padding: 5px 0;
  border-bottom: 1px solid var(--el-border-color-lighter);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.oi-kv-label { color: var(--el-text-color-secondary); }
</style>
