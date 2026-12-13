<script setup lang="ts">
import type { ComponentRenderProps } from "@openuidev/vue-lang";
import type { StatSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof StatSchema>>();
</script>

<template>
  <div class="oi-stat">
    <div class="oi-stat-label">{{ p.props.label }}</div>
    <div class="oi-stat-value">{{ p.props.value }}</div>
  </div>
</template>

<style scoped>
.oi-stat {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 8px 10px;
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 8px;
  background: var(--el-fill-color-blank);
}
.oi-stat-label { font-size: 11px; color: var(--el-text-color-secondary); }
.oi-stat-value { font-size: 18px; font-weight: 500; font-variant-numeric: tabular-nums; }
</style>
