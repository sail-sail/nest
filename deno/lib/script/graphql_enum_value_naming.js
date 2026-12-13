// 前端 codegen 的枚举成员名转换函数, 由 graphql_codegen_config.ts 的 namingConvention.enumValues 引用
//
// 默认规则是 pascalCase; 但 SortOrderEnum 同时有 asc 和 ASC, 两个都会转成 Asc,
// 生成的前端 TS 枚举里就成了重复标识符. 这里把全大写的那两个单独映射成 AscUpper/DescUpper,
// 其余枚举值仍走默认规则, 生成结果与不配置时完全一致.
//
// 与 rust 侧 rust/generated/common/script/graphql_enum_value_naming.js 保持一致.
const { createRequire } = require("module");

// change-case-all 是 codegen 的传递依赖, 这里从插件自身位置解析, 不额外装包
const codegenRequire = createRequire(require.resolve("@graphql-codegen/typescript"));
const { pascalCase } = codegenRequire("change-case-all");

module.exports.convertEnumValueName = function convertEnumValueName(name) {
  if (name === "ASC") {
    return "AscUpper";
  }
  if (name === "DESC") {
    return "DescUpper";
  }
  return pascalCase(name);
};
