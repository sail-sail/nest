<script setup lang="ts">
import { RenderNode, type ComponentRenderProps } from "@openuidev/vue-lang";
import type { CardSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof CardSchema>>();
</script>

<template>
  <section class="oi-card">
    <header class="oi-card-title">{{ p.props.title }}</header>
    <div class="oi-card-body">
      <RenderNode :value="p.props.children" />
    </div>
  </section>
</template>

<style scoped>
.oi-card {
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 8px;
  overflow: hidden;
}
.oi-card-title {
  padding: 8px 12px;
  font-size: 12px;
  font-weight: 500;
  background: var(--el-fill-color-light);
  border-bottom: 1px solid var(--el-border-color-lighter);
}
.oi-card-body { display: flex; flex-direction: column; gap: 10px; padding: 10px 12px; }
</style>
