<script setup lang="ts">
import { RenderNode, type ComponentRenderProps } from "@openuidev/vue-lang";
import type { RowSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof RowSchema>>();
</script>

<template>
  <div class="oi-row">
    <RenderNode :value="p.props.children" />
  </div>
</template>

<style scoped>
.oi-row {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
/* 宽容器里一行放 2-3 个, 窄容器(对话内联)自动堆叠 —— 这样不依赖全屏也读得清 */
.oi-row > :deep(*) { flex: 1 1 150px; min-width: 0; }
@media (max-width: 460px) {
  .oi-row > :deep(*) { flex: 1 1 100%; }
}
</style>
