<script setup lang="ts">
import type { ComponentRenderProps } from "@openuidev/vue-lang";
import type { TagSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof TagSchema>>();
</script>

<template>
  <el-tag :type="p.props.type ?? 'info'" size="small" disable-transitions class="oi-tag">{{ p.props.text }}</el-tag>
</template>

<style scoped>
/* 父容器是 flex 竖排, 不写 align-self 标签会被拉满整行 */
.oi-tag { align-self: flex-start; }
</style>
