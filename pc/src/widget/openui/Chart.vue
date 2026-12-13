<script setup lang="ts">
import type { ComponentRenderProps } from "@openuidev/vue-lang";
import CustomEChart from "@/components/CustomEChart.vue";

import type { ChartSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof ChartSchema>>();
</script>

<template>
  <CustomEChart :option="p.props.option" :height="p.props.height ?? '240px'" />
</template>
