<template>
<div
  v-if="props.readonly !== true"
  v-bind="root_attrs"
  un-flex="~"
  un-items-center
  un-gap="x-1"
  un-w="full"
  class="custom_phone"
  @paste="onPaste"
>
  <div
    v-if="props.useIntl"
    class="custom_phone_area"
    :style="area_style"
  >
    <Vue3CountryIntl
      ref="countryIntlRef"
      v-model="area_code"
      type="phone"
      schema="input"
      :iso2="iso2"
      :only-value="true"
      :show-label-img="true"
      :clearable="false"
      :max-height="280"
      :disabled="props.disabled === true"
      :use-chinese="is_zh"
      :selected-text="is_zh ? '已选择' : 'Selected'"
      :placeholder="is_zh ? '搜索国家' : 'Search country'"
      @change="onCountryChange"
    ></Vue3CountryIntl>
  </div>
  <el-input
    ref="numberInputRef"
    v-model="number"
    v-bind="input_attrs"
    class="flex-[1_0_0] overflow-hidden"
    :placeholder="props.placeholder"
    :disabled="props.disabled"
    :clearable="props.clearable"
    :maxlength="max_length"
    :formatter="format_number"
    :parser="parse_number"
  ></el-input>
</div>
<CustomInput
  v-else
  v-bind="attrs"
  :model-value="modelValue"
  :placeholder="props.placeholder"
  :readonly-placeholder="props.placeholder"
  readonly
></CustomInput>
</template>

<script lang="ts" setup>
import Vue3CountryIntl from "vue3-country-intl";
import "vue3-country-intl/lib/vue3-country-intl.css";

import {
  componentSizeMap,
  useFormItem,
  useFormSize,
} from "element-plus";

import {
  lang,
} from "@/locales/index.ts";

defineOptions({
  inheritAttrs: false,
});

type CountryInfo = {
  iso2?: string;
  dialCode?: string;
};

type CountryIntlInstance = {
  getCountryInfo?: (value?: string | number, type?: string, iso2?: string) => CountryInfo | null;
  hide?: () => void;
};

/** 默认区号: 中国 */
const DEFAULT_AREA_CODE = "86";

/** 默认国家: 中国 */
const DEFAULT_ISO2 = "cn";

/** 电话字段最大长度, 与数据库 varchar(20) 保持一致 */
const PHONE_MAX_LENGTH = 20;

/** 区号被多个国家共用时的默认国家, 避免回显成冷门国家 */
const DEFAULT_ISO2_BY_AREA_CODE: Record<string, string> = {
  "1": "us",
  "7": "ru",
  "44": "gb",
  "47": "no",
  "61": "au",
  "212": "ma",
  "262": "re",
  "290": "sh",
  "358": "fi",
  "590": "gp",
  "599": "cw",
};

const props = withDefaults(
  defineProps<{
    placeholder?: string;
    clearable?: boolean;
    disabled?: boolean;
    readonly?: boolean;
    /** 是否启用区号选择器(Vue3CountryIntl); 业务确定是国内号码时可保持关闭 */
    useIntl?: boolean;
  }>(),
  {
    placeholder: undefined,
    clearable: true,
    disabled: undefined,
    readonly: undefined,
    useIntl: false,
  },
);

const modelValue = defineModel<string | null | undefined>();

/** 国家编码(ISO2), 启用区号选择器时随区号联动, 关闭时保持外部值, 可直接绑定落库 */
const iso2_model = defineModel<string | null | undefined>("iso2");

const emit = defineEmits<{
  (e: "change", value: string): void;
}>();

const {
  formItem,
} = useFormItem();

const form_size = useFormSize();

const attrs = useAttrs();

/** 是否中文环境: 国家名称、搜索与已选文案跟随系统语言 */
const is_zh = !lang || lang.toLowerCase().startsWith("zh");

const countryIntlRef = useTemplateRef<CountryIntlInstance>("countryIntlRef");

const numberInputRef = useTemplateRef<{
  focus?: () => void;
  blur?: () => void;
}>("numberInputRef");

/** 区号 */
let area_code = $ref(DEFAULT_AREA_CODE);

/** 国家编码, 区号 1/7/44 等被多个国家共用时用于准确定位 */
let iso2 = $ref(DEFAULT_ISO2);

/** 不含区号的号码 */
let number = $ref("");

/** 回填时暂停向外同步, 避免旧数据被自动改写 */
let is_hydrating = false;

/** 号码是否包含数字, 只有分隔符时视为空 */
const has_number = computed(() => /\d/.test(String(number ?? "")));

/** 号码最大长度: 非国内号码需要给 "+区号 " 前缀留出空间 */
const max_length = computed(() => {
  if (!props.useIntl || !area_code || area_code === DEFAULT_AREA_CODE) {
    return PHONE_MAX_LENGTH;
  }
  return Math.max(1, PHONE_MAX_LENGTH - area_code.length - 2);
});

/** 区号选择器高度跟随 el-form 尺寸, 避免和右侧输入框错位 */
const area_style = computed(() => {
  const size = form_size.value || "default";
  const height = componentSizeMap[size as keyof typeof componentSizeMap] ?? 32;
  return {
    "--custom-phone-height": `${ height }px`,
    "--custom-phone-font-size": size === "small" ? "12px" : "14px",
  };
});

/** class/style 留在根节点, 其余属性(含事件)透传给内部输入框 */
const input_attrs = computed(() => {
  const result: Record<string, unknown> = {};
  for (const [ key, value ] of Object.entries(attrs)) {
    if (key === "class" || key === "style") {
      continue;
    }
    result[key] = value;
  }
  return result;
});

const root_attrs = computed(() => ({
  class: attrs.class,
  style: attrs.style,
}));

/** 按区号查找国家信息 */
function find_country_info(code?: string) {
  const value = String(code ?? "").trim();
  if (!value) {
    return null;
  }
  return countryIntlRef.value?.getCountryInfo?.(value, "phone") ?? null;
}

/** 按国家编码查找国家信息 */
function find_country_info_by_iso2(code?: string | null) {
  const value = String(code ?? "").trim().toLowerCase();
  if (!value) {
    return null;
  }
  return countryIntlRef.value?.getCountryInfo?.(value, "country") ?? null;
}

/** 规范国家编码: 去空格转小写, 只接受两位字母 */
function normalize_iso2(value?: string | null) {
  const code = String(value ?? "").trim().toLowerCase();
  return /^[a-z]{2}$/.test(code) ? code : "";
}

/** 拆分电话号码为区号和号码, 兼容没有区号的旧数据 */
function split_phone(value?: string | null) {
  const raw = String(value ?? "").trim();
  if (!raw) {
    return {
      area_code: DEFAULT_AREA_CODE,
      iso2: DEFAULT_ISO2,
      number: "",
    };
  }
  // 带分隔符的国际号码, 如 "+86 13800138000"
  const separated = raw.match(/^\+(\d{1,4})[\s\-.]+(.+)$/);
  if (separated) {
    const area_code = separated[1];
    const info = find_country_info(area_code);
    return {
      area_code,
      iso2: DEFAULT_ISO2_BY_AREA_CODE[area_code] ?? info?.iso2 ?? DEFAULT_ISO2,
      number: separated[2].trim(),
    };
  }
  // 不带分隔符的国际号码, 如 "+8613800138000", 从长到短匹配已知区号
  if (raw.startsWith("+")) {
    const digits = raw.replace(/\D/g, "");
    for (let len = 3; len >= 1; len -= 1) {
      const area_code = digits.slice(0, len);
      const rest = digits.slice(len);
      if (!rest) {
        continue;
      }
      const info = find_country_info(area_code);
      if (info?.iso2) {
        return {
          area_code,
          iso2: DEFAULT_ISO2_BY_AREA_CODE[area_code] ?? info.iso2,
          number: rest,
        };
      }
    }
    // 识别不了的区号不当成国内号码, 避免把 "+999" 混进号码里
    return {
      area_code: DEFAULT_AREA_CODE,
      iso2: DEFAULT_ISO2,
      number: "",
    };
  }
  // 没有区号的按国内号码处理
  return {
    area_code: DEFAULT_AREA_CODE,
    iso2: DEFAULT_ISO2,
    number: raw,
  };
}

/** 拼接区号和号码: 国内号码保持原样, 国际号码存为 "+区号 号码" */
function compose_phone() {
  const value = String(number ?? "").trim();
  if (!value || !/\d/.test(value)) {
    return "";
  }
  if (!props.useIntl || !area_code || area_code === DEFAULT_AREA_CODE) {
    return value;
  }
  return `+${ area_code } ${ value }`;
}

/** 用外部值回填区号和号码 */
function hydrate(value?: string | null) {
  // 只读态直接展示 modelValue, 不拆分区号, 避免切换可编辑前误改国家
  if (props.readonly) {
    return;
  }
  is_hydrating = true;
  const raw = String(value ?? "").trim();
  const preferred = normalize_iso2(iso2_model.value);
  const preferred_info = preferred ? find_country_info_by_iso2(preferred) : null;

  if (!props.useIntl) {
    // 纯国内模式: 原样回填, 不解析也不改写号码
    area_code = DEFAULT_AREA_CODE;
    iso2 = preferred || DEFAULT_ISO2;
    number = raw;
    nextTick(() => {
      is_hydrating = false;
    });
    return;
  }

  if (!raw) {
    // 空号码时保留外部已选国家, 避免打开表单就被重置
    iso2 = preferred || DEFAULT_ISO2;
    area_code = preferred_info?.dialCode ? String(preferred_info.dialCode) : DEFAULT_AREA_CODE;
    number = "";
    nextTick(() => {
      is_hydrating = false;
    });
    return;
  }

  const parsed = split_phone(raw);
  if (preferred) {
    if (!preferred_info) {
      // 区号选择器还没挂载, 先保留外部国家, 切到可编辑时会重新回填
      iso2 = preferred;
    } else if (preferred_info.iso2 && String(preferred_info.dialCode) === parsed.area_code) {
      // 外部国家与号码区号一致时优先保留, 用于区分 +1 的 US/CA 这类共享区号
      iso2 = preferred;
    } else {
      iso2 = parsed.iso2;
    }
  } else {
    iso2 = parsed.iso2;
  }
  area_code = parsed.area_code;
  number = parsed.number;
  nextTick(() => {
    is_hydrating = false;
  });
}

/** 号码输入过滤, 只保留数字和常用分隔符, "+" 由区号选择器负责 */
function parse_number(value: string): string {
  return String(value ?? "").replace(/[^\d\-()\s./]/g, "").slice(0, max_length.value);
}

/** 号码显示格式化, 原样返回(与 parse_number 配合使用) */
function format_number(value: string): string {
  return String(value ?? "");
}

/** 粘贴完整国际号码时自动拆分区号, 避免 "+区号" 被写进号码 */
function onPaste(event: ClipboardEvent) {
  const target = event.target as HTMLElement | null;
  // 只处理号码框, 不拦截区号搜索框
  if (!target || target.closest(".custom_phone_area")) {
    return;
  }
  const text = event.clipboardData?.getData("text")?.trim() ?? "";
  if (!text.startsWith("+")) {
    return;
  }
  if (!props.useIntl) {
    // 纯国内模式: 只去掉可能存在的 "+86" 前缀
    const domestic = text.replace(/^\+\s*86[\s-]*/, "");
    if (domestic === text || !domestic) {
      return;
    }
    event.preventDefault();
    number = parse_number(domestic);
    return;
  }
  const parsed = split_phone(text);
  if (!parsed.number) {
    return;
  }
  event.preventDefault();
  area_code = parsed.area_code;
  iso2 = parsed.iso2;
  number = parsed.number.slice(0, max_length.value);
}

/** 把当前国家同步给外部 v-model:iso2; 空表单不主动写默认值 */
function sync_iso2_model(force = false) {
  if (!iso2) {
    return;
  }
  if (!force && !has_number.value) {
    return;
  }
  if (iso2_model.value === iso2) {
    return;
  }
  iso2_model.value = iso2;
}

/** 选择国家后同步区号/国家编码并收起列表 */
function onCountryChange(country?: CountryInfo) {
  if (country?.dialCode) {
    area_code = String(country.dialCode);
  }
  if (country?.iso2) {
    iso2 = country.iso2.toLowerCase();
  }
  // 区号变长后号码上限会变小, 及时截断, 避免写入超出数据库长度
  if (number.length > max_length.value) {
    number = number.slice(0, max_length.value);
  }
  sync_iso2_model(true);
  countryIntlRef.value?.hide?.();
}

/** 组装号码并同步到 v-model; 返回是否发生了变更 */
function sync_model() {
  if (is_hydrating) {
    return false;
  }
  const value = compose_phone();
  if (value === (modelValue.value ?? "")) {
    return false;
  }
  modelValue.value = value;
  emit("change", value);
  return true;
}

watch(() => number, () => {
  sync_model();
});

// 区号变化不会触发 el-input 的校验, 这里补一次
watch(() => area_code, () => {
  if (sync_model()) {
    formItem?.validate("change").catch(() => { });
  }
});

// 号码非空时把推导出的国家同步给外部, 供业务落库
watch([
  () => iso2,
  () => number,
], () => {
  sync_iso2_model();
});

// 外部国家变化时反向联动; 等本轮 prop 同步完成再处理, 避免和号码回填互相覆盖
watch(iso2_model, async (value) => {
  if (!props.useIntl) {
    return;
  }
  const normalized = normalize_iso2(value);
  if (!normalized) {
    return;
  }
  await nextTick();
  if (is_hydrating || normalized === iso2) {
    return;
  }
  const info = find_country_info_by_iso2(normalized);
  if (!info?.iso2) {
    return;
  }
  const dial_code = String(info.dialCode ?? "");
  if (dial_code && dial_code !== area_code) {
    if (has_number.value) {
      // 已有号码时以号码区号为准, 把国家纠正回来, 避免改写号码
      sync_iso2_model(true);
      return;
    }
    area_code = dial_code;
  }
  iso2 = normalized;
});

watch(modelValue, (value) => {
  if ((value ?? "") === compose_phone()) {
    return;
  }
  hydrate(value);
});

// 切回可编辑或切换国内/国际模式时重新回填, 此时区号选择器才挂载完成
watch([
  () => props.readonly,
  () => props.useIntl,
], async ([ readonly ]) => {
  if (readonly) {
    return;
  }
  await nextTick();
  hydrate(modelValue.value);
});

onMounted(() => {
  hydrate(modelValue.value);
});

defineExpose({
  focus() {
    numberInputRef.value?.focus?.();
  },
  blur() {
    numberInputRef.value?.blur?.();
  },
});
</script>

<style lang="scss" scoped>
.custom_phone {
  .custom_phone_area {
    flex: none;
    width: 112px;
  }

  :deep(.country-intl-input) {
    height: var(--custom-phone-height, 32px);
    padding: 0 20px 0 8px;
    border-color: var(--el-border-color);
    border-radius: var(--el-border-radius-base);
    background-color: var(--el-fill-color-blank);
    color: var(--el-text-color-regular);
    font-size: var(--custom-phone-font-size, 14px);
    line-height: calc(var(--custom-phone-height, 32px) - 2px);
  }

  :deep(.country-intl-input:focus),
  :deep(.vue-country-intl-inputer.is-focused .country-intl-input) {
    border-color: var(--el-color-primary);
  }

  :deep(.vue-country-disabled .country-intl-input) {
    border-color: var(--el-disabled-border-color);
    background-color: var(--el-disabled-bg-color);
  }

  :deep(.country-intl-label) {
    padding: 0 8px;
    border-radius: var(--el-border-radius-base);
    background-color: var(--el-fill-color-blank);
    color: var(--el-text-color-regular);
    font-size: var(--custom-phone-font-size, 14px);
    line-height: calc(var(--custom-phone-height, 32px) - 2px);
  }

  :deep(.vue-country-disabled .country-intl-label) {
    background-color: var(--el-disabled-bg-color);
    color: var(--el-disabled-text-color);
  }

  :deep(.country-intl-label .iti-flag) {
    margin-right: 4px;
  }

  :deep(.country-intl-label-text) {
    white-space: nowrap;
  }

  :deep(.dropdown-flag) {
    padding-right: 20px;
  }
}

/* 区号列表被 teleport 到 body, 不跟随选择器宽度, 否则国家名称会被挤掉 */
:global(.easyest-dropdown-transition) {
  min-width: 320px !important;
}

/* 国家名称过长时换行, 避免出现横向滚动条 */
:global(.easyest-dropdown-transition .vue-country-item) {
  white-space: normal;
}
</style>
