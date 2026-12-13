<script setup lang="ts">
import { useStateField, type ComponentRenderProps } from "@openuidev/vue-lang";
import CustomInputNumber from "@/components/CustomInputNumber.vue";

import { registerFormField } from "./form-fields";
import type { NumberFieldSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof NumberFieldSchema>>();

registerFormField(p.props.name);

const field = useStateField(
  () => p.props.name,
  () => p.props.value,
);
</script>

<template>
  <div class="oi-field">
    <label class="oi-field-label">{{ p.props.label }}</label>
    <CustomInputNumber
      v-model="field.value"
      :precision="p.props.precision"
      align="left"
      placeholder="请输入"
    />
  </div>
</template>

<style scoped>
.oi-field { display: flex; flex-direction: column; gap: 4px; }
.oi-field-label { font-size: 12px; color: var(--el-text-color-secondary); }
</style>
