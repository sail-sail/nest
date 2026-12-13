import { inject, provide, reactive, type InjectionKey } from "vue";

/**
 * 表单字段登记表。
 *
 * `Form` 提交时要按名字把值捞出来, 但它只拿到 children 的值、看不到子组件的 props。
 * 与其让模型把字段名再抄一遍, 不如让字段自己登记: 字段组件 setup 时 `registerFormField`,
 * Form 提交时遍历这个名字集合。用 reactive Set 是为了表单里没字段时能给提示。
 */
export type FormFieldRegistry = Set<string>;

export const FORM_FIELDS: InjectionKey<FormFieldRegistry> = Symbol("openui-form-fields");

export function provideFormFields(): FormFieldRegistry {
  const fields = reactive(new Set<string>()) as FormFieldRegistry;
  provide(FORM_FIELDS, fields);
  return fields;
}

export function registerFormField(name: string | undefined) {
  if (!name) return;
  inject(FORM_FIELDS, null)?.add(name);
}
