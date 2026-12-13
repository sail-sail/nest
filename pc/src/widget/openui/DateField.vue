<script setup lang="ts">
import { useStateField, type ComponentRenderProps } from "@openuidev/vue-lang";
import CustomDatePicker from "@/components/CustomDatePicker.vue";

import { registerFormField } from "./form-fields";
import type { DateFieldSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof DateFieldSchema>>();

registerFormField(p.props.name);

const field = useStateField(
  () => p.props.name,
  () => p.props.value,
);
</script>

<template>
  <div class="oi-field">
    <label class="oi-field-label">{{ p.props.label }}</label>
    <CustomDatePicker
      v-model="field.value"
      :type="p.props.type ?? 'date'"
      placeholder="请选择"
    />
  </div>
</template>

<style scoped>
.oi-field { display: flex; flex-direction: column; gap: 4px; }
.oi-field-label { font-size: 12px; color: var(--el-text-color-secondary); }
</style>
