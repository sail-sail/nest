<script setup lang="ts">
import { RenderNode, type ComponentRenderProps } from "@openuidev/vue-lang";
import type { PageSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof PageSchema>>();
</script>

<template>
  <section class="oi-page">
    <h2 v-if="p.props.title" class="oi-page-title">{{ p.props.title }}</h2>
    <div class="oi-page-body">
      <RenderNode :value="p.props.children" />
    </div>
  </section>
</template>

<style scoped>
.oi-page { display: flex; flex-direction: column; gap: 12px; }
.oi-page-title { margin: 0; font-size: 15px; font-weight: 500; }
.oi-page-body { display: flex; flex-direction: column; gap: 10px; }
</style>
