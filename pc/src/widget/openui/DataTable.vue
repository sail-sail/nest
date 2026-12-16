<script setup lang="ts">
import { type ComponentRenderProps } from "@openuidev/vue-lang";
import type { TableSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof TableSchema>>();

/** 单元格统一走字符串, 数字右对齐; 空值显示破折号 */
function cell(value: unknown) {
  if (value === null || value === undefined || value === "") return "—";
  if (typeof value === "object") return JSON.stringify(value);
  return String(value);
}
</script>

<template>
  <el-table :data="p.props.rows" size="small" border class="oi-table">
    <el-table-column
      v-for="column in p.props.columns"
      :key="column.key"
      :label="column.label"
      :align="column.align ?? 'left'"
      min-width="120"
    >
      <template #default="{ row }">{{ cell(row[column.key]) }}</template>
    </el-table-column>
  </el-table>
</template>

<style scoped>
.oi-table { width: 100%; }
</style>
