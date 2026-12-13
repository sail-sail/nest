<script setup lang="ts">
import { useStateField, type ComponentRenderProps } from "@openuidev/vue-lang";

import { registerFormField } from "./form-fields";
import type { SelectFieldSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof SelectFieldSchema>>();

registerFormField(p.props.name);

const field = useStateField(
  () => p.props.name,
  () => p.props.value,
);
</script>

<template>
  <div class="oi-field">
    <label class="oi-field-label">{{ p.props.label }}</label>
    <el-select v-model="field.value" :placeholder="p.props.placeholder ?? '请选择'" style="width: 100%">
      <el-option
        v-for="option in p.props.options"
        :key="String(option.value)"
        :label="option.label"
        :value="option.value"
      />
    </el-select>
  </div>
</template>

<style scoped>
.oi-field { display: flex; flex-direction: column; gap: 4px; }
.oi-field-label { font-size: 12px; color: var(--el-text-color-secondary); }
</style>
