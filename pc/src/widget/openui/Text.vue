<script setup lang="ts">
import type { ComponentRenderProps } from "@openuidev/vue-lang";
import type { TextSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof TextSchema>>();
</script>

<template>
  <p class="oi-text">{{ p.props.text }}</p>
</template>

<style scoped>
.oi-text {
  margin: 0;
  font-size: 12px;
  color: var(--el-text-color-regular);
}
</style>
