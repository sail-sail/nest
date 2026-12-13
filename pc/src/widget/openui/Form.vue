<script setup lang="ts">
import {
  provideFormName,
  RenderNode,
  useOpenUI,
  type ComponentRenderProps,
} from "@openuidev/vue-lang";
import { ElMessage } from "element-plus";
import { computed, inject, ref } from "vue";

import { readPayload } from "../mcp-bridge";
import { provideFormFields } from "./form-fields";
import type { FormSchema } from "./schemas";

const p = defineProps<ComponentRenderProps<typeof FormSchema>>();

/** 让里面的字段绑到这个表单名下, useStateField 会自动跟随 */
const formName = computed(() => p.props.name);
provideFormName(formName);

/** 字段自己登记进来, 提交时按名字取值 */
const fields = provideFormFields();

const { getFieldValue } = useOpenUI();

const widget = inject<{
  callTool: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
} | null>("rustWidget", null);

const submitting = ref(false);
const message = ref("");
const failed = ref(false);

function collect() {
  const input: Record<string, unknown> = {};
  for (const name of fields) {
    const value = getFieldValue(formName.value, name);
    if (value === undefined || value === null || value === "") continue;
    input[name] = value;
  }
  return input;
}

/** 直接走 graphql_execute: 权限、租户、审计都由后端照常校验 */
async function submit() {
  if (!widget || submitting.value) return;
  const input = collect();
  submitting.value = true;
  message.value = "";
  failed.value = false;
  try {
    const response = await widget.callTool("graphql_execute", {
      query: p.props.mutation,
      variables: { input },
    });
    const payload = readPayload(response);
    const errors = (payload?.errors ?? []) as { message?: string }[];
    if (errors.length > 0) {
      failed.value = true;
      message.value = errors.map((item) => item.message ?? "提交失败").join("; ");
      ElMessage.error(message.value);
    } else {
      const data = payload?.data ?? {};
      const ids = Object.values(data).flat();
      message.value = `已保存: ${ids.join(", ") || "成功"}`;
      ElMessage.success("已保存");
    }
  } catch (error) {
    failed.value = true;
    message.value = error instanceof Error ? error.message : String(error);
    ElMessage.error(message.value);
  } finally {
    submitting.value = false;
  }
}
</script>

<template>
  <section class="oi-form">
    <header class="oi-form-title">{{ p.props.title }}</header>
    <div class="oi-form-body">
      <p v-if="!fields.size" class="oi-form-tip">表单里还没有可提交的字段</p>
      <div class="oi-form-children">
        <RenderNode :value="p.props.children" />
      </div>
      <p v-if="message" class="oi-form-msg" :class="{ 'is-error': failed }">{{ message }}</p>
      <el-button type="primary" :loading="submitting" class="oi-form-submit" @click="submit">
        {{ p.props.submitLabel ?? "保存" }}
      </el-button>
    </div>
  </section>
</template>

<style scoped>
.oi-form { border: 1px solid var(--el-border-color-lighter); border-radius: 8px; overflow: hidden; }
.oi-form-title { padding: 8px 12px; font-size: 12px; font-weight: 500; background: var(--el-fill-color-light); border-bottom: 1px solid var(--el-border-color-lighter); }
.oi-form-body { display: flex; flex-direction: column; gap: 10px; padding: 10px 12px; }
/* 容器通常有 ~950px 宽: 字段按 320px 起排, 自动落成两列, 不再让 8 个字段竖成一列 */
.oi-form-children {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
  gap: 10px 14px;
}
/* 说明性文字/分隔线之类要占满整行 */
.oi-form-children > :deep(.oi-text) { grid-column: 1 / -1; }
.oi-form-tip { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); }
.oi-form-msg { margin: 0; font-size: 12px; color: var(--el-color-success); word-break: break-all; }
.oi-form-msg.is-error { color: var(--el-color-danger); }
.oi-form-submit { align-self: flex-start; }
</style>
