<script setup lang="ts">
import { useStateField, type ComponentRenderProps } from "@openuidev/vue-lang";
import CustomInput from "@/components/CustomInput.vue";

import { registerFormField } from "./form-fields";
import type { TextFieldSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof TextFieldSchema>>();

registerFormField(p.props.name);

const field = useStateField(
  () => p.props.name,
  () => p.props.value,
);
</script>

<template>
  <div class="oi-field">
    <label class="oi-field-label">{{ p.props.label }}</label>
    <CustomInput
      v-model="field.value"
      :placeholder="p.props.placeholder ?? '请输入'"
      :clearable="true"
      align="left"
    />
  </div>
</template>

<style scoped>
.oi-field { display: flex; flex-direction: column; gap: 4px; }
.oi-field-label { font-size: 12px; color: var(--el-text-color-secondary); }
</style>
