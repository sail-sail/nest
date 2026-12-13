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
  gap: 10px;
}
.oi-row > :deep(*) { flex: 1 1 0; min-width: 0; }
</style>
