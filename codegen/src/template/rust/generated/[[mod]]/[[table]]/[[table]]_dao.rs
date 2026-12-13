<#
const hasOrderBy = columns.some((column) => column.COLUMN_NAME === 'order_by');
const hasPassword = columns.some((column) => column.isPassword);
const hasLocked = columns.some((column) => column.COLUMN_NAME === "is_locked");
const hasEnabled = columns.some((column) => column.COLUMN_NAME === "is_enabled");
const hasDefault = columns.some((column) => column.COLUMN_NAME === "is_default");
const hasTenantId = columns.some((column) => column.COLUMN_NAME === "tenant_id");
const hasIsSys = columns.some((column) => column.COLUMN_NAME === "is_sys");
const hasMany2manyNotInline = columns.some((column) => {
  if (column.ignoreCodegen) {
    return false;
  }
  if (column.isVirtual) {
    return false;
  }
  const foreignKey = column.foreignKey;
  if (foreignKey && foreignKey.type === "many2many" && !column.inlineMany2manyTab) {
    return true;
  }
  return false;
});
const hasMany2many = columns.some((column) => {
  if (column.ignoreCodegen) {
    return false;
  }
  if (column.isVirtual) {
    return false;
  }
  const foreignKey = column.foreignKey;
  if (foreignKey && foreignKey.type === "many2many") {
    return true;
  }
  return false;
});
const hasCreateTime = columns.some((column) => column.COLUMN_NAME === "create_time");
const hasIsMonth = columns.some((column) => column.isMonth);
const hasIsDeleted = columns.some((column) => column.COLUMN_NAME === "is_deleted");
/**
 * 唯一键中的自引用外键列(树形表的 parent_id 等): 空 id 代表"无上级"(根级),
 * 插入时缺省会落成列默认值(空串), 因此校验前需把缺省值补成空 id, 保证根级也参与同级唯一校验
 */
const selfFkUniqueColumns = (opts?.uniques || [ ])
  .flat()
  .filter((unique, index, list) => list.indexOf(unique) === index)
  .filter((unique) => {
    const column = columns.find((item) => item.COLUMN_NAME === unique);
    if (!column) return false;
    if (column.ignoreCodegen) return false;
    if (column.isVirtual) return false;
    if (column.isPassword) return false;
    if (column.isEncrypt) return false;
    const foreignKey = column.foreignKey;
    if (!foreignKey) return false;
    if (foreignKey.type === "many2many") return false;
    if (foreignKey.table !== table) return false;
    if (foreignKey.mod != null && foreignKey.mod !== mod) return false;
    return true;
  });
/**
 * 自引用外键列里的非空列: 只有这类列的缺省值会落成空串(根级), 才能补空 id;
 * 可空列缺省即 NULL, 补空串会改变落库语义, 不参与该处理
 */
const selfFkNotNullUniqueColumns = selfFkUniqueColumns.filter((unique) => {
  const column = columns.find((item) => item.COLUMN_NAME === unique);
  return column && column.IS_NULLABLE !== "YES";
});
const hasInlineForeignTabs = opts?.inlineForeignTabs && opts?.inlineForeignTabs.length > 0;
const hasIsIcon = columns.some((column) => column.isIcon);
const inlineForeignTabs = opts?.inlineForeignTabs || [ ];
const Table_Up = tableUp.split("_").map(function(item) {
  return item.substring(0, 1).toUpperCase() + item.substring(1);
}).join("");
const tableUP = tableUp.split("_").map(function(item) {
  return item.substring(0, 1).toUpperCase() + item.substring(1);
}).join("");
const hasDict = columns.some((column) => {
  if (column.ignoreCodegen) return false;
  if (column.isVirtual) return false;
  const column_name = column.COLUMN_NAME;
  if (column_name === "id") return false;
  if (
    column_name === "tenant_id" ||
    column_name === "is_sys" ||
    column_name === "is_deleted"
  ) return false;
  const column_comment = column.COLUMN_COMMENT || "";
  if (!column.dict) return false;
  return true;
});
const hasDictbiz = columns.some((column) => {
  if (column.ignoreCodegen) return false;
  if (column.isVirtual) return false;
  const column_name = column.COLUMN_NAME;
  if (column_name === "id") return false;
  if (
    column_name === "tenant_id" ||
    column_name === "is_sys" ||
    column_name === "is_deleted"
  ) return false;
  const column_comment = column.COLUMN_COMMENT || "";
  if (!column.dictbiz) return false;
  return true;
});
const hasDictModelLabel = columns.some((column) => {
  if (column.ignoreCodegen) {
    return false;
  }
  if (column.isVirtual) {
    return false;
  }
  const column_name = column.COLUMN_NAME;
  if (column_name === "id") return false;
  if (column_name === "is_sys") return false;
  if (column_name === "is_deleted") return false;
  const modelLabel = column.modelLabel;
  if (modelLabel) return false;
  return column.dict;
});
const hasDictbizModelLabel = columns.some((column) => {
  if (column.ignoreCodegen) {
    return false;
  }
  if (column.isVirtual) {
    return false;
  }
  const column_name = column.COLUMN_NAME;
  if (column_name === "id") return false;
  if (column_name === "is_sys") return false;
  if (column_name === "is_deleted") return false;
  const modelLabel = column.modelLabel;
  if (modelLabel) return false;
  return column.dictbiz;
});
const hasEncrypt = columns.some((column) => {
  if (column.ignoreCodegen) {
    return false;
  }
  if (column.isVirtual) {
    return false;
  }
  return !!column.isEncrypt;
});
const langTableExcludeArr = [
  "id",
  "lang_id",
  "create_usr_id",
  "create_usr_id_lbl",
  "create_time",
  "update_usr_id",
  "update_usr_id_lbl",
  "update_time",
  "is_deleted",
  "tenant_id",
  "deleted_usr_id",
  "deleted_usr_id_lbl",
  "deleted_time",
];
langTableExcludeArr.push(`${ table }_id`);
const langTableRecords = [ ];
for (let i = 0; i < (opts.langTable?.records?.length || 0); i++) {
  const record = opts.langTable.records[i];
  const column_name = record.COLUMN_NAME;
  if (
    langTableExcludeArr.includes(column_name)
  ) continue;
  langTableRecords.push(record);
}
const autoCodeColumn = columns.find((item) => item.autoCode);

// 审核
const hasAudit = !!opts?.audit;
let hasReviewed = false;
let auditColumn = "";
let auditMod = "";
let auditTable = "";
if (hasAudit) {
  auditColumn = opts.audit.column;
  auditMod = opts.audit.auditMod;
  auditTable = opts.audit.auditTable;
  // 是否有复核
  hasReviewed = opts?.audit?.hasReviewed;
}
const auditTableUp = auditTable.substring(0, 1).toUpperCase()+auditTable.substring(1);
const auditTable_Up = auditTableUp.split("_").map(function(item) {
  return item.substring(0, 1).toUpperCase() + item.substring(1);
}).join("");
const auditTableSchema = opts?.audit?.auditTableSchema;

const inline_column_modelLabels = [ ];
for (const inlineForeignTab of inlineForeignTabs) {
  const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
  const inline_column = inlineForeignSchema.columns.find(function(item) {
    return item.COLUMN_NAME === inlineForeignTab.column;
  });
  if (!inline_column) {
    throw `表: ${ mod }_${ table } 的 inlineForeignTabs 中的 ${ inlineForeignTab.mod }_${ inlineForeignTab.table } 的列 ${ inlineForeignTab.column } 不存在`;
    process.exit(1);
  }
  const inline_column_modelLabel = inline_column.modelLabel;
  if (inline_column_modelLabel) {
    inline_column_modelLabels.push(inline_column_modelLabel);
  }
}

// 根据关键字搜索
const searchByKeyword = opts?.searchByKeyword;

const hasSummary = columns.some((column) => column.showSummary);

const findByIdTableUps = [ ];
const findOneTableUps = [ ];
const findAllTableUps = [ ];
const createTableUps = [ ];
const deleteByIdsTableUps = [ ];
const revertByIdsTableUps = [ ];
const updateByIdTableUps = [ ];
const forceDeleteByIdsUps = [ ];
const equalsByUniqueTableUps = [ ];
const searchTableUps = [ ];
#>
#![allow(clippy::clone_on_copy)]
#![allow(clippy::redundant_clone)]
#![allow(clippy::collapsible_if)]

#[allow(unused_imports)]
use serde::{Serialize, Deserialize};
#[allow(unused_imports)]
use std::collections::HashMap;
#[allow(unused_imports)]
use std::collections::HashSet;

use color_eyre::eyre::{Result, eyre};
#[allow(unused_imports)]
use tracing::{info, error};<#
if (cache) {
#>

use crate::common::cache::cache_dao;<#
}
#><#
if (hasPassword) {
#>
use crate::common::auth::auth_dao::get_password;<#
}
#><#
if (hasIsMonth) {
#>
use chrono::Datelike;<#
}
#>
#[allow(unused_imports)]
use crate::common::util::string::sql_like;
#[allow(unused_imports)]
use crate::common::gql::model::SortOrderEnum;<#
if (hasMany2manyNotInline) {
#>

use crate::common::util::dao::{
  many2many_update,
  ManyOpts,
};<#
}
#><#
if (hasEncrypt) {
#>

use crate::common::util::dao::encrypt;<#
}
#><#
if (hasDataPermit()) {
#>

#[allow(unused_imports)]
use crate::base::data_permit::data_permit_model::{
  DataPermitType,
  DataPermitScope,
};
use crate::common::data_permit::data_permit_dao::get_data_permits;
#[allow(unused_imports)]
use crate::common::dept::dept_dao::{
  get_dept_ids,
  get_auth_dept_ids,
  get_parents_dept_ids,
  get_auth_and_parents_dept_ids,
  get_auth_and_children_dept_ids,
};
use crate::common::role::role_dao::{
  get_role_ids,
  get_auth_role_ids,
};<#
}
#><#
if (opts?.isUseDynPageFields) {
#>


use crate::base::dyn_page::dyn_page_model::{
  DynPageSearch,
};
use crate::base::dyn_page::dyn_page_dao::{
  find_one_dyn_page,
};

use crate::base::dyn_page_val::dyn_page_val_model::{
  DynPageValInput,
  DynPageValSearch,
};
use crate::base::dyn_page_val::dyn_page_val_dao::{
  find_all_dyn_page_val,
  update_by_id_dyn_page_val,
  create_dyn_page_val,
};<#
}
#>

#[allow(unused_imports)]
use crate::common::context::{
  get_auth_id,
  get_auth_tenant_id,
  execute,
  query,
  query_one,
  get_now,
  get_req_id,
  QueryArgs,
  Options,
  FIND_ALL_IDS_LIMIT,
  MAX_SAFE_INTEGER,
  get_find_all_result_limit,
  CountModel,
  UniqueType,<#
  if (hasOrderBy) {
  #>
  OrderByModel,<#
  }
  #>
  get_short_uuid,
  get_order_by_query,
  get_page_query,
  del_caches,
  get_is_debug,
  get_is_silent_mode,
  get_is_creating,<#
  if (hasOrgId) {
  #>
  get_auth_org_id,<#
  }
  #>
};
use crate::common::exceptions::service_exception::ServiceException;
use crate::common::validators::ValidateMode;<#
if (hasIsIcon) {
#>

use sha2::Digest;
use base64::Engine;
use base64::engine::general_purpose;

use crate::common::oss::oss_dao::{
  head_object,
  get_object,
  put_object,
};<#
}
#><#
if (isUseI18n) {
#>

use crate::common::i18n::i18n_dao;<#
}
#>

use crate::common::gql::model::{
  PageInput,
  SortInput,
};<#
if (hasAudit && auditTable_Up && !findAllTableUps.includes(auditTable_Up)) {
#><#
const hasFindByIdTableUps = findAllTableUps.includes(auditTable_Up);
if (!hasFindByIdTableUps) {
  findAllTableUps.push(auditTable_Up);
#>

use crate::<#=auditMod#>::<#=auditTable#>::<#=auditTable#>_dao::find_all_<#=auditTable#>;<#
}
#><#
const hasSearchTableUps = searchTableUps.includes(auditTable_Up);
if (!hasSearchTableUps) {
  searchTableUps.push(auditTable_Up);
#>
use crate::<#=auditMod#>::<#=auditTable#>::<#=auditTable#>_model::<#=auditTable_Up#>Search;<#
}
#><#
}
#><#
  if (hasDict) {
#>

use crate::common::dict_detail::dict_detail_dao::get_dict;<#
  }
#><#
  if (hasDictbiz) {
#>

use crate::common::dictbiz_detail::dictbiz_detail_dao::get_dictbiz;<#
  }
#><#
if (opts?.langTable && isUseI18n) {
#>

use crate::common::lang::lang_dao::get_lang_id;
use crate::base::lang::lang_model::LangId;<#
}
#><#
if (isUseI18n) {
#>
use crate::common::i18n::i18n_dao::get_server_i18n_enable;<#
}
#>

use super::<#=table#>_model::*;<#
for (const inlineForeignTab of inlineForeignTabs) {
  const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
  const table = inlineForeignTab.table;
  const mod = inlineForeignTab.mod;
  const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
  const Table_Up = tableUp.split("_").map(function(item) {
    return item.substring(0, 1).toUpperCase() + item.substring(1);
  }).join("");
  const hasIsDeleted = inlineForeignSchema.columns.some(function(item) {
    return item.COLUMN_NAME === "is_deleted";
  });
  if (
    findAllTableUps.includes(Table_Up) &&
    createTableUps.includes(Table_Up) &&
    deleteByIdsTableUps.includes(Table_Up) &&
    revertByIdsTableUps.includes(Table_Up) &&
    updateByIdTableUps.includes(Table_Up) &&
    forceDeleteByIdsUps.includes(Table_Up)
  ) {
    continue;
  }
  const hasFindAllTableUps = findAllTableUps.includes(Table_Up);
  if (!hasFindAllTableUps) {
    findAllTableUps.push(Table_Up);
  }
  const hasCreateTableUps = createTableUps.includes(Table_Up);
  if (!hasCreateTableUps) {
    createTableUps.push(Table_Up);
  }
  const hasDeleteByIdsTableUps = deleteByIdsTableUps.includes(Table_Up);
  if (!hasDeleteByIdsTableUps) {
    deleteByIdsTableUps.push(Table_Up);
  }
  const hasRevertByIdsTableUps = revertByIdsTableUps.includes(Table_Up);
  if (!hasRevertByIdsTableUps) {
    revertByIdsTableUps.push(Table_Up);
  }
  const hasUpdateByIdTableUps = updateByIdTableUps.includes(Table_Up);
  if (!hasUpdateByIdTableUps) {
    updateByIdTableUps.push(Table_Up);
  }
  const hasForceDeleteByIdsUps = forceDeleteByIdsUps.includes(Table_Up);
  if (!hasForceDeleteByIdsUps) {
    forceDeleteByIdsUps.push(Table_Up);
  }
#>

// <#=inlineForeignTab.label#>
#[allow(unused_imports)]
use crate::<#=mod#>::<#=table#>::<#=table#>_dao::{<#
  if (!hasFindAllTableUps) {
  #>
  find_all_<#=table#>,<#
  }
  #><#
  if (!hasCreateTableUps) {
  #>
  create_<#=table#>,<#
  }
  #><#
  if (!hasDeleteByIdsTableUps) {
  #>
  delete_by_ids_<#=table#>,<#
  }
  #><#
  if (hasIsDeleted && !hasRevertByIdsTableUps) {
  #>
  revert_by_ids_<#=table#>,<#
  }
  #><#
  if (!hasUpdateByIdTableUps) {
  #>
  update_by_id_<#=table#>,<#
  }
  #><#
  if (hasIsDeleted && !hasForceDeleteByIdsUps) {
  #>
  force_delete_by_ids_<#=table#>,<#
  }
  #>
};<#
}
#><#
for (let i = 0; i < columns.length; i++) {
  const column = columns[i];
  if (column.ignoreCodegen) continue;
  if (column.isVirtual) continue;
  const column_name = column.COLUMN_NAME;
  const table_comment = column.COLUMN_COMMENT;
  let is_nullable = column.IS_NULLABLE === "YES";
  const foreignKey = column.foreignKey;
  const foreignTable = foreignKey && foreignKey.table;
  const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
  const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
    return item.substring(0, 1).toUpperCase() + item.substring(1);
  }).join("");
  let data_type = column.DATA_TYPE;
  const many2many = column.many2many;
  if (!many2many || !foreignKey) continue;
  if (!column.inlineMany2manyTab) continue;
  const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
  const table = many2many.table;
  const mod = many2many.mod;
  if (!inlineMany2manySchema) {
    throw `表: ${ mod }_${ table } 的 inlineMany2manyTab 中的 ${ foreignKey.mod }_${ foreignKey.table } 不存在`;
    process.exit(1);
  }
  const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
  const Table_Up = tableUp.split("_").map(function(item) {
    return item.substring(0, 1).toUpperCase() + item.substring(1);
  }).join("");
  if (
    findAllTableUps.includes(Table_Up) &&
    createTableUps.includes(Table_Up) &&
    deleteByIdsTableUps.includes(Table_Up) &&
    revertByIdsTableUps.includes(Table_Up) &&
    updateByIdTableUps.includes(Table_Up) &&
    forceDeleteByIdsUps.includes(Table_Up) &&
    equalsByUniqueTableUps.includes(Table_Up)
  ) {
    continue;
  }
  const hasFindAllTableUps = findAllTableUps.includes(Table_Up);
  if (!hasFindAllTableUps) {
    findAllTableUps.push(Table_Up);
  }
  const hasCreateTableUps = createTableUps.includes(Table_Up);
  if (!hasCreateTableUps) {
    createTableUps.push(Table_Up);
  }
  const hasDeleteByIdsTableUps = deleteByIdsTableUps.includes(Table_Up);
  if (!hasDeleteByIdsTableUps) {
    deleteByIdsTableUps.push(Table_Up);
  }
  const hasRevertByIdsTableUps = revertByIdsTableUps.includes(Table_Up);
  if (!hasRevertByIdsTableUps) {
    revertByIdsTableUps.push(Table_Up);
  }
  const hasUpdateByIdTableUps = updateByIdTableUps.includes(Table_Up);
  if (!hasUpdateByIdTableUps) {
    updateByIdTableUps.push(Table_Up);
  }
  const hasForceDeleteByIdsUps = forceDeleteByIdsUps.includes(Table_Up);
  if (!hasForceDeleteByIdsUps) {
    forceDeleteByIdsUps.push(Table_Up);
  }
  const hasEqualsByUniqueTableUps = equalsByUniqueTableUps.includes(Table_Up);
  if (!hasEqualsByUniqueTableUps) {
    equalsByUniqueTableUps.push(Table_Up);
  }
#>

// <#=table_comment#>
use crate::<#=mod#>::<#=table#>::<#=table#>_dao::{<#
  if (!hasFindAllTableUps) {
  #>
  find_all_<#=table#>,<#
  }
  #><#
  if (!hasCreateTableUps) {
  #>
  create_<#=table#>,<#
  }
  #><#
  if (!hasDeleteByIdsTableUps) {
  #>
  delete_by_ids_<#=table#>,<#
  }
  #><#
  if (!hasRevertByIdsTableUps) {
  #>
  revert_by_ids_<#=table#>,<#
  }
  #><#
  if (!hasUpdateByIdTableUps) {
  #>
  update_by_id_<#=table#>,<#
  }
  #><#
  if (!hasForceDeleteByIdsUps) {
  #>
  force_delete_by_ids_<#=table#>,<#
  }
  #><#
  if (!hasEqualsByUniqueTableUps) {
  #>
  equals_by_unique_<#=table#>,<#
  }
  #>
};<#
}
#><#
// 如果有两个相同的 cascadeUpdateField 就报错
const cascadeUpdateFields = opts.cascadeUpdateFields || [ ];
const cascadeUpdateFieldMap = new Map();
const cascadeUpdateFieldTables = [ ];
const cascadeUpdateFieldWatchColumns = [ ];
for (const cascadeUpdateField of cascadeUpdateFields) {
  const key = `${cascadeUpdateField.mod}_${cascadeUpdateField.table}.${cascadeUpdateField.column}`;
  if (cascadeUpdateFieldMap.has(key)) {
    throw `表 ${mod}_${table} 的级联更新 cascadeUpdateFields 字段 ${JSON.stringify(cascadeUpdateField)} 重复`;
  }
  cascadeUpdateFieldMap.set(key, cascadeUpdateField);
  if (!cascadeUpdateFieldTables.some((item) => item.mod === cascadeUpdateField.mod && item.table === cascadeUpdateField.table)) {
    cascadeUpdateFieldTables.push({
      mod: cascadeUpdateField.mod,
      table: cascadeUpdateField.table,
      idColumn: cascadeUpdateField.idColumn,
      column: cascadeUpdateField.column,
    });
  }
  if (!cascadeUpdateFieldWatchColumns.includes(cascadeUpdateField.watchColumn)) {
    cascadeUpdateFieldWatchColumns.push(cascadeUpdateField.watchColumn);
  }
}

// 已经导入的ID列表
const modelIds = [ ];
modelIds.push(Table_Up + "Id");
#><#
const modelTableUps = [ ];
for (const inlineForeignTab of inlineForeignTabs) {
  const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
  if (!inlineForeignSchema) {
    throw `表: ${ mod }_${ table } 的 inlineForeignTabs 中的 ${ inlineForeignTab.mod }_${ inlineForeignTab.table } 不存在`;
    process.exit(1);
  }
  const table = inlineForeignTab.table;
  const mod = inlineForeignTab.mod;
  const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
  const Table_Up = tableUp.split("_").map(function(item) {
    return item.substring(0, 1).toUpperCase() + item.substring(1);
  }).join("");
  const hasModelTableUps = modelTableUps.includes(Table_Up);
  if (hasModelTableUps) {
    continue;
  }
  modelTableUps.push(Table_Up);
  const modelId = Table_Up + "ID";
  modelIds.push(modelId);
#>

// <#=inlineForeignTab.label#>
use crate::<#=mod#>::<#=table#>::<#=table#>_model::*;<#
}
#><#
for (let i = 0; i < columns.length; i++) {
  const column = columns[i];
  if (column.ignoreCodegen) continue;
  if (column.isVirtual) continue;
  const column_name = column.COLUMN_NAME;
  const table_comment = column.COLUMN_COMMENT;
  let is_nullable = column.IS_NULLABLE === "YES";
  const foreignKey = column.foreignKey;
  const foreignTable = foreignKey && foreignKey.table;
  const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
  const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
    return item.substring(0, 1).toUpperCase() + item.substring(1);
  }).join("");
  let data_type = column.DATA_TYPE;
  const many2many = column.many2many;
  if (!many2many || !foreignKey) continue;
  if (!column.inlineMany2manyTab) continue;
  const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
  const table = many2many.table;
  const mod = many2many.mod;
  if (!inlineMany2manySchema) {
    throw `表: ${ mod }_${ table } 的 inlineMany2manyTab 中的 ${ foreignKey.mod }_${ foreignKey.table } 不存在`;
    process.exit(1);
  }
  const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
  const Table_Up = tableUp.split("_").map(function(item) {
    return item.substring(0, 1).toUpperCase() + item.substring(1);
  }).join("");
  const hasModelTableUps = modelTableUps.includes(Table_Up);
  if (hasModelTableUps) {
    continue;
  }
  modelTableUps.push(Table_Up);
  const modelId = Table_Up + "ID";
  modelIds.push(modelId);
#>

// <#=table_comment#>
use crate::<#=mod#>::<#=table#>::<#=table#>_model::*;<#
}
#><#
if (hasTenantId && !modelIds.includes("TenantId")) {
#>

use crate::base::tenant::tenant_model::TenantId;<#
modelIds.push("TenantId");
#><#
}
#><#
for (let i = 0; i < columns.length; i++) {
  const column = columns[i];
  if (column.ignoreCodegen) continue;
  if (column.isVirtual) continue;
  const column_name = column.COLUMN_NAME;
  if (
    column_name === "tenant_id" ||
    column_name === "is_sys" ||
    column_name === "is_deleted"
  ) continue;
  const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
  if (column_name === 'id') continue;
  const data_type = column.DATA_TYPE;
  const column_type = column.COLUMN_TYPE?.toLowerCase() || "";
  const column_comment = column.COLUMN_COMMENT || "";
  const foreignKey = column.foreignKey;
  if (!foreignKey) {
    continue;
  }
  const foreignTable = foreignKey && foreignKey.table;
  const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
  const foreignTable_Up = foreignTableUp.split("_").map(function(item) {
    return item.substring(0, 1).toUpperCase() + item.substring(1);
  }).join("");
  const foreignSchema = optTables[foreignKey.mod + "_" + foreignTable];
  if (!foreignSchema) {
    throw `表: ${ mod }_${ table } 的外键 ${ foreignKey.mod }_${ foreignKey.table } 不存在`;
    process.exit(1);
  }
  const modelId = foreignTable_Up + "Id";
  if (modelIds.includes(modelId)) {
    continue;
  }
  modelIds.push(modelId);
#>
#[allow(unused_imports)]
use crate::<#=foreignKey.mod#>::<#=foreignTable#>::<#=foreignTable#>_model::<#=modelId#>;<#
}
#><#
if (
  (
    (hasCreateUsrId && hasCreateUsrIdLbl)
    || (hasUpdateUsrId && hasUpdateUsrIdLbl)
    || (hasDeleteUsrId && hasDeleteUsrIdLbl)
  )
  && !findByIdTableUps.includes(Table_Up)
) {
  const hasFindByIdTableUps = findByIdTableUps.includes(Table_Up);
  if (!hasFindByIdTableUps) {
    findByIdTableUps.push(Table_Up);
  }
#><#
if (table_name !== "base_usr") {
#>

use crate::base::usr::usr_dao::find_by_id_usr;<#
}
#><#
}
#><#
if (
  (hasCreateUsrId && hasCreateUsrIdLbl)
  || (hasUpdateUsrId && hasUpdateUsrIdLbl)
  || (hasDeleteUsrId && hasDeleteUsrIdLbl)
  || opts?.uniques?.some((item) => item.includes("create_usr_id"))
) {
#><#
if (!modelIds.includes("UsrId")) {
  modelIds.push("UsrId");
#>

use crate::base::usr::usr_model::UsrId;<#
}
#><#
}
#><#
if (opts?.isUseDynPageFields) {
#>

use crate::common::gql::model::JSONObject;<#
}
#><#
// 只有数据权限/动态页面字段查询才会在函数体内产生 await, 其余情况生成同步函数
const whereQueryIsAsync = !!opts?.isUseDynPageFields
  || (hasDataPermit() && hasCreateUsrId);
#>

#[allow(unused_variables)]
<#=whereQueryIsAsync ? "async " : ""#>fn get_where_query(
  args: &mut QueryArgs,
  search: Option<&<#=tableUP#>Search>,
  options: Option<&Options>,
) -> Result<String> {<#
  if (opts?.langTable && isUseI18n) {
  #>
  
  let server_i18n_enable = get_server_i18n_enable();<#
  }
  #><#
  if (hasIsDeleted) {
  #>
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);<#
  }
  #><#
  if (hasDataPermit() && hasCreateUsrId) {
  #>
  
  let data_permit_models = get_data_permits(
    get_page_path_<#=table#>(),
    options,
  ).await?;
  let has_create_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Create);
  let has_role_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Role);
  let has_dept_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Dept);
  let has_dept_parent_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::DeptParent);
  let has_tenant_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Tenant);<#
  }
  #>
  
  let mut where_query = String::with_capacity(80 * <#=columns.length#> * 6);<#
  if (hasIsDeleted) {
  #>
  
  where_query.push_str(" t.is_deleted=?");
  args.push(is_deleted.into());<#
  } else {
  #>
  
  where_query.push_str(" 1=1");<#
  }
  #>
  {
    if let Some(id) = search.and_then(|item| item.id) {
      where_query.push_str(" and t.id=?");
      args.push(id.into());
    }
  }
  {
    if let Some(ids) = search.and_then(|item| item.ids.as_deref()) {
      let arg = {
        if ids.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(ids.len());
          for id in ids {
            args.push(id.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.id in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }<#
  if (hasDataPermit() && hasCreateUsrId) {
  #>
  if !has_tenant_permit && !has_dept_permit && !has_role_permit && has_create_permit {
    let usr_id = get_auth_id().unwrap_or_default();
    where_query.push_str(" and t.create_usr_id=?");
    args.push(usr_id.into());
  } else if !has_tenant_permit && has_dept_parent_permit {
    let dept_ids = get_auth_and_children_dept_ids().await?;
    let arg = {
      if dept_ids.is_empty() {
        String::from("null")
      } else {
        let mut items = Vec::with_capacity(dept_ids.len());
        for dept_id in dept_ids {
          args.push(dept_id.into());
          items.push("?");
        }
        items.join(",")
      }
    };
    where_query.push_str(" and _permit_usr_dept_.dept_id in (");
    where_query.push_str(&arg);
    where_query.push(')');
  } else if !has_tenant_permit && has_dept_permit {
    let dept_ids = get_auth_dept_ids().await?;
    let arg = {
      if dept_ids.is_empty() {
        String::from("null")
      } else {
        let mut items = Vec::with_capacity(dept_ids.len());
        for dept_id in dept_ids {
          args.push(dept_id.into());
          items.push("?");
        }
        items.join(",")
      }
    };
    where_query.push_str(" and _permit_usr_dept_.dept_id in (");
    where_query.push_str(&arg);
    where_query.push(')');
  } else if !has_tenant_permit && has_role_permit {
    let role_ids = get_auth_role_ids().await?;
    let arg = {
      if role_ids.is_empty() {
        String::from("null")
      } else {
        let mut items = Vec::with_capacity(role_ids.len());
        for role_id in role_ids {
          args.push(role_id.into());
          items.push("?");
        }
        items.join(",")
      }
    };
    where_query.push_str(" and _permit_usr_role_.role_id in (");
    where_query.push_str(&arg);
    where_query.push(')');
  }<#
  }
  #><#
  if (hasTenantId) {
  #>
  {
    let tenant_id = {
      let tenant_id = match search {
        Some(item) => item.tenant_id,
        None => None,
      };
      match tenant_id {
        None => get_auth_tenant_id(),
        Some(item) => match item.as_str() {
          "" => None,
          _ => item.into(),
        },
      }
    };
    if let Some(tenant_id) = tenant_id {
      where_query.push_str(" and t.tenant_id=?");
      args.push(tenant_id.into());
    }
  }<#
  }
  #><#
  if (searchByKeyword) {
    const prop = searchByKeyword.prop;
    const prop_rust = rustKeyEscape(prop);
    const fields = searchByKeyword.fields;
  #>
  {
    let <#=prop_rust#>: Option<String> = match search {
      Some(item) => item.<#=prop_rust#>.clone(),
      None => None,
    };
    if let Some(<#=prop_rust#>) = <#=prop_rust#> && !<#=prop_rust#>.is_empty() {
      where_query.push_str(" and (");<#
      for (let i = 0; i < fields.length; i++) {
        const field = fields[i];
        const field_rust = rustKeyEscape(field);
      #><#
        if (i > 0) {
      #>
        
      where_query.push_str(" or");<#
        }
      #>
      where_query.push_str(" t.<#=field#> like ?");
      args.push(format!("%{}%", sql_like(&<#=prop_rust#>)).into());<#
      }
      #>
      where_query.push(')');
    }
  }<#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === 'id') continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const isIcon = column.isIcon;
    if (isIcon) {
      continue;
    }
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME); 
    const data_type = column.DATA_TYPE;
    const column_type = column.COLUMN_TYPE?.toLowerCase() || "";
    const column_comment = column.COLUMN_COMMENT || "";
    const isPassword = column.isPassword;
    if (isPassword) {
      continue;
    }
    if (column.isEncrypt) {
      continue;
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const modelLabel = column.modelLabel;
    const modelLabel_rust = rustKeyEscape(modelLabel);
    let is_nullable = column.IS_NULLABLE === "YES";
    let _data_type = "String";
    if (foreignKey && foreignKey.multiple) {
      _data_type = `Vec<${ foreignTable_Up }Id>`;
      is_nullable = true;
    } else if (foreignKey && !foreignKey.multiple) {
      _data_type = `${ foreignTable_Up }Id`;
    } else if (data_type === 'varchar') {
      _data_type = 'String';
    } else if (data_type === 'date') {
      _data_type = "chrono::NaiveDate";
    } else if (data_type === 'datetime') {
      _data_type = "chrono::NaiveDateTime";
    } else if (data_type === 'time') {
      _data_type = "chrono::NaiveTime";
    } else if (data_type === 'int' && !column_type.endsWith("unsigned")) {
      _data_type = 'i32';
    } else if (data_type === 'int' && column_type.endsWith("unsigned")) {
      _data_type = 'u32';
    } else if (data_type === 'json') {
      _data_type = 'String';
    } else if (data_type === 'text') {
      _data_type = 'String';
    } else if (data_type === 'tinyint' && !column_type.endsWith("unsigned")) {
      _data_type = 'i8';
    } else if (data_type === 'tinyint' && column_type.endsWith("unsigned")) {
      _data_type = 'u8';
    } else if (data_type === 'decimal') {
      _data_type = "rust_decimal::Decimal";
    }
    let foreignSchema = undefined;
    const foreignLangTableRecords = [ ];
    if (foreignKey) {
      foreignSchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      for (let i = 0; i < (foreignSchema.opts?.langTable?.records?.length || 0); i++) {
        const record = foreignSchema.opts?.langTable.records[i];
        const column_name = record.COLUMN_NAME;
        if (
          langTableExcludeArr.includes(column_name)
        ) continue;
        foreignLangTableRecords.push(record);
      }
    }
  #><#
    if ([
      "is_sys",
    ].includes(column_name)) {
  #>
  // <#=column_comment#>
  {
    let <#=column_name_rust#>: Option<Vec<<#=_data_type#>>> = match search {
      Some(item) => item.<#=column_name_rust#>.clone(),
      None => Default::default(),
    };
    if let Some(<#=column_name_rust#>) = <#=column_name_rust#> {
      let arg = {
        if <#=column_name_rust#>.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(<#=column_name_rust#>.len());
          for item in <#=column_name_rust#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.<#=column_name#> in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }<#
    } else if (foreignKey && foreignKey.type !== "many2many") {
  #>
  // <#=column_comment#>
  {
    if let Some(<#=column_name_rust#>) = search.and_then(|item| item.<#=column_name_rust#>.as_deref()) {
      let arg = {
        if <#=column_name_rust#>.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(<#=column_name_rust#>.len());
          for item in <#=column_name_rust#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.<#=column_name#> in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let <#=column_name#>_is_null: bool = match search {
      Some(item) => item.<#=column_name#>_is_null.unwrap_or(false),
      None => false,
    };
    if <#=column_name#>_is_null {
      where_query.push_str(" and t.<#=column_name#> is null");
    }
  }<#
    if (foreignKey.is_where_query_not_null) {
  #>
  {
    let <#=column_name#>_is_not_null: bool = match search {
      Some(item) => item.<#=column_name#>_is_not_null.unwrap_or(false),
      None => false,
    };
    if <#=column_name#>_is_not_null {
      where_query.push_str(" and t.<#=column_name#> is not null");
    }
  }<#
    }
  #><#
    if (modelLabel) {
  #>
  {<#
    if (!langTableRecords.some((record) => record.COLUMN_NAME === modelLabel)) {
    #>
    let <#=modelLabel_rust#>: Option<Vec<String>> = match search {
      Some(item) => item.<#=modelLabel_rust#>.clone(),
      None => None,
    };
    if let Some(<#=modelLabel_rust#>) = <#=modelLabel_rust#> {
      let arg = {
        if <#=modelLabel_rust#>.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(<#=modelLabel_rust#>.len());
          for item in <#=modelLabel_rust#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.<#=modelLabel#> in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }<#
    } else {
    #>
    let <#=modelLabel_rust#>: Option<Vec<String>> = match search {
      Some(item) => item.<#=modelLabel_rust#>.clone(),
      None => None,
    };
    if let Some(<#=modelLabel_rust#>) = <#=modelLabel_rust#> {
      let arg = {
        if <#=modelLabel_rust#>.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(<#=modelLabel_rust#>.len());
          for item in <#=modelLabel_rust#> {
            args.push(item.into());
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and (t.<#=modelLabel#> in (");
      where_query.push_str(&arg);
      where_query.push(')');<#
      if (isUseI18n) {
      #>
      if server_i18n_enable {
        where_query.push_str(" or <#=opts?.langTable.opts.table_name#>.<#=modelLabel#> in (");
        where_query.push_str(&arg);
        where_query.push(')');
      }<#
      }
      #>
      where_query.push(')');
    }<#
    }
    #>
    {
      let <#=modelLabel#>_like = match search {
        Some(item) => item.<#=modelLabel#>_like.clone(),
        None => None,
      };
      if let Some(<#=modelLabel#>_like) = <#=modelLabel#>_like {<#
        if (!langTableRecords.some((record) => record.COLUMN_NAME === modelLabel)) {
        #>
        if !<#=modelLabel#>_like.is_empty() {
          where_query.push_str(" and <#=modelLabel#> like ?");
          args.push(format!("%{}%", sql_like(&<#=modelLabel#>_like)).into());
        }<#
        } else {
        #>
        if !<#=modelLabel#>_like.is_empty() {<#
          if (isUseI18n) {
          #>
          if server_i18n_enable {
            where_query.push_str(" and (<#=modelLabel#> like ? or <#=opts?.langTable.opts.table_name#>.<#=modelLabel#> like ?)");
            let like_str = format!("%{}%", sql_like(&<#=modelLabel#>_like));
            args.push(like_str.as_str().into());
            args.push(like_str.as_str().into());
          } else {
            where_query.push_str(" and <#=modelLabel#> like ?");
            args.push(format!("%{}%", sql_like(&<#=modelLabel#>_like)).into());
          }<#
          } else {
          #>
          where_query.push_str(" and <#=modelLabel#> like ?");
          args.push(format!("%{}%", sql_like(&<#=modelLabel#>_like)).into());<#
          }
          #>
        }<#
        }
        #>
      }
    }
  }<#
    } else if (foreignKey.lbl) {
  #>
  {
    let <#=column_name#>_<#=foreignKey.lbl#>: Option<Vec<String>> = match search {
      Some(item) => item.<#=column_name#>_<#=foreignKey.lbl#>.clone(),
      None => None,
    };
    if let Some(<#=column_name#>_<#=foreignKey.lbl#>) = <#=column_name#>_<#=foreignKey.lbl#> {
      let arg = {
        if <#=column_name#>_<#=foreignKey.lbl#>.is_empty() {
          String::from("''")
        } else {
          let mut items = Vec::with_capacity(<#=column_name#>_<#=foreignKey.lbl#>.len());
          for item in <#=column_name#>_<#=foreignKey.lbl#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and <#=column_name#>_lbl.<#=foreignKey.lbl#> in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }
  {
    let <#=column_name#>_<#=foreignKey.lbl#>_like = match search {
      Some(item) => item.<#=column_name#>_<#=foreignKey.lbl#>_like.clone(),
      None => None,
    };
    if let Some(<#=column_name#>_<#=foreignKey.lbl#>_like) = <#=column_name#>_<#=foreignKey.lbl#>_like {<#
      if (!isUseI18n || !foreignLangTableRecords.some((record) => record.COLUMN_NAME === column_name+"_"+foreignKey.lbl)) {
      #>
      where_query.push_str(" and <#=column_name#>_lbl.<#=foreignKey.lbl#> like ?");
      args.push(format!("%{}%", sql_like(&<#=column_name#>_<#=foreignKey.lbl#>_like)).into());<#
      } else {
      #>
      where_query.push_str(" and (<#=column_name#>_lbl.<#=foreignKey.lbl#> like ? or <#=foreignSchema.opts?.langTable.opts.table_name#>.<#=column_name#>_<#=foreignKey.lbl#> like ?)");
      let like_str = format!("%{}%", sql_like(&<#=column_name#>_<#=foreignKey.lbl#>_like));
      args.push(like_str.as_str().into());
      args.push(like_str.as_str().into());<#
      }
      #>
    }
  }<#
    }
  #><#
    } else if (foreignKey && foreignKey.type === "many2many") {
      const many2many = column.many2many;
      const m2mTable = many2many.mod + "_" + many2many.table;
      const m2mColumn1 = many2many.column1;
      const m2mColumn2 = many2many.column2;
      const m2mForeignTable = foreignKey.mod + "_" + foreignKey.table;
      const m2mForeignSchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      const m2mForeignHasIsDeleted = m2mForeignSchema.columns.some((column) => column.COLUMN_NAME === "is_deleted");
      const m2mIsDeletedCond = hasIsDeleted ? m2mTable + ".is_deleted=? and " : "";
      const m2mForeignIsDeletedCond = (hasIsDeleted && m2mForeignHasIsDeleted) ? m2mForeignTable + ".is_deleted=? and " : "";
      const m2mExistsIsDeletedCond = hasIsDeleted ? " and " + m2mTable + ".is_deleted=?" : "";
  #>
  // <#=column_comment#>
  {
    if let Some(<#=column_name_rust#>) = search.and_then(|item| item.<#=column_name_rust#>.as_deref()) {
      where_query.push_str(" and t.id in (select <#=m2mTable#>.<#=m2mColumn1#> from <#=m2mTable#> where <#=m2mIsDeletedCond#><#=m2mTable#>.<#=m2mColumn2#> in (");<#
      if (hasIsDeleted) {
      #>
      args.push(is_deleted.into());<#
      }
      #>
      let arg = {
        if <#=column_name_rust#>.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(<#=column_name_rust#>.len());
          for item in <#=column_name_rust#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(&arg);
      where_query.push_str("))");
    }
  }
  {
    let <#=column_name#>_is_null: bool = match search {
      Some(item) => item.<#=column_name#>_is_null.unwrap_or(false),
      None => false,
    };
    if <#=column_name#>_is_null {
      where_query.push_str(" and not exists (select 1 from <#=m2mTable#> where <#=m2mTable#>.<#=m2mColumn1#>=t.id<#=m2mExistsIsDeletedCond#>)");<#
      if (hasIsDeleted) {
      #>
      args.push(is_deleted.into());<#
      }
      #>
    }
  }<#
    if (foreignKey.is_where_query_not_null) {
  #>
  {
    let <#=column_name#>_is_not_null: bool = match search {
      Some(item) => item.<#=column_name#>_is_not_null.unwrap_or(false),
      None => false,
    };
    if <#=column_name#>_is_not_null {
      where_query.push_str(" and exists (select 1 from <#=m2mTable#> where <#=m2mTable#>.<#=m2mColumn1#>=t.id<#=m2mExistsIsDeletedCond#>)");<#
      if (hasIsDeleted) {
      #>
      args.push(is_deleted.into());<#
      }
      #>
    }
  }<#
    }
  #><#
  if (foreignKey.lbl) {
  #>
  {
    let <#=column_name#>_<#=foreignKey.lbl#>_like = match search {
      Some(item) => item.<#=column_name#>_<#=foreignKey.lbl#>_like.clone(),
      None => None,
    };
    if let Some(<#=column_name#>_<#=foreignKey.lbl#>_like) = <#=column_name#>_<#=foreignKey.lbl#>_like && !<#=column_name#>_<#=foreignKey.lbl#>_like.is_empty() {
      where_query.push_str(" and t.id in (select <#=m2mTable#>.<#=m2mColumn1#> from <#=m2mTable#> inner join <#=m2mForeignTable#> on <#=m2mForeignTable#>.<#=foreignKey.column#>=<#=m2mTable#>.<#=m2mColumn2#> where <#=m2mIsDeletedCond#><#=m2mForeignIsDeletedCond#><#=m2mForeignTable#>.<#=foreignKey.lbl#> like ?)");<#
      if (hasIsDeleted) {
      #>
      args.push(is_deleted.into());<#
      }
      if (hasIsDeleted && m2mForeignHasIsDeleted) {
      #>
      args.push(is_deleted.into());<#
      }
      #>
      args.push(format!("%{}%", sql_like(&<#=column_name#>_<#=foreignKey.lbl#>_like)).into());
    }
  }<#
  }
  #><#
    } else if (column.dict || column.dictbiz) {
      const columnDictModels = [
        ...dictModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
        ...dictbizModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
      ];
      let enumColumnName = _data_type;
      if (![ "int", "decimal", "tinyint" ].includes(data_type) && columnDictModels.length > 0) {
        let Column_Up = column_name.substring(0, 1).toUpperCase()+column_name.substring(1);
        Column_Up = Column_Up.split("_").map(function(item) {
          return item.substring(0, 1).toUpperCase() + item.substring(1);
        }).join("");
        enumColumnName = Table_Up + Column_Up;
      }
  #>
  // <#=column_comment#>
  {
    let <#=column_name_rust#>: Option<Vec<<#=enumColumnName#>>> = match search {
      Some(item) => item.<#=column_name_rust#>.clone(),
      None => None,
    };
    if let Some(<#=column_name_rust#>) = <#=column_name_rust#> {
      let arg = {
        if <#=column_name_rust#>.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(<#=column_name_rust#>.len());
          for item in <#=column_name_rust#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.<#=column_name#> in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }<#
    } else if (data_type === "int" && column_name.startsWith("is_")) {
  #>
  // <#=column_comment#>
  {
    let <#=column_name_rust#> = match search {
      Some(item) => item.<#=column_name_rust#>.clone(),
      None => None,
    };
    if let Some(<#=column_name_rust#>) = <#=column_name_rust#> {
      where_query.push_str(" and t.<#=column_name#>=?");
      args.push(<#=column_name_rust#>.into());
    }
  }<#
    } else if (data_type === "int" || data_type === "decimal" || data_type === "double" || data_type === "datetime" || data_type === "date") {
  #>
  // <#=column_comment#>
  {
    let mut <#=column_name_rust#> = match search {
      Some(item) => item.<#=column_name_rust#>.unwrap_or_default(),
      None => Default::default(),
    };
    let <#=column_name#>_gt = <#=column_name_rust#>[0].take();
    let <#=column_name#>_lt = <#=column_name_rust#>[1].take();
    if let Some(<#=column_name#>_gt) = <#=column_name#>_gt {
      where_query.push_str(" and t.<#=column_name#> >= ?");
      args.push(<#=column_name#>_gt.into());
    }
    if let Some(<#=column_name#>_lt) = <#=column_name#>_lt {
      where_query.push_str(" and t.<#=column_name#> <= ?");
      args.push(<#=column_name#>_lt.into());
    }
  }<#
    } else if (data_type === "tinyint") {
  #>
  // <#=column_comment#>
  {
    let <#=column_name_rust#>: Option<Vec<<#=_data_type#>>> = match search {
      Some(item) => item.<#=column_name_rust#>.clone(),
      None => None,
    };
    if let Some(<#=column_name_rust#>) = <#=column_name_rust#> {
      let arg = {
        if <#=column_name_rust#>.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(<#=column_name_rust#>.len());
          for item in <#=column_name_rust#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.<#=column_name#> in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }
  }<#
    } else if (data_type === "varchar" || data_type === "text") {
  #>
  // <#=column_comment#>
  {
    let <#=column_name_rust#> = match search {
      Some(item) => item.<#=column_name_rust#>.clone(),
      None => None,
    };
    if let Some(<#=column_name_rust#>) = <#=column_name_rust#> {<#
      if (!langTableRecords.some((record) => record.COLUMN_NAME === column_name)) {
      #>
      where_query.push_str(" and t.<#=column_name#>=?");
      args.push(<#=column_name_rust#>.into());<#
      } else {
      #><#
      if (isUseI18n) {
      #>
      if server_i18n_enable {
        where_query.push_str(" and (t.<#=column_name#>=? or <#=opts?.langTable.opts.table_name#>.<#=column_name#>=?)");
        args.push(<#=column_name_rust#>.as_str().into());
        args.push(<#=column_name_rust#>.as_str().into());
      } else {
        where_query.push_str(" and t.<#=column_name#>=?");
        args.push(<#=column_name_rust#>.into());
      }<#
      } else {
      #>
      where_query.push_str(" and t.<#=column_name#>=?");
      args.push(<#=column_name_rust#>.into());<#
      }
      #><#
      }
      #>
    }<#
    if (column.searchByArray) {
    #>
    if let Some(<#=column_name#>s) = search.and_then(|item| item.<#=column_name#>s.as_deref()) {
      let arg = {
        if <#=column_name#>s.is_empty() {
          String::from("null")
        } else {
          let mut items = Vec::with_capacity(<#=column_name#>s.len());
          for item in <#=column_name#>s {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        }
      };
      where_query.push_str(" and t.<#=column_name#> in (");
      where_query.push_str(&arg);
      where_query.push(')');
    }<#
    }
    #>
    let <#=column_name#>_like = match search {
      Some(item) => item.<#=column_name#>_like.clone(),
      None => None,
    };
    if let Some(<#=column_name#>_like) = <#=column_name#>_like && !<#=column_name#>_like.is_empty() {<#
      if (!langTableRecords.some((record) => record.COLUMN_NAME === column_name)) {
      #>
      where_query.push_str(" and t.<#=column_name#> like ?");
      args.push(format!("%{}%", sql_like(&<#=column_name#>_like)).into());<#
      } else {
      #><#
      if (isUseI18n) {
      #>
      if server_i18n_enable {
        where_query.push_str(" and (t.<#=column_name#> like ? or <#=opts?.langTable.opts.table_name#>.<#=column_name#> like ?)");
        let like_str = format!("%{}%", sql_like(&<#=column_name#>_like));
        args.push(like_str.as_str().into());
        args.push(like_str.as_str().into());
      } else {
        where_query.push_str(" and t.<#=column_name#> like ?");
        args.push(format!("%{}%", sql_like(&<#=column_name#>_like)).into());
      }<#
      } else {
      #>
      where_query.push_str(" and t.<#=column_name#> like ?");
      args.push(format!("%{}%", sql_like(&<#=column_name#>_like)).into());<#
      }
      #><#
      }
      #>
    }
  }<#
    } else if (!column.isEncrypt) {
  #>
  // <#=column_comment#>
  {
    let <#=column_name_rust#> = match search {
      Some(item) => item.<#=column_name_rust#>.clone(),
      None => None,
    };
    if let Some(<#=column_name_rust#>) = <#=column_name_rust#> {<#
      if (!langTableRecords.some((record) => record.COLUMN_NAME === column_name)) {
      #>
      where_query.push_str(" and t.<#=column_name#>=?");
      args.push(<#=column_name_rust#>.into());<#
      } else {
      #><#
      if (isUseI18n) {
      #>
      if server_i18n_enable {
        where_query.push_str(" and (t.<#=column_name#>=? or <#=opts?.langTable.opts.table_name#>.<#=column_name#>=?)");
        args.push(<#=column_name_rust#>.as_str().into());
        args.push(<#=column_name_rust#>.as_str().into());
      } else {
        where_query.push_str(" and t.<#=column_name#>=?");
        args.push(<#=column_name_rust#>.into());
      }<#
      } else {
      #>
      where_query.push_str(" and t.<#=column_name#>=?");
      args.push(<#=column_name_rust#>.into());<#
      }
      #><#
      }
      #>
    }
  }<#
    }
  #><#
  }
  #><#
  if (opts?.isUseDynPageFields) {
  #>
  
  // 动态页面字段查询
  if let Some(search) = search {
    if let Some(ref dyn_page_data) = search.dyn_page_data {
      let page_path = get_page_path_<#=table#>();
      
      let dyn_page_search = DynPageSearch {
        code: Some(page_path.to_string()),
        is_enabled: Some(vec![1]),
        ..Default::default()
      };
      
      let dyn_page_model = find_one_dyn_page(
        Some(dyn_page_search),
        None,
        options.cloned(),
      ).await?;
      
      if let Some(dyn_page_model) = dyn_page_model {
        let dyn_page_field_models = dyn_page_model.dyn_page_field;
        if !dyn_page_field_models.is_empty() {
          where_query.push_str(" and t.id in (select v.ref_id from base_dyn_page_val v where v.ref_code=?");
          args.push(page_path.into());
          
          for field in dyn_page_field_models {
            let field_code = &field.code;
            let field_type = &field.r#type;
            
            if let Some(val) = dyn_page_data.0.get(field_code.as_str()) {
              let range_types = ["CustomCheckbox", "CustomInputNumber", "CustomSwitch", "CustomDatePicker"];
              
              if range_types.contains(&field_type.as_str()) {
                // 范围查询字段
                if let serde_json::Value::Array(arr) = val {
                  if arr.len() >= 2 {
                    if !arr[0].is_null() {
                      where_query.push_str(" and v.code=? and v.lbl>=?");
                      args.push(field_code.clone().into());
                      args.push(arr[0].clone().into());
                    }
                    if !arr[1].is_null() {
                      where_query.push_str(" and v.code=? and v.lbl<=?");
                      args.push(field_code.clone().into());
                      args.push(arr[1].clone().into());
                    }
                  }
                }
              } else {
                // 精确匹配
                if !val.is_null() {
                  where_query.push_str(" and v.code=? and v.lbl=?");
                  args.push(field_code.clone().into());
                  args.push(val.clone().into());
                }
              }
            }
            
            // 模糊查询
            let field_code_like = format!("{}_like", field_code);
            if let Some(val_like) = dyn_page_data.0.get(&field_code_like) {
              if let serde_json::Value::String(val_like_str) = val_like {
                if !val_like_str.is_empty() {
                  where_query.push_str(" and v.code=? and v.lbl like ?");
                  args.push(field_code.clone().into());
                  args.push(format!("%{}%", sql_like(val_like_str)).into());
                }
              }
            }
            
          }
          
          where_query.push(')');
        }
      }
    }
  }<#
  }
  #>
  Ok(where_query)
}
<#
// 只有数据权限/语言表关联时才会在函数体内产生 await, 其余情况生成同步函数
const fromQueryIsAsync = (hasDataPermit() && hasCreateUsrId)
  || (opts?.langTable && isUseI18n);
#>
#[allow(unused_variables)]
<#=fromQueryIsAsync ? "async " : ""#>fn get_from_query(
  args: &mut QueryArgs,
  search: Option<&<#=tableUP#>Search>,
  options: Option<&Options>,
) -> Result<String> {<#
  if (isUseI18n) {
  #>
  
  let server_i18n_enable = get_server_i18n_enable();<#
  }
  #><#
  if (hasIsDeleted && hasMany2many) {
  #>
  
  let is_deleted = search
    .and_then(|item| item.is_deleted)
    .unwrap_or(0);<#
  }
  #><#
  if (hasDataPermit() && hasCreateUsrId) {
  #>
  
  let data_permit_models = get_data_permits(
    get_page_path_<#=table#>(),
    options,
  ).await?;
  let has_create_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Create);
  let has_role_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Role);
  let has_dept_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Dept || item.scope == DataPermitScope::DeptParent);
  let has_tenant_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Tenant);<#
  }
  #>
  
  let<#
  if (
    (hasDataPermit() && hasCreateUsrId)
    || (opts?.langTable && isUseI18n)
  ) {
  #> mut<#
  }
  #> from_query = r#"<#=mod#>_<#=table#> t<#
  let fromQueryIsDeletedNum = 0;
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const foreignKey = column.foreignKey;
    let data_type = column.DATA_TYPE;
    if (!foreignKey) continue;
    const foreignTable = foreignKey.table;
    const foreignTableUp = foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const many2many = column.many2many;
    const modelLabel = column.modelLabel;
    let cascade_fields = foreignKey.cascade_fields || [ ];
    if (foreignKey.lbl && cascade_fields.includes(foreignKey.lbl) && !modelLabel) {
      cascade_fields = cascade_fields.filter((item) => item !== foreignKey.lbl);
    }
    const foreignSchema = optTables[foreignKey.mod + "_" + foreignTable];
  #><#
    if (foreignKey.type === "many2many") {
  #>
  left join (select json_objectagg(<#=foreignKey.mod#>_<#=foreignTable#>.id,<#=many2many.mod#>_<#=many2many.table#>.order_by) <#=column_name#>,<#
    if ((foreignKey.lbl && !modelLabel) || foreignKey.isForceJoinQuery) {
  #>
  json_objectagg(<#=foreignKey.mod#>_<#=foreignTable#>.id,<#=foreignKey.mod#>_<#=foreignTable#>.<#=foreignKey.lbl#>) <#=column_name#>_lbl,<#
    }
  #><#
    for (let j = 0; j < cascade_fields.length; j++) {
      const cascade_field = cascade_fields[j];
  #>
  json_objectagg(<#=foreignKey.mod#>_<#=foreignTable#>.id,<#=foreignKey.mod#>_<#=foreignTable#>.<#=cascade_field#>) <#=column_name#>_<#=cascade_field#>,<#
    }
  #>
  <#=mod#>_<#=table#>.id <#=many2many.column1#> from <#=many2many.mod#>_<#=many2many.table#>
  inner join <#=foreignKey.mod#>_<#=foreignKey.table#> on <#=foreignKey.mod#>_<#=foreignKey.table#>.<#=foreignKey.column#>=<#=many2many.mod#>_<#=many2many.table#>.<#=many2many.column2#>
  inner join <#=mod#>_<#=table#> on <#=mod#>_<#=table#>.id=<#=many2many.mod#>_<#=many2many.table#>.<#=many2many.column1#><#
  if (hasIsDeleted) {
    fromQueryIsDeletedNum++;
  #> where <#=many2many.mod#>_<#=many2many.table#>.is_deleted=?<#
  }
  #>
  group by <#=many2many.column1#>) _<#=foreignTable#> on _<#=foreignTable#>.<#=many2many.column1#>=t.id<#
    } else if (foreignKey && !foreignKey.multiple) {
      if (modelLabel && !foreignKey.isForceJoinQuery) {
        continue;
      }
  #>
  left join <#=foreignKey.mod#>_<#=foreignTable#> <#=column_name#>_lbl on <#=column_name#>_lbl.<#=foreignKey.column#>=t.<#=column_name#><#
    }
  #><#
  }
  #>"#.to_owned();<#
  if (hasIsDeleted && hasMany2many) {
  #>
  for _ in 0..<#=fromQueryIsDeletedNum#> {
    args.push(is_deleted.into());
  }<#
  }
  #><#
  if (opts?.langTable && isUseI18n) {
  #>
  if server_i18n_enable {
    from_query += " left join <#=opts?.langTable.opts.table_name#> on <#=opts?.langTable.opts.table_name#>.<#=table#>_id=t.id and <#=opts?.langTable.opts.table_name#>.lang_id=?";
    args.push(get_lang_id().await?.unwrap_or_default().to_string().into());
  }<#
  }
  #><#
  if (hasDataPermit() && hasCreateUsrId) {
  #>
  if !has_tenant_permit && has_dept_permit {
    from_query += r#" left join base_usr_dept _permit_usr_dept_ on _permit_usr_dept_.usr_id=t.create_usr_id"#;
  }
  if !has_tenant_permit && has_role_permit {
    from_query += r#" left join base_usr_role _permit_usr_role_ on _permit_usr_role_.usr_id=t.create_usr_id"#;
  }<#
  }
  #>
  Ok(from_query)
}<#
if (opts?.isUseDynPageFields) {
#>

// MARK: set_dyn_page_data_<#=table#>
/// 设置动态页面数据
pub async fn set_dyn_page_data_<#=table#>(
  models: &mut [<#=tableUP#>Model],
  options: Option<Options>,
) -> Result<()> {
  
  let page_path = get_page_path_<#=table#>();
  
  let dyn_page_model = find_one_dyn_page(
    Some(DynPageSearch {
      code: Some(page_path.clone()),
      is_enabled: Some(vec![1]),
      ..Default::default()
    }),
    None,
    options,
  ).await?;
  
  let dyn_page_model = match dyn_page_model {
    Some(x) => x,
    None => return Ok(()),
  };
  
  let dyn_page_field_models = dyn_page_model.dyn_page_field;
  
  if dyn_page_field_models.is_empty() {
    return Ok(());
  }
  
  let ids: Vec<<#=tableUP#>Id> = models
    .iter()
    .map(|item| item.id.clone())
    .collect();
  
  let dyn_page_val_models = find_all_dyn_page_val(
    Some(DynPageValSearch {
      ref_code: Some(page_path.clone()),
      ref_ids: Some(
        ids
          .into_iter()
          .map(|item| item.as_str().to_string())
          .collect::<Vec<String>>()
      ),
      ..Default::default()
    }),
    None,
    None,
    options,
  ).await?;
  
  for model in models.iter_mut() {
    
    model.dyn_page_data = JSONObject::default();
    
    for field in dyn_page_field_models.iter() {
      
      let val_model_opt = dyn_page_val_models.iter()
        .find(|item| item.ref_id == model.id.as_str() && item.code == field.code);
      
      let mut val: Option<serde_json::Value> = None;
      if let Some(val_model) = val_model_opt {
        val = Some(serde_json::json!(val_model.lbl));
      }
      if [
        "CustomCheckbox",
        "CustomInputNumber",
        "CustomSwitch",
      ].contains(&field.r#type.as_str()) {
        if let Some(v) = &val {
          if !v.is_null() {
            val = Some(serde_json::json!(v.as_str().unwrap_or_default().parse::<i64>().unwrap_or_default()));
          }
        }
      }
      if val.is_none() || val.as_ref().unwrap().is_null() {
        val = Some(serde_json::json!(""));
      }
      
      model
        .dyn_page_data.0
        .insert(field.code.clone(), val.unwrap_or_default());
    }
  }
  
  Ok(())
}<#
}
#>

// MARK: find_all_<#=table#>
/// 根据搜索条件和分页查找<#=table_comment#>列表
#[allow(unused_mut, unused_variables)]
pub async fn find_all_<#=table#>(
  search: Option<<#=tableUP#>Search>,
  page: Option<PageInput>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<<#=tableUP#>Model>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_all_<#=table#>";<#
  if (opts.langTable && isUseI18n) {
  #>
  
  let server_i18n_enable= get_server_i18n_enable();<#
  }
  #>
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(page) = &page {
      msg += &format!(" page: {page:?}");
    }
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let ids_limit = options
    .as_ref()
    .and_then(|x| x.get_ids_limit())
    .unwrap_or(FIND_ALL_IDS_LIMIT);
  
  if let Some(search) = &search {
    if let Some(id) = &search.id && id.is_empty() {
      return Ok(vec![]);
    }
    if let Some(ids) = &search.ids && ids.is_empty() {
      return Ok(vec![]);
    }
  }<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === 'id') continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME); 
    const data_type = column.DATA_TYPE;
    const column_type = column.COLUMN_TYPE?.toLowerCase() || "";
    const column_comment = column.COLUMN_COMMENT || "";
    const isPassword = column.isPassword;
    if (isPassword) {
      continue;
    }
    if (column.isEncrypt) {
      continue;
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
  #><#
    if (
      [
        "is_sys",
      ].includes(column_name)
      || foreignKey
      || column.dict || column.dictbiz
    ) {
  #>
  // <#=column_comment#>
  if let Some(search) = &search && let Some(<#=column_name_rust#>) = &search.<#=column_name_rust#> {
    let len = <#=column_name_rust#>.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.<#=column_name#>.length > {ids_limit}"));
    }
  }<#
    }
  #><#
    if (column.searchByArray) {
  #>
  // <#=column_comment#>
  if let Some(search) = &search && let Some(<#=column_name#>s) = &search.<#=column_name#>s {
    let len = <#=column_name#>s.len();
    if len == 0 {
      return Ok(vec![]);
    }
    if len > ids_limit {
      return Err(eyre!("search.<#=column_name#>s.length > {ids_limit}"));
    }
  }<#
    }
  #><#
  }
  #><#
  if (opts.langTable && isUseI18n) {
  #>
  
  let lang_sql = {
    let mut lang_sql = String::new();
    if server_i18n_enable {<#
      for (let i = 0; i < langTableRecords.length; i++) {
        const record = langTableRecords[i];
        const column_name = record.COLUMN_NAME;
      #>
      lang_sql += ",max(<#=opts.langTable.opts.table_name#>.<#=column_name#>) <#=column_name#>_lang";<#
      }
      #>
    }
    lang_sql
  };<#
  }
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);<#
  if (hasIsDeleted) {
  #>
  
  #[allow(unused_variables)]
  let is_deleted = search.as_ref()
    .and_then(|item| item.is_deleted);<#
  }
  #>
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())<#=fromQueryIsAsync ? ".await" : ""#>?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())<#=whereQueryIsAsync ? ".await" : ""#>?;
  
  let mut sort = sort.unwrap_or_default();<#
  // 排序方向只认 ascending/descending, 直接映射成 Rust 变体; 其它值报错, 避免静默变成升序
  const genSortOrder = (order, name) => {
    if (order === "ascending") {
      return "SortOrderEnum::Asc";
    }
    if (order === "descending") {
      return "SortOrderEnum::Desc";
    }
    throw new Error(`排序配置 ${ name } 的 order 只能是 ascending 或 descending, 实际为 ${ JSON.stringify(order) }`);
  };
  if (opts?.defaultSort) {
    const prop = opts?.defaultSort.prop;
    const order = genSortOrder(opts?.defaultSort.order, `defaultSort.${ prop }`);
  #>
  
  if !sort.iter().any(|item| item.prop == "<#=prop#>") {
    sort.push(SortInput {
      prop: "<#=prop#>".into(),
      order: <#=order#>,
    });
  }<#
  }
  #><#
  const secondSorts = opts?.secondSorts || [ ];
  for (let i = 0; i < secondSorts.length; i++) {
    const secondSort = secondSorts[i];
    const prop = secondSort.prop;
    const order = genSortOrder(secondSort.order, `secondSorts[${ i }].${ prop }`);
  #>
  
  if !sort.iter().any(|item| item.prop == "<#=prop#>") {
    sort.push(SortInput {
      prop: "<#=prop#>".into(),
      order: <#=order#>,
    });
  }<#
  }
  #><#
  if (hasCreateTime && opts?.defaultSort.prop !== "create_time") {
  #>
  
  if !sort.iter().any(|item| item.prop == "create_time") {
    sort.push(SortInput {
      prop: "create_time".into(),
      order: SortOrderEnum::Asc,
    });
  }<#
  }
  #>
  
  // 主排序值重复时用 id 兜底定序, 保证 limit/offset 翻页不重复不漏行
  let id_sort_order = sort.first().map(|item| item.order).unwrap_or_default();
  sort.push(SortInput {
    prop: "t.id".into(),
    order: id_sort_order,
  });
  
  let order_by_query = get_order_by_query(Some(sort));
  let is_result_limit = page.as_ref()
    .and_then(|item| item.is_result_limit)
    .unwrap_or(true);
  let page_query = get_page_query(page);<#
  if (opts?.isHasForUpdate) {
  #>
  let for_update_str = if options.as_ref().and_then(|x| x.get_is_for_update()).unwrap_or(false) {
    " for update"
  } else {
    ""
  };<#
  }
  #>
  
  let sql = format!(r#"select f.* from (select t.*<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const foreignKey = column.foreignKey;
    let data_type = column.DATA_TYPE;
    if (!foreignKey) continue;
    const foreignTable = foreignKey.table;
    const foreignTableUp = foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const many2many = column.many2many;
    let modelLabel = column.modelLabel;
    let cascade_fields = [ ];
    if (foreignKey) {
      cascade_fields = foreignKey.cascade_fields || [ ];
      if (foreignKey.lbl && cascade_fields.includes(foreignKey.lbl) && !modelLabel) {
        cascade_fields = cascade_fields.filter((item) => item !== column_name + "_" + foreignKey.lbl);
      } else if (modelLabel) {
        cascade_fields = cascade_fields.filter((item) => item !== modelLabel);
      }
    }
    if (foreignKey && foreignKey.lbl && !modelLabel) {
      modelLabel = column_name + "_" + foreignKey.lbl;
    } else if (!foreignKey && !modelLabel) {
      modelLabel = column_name + "_lbl";
    }
    let hasModelLabel = !!column.modelLabel;
    if (column.dict || column.dictbiz || data_type === "date" || data_type === "datetime") {
      hasModelLabel = true;
    } else if (foreignKey && foreignKey.lbl) {
      hasModelLabel = true;
    }
  #><#
    if (foreignKey.type === "many2many") {
  #>
  ,max(<#=column_name#>) <#=column_name#><#
    if (!column.modelLabel && modelLabel) {
  #>
  ,max(<#=modelLabel#>) <#=modelLabel#><#
    }
  #><#
    for (let j = 0; j < cascade_fields.length; j++) {
      const cascade_field = cascade_fields[j];
  #>
  ,max(<#=column_name#>_<#=cascade_field#>) <#=column_name#>_<#=cascade_field#><#
    }
  #><#
  } else {
  #><#
    if ((!column.modelLabel && foreignKey.lbl) || foreignKey.isForceJoinQuery) {
  #><#
    if (!column.modelLabel && foreignKey.lbl) {
  #>
  ,<#=column_name#>_lbl.<#=foreignKey.lbl#> <#=modelLabel#><#
    }
  #><#
    for (let j = 0; j < cascade_fields.length; j++) {
      const cascade_field = cascade_fields[j];
  #>
  ,max(<#=column_name#>_lbl.<#=cascade_field#>) <#=column_name#>_<#=cascade_field#><#
    }
  #><#
    } else {
  #><#
    for (let j = 0; j < cascade_fields.length; j++) {
      const cascade_field = cascade_fields[j];
  #>
  ,max(<#=column_name#>_<#=cascade_field#>) <#=column_name#>_<#=cascade_field#><#
    }
  #><#
    }
  #><#
  }
  #><#
  }
  #><#
  if (opts.langTable && isUseI18n) {
  #>
  {lang_sql}<#
  }
  #>
  from {from_query} where {where_query} group by t.id{order_by_query}) f {page_query}<#
  if (opts?.isHasForUpdate) {
  #>{for_update_str}<#
  }
  #>"#);
  
  let args = args.into();<#
  if (cache) {
  #>
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let res = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: Vec<<#=tableUP#>Model>;
      let res = serde_json::from_str::<Vec<<#=tableUP#>Model>>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = vec![];
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let mut res: Vec<<#=tableUP#>Model> = if let Some(res) = res {
    res
  } else {
    let res = query(
      sql,
      args,
      options,
    ).await?;
    if cache_enabled {
      let str = serde_json::to_string(&res)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    res
  };<#
  } else {
  #>
  
  let mut res: Vec<<#=tableUP#>Model> = query(
    sql,
    args,
    options,
  ).await?;<#
  }
  #>
  
  let len = res.len();
  let result_limit_num = get_find_all_result_limit();
  
  if is_result_limit && len > result_limit_num {
    return Err(eyre!(
      ServiceException {
        message: format!("{table}.{method}: result length {len} > {result_limit_num}"),
        trace: true,
        ..Default::default()
      },
    ));
  }<#
  if (opts?.isUseDynPageFields) {
  #>
  
  set_dyn_page_data_<#=table#>(
    &mut res,
    options,
  ).await?;
  <#
  }
  #><#
    if (hasDictModelLabel) {
  #>
  
  let dict_vec = get_dict(&[<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_comment = column.COLUMN_COMMENT || "";
    if (!column.dict) continue;
    const modelLabel = column.modelLabel;
    if (modelLabel) continue;
  #>
    "<#=column.dict#>",<#
  }
  #>
  ]).await?;
  let [<#
    let dictNum = 0;
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      if (column_name === "id") continue;
      if (
        column_name === "tenant_id" ||
        column_name === "is_sys" ||
        column_name === "is_deleted"
      ) continue;
      const column_comment = column.COLUMN_COMMENT || "";
      if (!column.dict) continue;
      const modelLabel = column.modelLabel;
    if (modelLabel) continue;
    #>
    <#=column_name#>_dict,<#
      dictNum++;
    }
    #>
  ]: [Vec<_>; <#=dictNum#>] = dict_vec
    .try_into()
    .map_err(|err| eyre!("{:#?}", err))?;<#
    }
  #><#
    if (hasDictbizModelLabel) {
  #>
  
  let dictbiz_vec = get_dictbiz(&[<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_comment = column.COLUMN_COMMENT || "";
    if (!column.dictbiz) continue;
    const modelLabel = column.modelLabel;
    if (modelLabel) continue;
  #>
    "<#=column.dictbiz#>",<#
  }
  #>
  ]).await?;
  let [<#
    let dictBizNum = 0;
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      if (column_name === "id") continue;
      if (
        column_name === "tenant_id" ||
        column_name === "is_sys" ||
        column_name === "is_deleted"
      ) continue;
      const column_comment = column.COLUMN_COMMENT || "";
      if (!column.dictbiz) continue;
      const modelLabel = column.modelLabel;
      if (modelLabel) continue;
    #>
    <#=column_name#>_dict,<#
    dictBizNum++;
    }
    #>
  ]: [Vec<_>; <#=dictBizNum#>] = dictbiz_vec
    .try_into()
    .map_err(|err| eyre!("{:#?}", err))?;<#
    }
  #><#
  for (const inlineForeignTab of inlineForeignTabs) {
    const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
    const inlineForeignTable = inlineForeignTab.table;
    const inlineForeignMod = inlineForeignTab.mod;
    const inlineForeignTableUp = inlineForeignTable.substring(0, 1).toUpperCase()+inlineForeignTable.substring(1);
    const inlineForeignTable_Up = inlineForeignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const inline_column_name = inlineForeignTab.column_name;
    const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
    if (!inlineForeignSchema) {
      throw new Error(`Inline foreign schema not found for ${inlineForeignTab.mod}_${inlineForeignTab.table}`);
    }
    const hasIsDeleted = inlineForeignSchema.columns.some(col => col.COLUMN_NAME === "is_deleted");
  #>
  
  // <#=inlineForeignTab.label#>
  let <#=inline_column_name#>_models = find_all_<#=inlineForeignTable#>(
    Some(<#=inlineForeignTable_Up#>Search {
      <#=inlineForeignTab.column#>: res
        .iter()
        .map(|item| item.id)
        .collect::<Vec<<#=Table_Up#>Id>>()
        .into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted,<#
      }
      #>
      ..Default::default()
    }),
    None,
    None,
    options,
  ).await?;<#
  }
  #><#
  const oldTable = table;
  const oldTableUp = tableUp;
  const oldTable_UP = Table_Up;
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const table_comment = column.COLUMN_COMMENT;
    let is_nullable = column.IS_NULLABLE === "YES";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    let data_type = column.DATA_TYPE;
    const many2many = column.many2many;
    if (!many2many || !foreignKey) continue;
    if (!column.inlineMany2manyTab) continue;
    const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
    const table = many2many.table;
    const mod = many2many.mod;
    if (!inlineMany2manySchema) {
      throw `表: ${ mod }_${ table } 的 inlineMany2manyTab 中的 ${ many2many.mod }_${ many2many.table } 不存在`;
      process.exit(1);
    }
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
  #>
  
  // <#=table_comment#>
  let <#=column_name#>_<#=table#>_models = find_all_<#=table#>(
    Some(<#=Table_Up#>Search {
      <#=many2many.column1#>: res
        .iter()
        .map(|item| item.id)
        .collect::<Vec<<#=oldTable_UP#>Id>>()
        .into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted,<#
      }
      #>
      ..Default::default()
    }),
    None,
    None,
    options,
  ).await?;<#
  }
  #><#
  if (hasAudit && auditTable_Up) {
  #>
  
  let <#=auditColumn#>_recent_models = find_all_<#=auditTable#>(
    Some(<#=auditTable_Up#>Search {
      <#=table#>_id: res
        .iter()
        .map(|item| item.id)
        .collect::<Vec<<#=oldTable_UP#>Id>>()
        .into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted,<#
      }
      #>
      ..Default::default()
    }),
    None,
    Some(vec![SortInput {
      prop: "audit_time".into(),
      order: SortOrderEnum::Desc,
    }]),
    options,
  ).await?;<#
  }
  #>
  
  #[allow(unused_variables)]
  for model in &mut res {<#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = rustKeyEscape(column.COLUMN_NAME);
      if (column_name === "id") continue;
      if (
        [
          "is_deleted",
          "is_sys",
        ].includes(column_name)
      ) continue;
      const data_type = column.DATA_TYPE;
      const column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const isIcon = column.isIcon;
      if (!isIcon) continue;
    #>
    
    // <#=column_comment#>
    model.<#=column_name#>_lbl = {
      if model.<#=column_name#>.is_empty() {
        String::from("")
      } else {
        let res = get_object(&model.<#=column_name#>).await?;
        if let Some(res) = res && res.status_code() != 404 {
          String::from_utf8(res.to_vec())?
        } else {
          String::from("")
        }
      }
    };<#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = rustKeyEscape(column.COLUMN_NAME);
      if (column_name === "id") continue;
      if (
        [
          "is_deleted",
          "is_sys",
        ].includes(column_name)
      ) continue;
      const data_type = column.DATA_TYPE;
      const column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const many2many = column.many2many;
      const modelLabel = column.modelLabel;
      const isPassword = column.isPassword;
    #><#
    if ((column.dict || column.dictbiz) && ![ "int", "decimal", "tinyint" ].includes(data_type)) {
      if (modelLabel) {
        continue;
      }
      let Column_Up = column_name.substring(0, 1).toUpperCase()+column_name.substring(1);
      Column_Up = Column_Up.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const enumColumnName = Table_Up + Column_Up;
      const columnDictModels = [
        ...dictModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
        ...dictbizModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
      ];
    #>
    
    // <#=column_comment#>
    model.<#=column_name#>_lbl = {
      <#=column_name#>_dict
        .iter()
        .find(|item| item.val == model.<#=column_name#>.as_str())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.<#=column_name#>.clone()<#
          if (columnDictModels.length > 0) {
        #>.into()<#
          }
        #>)
    };<#
    } else if ((column.dict || column.dictbiz) && [ "int", "decimal", "tinyint" ].includes(data_type)) {
      if (modelLabel) {
        continue;
      }
    #>
    
    // <#=column_comment#>
    model.<#=column_name#>_lbl = {
      <#=column_name#>_dict
        .iter()
        .find(|item| item.val == model.<#=column_name#>.to_string())
        .map(|item| item.lbl.clone())
        .unwrap_or_else(|| model.<#=column_name#>.to_string())
    };<#
    }
    #><#
    }
    #><#
    for (const inlineForeignTab of inlineForeignTabs) {
      const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
      const table = inlineForeignTab.table;
      const mod = inlineForeignTab.mod;
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const inline_column_name = inlineForeignTab.column_name;
      const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
    #><#
      if (inline_foreign_type === "one2many") {
    #>
    
    // <#=inlineForeignTab.label#>
    model.<#=inline_column_name#> = <#=inline_column_name#>_models
      .iter()
      .filter(|item|
        item.<#=inlineForeignTab.column#> == model.id
      )
      .cloned()
      .collect::<Vec<_>>();<#
    } else if (inline_foreign_type === "one2one") {
    #>
    
    // <#=inlineForeignTab.label#>
    model.<#=inline_column_name#> = <#=inline_column_name#>_models
      .iter()
      .filter(|item|
        item.<#=inlineForeignTab.column#> == model.id
      )
      .take(1)
      .cloned()
      .collect::<Vec<_>>()
      .pop();<#
      }
    #><#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      let is_nullable = column.IS_NULLABLE === "YES";
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      let data_type = column.DATA_TYPE;
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      if (!column.inlineMany2manyTab) continue;
      const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      const table = many2many.table;
      const mod = many2many.mod;
      if (!inlineMany2manySchema) {
        throw `表: ${ mod }_${ table } 的 inlineMany2manyTab 中的 ${ many2many.mod }_${ many2many.table } 不存在`;
        process.exit(1);
      }
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
    #>
    
    // <#=column_comment#>
    model.<#=column_name#>_<#=table#>_models = <#=column_name#>_<#=table#>_models.clone()
      .iter()
      .filter(|item|
        item.<#=many2many.column1#> == model.id
      )
      .cloned()
      .collect::<Vec<_>>()
      .into();<#
    }
    #><#
    if (hasAudit && auditTable_Up) {
    #>
    
    model.<#=auditColumn#>_recent_model = <#=auditColumn#>_recent_models
      .iter()
      .filter(|item|
        item.<#=table#>_id == model.id
      )
      .take(1)
      .cloned()
      .collect::<Vec<_>>()
      .pop();<#
    }
    #>
    
  }
  
  Ok(res)
}

// MARK: find_count_<#=table#>
/// 根据条件查找<#=table_comment#>总数
pub async fn find_count_<#=table#>(
  search: Option<<#=tableUP#>Search>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_count_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if let Some(search) = &search {
    if search.id.is_some() && search.id.as_ref().unwrap().is_empty() {
      return Ok(0);
    }
    if search.ids.is_some() && search.ids.as_ref().unwrap().is_empty() {
      return Ok(0);
    }
  }<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === 'id') continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME); 
    const data_type = column.DATA_TYPE;
    const column_type = column.COLUMN_TYPE?.toLowerCase() || "";
    const column_comment = column.COLUMN_COMMENT || "";
    const isPassword = column.isPassword;
    if (isPassword) {
      continue;
    }
    if (column.isEncrypt) {
      continue;
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
  #><#
    if (
      [
        "is_sys",
      ].includes(column_name)
      || foreignKey
      || column.dict || column.dictbiz
    ) {
  #>
  // <#=column_comment#>
  if let Some(search) = &search && search.<#=column_name_rust#>.is_some() {
    let len = search.<#=column_name_rust#>.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.<#=column_name#>.length > {ids_limit}"));
    }
  }<#
    }
  #><#
    if (column.searchByArray) {
  #>
  // <#=column_comment#>
  if let Some(search) = &search && search.<#=column_name#>s.is_some() {
    let len = search.<#=column_name#>s.as_ref().unwrap().len();
    if len == 0 {
      return Ok(0);
    }
    let ids_limit = options
      .as_ref()
      .and_then(|x| x.get_ids_limit())
      .unwrap_or(FIND_ALL_IDS_LIMIT);
    if len > ids_limit {
      return Err(eyre!("search.<#=column_name#>s.length > {ids_limit}"));
    }
  }<#
    }
  #><#
  }
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())<#=fromQueryIsAsync ? ".await" : ""#>?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())<#=whereQueryIsAsync ? ".await" : ""#>?;
  
  let sql = format!(r#"select count(1) total from(select 1 from {from_query} where {where_query} group by t.id) t"#);
  
  let args = args.into();<#
  if (cache) {
  #>
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let total = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: u64;
      let res = serde_json::from_str::<u64>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = 0;
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let total: u64 = if let Some(total) = total {
    total
  } else {
    let options = Options::from(options)
      .set_is_debug(Some(false));
    let options = Some(options);
    
    let res: Option<CountModel> = query_one(
      sql,
      args,
      options,
    ).await?;
    let total = res
      .map(|item| item.total)
      .unwrap_or_default();
    if cache_enabled {
      let str = serde_json::to_string(&total)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    total
  };<#
  } else {
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let res: Option<CountModel> = query_one(
    sql,
    args,
    options,
  ).await?;
  
  let total = res
    .map(|item| item.total)
    .unwrap_or_default();<#
  }
  #>
  
  if total > MAX_SAFE_INTEGER {
    return Err(eyre!("total > MAX_SAFE_INTEGER"));
  }
  
  Ok(total)
}<#
if (isUseI18n) {
#>

/// 获取当前路由的国际化
pub fn get_n_route() -> i18n_dao::NRoute {
  i18n_dao::NRoute {<#
  if (opts?.isUseDynPageFields) {
  #>
    route_path: Some(get_page_path_<#=table#>(None)),<#
  } else {
  #>
    route_path: Some(get_page_path_<#=table#>().to_owned()),<#
  }
  #>
  }
}<#
}
#>

// MARK: get_field_comments_<#=table#><#
// 只有 i18n/动态页面字段查询才会在函数体内产生 await, 其余情况生成同步函数
const fieldCommentsIsAsync = isUseI18n
  || !!opts?.isUseDynPageFields;
#>
/// 获取<#=table_comment#>字段注释
#[allow(unused_mut)]
pub <#=fieldCommentsIsAsync ? "async " : ""#>fn get_field_comments_<#=table#>(<#
  if (opts?.isUseDynPageFields) {
  #>
  options: Option<Options>,<#
  } else {
  #>
  _options: Option<Options>,<#
  }
  #>
) -> Result<<#=tableUP#>FieldComment> {<#
  if (opts?.isUseDynPageFields) {
  #>
  
  let page_path = get_page_path_<#=table#>();<#
  }
  #><#
  if (isUseI18n) {
  #>
  
  let n_route = get_n_route();
  
  let i18n_code_maps: Vec<i18n_dao::I18nCodeMap> = vec![<#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.onlyCodegenDeno && !column.onlyCodegenDenoButApi) continue;
      const column_name = column.COLUMN_NAME;
      if (
        column_name === "tenant_id" ||
        column_name === "is_sys" ||
        column_name === "is_deleted"
      ) continue;
      const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
      const data_type = column.DATA_TYPE;
      const column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const isPassword = column.isPassword;
      if (isPassword) continue;
      const foreignKey = column.foreignKey;
      let modelLabel = column.modelLabel;
      let cascade_fields = [ ];
      if (foreignKey) {
        cascade_fields = foreignKey.cascade_fields || [ ];
        if (foreignKey.lbl && cascade_fields.includes(foreignKey.lbl) && !modelLabel) {
          cascade_fields = cascade_fields.filter((item) => item !== column_name + "_" + foreignKey.lbl);
        } else if (modelLabel) {
          cascade_fields = cascade_fields.filter((item) => item !== modelLabel);
        }
      }
      if (foreignKey && foreignKey.lbl && !modelLabel) {
        modelLabel = column_name + "_" + foreignKey.lbl;
      } else if (!foreignKey && !modelLabel) {
        modelLabel = column_name + "_lbl";
      }
      let hasModelLabel = !!column.modelLabel;
      if (column.dict || column.dictbiz || data_type === "date" || data_type === "datetime") {
        hasModelLabel = true;
      } else if (foreignKey && foreignKey.lbl) {
        hasModelLabel = true;
      }
    #><#
      if (foreignKey || column.dict || column.dictbiz) {
    #>
    "<#=column_comment#>".into(),<#
      if (!columns.some((item) => item.COLUMN_NAME === column_name + "_lbl")) {
    #>
    "<#=column_comment#>".into(),<#
      }
    #><#
      } else if (data_type === "datetime" || data_type === "date") {
    #>
    "<#=column_comment#>".into(),<#
      if (!columns.some((item) => item.COLUMN_NAME === column_name + "_lbl")) {
    #>
    "<#=column_comment#>".into(),<#
      }
    #><#
      } else {
    #>
    "<#=column_comment#>".into(),<#
      }
    #><#
    }
    #><#
    for (const inlineForeignTab of inlineForeignTabs) {
      const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
      if (!inlineForeignSchema) {
        throw `表: ${ mod }_${ table } 的 inlineForeignTabs 中的 ${ inlineForeignTab.mod }_${ inlineForeignTab.table } 不存在`;
        process.exit(1);
      }
      const table = inlineForeignTab.table;
      const mod = inlineForeignTab.mod;
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const inline_column_name = inlineForeignTab.column_name;
      const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
    #><#
      if (inline_foreign_type === "one2many") {
    #>
    "<#=inlineForeignTab.label#>".into(),<#
      } else if (inline_foreign_type === "one2one") {
    #>
    "<#=inlineForeignTab.label#>".into(),<#
      }
    #><#
    }
    #>
  ];
  
  let map = n_route.n_batch(
    i18n_code_maps.clone(),
  ).await?;
  
  let vec = i18n_code_maps.into_iter()
    .map(|item|
      map.get(&item.code)
        .map(|item| item.to_owned())
        .unwrap_or_default()
    )
    .collect::<Vec<String>>();
  
  let mut field_comments = <#=tableUP#>FieldComment {<#
    var num = -1;
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.onlyCodegenDeno && !column.onlyCodegenDenoButApi) continue;
      const column_name = column.COLUMN_NAME;
      if (
        column_name === "tenant_id" ||
        column_name === "is_sys" ||
        column_name === "is_deleted"
      ) continue;
      const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
      const data_type = column.DATA_TYPE;
      const column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const isPassword = column.isPassword;
      if (isPassword) continue;
      const foreignKey = column.foreignKey;
      let modelLabel = column.modelLabel;
      let cascade_fields = [ ];
      if (foreignKey) {
        cascade_fields = foreignKey.cascade_fields || [ ];
        if (foreignKey.lbl && cascade_fields.includes(foreignKey.lbl) && !modelLabel) {
          cascade_fields = cascade_fields.filter((item) => item !== column_name + "_" + foreignKey.lbl);
        } else if (modelLabel) {
          cascade_fields = cascade_fields.filter((item) => item !== modelLabel);
        }
      }
      if (foreignKey && foreignKey.lbl && !modelLabel) {
        modelLabel = column_name + "_" + foreignKey.lbl;
      } else if (!foreignKey && !modelLabel) {
        modelLabel = column_name + "_lbl";
      }
      let hasModelLabel = !!column.modelLabel;
      if (column.dict || column.dictbiz || data_type === "date" || data_type === "datetime") {
        hasModelLabel = true;
      } else if (foreignKey && foreignKey.lbl) {
        hasModelLabel = true;
      }
    #><#
      if (foreignKey || column.dict || column.dictbiz) {
        num++;
    #>
    <#=column_name_rust#>: vec[<#=String(num)#>].to_owned(),<#
        if (!columns.some((item) => item.COLUMN_NAME === column_name + "_lbl")) {
          num++;
    #>
    <#=column_name#>_lbl: vec[<#=String(num)#>].to_owned(),<#
        }
    #><#
      } else if (data_type === "datetime" || data_type === "date") {
        num++;
    #>
    <#=column_name_rust#>: vec[<#=String(num)#>].to_owned(),<#
        if (!columns.some((item) => item.COLUMN_NAME === column_name + "_lbl")) {
          num++;
    #>
    <#=column_name#>_lbl: vec[<#=String(num)#>].to_owned(),<#
        }
    #><#
      } else {
        num++;
    #>
    <#=column_name_rust#>: vec[<#=String(num)#>].to_owned(),<#
      }
    #><#
    }
    #><#
    for (const inlineForeignTab of inlineForeignTabs) {
      const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
      if (!inlineForeignSchema) {
        throw `表: ${ mod }_${ table } 的 inlineForeignTabs 中的 ${ inlineForeignTab.mod }_${ inlineForeignTab.table } 不存在`;
        process.exit(1);
      }
      const table = inlineForeignTab.table;
      const mod = inlineForeignTab.mod;
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const inline_column_name = inlineForeignTab.column_name;
      const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
    #><#
      if (inline_foreign_type === "one2many") {
        num++;
    #>
    <#=inline_column_name#>: vec[<#=String(num)#>].to_owned(),<#
      } else if (inline_foreign_type === "one2one") {
        num++;
    #>
    <#=inline_column_name#>: vec[<#=String(num)#>].to_owned(),<#
      }
    #><#
    }
    #><#
    if (opts?.isUseDynPageFields) {
    #>
    dyn_page_data: JSONObject::default(),<#
    }
    #>
  };<#
  } else {
  #>
  
  let mut field_comments = <#=tableUP#>FieldComment {<#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.onlyCodegenDeno && !column.onlyCodegenDenoButApi) continue;
      const column_name = column.COLUMN_NAME;
      if (
        column_name === "tenant_id" ||
        column_name === "is_sys" ||
        column_name === "is_deleted"
      ) continue;
      const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
      const data_type = column.DATA_TYPE;
      const column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const isPassword = column.isPassword;
      if (isPassword) continue;
      const foreignKey = column.foreignKey;
      let modelLabel = column.modelLabel;
      let cascade_fields = [ ];
      if (foreignKey) {
        cascade_fields = foreignKey.cascade_fields || [ ];
        if (foreignKey.lbl && cascade_fields.includes(foreignKey.lbl) && !modelLabel) {
          cascade_fields = cascade_fields.filter((item) => item !== column_name + "_" + foreignKey.lbl);
        } else if (modelLabel) {
          cascade_fields = cascade_fields.filter((item) => item !== modelLabel);
        }
      }
      if (foreignKey && foreignKey.lbl && !modelLabel) {
        modelLabel = column_name + "_" + foreignKey.lbl;
      } else if (!foreignKey && !modelLabel) {
        modelLabel = column_name + "_lbl";
      }
      let hasModelLabel = !!column.modelLabel;
      if (column.dict || column.dictbiz || data_type === "date" || data_type === "datetime") {
        hasModelLabel = true;
      } else if (foreignKey && foreignKey.lbl) {
        hasModelLabel = true;
      }
    #><#
      if (foreignKey || column.dict || column.dictbiz) {
    #>
    <#=column_name_rust#>: "<#=column_comment#>".into(),
    <#=column_name#>_lbl: "<#=column_comment#>".into(),<#
      } else if (data_type === "datetime" || data_type === "date") {
    #>
    <#=column_name_rust#>: "<#=column_comment#>".into(),
    <#=column_name#>_lbl: "<#=column_comment#>".into(),<#
      } else {
    #>
    <#=column_name_rust#>: "<#=column_comment#>".into(),<#
      }
    #><#
    }
    #><#
    for (const inlineForeignTab of inlineForeignTabs) {
      const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
      if (!inlineForeignSchema) {
        throw `表: ${ mod }_${ table } 的 inlineForeignTabs 中的 ${ inlineForeignTab.mod }_${ inlineForeignTab.table } 不存在`;
        process.exit(1);
      }
      const table = inlineForeignTab.table;
      const mod = inlineForeignTab.mod;
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const inline_column_name = inlineForeignTab.column_name;
      const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
    #><#
      if (inline_foreign_type === "one2many") {
    #>
    <#=inline_column_name#>: "<#=inlineForeignTab.label#>".into(),<#
      } else if (inline_foreign_type === "one2one") {
    #>
    <#=inline_column_name#>: "<#=inlineForeignTab.label#>".into(),<#
      }
    #><#
    }
    #><#
    if (opts?.isUseDynPageFields) {
    #>
    dyn_page_data: JSONObject::default(),<#
    }
    #>
  };<#
  }
  #><#
  if (opts?.isUseDynPageFields) {
  #>
  
  let dyn_page_model = find_one_dyn_page(
    Some(DynPageSearch {
      code: Some(page_path.clone()),
      is_enabled: Some(vec![1]),
      ..Default::default()
    }),
    None,
    options,
  ).await?;
  
  if let Some(dyn_page_model) = dyn_page_model {
    
    let dyn_page_field_models = dyn_page_model.dyn_page_field;
    
    for dyn_page_field_model in dyn_page_field_models {
      let field_code = &dyn_page_field_model.code;
      let field_lbl = &dyn_page_field_model.lbl;
      
      field_comments
        .dyn_page_data
        .0
        .insert(field_code.to_string(), serde_json::json!(field_lbl));
    }
    
  }<#
  }
  #>
  Ok(field_comments)
}

// MARK: find_one_ok_<#=table#>
/// 根据条件查找第一个<#=table_comment#>, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_one_ok_<#=table#>(
  search: Option<<#=tableUP#>Search>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<<#=tableUP#>Model> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_one_ok_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let <#=table#>_model = find_one_<#=table#>(
    search,
    sort,
    options,
  ).await?;
  
  let Some(<#=table#>_model) = <#=table#>_model else {<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      "<#=table_comment#>".to_owned(),
      None,
    ).await?;
    let map = HashMap::from([
      ("0".to_owned(), table_comment),
    ]);
    let err_msg = i18n_dao::ns(
      "此 {0} 已被删除".to_owned(),
      map.into(),
    ).await?;<#
    } else {
    #>
    let err_msg = "此 <#=table_comment#> 已被删除";<#
    }
    #>
    return Err(eyre!(err_msg));
  };
  
  Ok(<#=table#>_model)
}

// MARK: find_one_<#=table#>
/// 根据条件查找第一个<#=table_comment#>
#[allow(dead_code)]
pub async fn find_one_<#=table#>(
  search: Option<<#=tableUP#>Search>,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Option<<#=tableUP#>Model>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_one_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if let Some(search) = &search && search.id.is_some() && search.id.as_ref().unwrap().is_empty() {
    return Ok(None);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let page = Some(PageInput {
    pg_offset: Some(0),
    pg_size: Some(1),
    is_result_limit: Some(true),
  });
  
  let res = find_all_<#=table#>(
    search,
    page,
    sort,
    options,
  ).await?;
  
  let model: Option<<#=tableUP#>Model> = res.into_iter().next();
  
  Ok(model)
}

// MARK: find_by_id_ok_<#=table#>
/// 根据 id 查找<#=table_comment#>, 如果不存在则抛错
#[allow(dead_code)]
pub async fn find_by_id_ok_<#=table#>(
  id: <#=Table_Up#>Id,
  options: Option<Options>,
) -> Result<<#=tableUP#>Model> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_by_id_ok_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let <#=table#>_model = find_by_id_<#=table#>(
    id,
    options,
  ).await?;
  
  let Some(<#=table#>_model) = <#=table#>_model else {<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      String::from("<#=table_comment#>"),
      None,
    ).await?;
    let map = HashMap::from([
      (String::from("0"), table_comment),
    ]);
    let err_msg = i18n_dao::ns(
      String::from("此 {0} 已被删除"),
      map.into(),
    ).await?;<#
    } else {
    #>
    let err_msg = String::from("此 <#=table_comment#> 已被删除");<#
    }
    #>
    error!(
      "{req_id} {err_msg} id: {id:?}",
      req_id = get_req_id(),
    );
    return Err(eyre!(ServiceException {
      message: err_msg,
      trace: true,
      ..Default::default()
    }));
  };
  
  Ok(<#=table#>_model)
}

// MARK: find_by_id_<#=table#>
/// 根据 id 查找<#=table_comment#>
pub async fn find_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  options: Option<Options>,
) -> Result<Option<<#=tableUP#>Model>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_by_id_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if id.is_empty() {
    return Ok(None);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let search = <#=tableUP#>Search {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let <#=table#>_model = find_one_<#=table#>(
    search,
    None,
    options,
  ).await?;
  
  Ok(<#=table#>_model)
}

// MARK: find_by_ids_ok_<#=table#>
/// 根据 ids 查找<#=table_comment#>, 出现查询不到的 id 则报错
#[allow(dead_code)]
pub async fn find_by_ids_ok_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  options: Option<Options>,
) -> Result<Vec<<#=Table_Up#>Model>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_by_ids_ok_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(vec![]);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let len = ids.len();
  
  if len > FIND_ALL_IDS_LIMIT {
    return Err(eyre!(
      ServiceException {
        message: "ids.length > FIND_ALL_IDS_LIMIT".into(),
        trace: true,
        ..Default::default()
      },
    ));
  }
  
  let <#=table#>_models = find_by_ids_<#=table#>(
    ids.clone(),
    options,
  ).await?;
  
  if <#=table#>_models.len() != len {<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      "<#=table_comment#>".to_owned(),
      None,
    ).await?;
    let map = HashMap::from([
      (String::from("0"), table_comment),
    ]);
    let err_msg = i18n_dao::ns(
      String::from("此 {0} 已被删除"),
      map.into(),
    ).await?;<#
    } else {
    #>
    let err_msg = String::from("此 <#=table_comment#> 已被删除");<#
    }
    #>
    return Err(eyre!(err_msg));
  }
  
  let mut <#=table#>_models_res = Vec::with_capacity(len);
  for id in ids {
    let model = <#=table#>_models
      .iter()
      .find(|item| item.id == id);
    if let Some(model) = model {
      <#=table#>_models_res.push(model.clone());
      continue;
    }<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      "<#=table_comment#>".to_owned(),
      None,
    ).await?;
    let map = HashMap::from([
      ("0".to_owned(), table_comment),
    ]);
    let err_msg = i18n_dao::ns(
      String::from("此 {0} 已经被删除"),
      map.into(),
    ).await?;<#
    } else {
    #>
    let err_msg = String::from("此 <#=table_comment#> 已经被删除");<#
    }
    #>
    return Err(eyre!(err_msg));
  }
  
  Ok(<#=table#>_models_res)
}

// MARK: find_by_ids_<#=table#>
/// 根据 ids 查找<#=table_comment#>
#[allow(dead_code)]
pub async fn find_by_ids_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  options: Option<Options>,
) -> Result<Vec<<#=Table_Up#>Model>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_by_ids_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(vec![]);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let len = ids.len();
  
  if len > FIND_ALL_IDS_LIMIT {
    return Err(eyre!(
      ServiceException {
        message: "ids.length > FIND_ALL_IDS_LIMIT".into(),
        trace: true,
        ..Default::default()
      },
    ));
  }
  
  let search = <#=Table_Up#>Search {
    ids: Some(ids.clone()),
    ..Default::default()
  }.into();
  
  let <#=table#>_models = find_all_<#=table#>(
    search,
    None,
    None,
    options,
  ).await?;
  
  let <#=table#>_models = ids
    .into_iter()
    .filter_map(|id| {
      <#=table#>_models
        .iter()
        .find(|item| item.id == id)
        .cloned()
    })
    .collect::<Vec<<#=Table_Up#>Model>>();
  
  Ok(<#=table#>_models)
}

// MARK: exists_<#=table#>
/// 根据搜索条件判断<#=table_comment#>是否存在
#[allow(dead_code)]
pub async fn exists_<#=table#>(
  search: Option<<#=tableUP#>Search>,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_<#=table#>();
  let method = "exists_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(search) = &search {
      msg += &format!(" search: {search:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let ids_limit = options
    .as_ref()
    .and_then(|x| x.get_ids_limit())
    .unwrap_or(FIND_ALL_IDS_LIMIT);
  
  if let Some(search) = &search {
    if let Some(id) = &search.id && id.is_empty() {
      return Ok(false);
    }
    if let Some(ids) = &search.ids && ids.is_empty() {
      return Ok(false);
    }
  }<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === 'id') continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME); 
    const data_type = column.DATA_TYPE;
    const column_type = column.COLUMN_TYPE?.toLowerCase() || "";
    const column_comment = column.COLUMN_COMMENT || "";
    const isPassword = column.isPassword;
    if (isPassword) {
      continue;
    }
    if (column.isEncrypt) {
      continue;
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
  #><#
    if (
      [
        "is_sys",
      ].includes(column_name)
      || foreignKey
      || column.dict || column.dictbiz
    ) {
  #>
  // <#=column_comment#>
  if let Some(search) = &search && let Some(<#=column_name_rust#>) = &search.<#=column_name_rust#> {
    let len = <#=column_name_rust#>.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.<#=column_name#>.length > {ids_limit}"));
    }
  }<#
    }
  #><#
    if (column.searchByArray) {
  #>
  // <#=column_comment#>
  if let Some(search) = &search && let Some(<#=column_name#>s) = &search.<#=column_name#>s {
    let len = <#=column_name#>s.len();
    if len == 0 {
      return Ok(false);
    }
    if len > ids_limit {
      return Err(eyre!("search.<#=column_name#>s.length > {ids_limit}"));
    }
  }<#
    }
  #><#
  }
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);<#
  if (hasIsDeleted) {
  #>
  
  #[allow(unused_variables)]
  let is_deleted = search.as_ref()
    .and_then(|item| item.is_deleted);<#
  }
  #>
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())<#=fromQueryIsAsync ? ".await" : ""#>?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())<#=whereQueryIsAsync ? ".await" : ""#>?;<#
  if (opts?.isHasForUpdate) {
  #>
  let for_update_str = if options.as_ref().and_then(|x| x.get_is_for_update()).unwrap_or(false) {
    " for update"
  } else {
    ""
  };<#
  }
  #>
  
  let sql = format!(r#"select exists(select 1 from {from_query} where {where_query} group by t.id)<#
  if (opts?.isHasForUpdate) {
  #>{for_update_str}<#
  }
  #>"#);
  
  let args = args.into();<#
  if (cache) {
  #>
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let exists_res = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: bool;
      let res = serde_json::from_str::<bool>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = false;
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let exists_res: bool = if let Some(exists_res) = exists_res {
    exists_res
  } else {
    let res: Option<(bool,)> = query_one(
      sql,
      args,
      options,
    ).await?;
    let exists_res = res
      .map(|item| item.0)
      .unwrap_or_default();
    if cache_enabled {
      let str = serde_json::to_string(&exists_res)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    exists_res
  };
  
  Ok(exists_res)<#
  } else {
  #>
  
  let res: Option<(bool,)> = query_one(
    sql,
    args,
    options,
  ).await?;
  
  Ok(res
    .map(|item| item.0)
    .unwrap_or_default())<#
  }
  #>
}

// MARK: exists_by_id_<#=table#>
/// 根据 id 判断<#=table_comment#>是否存在
#[allow(dead_code)]
pub async fn exists_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  options: Option<Options>,
) -> Result<bool> {
  
  let table = get_table_name_<#=table#>();
  let method = "exists_by_id_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let search = <#=tableUP#>Search {
    id: Some(id),
    ..Default::default()
  }.into();
  
  let exists = exists_<#=table#>(
    search,
    options,
  ).await?;
  
  Ok(exists)
}

// MARK: find_by_unique_<#=table#>
/// 通过唯一约束获得数据列表
#[allow(unused_variables)]
pub async fn find_by_unique_<#=table#>(
  search: <#=tableUP#>Search,
  sort: Option<Vec<SortInput>>,
  options: Option<Options>,
) -> Result<Vec<<#=tableUP#>Model>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_by_unique_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" search: {search:?}");
    if let Some(sort) = &sort {
      msg += &format!(" sort: {sort:?}");
    }
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  if let Some(id) = search.id {
    let model = find_by_id_<#=table#>(
      id,
      options,
    ).await?;
    return Ok(model.map_or_else(Vec::new, |m| vec![m]));
  }<#
  if (!opts.uniques || opts.uniques.length === 0) {
  #>
  
  Ok(vec![])<#
  } else {
  #>
  
  let mut models: Vec<<#=tableUP#>Model> = vec![];<#
  if (opts.uniques?.some((item) => item.includes("create_usr_id"))) {
  #>
  
  let create_usr_id: Option<Vec<UsrId>> = {
    if !is_silent_mode && search.create_usr_id.is_none() && let Some(auth_usr_id) = get_auth_id() {
      Some(vec![auth_usr_id])
    } else {
      search.create_usr_id
    }
  };<#
  }
  #><#
  for (let i = 0; i < (opts.uniques || [ ]).length; i++) {
    const uniques = opts.uniques[i];
  #>
  
  let mut models_tmp = if<#
    for (let k = 0; k < uniques.length; k++) {
      const unique = uniques[k];
      const unique_rust = rustKeyEscape(unique);
    #><#
      if (unique !== "create_usr_id") {
    #>
    search.<#=unique_rust#>.is_none()<#=k === (uniques.length - 1) ? "" : " ||"#><#
      } else {
    #>
    create_usr_id.is_none()<#=k === (uniques.length - 1) ? "" : " ||"#><#
      }
    #><#
    }
    #>
  {
    vec![]
  } else {
    let search = <#=tableUP#>Search {<#
    if (hasTenantId && !uniques.includes("tenant_id")) {
    #>
      tenant_id: search.tenant_id,<#
    }
    #><#
    for (let k = 0; k < uniques.length; k++) {
      const unique = uniques[k];
      const column = columns.find((item) => item.COLUMN_NAME === unique);
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      if (column.isPassword) continue;
      if (column.isEncrypt) continue;
      const data_type = column.DATA_TYPE;
      const unique_rust = rustKeyEscape(unique);
      let hasClone = true;
      if ([ "int", "decimal", "tinyint", "date", "datetime" ].includes(data_type)) {
        hasClone = false;
      }
    #><#
      if (unique !== "create_usr_id") {
    #>
      <#=unique_rust#>: search.<#=unique_rust#><#
      if (hasClone) {
    #>.clone()<#
      }
    #>,<#
      } else {
    #>
      create_usr_id,<#
      }
    #><#
    }
    #>
      ..Default::default()
    };
    
    find_all_<#=table#>(
      search.into(),
      None,
      sort.clone(),
      options,
    ).await?
  };
  models.append(&mut models_tmp);<#
  }
  #>
  
  Ok(models)<#
  }
  #>
}

/// 根据唯一约束对比对象是否相等
#[allow(dead_code, unused_variables)]
pub fn equals_by_unique(
  input: &<#=tableUP#>Input,
  model: &<#=tableUP#>Model,
  options: Option<&Options>,
) -> bool {
  if input.id.as_ref().is_some() {
    return input.id.as_ref().unwrap() == &model.id;
  }
  
  let is_silent_mode = get_is_silent_mode(options);<#
  if (opts?.uniques?.some((item) => item.includes("create_usr_id"))) {
  #>
  
  let create_usr_id: Option<UsrId> = {
    if !is_silent_mode && input.create_usr_id.is_none() && let Some(auth_usr_id) = get_auth_id() {
      Some(auth_usr_id)
    } else {
      input.create_usr_id
    }
  };<#
  }
  #><#
  if (opts.uniques && opts.uniques.length > 0) {
  #><#
  for (let i = 0; i < (opts.uniques || [ ]).length; i++) {
    const uniques = opts.uniques[i];
  #>
  
  if<#
    for (let i = 0; i < uniques.length; i++) {
      const unique = uniques[i];
      const unique_rust = rustKeyEscape(unique);
    #><#
      if (unique !== "create_usr_id") {
    #>
    input.<#=unique_rust#>.as_ref().is_some() && input.<#=unique_rust#>.as_ref().unwrap() == &model.<#=unique_rust#><#
      } else {
    #>
    create_usr_id.is_some() && create_usr_id.unwrap() == model.create_usr_id<#
      }
    #><#
      if (i !== uniques.length - 1) {
    #> &&<#
      }
    #><#
    }
    #>
  {
    return true;
  }<#
  }
  #>
  false<#
  } else {
  #>
  false<#
  }
  #>
}

// MARK: check_by_unique_<#=table#>
/// 通过唯一约束检查数据是否已经存在
#[allow(unused_variables)]
pub async fn check_by_unique_<#=table#>(
  input: <#=tableUP#>Input,
  model: <#=tableUP#>Model,
  options: Option<Options>,
) -> Result<Option<<#=Table_Up#>Id>> {
  
  let table = get_table_name_<#=table#>();
  let method = "check_by_unique_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" input: {input:?}");
    msg += &format!(" model: {model:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let is_equals = equals_by_unique(
    &input,
    &model,
    options.as_ref(),
  );
  if !is_equals {
    return Ok(None);
  }
  
  let unique_type = options
    .as_ref()
    .and_then(|item| item.get_unique_type())
    .unwrap_or_default();
  
  if unique_type == UniqueType::Ignore {
    // 静默跳过: 返回已存在的数据 id, 调用方不会再插入
    return Ok(model.id.into());
  }
  if unique_type == UniqueType::Update {
    let id = update_by_id_<#=table#>(
      model.id,
      input,
      options,
    ).await?;
    return Ok(id.into());
  }
  if unique_type == UniqueType::Throw {<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      "<#=table_comment#>".to_owned(),
      None,
    ).await?;
    let map = HashMap::from([
      ("0".to_owned(), table_comment),
    ]);
    let err_msg = i18n_dao::ns(
      "{0} 重复".to_owned(),
      map.into(),
    ).await?;<#
    } else {
    #>
    let err_msg = "<#=table_comment#> 重复";<#
    }
    #>
    return Err(eyre!(err_msg));
  }
  Ok(None)
}

// MARK: set_id_by_lbl_<#=table#>
/// 根据lbl翻译业务字典, 外键关联id, 日期
#[allow(unused_variables, dead_code)]
pub async fn set_id_by_lbl_<#=table#>(
  input: <#=tableUP#>Input,
) -> Result<<#=tableUP#>Input> {
  
  #[allow(unused_mut)]
  let mut input = input;<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    if (column.isPassword) continue;
    if (column.isEncrypt) continue;
    if (column.onlyCodegenDeno) continue;
    const column_name = column.COLUMN_NAME;
    if (
      [
        "id",
        "create_usr_id",
        "create_time",
        "update_usr_id",
        "update_time",
        "is_deleted",
        "is_sys",
      ].includes(column_name)
    ) continue;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    let column_comment = column.COLUMN_COMMENT || "";
    const data_type = column.DATA_TYPE;
  #><#
    if (column.isMonth) {
  #>
  
  // <#=column_comment#>
  if input.<#=column_name_rust#>.is_none() && let Some(<#=column_name#>_lbl) = input.<#=column_name#>_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.<#=column_name_rust#> = chrono::NaiveDate::parse_from_str(<#=column_name#>_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.<#=column_name_rust#>.is_none() {
      input.<#=column_name_rust#> = chrono::NaiveDate::parse_from_str(<#=column_name#>_lbl, "%Y-%m-%d").ok();
    }
    if input.<#=column_name_rust#>.is_none() {
      let field_comments = get_field_comments_<#=table#>(
        None,
      )<#=fieldCommentsIsAsync ? ".await" : ""#>?;
      let column_comment = field_comments.<#=column_name_rust#>;<#
      if (isUseI18n) {
      #>
      
      let err_msg = i18n_dao::ns(
        "日期格式错误".to_owned(),
        None,
      ).await?;<#
      } else {
      #>
      
      let err_msg = "日期格式错误";<#
      }
      #>
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
    input.<#=column_name_rust#> = <#=column_name_rust#>.with_day(1);
  }<#
    } else if (data_type === "date") {
  #>
  
  // <#=column_comment#>
  if input.<#=column_name_rust#>.is_none() && let Some(<#=column_name#>_lbl) = input.<#=column_name#>_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.<#=column_name_rust#> = chrono::NaiveDate::parse_from_str(<#=column_name#>_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.<#=column_name_rust#>.is_none() {
      input.<#=column_name_rust#> = chrono::NaiveDate::parse_from_str(<#=column_name#>_lbl, "%Y-%m-%d").ok();
    }
    if input.<#=column_name_rust#>.is_none() {
      let field_comments = get_field_comments_<#=table#>(
        None,
      )<#=fieldCommentsIsAsync ? ".await" : ""#>?;
      let column_comment = field_comments.<#=column_name_rust#>;<#
      if (isUseI18n) {
      #>
      
      let err_msg = i18n_dao::ns(
        "日期格式错误".to_owned(),
        None,
      ).await?;<#
      } else {
      #>
      
      let err_msg = "日期格式错误";<#
      }
      #>
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }<#
    } else if (data_type === "datetime") {
  #>
  
  // <#=column_comment#>
  if input.<#=column_name_rust#>.is_none() && let Some(<#=column_name#>_lbl) = input.<#=column_name#>_lbl.as_ref().filter(|s| !s.is_empty()) {
    input.<#=column_name_rust#> = chrono::NaiveDateTime::parse_from_str(<#=column_name#>_lbl, "%Y-%m-%d %H:%M:%S").ok();
    if input.<#=column_name_rust#>.is_none() {
      input.<#=column_name_rust#> = chrono::NaiveDateTime::parse_from_str(<#=column_name#>_lbl, "%Y-%m-%d").ok();
    }
    if input.<#=column_name_rust#>.is_none() {
      let field_comments = get_field_comments_<#=table#>(
        None,
      )<#=fieldCommentsIsAsync ? ".await" : ""#>?;
      let column_comment = field_comments.<#=column_name_rust#>;<#
      if (isUseI18n) {
      #>
      
      let err_msg = i18n_dao::ns(
        "日期格式错误".to_owned(),
        None,
      ).await?;<#
      } else {
      #>
      
      let err_msg = "日期格式错误";<#
      }
      #>
      return Err(eyre!("{column_comment} {err_msg}"));
    }
  }<#
    }
  #><#
  }
  #><#
  let dictNumMap = { };
  let dictBizNumMap = { };
    if (hasDict) {
  #>
  
  let dict_vec = get_dict(&[<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_comment = column.COLUMN_COMMENT || "";
    if (!column.dict) continue;
  #>
    "<#=column.dict#>",<#
  }
  #>
  ]).await?;<#
  let dictNum = 0;
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    if (column_name === "id") continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_comment = column.COLUMN_COMMENT || "";
    if (!column.dict) continue;
  #>
  
  // <#=column_comment#>
  if input.<#=column_name_rust#>.is_none() {
    let <#=column_name#>_dict = &dict_vec[<#=String(dictNum)#>];
    if let Some(<#=column_name#>_lbl) = input.<#=column_name#>_lbl.clone() {
      input.<#=column_name_rust#> = <#=column_name#>_dict
        .iter()
        .find(|item| {
          item.lbl == <#=column_name#>_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }<#
    dictNumMap[column_name] = dictNum.toString();
    dictNum++;
  }
  #><#
    }
  #><#
    if (hasDictbiz) {
  #>
  let dictbiz_vec = get_dictbiz(&[<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    const column_comment = column.COLUMN_COMMENT || "";
    if (!column.dictbiz) continue;
  #>
    "<#=column.dictbiz#>",<#
  }
  #>
  ]).await?;<#
  let dictBizNum = 0;
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    const column_comment = column.COLUMN_COMMENT || "";
    if (!column.dictbiz) continue;
  #>
  
  // <#=column_comment#>
  if input.<#=column_name_rust#>.is_none() {
    let <#=column_name#>_dictbiz = &dictbiz_vec[<#=dictBizNum.toString()#>];
    if let Some(<#=column_name#>_lbl) = input.<#=column_name#>_lbl.clone() {
      input.<#=column_name_rust#> = <#=column_name#>_dictbiz
        .iter()
        .find(|item| {
          item.lbl == <#=column_name#>_lbl
        })
        .map(|item| {
          item.val.parse().unwrap_or_default()
        });
    }
  }<#
  dictBizNumMap[column_name] = dictBizNum.toString();
  dictBizNum++;
  }
  #><#
    }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if ([ "id", "create_usr_id", "create_time", "update_usr_id", "update_time" ].includes(column_name)) continue;
    if (
      column_name === "tenant_id" ||
      column_name === "is_sys" ||
      column_name === "is_deleted"
    ) continue;
    const column_name_rust = rustKeyEscape(column_name);
    let data_type = column.DATA_TYPE;
    let column_type = column.COLUMN_TYPE;
    let column_comment = column.COLUMN_COMMENT || "";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    let foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    foreignTableUp = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const foreignTable_Up = foreignTableUp && foreignTableUp.substring(0, 1).toUpperCase()+foreignTableUp.substring(1);
    const many2many = column.many2many;
    const isPassword = column.isPassword;
    let daoStr = "";
    if (foreignKey && foreignTable) {
      if (foreignTable !== table) {
        daoStr = `crate::${ foreignKey.mod }::${ foreignTable }::${ foreignTable }_dao::`;
      }
    }
    let modelLabel = column.modelLabel;
    const hasModelLabel = !!modelLabel;
    if (!modelLabel && foreignKey?.lbl) {
      modelLabel = column_name + "_" + foreignKey.lbl;
    }
  #><#
    if (column.dict) {
      let Column_Up = column_name.substring(0, 1).toUpperCase()+column_name.substring(1);
      Column_Up = Column_Up.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const enumColumnName = Table_Up + Column_Up;
      const columnDictModels = [
        ...dictModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
        ...dictbizModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
      ];
  #>
  
  // <#=column_comment#>
  if
    input.<#=column_name#>_lbl.is_some() && !input.<#=column_name#>_lbl.as_ref().unwrap().is_empty()
    && input.<#=column_name_rust#>.is_none()
  {
    let <#=column_name#>_dict = &dict_vec[<#=dictNumMap[column_name]#>];
    let dict_model = <#=column_name#>_dict.iter().find(|item| {
      item.lbl == input.<#=column_name#>_lbl.clone().unwrap_or_default()
    });
    let val = dict_model.map(|item| item.val.to_string());
    if let Some(val) = val {
      input.<#=column_name_rust#> = val<#
        if (columnDictModels.length > 0 && ![ "int", "decimal", "tinyint" ].includes(data_type)) {
      #>.parse::<<#=enumColumnName#>>()?<#
        } else if ([ "int" ].includes(data_type) && column_type.endsWith("unsigned")) {
      #>.parse::<u32>()?<#
        } else if ([ "int" ].includes(data_type) && !column_type.endsWith("unsigned")) {
      #>.parse::<i32>()?<#
        } else if ([ "decimal" ].includes(data_type)) {
      #>.parse::<rust_decimal::Decimal>()?<#
        } else if ([ "tinyint" ].includes(data_type) && column_type.endsWith("unsigned")) {
      #>.parse::<u8>()?<#
        } else if ([ "tinyint" ].includes(data_type) && !column_type.endsWith("unsigned")) {
      #>.parse::<i8>()?<#
        }
      #>.into();
    }
  } else if
    (input.<#=column_name#>_lbl.is_none() || input.<#=column_name#>_lbl.as_ref().unwrap().is_empty())
    && input.<#=column_name_rust#>.is_some()
  {
    let <#=column_name#>_dict = &dict_vec[<#=dictNumMap[column_name]#>];
    let dict_model = <#=column_name#>_dict.iter().find(|item| {
      item.val == input.<#=column_name_rust#><#
        if (columnDictModels.length === 0 && [ "varchar", "char", "text" ].includes(data_type)) {
      #>.clone()<#
        }
      #>.unwrap_or_default()<#
        if (columnDictModels.length > 0 || ![ "varchar", "char", "text" ].includes(data_type)) {
      #>.to_string()<#
        }
      #>
    });
    let lbl = dict_model.map(|item| item.lbl.to_string());
    input.<#=column_name#>_lbl = lbl;
  }<#
    } else if (column.dictbiz) {
      let Column_Up = column_name.substring(0, 1).toUpperCase()+column_name.substring(1);
      Column_Up = Column_Up.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const enumColumnName = Table_Up + Column_Up;
      const columnDictModels = [
        ...dictModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
        ...dictbizModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
      ];
  #>
  
  // <#=column_comment#>
  if
    input.<#=column_name#>_lbl.is_some() && !input.<#=column_name#>_lbl.as_ref().unwrap().is_empty()
    && input.<#=column_name_rust#>.is_none()
  {
    let <#=column_name#>_dictbiz = &dictbiz_vec[<#=dictBizNumMap[column_name]#>];
    let dictbiz_model = <#=column_name#>_dictbiz.iter().find(|item| {
      item.lbl == input.<#=column_name#>_lbl.clone().unwrap_or_default()
    });
    let val = dictbiz_model.map(|item| item.val.clone());
    if let Some(val) = val {
      input.<#=column_name_rust#> = val<#
        if (columnDictModels.length > 0 && ![ "int", "decimal", "tinyint" ].includes(data_type)) {
      #>.parse::<<#=enumColumnName#>>()?<#
        } else if ([ "int" ].includes(data_type)) {
      #>.parse::<u32>()?<#
        } else if ([ "decimal" ].includes(data_type)) {
      #>.parse::<rust_decimal::Decimal>()?<#
        } else if ([ "tinyint" ].includes(data_type)) {
      #>.parse::<u8>()?<#
        }
      #>.into();
    }
  } else if
    (input.<#=column_name#>_lbl.is_none() || input.<#=column_name#>_lbl.as_ref().unwrap().is_empty())
    && input.<#=column_name_rust#>.is_some()
  {
    let <#=column_name#>_dictbiz = &dictbiz_vec[<#=dictBizNumMap[column_name]#>];
    let dictbiz_model = <#=column_name#>_dictbiz.iter().find(|item| {
      item.val == input.<#=column_name_rust#><#
        if (columnDictModels.length === 0 && [ "varchar", "char", "text" ].includes(data_type)) {
      #>.clone()<#
        }
      #>.unwrap_or_default()<#
        if (columnDictModels.length > 0 || ![ "varchar", "char", "text" ].includes(data_type)) {
      #>.to_string()<#
        }
      #>
    });
    let lbl = dictbiz_model.map(|item| item.lbl.clone());
    input.<#=column_name#>_lbl = lbl;
  }<#
    } else if (foreignKey && foreignKey.type !== "many2many" && !foreignKey.multiple && foreignKey.lbl) {
  #>
  
  // <#=column_comment#>
  if input.<#=rustKeyEscape(modelLabel)#>.is_some()
    && !input.<#=rustKeyEscape(modelLabel)#>.as_ref().unwrap().is_empty()
    && input.<#=column_name_rust#>.is_none()
  {
    input.<#=rustKeyEscape(modelLabel)#> = input.<#=rustKeyEscape(modelLabel)#>.map(|item| 
      String::from(item.trim())
    );<#
    if (foreignTableUp !== tableUP) {
    #>
    let model = <#=daoStr#>find_one_<#=foreignTable#>(
      crate::<#=foreignKey.mod#>::<#=foreignTable#>::<#=foreignTable#>_model::<#=foreignTableUp#>Search {
        <#=rustKeyEscape(foreignKey.lbl)#>: input.<#=rustKeyEscape(modelLabel)#>.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;<#
    } else {
    #>
    let model = <#=daoStr#>find_one_<#=foreignTable#>(
      <#=tableUP#>Search {
        <#=rustKeyEscape(foreignKey.lbl)#>: input.<#=rustKeyEscape(modelLabel)#>.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;<#
    }
    #>
    if let Some(model) = model {
      input.<#=column_name_rust#> = model.id.into();
    }
  } else if
    (input.<#=rustKeyEscape(modelLabel)#>.is_none() || input.<#=rustKeyEscape(modelLabel)#>.as_ref().unwrap().is_empty())
    && input.<#=column_name_rust#>.is_some()
  {<#
    if (foreignTableUp !== tableUP) {
    #>
    let <#=foreignTable#>_model = <#=daoStr#>find_one_<#=foreignTable#>(
      crate::<#=foreignKey.mod#>::<#=foreignTable#>::<#=foreignTable#>_model::<#=foreignTableUp#>Search {
        id: input.<#=column_name_rust#>.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;<#
    } else {
    #>
    let <#=foreignTable#>_model = <#=daoStr#>find_one_<#=foreignTable#>(
      <#=tableUP#>Search {
        id: input.<#=column_name_rust#>.clone(),
        ..Default::default()
      }.into(),
      None,
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;<#
    }
    #>
    if let Some(<#=foreignTable#>_model) = <#=foreignTable#>_model {
      input.<#=rustKeyEscape(modelLabel)#> = <#=foreignTable#>_model.<#=rustKeyEscape(foreignKey.lbl)#>.into();
    }
  }<#
    } else if (foreignKey && (foreignKey.type === "many2many" || foreignKey.multiple) && modelLabel && !foreignKey.notSetIdByLbl) {
  #>
  
  // <#=column_comment#>
  if input.<#=rustKeyEscape(modelLabel)#>.is_some() && input.<#=column_name_rust#>.is_none() {
    input.<#=rustKeyEscape(modelLabel)#> = input.<#=rustKeyEscape(modelLabel)#>.map(|item| 
      item.into_iter()
        .map(|item| String::from(item.trim()))
        .filter(|item| !item.is_empty())
        .collect::<Vec<String>>()
    );
    input.<#=rustKeyEscape(modelLabel)#> = input.<#=rustKeyEscape(modelLabel)#>.map(|item| {
      let mut set = HashSet::new();
      item.into_iter()
        .filter(|item| set.insert(item.clone()))
        .collect::<Vec<String>>()
    });
    let mut models = vec![];
    for lbl in input.<#=rustKeyEscape(modelLabel)#>.clone().unwrap_or_default() {
      let model = <#=daoStr#>find_one_<#=foreignTable#>(
        crate::<#=foreignKey.mod#>::<#=foreignTable#>::<#=foreignTable#>_model::<#=foreignTableUp#>Search {
          <#=rustKeyEscape(foreignKey.lbl)#>: lbl.into(),
          ..Default::default()
        }.into(),
        None,
        Some(Options::new().set_is_debug(Some(false))),
      ).await?;
      if let Some(model) = model {
        models.push(model);
      }
    }
    input.<#=column_name_rust#> = models.into_iter()
      .map(|item| item.id)
      .collect::<Vec<<#=foreignTable_Up#>Id>>()
      .into();
  }<#
    }
  #><#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    const column_comment = column.COLUMN_COMMENT || "";
    const redundLbl = column.redundLbl;
    if (!redundLbl) {
      continue;
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    if (foreignTable) {
      continue;
    }
    const redundLblKeys = Object.keys(redundLbl);
    if (redundLblKeys.length === 0) {
      continue;
    }
  #><#
    if (column.dict) {
  #>
  
  // <#=column_comment#>
  if input.<#=column_name#>.is_some() {
    let <#=column_name#>_dict = &dict_vec[<#=dictNumMap[column_name]#>];
    let dict_model = <#=column_name#>_dict.iter().find(|item| {
      item.val.to_string() == input.<#=column_name#>.unwrap_or_default().to_string()
    });
    if let Some(dict_model) = dict_model {<#
      for (const key of redundLblKeys) {
        const val = redundLbl[key];
      #>
      input.<#=rustKeyEscape(val)#> = dict_model.<#=rustKeyEscape(key)#>.to_owned().into();<#
      }
      #>
    }
  }<#
    } else if (column.dictbiz) {
  #>
  
  // <#=column_comment#>
  if input.<#=column_name#>.is_some() {
    let <#=column_name#>_dictbiz = &dictbiz_vec[<#=dictBizNumMap[column_name]#>];
    let dictbiz_model = <#=column_name#>_dictbiz.iter().find(|item| {
      item.val.to_string() == input.<#=column_name#>.unwrap_or_default().to_string()
    });
    if let Some(dictbiz_model) = dictbiz_model {<#
      for (const key of redundLblKeys) {
        const val = redundLbl[key];
      #>
      input.<#=rustKeyEscape(val)#> = dictbiz_model.<#=rustKeyEscape(key)#>.to_owned().into();<#
      }
      #>
    }
  }<#
    }
  #><#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    const column_comment = column.COLUMN_COMMENT || "";
    const redundLbl = column.redundLbl;
    if (!redundLbl) {
      continue;
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    if (!foreignTable) {
      continue;
    }
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const redundLblKeys = Object.keys(redundLbl);
    if (redundLblKeys.length === 0) {
      continue;
    }
  #>
  
  // <#=column_comment#>
  if input.<#=column_name#>.is_some()
    && !input.<#=column_name#>.as_ref().unwrap().is_empty()
  {
    let find_by_id_<#=foreignTable#> = crate::<#=foreignKey.mod#>::<#=foreignTable#>::<#=foreignTable#>_dao::find_by_id;
    let <#=foreignTable#>_model = find_by_id_<#=foreignTable#>(
      input.<#=column_name#>.clone().unwrap(),
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(<#=foreignTable#>_model) = <#=foreignTable#>_model {<#
      for (const key of redundLblKeys) {
        const val = redundLbl[key];
      #>
      input.<#=rustKeyEscape(val)#> = <#=foreignTable#>_model.<#=rustKeyEscape(key)#>.into();<#
      }
      #>
    }
  }<#
  }
  #>
  
  Ok(input)
}

// MARK: creates_return_<#=table#>
/// 批量创建<#=table_comment#>并返回
#[allow(dead_code)]
pub async fn creates_return_<#=table#>(
  inputs: Vec<<#=tableUP#>Input>,
  options: Option<Options>,
) -> Result<Vec<<#=Table_Up#>Model>> {
  
  let table = get_table_name_<#=table#>();
  let method = "creates_return_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" inputs: {inputs:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let ids = _creates(
    inputs.clone(),
    options,
  ).await?;
  
  let models_<#=table#> = find_by_ids_<#=table#>(
    ids,
    options,
  ).await?;
  
  Ok(models_<#=table#>)
}

// MARK: creates_<#=table#>
/// 批量创建<#=table_comment#>
pub async fn creates_<#=table#>(
  inputs: Vec<<#=tableUP#>Input>,
  options: Option<Options>,
) -> Result<Vec<<#=Table_Up#>Id>> {
  
  let table = get_table_name_<#=table#>();
  let method = "creates_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" inputs: {inputs:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let ids = _creates(
    inputs,
    options,
  ).await?;
  
  Ok(ids)
}<#
  const uniqueKeySets = (opts?.uniques || [ ]).filter((uniques) => {
    if (!uniques || uniques.length === 0) return false;
    return uniques.every((unique) => {
      const column = columns.find((item) => item.COLUMN_NAME === unique);
      if (!column) return false;
      if (column.ignoreCodegen) return false;
      if (column.isVirtual) return false;
      if (column.isPassword) return false;
      if (column.isEncrypt) return false;
      return true;
    });
  });
  const hasUniqueCreateUsrId = uniqueKeySets.some((item) => item.includes("create_usr_id"));
#>

/// 计算唯一键, 用于同一批次内的数据去重
#[allow(dead_code, unused_variables, unused_mut)]
pub fn get_unique_keys_<#=table#>(
  input: &<#=tableUP#>Input,
  is_silent_mode: bool,
) -> Vec<String> {
  let mut keys: Vec<String> = Vec::with_capacity(<#=String(uniqueKeySets.length)#>);<#
  if (hasTenantId) {
  #>
  
  let tenant_id: Option<TenantId> = input.tenant_id.or_else(get_auth_tenant_id);
  let tenant_id = tenant_id
    .map(|item| item.as_str().to_owned())
    .unwrap_or_default();<#
  }
  if (hasUniqueCreateUsrId) {
  #>
  
  let create_usr_id: Option<UsrId> = {
    if !is_silent_mode && input.create_usr_id.is_none() && let Some(auth_usr_id) = get_auth_id() {
      Some(auth_usr_id)
    } else {
      input.create_usr_id
    }
  };<#
  }
  for (const uniques of uniqueKeySets) {
    const partsNum = uniques.length + (hasTenantId && !uniques.includes("tenant_id") ? 1 : 0);
  #>
  
  {
    let mut parts: Vec<String> = Vec::with_capacity(<#=partsNum#>);<#
    if (hasTenantId && !uniques.includes("tenant_id")) {
    #>
    parts.push(format!("tenant_id={tenant_id}"));<#
    }
    for (const unique of uniques) {
      const unique_rust = rustKeyEscape(unique);
    #>
    if let Some(<#=unique_rust#>) = <#=unique === "create_usr_id" ? "create_usr_id" : "input." + unique_rust#>.as_ref() {
      parts.push(format!("<#=unique#>={:?}", <#=unique_rust#>));
    }<#
    }
    #>
    if parts.len() == <#=partsNum#> {
      keys.push(parts.join("\\u{1}"));
    }
  }<#
  }
  #>
  
  keys
}

/// 批量创建<#=table_comment#>
#[allow(unused_variables, clippy::redundant_locals, unused_mut)]
async fn _creates(
  inputs: Vec<<#=tableUP#>Input>,
  options: Option<Options>,
) -> Result<Vec<<#=Table_Up#>Id>> {
  
  let table = get_table_name_<#=table#>();
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  
  let unique_type = options.as_ref()
    .and_then(|item|
      item.get_unique_type()
    )
    .unwrap_or_default();<#
  if (autoCodeColumn) {
    const dateSeq = autoCodeColumn.autoCode.dateSeq;
  #>
  
  // 设置自动编码
  let mut inputs = inputs;
  let auto_code_num = inputs.iter()
    .filter(|input|
      input.<#=autoCodeColumn.COLUMN_NAME#>.as_ref().is_none_or(|x| x.is_empty())
    )
    .count();
  let auto_codes = find_auto_code_<#=table#>(
    u32::try_from(auto_code_num)?,
    options,
  ).await?;
  let mut auto_codes = auto_codes.into_iter();
  for input in &mut inputs {
    if input.<#=autoCodeColumn.COLUMN_NAME#>.as_ref().is_some_and(|x| !x.is_empty()) {
      continue;
    }
    let (<#
      if (dateSeq) {
      #>
      <#=dateSeq#>,<#
      }
      #>
      <#=autoCodeColumn.autoCode.seq#>,
      <#=autoCodeColumn.COLUMN_NAME#>,
    ) = auto_codes.next().ok_or_else(|| eyre!("Not enough auto codes"))?;<#
    if (dateSeq) {
    #>
    input.<#=dateSeq#> = Some(<#=dateSeq#>);<#
    }
    #>
    input.<#=autoCodeColumn.autoCode.seq#> = Some(<#=autoCodeColumn.autoCode.seq#>);
    input.<#=autoCodeColumn.COLUMN_NAME#> = Some(<#=autoCodeColumn.COLUMN_NAME#>);
  }<#
  }
  #><#
  if (hasIsIcon) {
  #>
  
  // 设置图标
  let mut inputs = inputs;
  for input in &mut inputs {<#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      if (column_name === "id") continue;
      if (column_name === "create_usr_id") continue;
      if (column_name === "create_time") continue;
      if (column_name === "update_usr_id") continue;
      if (column_name === "update_time") continue;
      const data_type = column.DATA_TYPE;
      const column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const isIcon = column.isIcon;
      if (!isIcon) continue;
    #>
    // <#=column_comment#>
    if input.<#=column_name#>.is_none() || input.<#=column_name#>.as_ref().unwrap().is_empty() {
      if let Some(<#=column_name#>_lbl) = input.<#=column_name#>_lbl.as_ref().filter(|<#=column_name#>_lbl| !<#=column_name#>_lbl.is_empty()) {
        let mut hash = sha2::Sha256::new();
        hash.update(<#=column_name#>_lbl.clone().as_bytes());
        let hash = hash.finalize();
        let bytes = hash.as_slice();
        let <#=column_name#> = general_purpose::STANDARD.encode(bytes);
        let <#=column_name#> = String::from(<#=column_name#>.get(0..22).unwrap_or_default());
        let stat = head_object(&<#=column_name#>).await?;
        if stat.is_none() {
          let content_type = <#=column_name#>_lbl
            .get(<#=column_name#>_lbl.find("data:").unwrap_or_default() + 5..<#=column_name#>_lbl.find(";").unwrap_or(<#=column_name#>_lbl.len()))
            .unwrap_or_default();
          if !content_type.starts_with("image/") {
            error!(
              "{req_id} <#=column_name#>_lbl is not image: {<#=column_name#>_lbl}",
              req_id = get_req_id(),
            );
            return Err(eyre!("<#=column_name#>_lbl is not image"));
          }<#
          if (hasTenant_id) {
          #>
          let tenant_id = {
            if input.tenant_id.is_some() {
              input.tenant_id
            } else {
              get_auth_tenant_id()
            }
          };<#
          }
          #>
          put_object(
            &<#=column_name#>,
            <#=column_name#>_lbl.clone().as_bytes(),
            content_type,
            &<#=column_name#>,<#
            if (column.isPublicAtt) {
            #>
            Some("1"),<#
            } else {
            #>
            Some("0"),<#
            }
            #><#
            if (hasTenant_id) {
            #>
            tenant_id,<#
            } else {
            #>
            None,<#
            }
            #>
            Some("<#=table_name#>.<#=column_name#>"),
            Some(&<#=column_name#>),
          ).await?;
        }
        input.<#=column_name#> = Some(<#=column_name#>);
      }
    }<#
    }
    #>
  }<#
  }
  #><#
  if (hasOrgId) {
  #>

  let auth_org_id = get_auth_org_id();
  let mut auth_org_id_lbl = String::from("");
  if let Some(auth_org_id) = auth_org_id {
    let org_model = crate::base::org::org_dao::find_by_id_org(
      auth_org_id,
      options,
    ).await?;
    if let Some(org_model) = org_model {
      auth_org_id_lbl = org_model.lbl;
    }
  }
  let mut inputs = inputs;
  for input in &mut inputs {
    if input.org_id.is_none_or(|x| x.is_empty()) {
      input.org_id = auth_org_id;
      input.org_id_lbl = Some(auth_org_id_lbl.clone());
    }
  }<#
  }
  #><#
  if (hasInlineForeignTabs && hasOrgId) {
  #>
  
  // org_id
  let mut inputs = inputs;
  for input in &mut inputs {
    let org_id = input.org_id;<#
    if (hasOrgIdLbl) {
    #>
    let org_id_lbl = input.org_id_lbl.clone();<#
    }
    #><#
    for (const inlineForeignTab of inlineForeignTabs) {
      const table = inlineForeignTab.table;
      const mod = inlineForeignTab.mod;
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
      const inline_column_name = inlineForeignTab.column_name;
      const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
      const inlineForeignColumns = inlineForeignSchema.columns;
      const inlineForeignOrgIdColumn = inlineForeignColumns.find((item) => item.COLUMN_NAME === "org_id");
      const inlineForeignHasOrgId = !!inlineForeignOrgIdColumn;
      const inlineForeignHasOrgIdLbl = !!inlineForeignOrgIdColumn?.modelLabel;
    #><#
    if (inline_foreign_type === "one2many") {
    #>
    
    input.<#=inline_column_name#>.iter_mut().for_each(|items| {
      for item in items {
        item.org_id = org_id;<#
        if (inlineForeignHasOrgIdLbl) {
        #>
        item.org_id_lbl = org_id_lbl.clone();<#
        }
        #>
      }
    });<#
    } else if (inline_foreign_type === "one2one") {
    #>
    
    input.<#=inline_column_name#>.iter_mut().for_each(|item| {
      item.org_id = org_id;<#
      if (inlineForeignHasOrgIdLbl) {
      #>
      item.org_id_lbl = org_id_lbl.clone();<#
      }
      #>
    });<#
    }
    #><#
    }
    #>
    
  }<#
  }
  #>
  
  let mut ids2: Vec<<#=Table_Up#>Id> = vec![];
  let mut inputs2: Vec<<#=tableUP#>Input> = vec![];
  // 待插入数据的 id, 与 inputs2 一一对应
  let mut inputs2_ids: Vec<<#=Table_Up#>Id> = vec![];
  // 同批次唯一键 -> id, 本批次数据尚未入库, 无法通过数据库查询发现批内重复
  let mut batch_map: HashMap<String, <#=Table_Up#>Id> = HashMap::new();
  // Update 模式下, 同批次内的重复数据需在插入之后更新
  let mut pending_updates: Vec<(<#=Table_Up#>Id, <#=tableUP#>Input)> = vec![];
  
  for input in inputs<#
  if (opts.langTable && isUseI18n) {
  #>.clone()<#
  }
  #> {
  
    if input.id.is_some() {
      return Err(eyre!("Can not set id when create in dao: {table}"));
    }<#
    if (mod === "base" && table === "role") {
    #>
    
    let mut input = input;
    if input.menu_ids.is_some() {
      input.menu_ids = crate::common::tenant::tenant_dao::filter_menu_ids_by_tenant(
        input.menu_ids.unwrap(),
      ).await?.into();
    }
    let input = input;<#
    }
    #>

    let mut input = input;<#
    if (selfFkNotNullUniqueColumns.length > 0) {
    #>
    // 空父级 = 根级: 插入时缺省会落成列默认值(空串), 补齐空 id 后根级同名同样会被拦截<#
    for (const unique of selfFkNotNullUniqueColumns) {
      const unique_rust = rustKeyEscape(unique);
    #>
    if input.<#=unique_rust#>.is_none() {
      input.<#=unique_rust#> = Some(Default::default());
    }<#
    }
    #><#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      if (column_name === "id") continue;
      if (
        column_name === "tenant_id" ||
        column_name === "is_sys" ||
        column_name === "is_deleted"
      ) continue;
      if (
        column_name === "create_usr_id" ||
        column_name === "create_time" ||
        column_name === "update_usr_id" ||
        column_name === "update_time"
      ) continue;
      const column_name_rust = rustKeyEscape(column_name);
      const column_comment = column.COLUMN_COMMENT || "";
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      let daoStr = "";
      if (foreignKey && foreignTable) {
        if (foreignTable !== table) {
          daoStr = `crate::${ foreignKey.mod }::${ foreignTable }::${ foreignTable }_dao::`;
        }
      }
      const modelLabel = column.modelLabel;
    #><#
      if (foreignKey && foreignKey.type !== "many2many" && !foreignKey.multiple && foreignKey.lbl && modelLabel) {
    #>

    // <#=column_comment#>
    if (input.<#=rustKeyEscape(modelLabel)#>.is_none() || input.<#=rustKeyEscape(modelLabel)#>.as_ref().unwrap().is_empty())
      && input.<#=column_name_rust#>.is_some()
      && !input.<#=column_name_rust#>.as_ref().unwrap().is_empty()
    {
      let <#=foreignTable#>_model = <#=daoStr#>find_by_id_<#=foreignTable#>(
        input.<#=column_name_rust#>.clone().unwrap(),
        Some(Options::new().set_is_debug(Some(false))),
      ).await?;
      if let Some(<#=foreignTable#>_model) = <#=foreignTable#>_model {
        input.<#=rustKeyEscape(modelLabel)#> = <#=foreignTable#>_model.<#=rustKeyEscape(foreignKey.lbl)#>.into();
      }
    }<#
      }
    #><#
    }
    #>
    let input = input;
    
    let new_id: <#=Table_Up#>Id = get_short_uuid().into();
    let unique_keys = get_unique_keys_<#=table#>(
      &input,
      is_silent_mode,
    );
    
    // 同批次去重: 本批次数据尚未入库, 需在内存中判重
    if let Some(old_id) = unique_keys
      .iter()
      .find_map(|key| batch_map.get(key))
      .cloned()
    {
      match unique_type {
        UniqueType::Throw => {
          let err_msg = "<#=table_comment#> 重复";
          return Err(eyre!(err_msg));
        }
        UniqueType::Ignore => {
          ids2.push(old_id);
          continue;
        }
        UniqueType::Update => {
          pending_updates.push((old_id.clone(), input));
          ids2.push(old_id);
          continue;
        }
      }
    }
    
    for key in &unique_keys {
      batch_map.insert(key.clone(), new_id);
    }
    
    let old_models = find_by_unique_<#=table#>(
      input.clone().into(),
      None,
      options,
    ).await?;
    
    if !old_models.is_empty() {
      let mut id: Option<<#=Table_Up#>Id> = None;
      
      for old_model in old_models {
        let options = Options::from(options)
          .set_unique_type(unique_type);
        
        id = check_by_unique_<#=table#>(
          input.clone(),
          old_model,
          Some(options),
        ).await?;
        
        if id.is_some() {
          break;
        }
      }
      if let Some(id) = id {
        for key in &unique_keys {
          batch_map.insert(key.clone(), id);
        }
        ids2.push(id);
        continue;
      }
    }
    
    ids2.push(new_id);
    inputs2_ids.push(new_id);
    inputs2.push(input);
  }
  
  if inputs2.is_empty() {
    // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
    for (id, input) in pending_updates.drain(..) {
      update_by_id_<#=table#>(
        id,
        input,
        options,
      ).await?;
    }
    return Ok(ids2);
  }
    
  let mut args = QueryArgs::new();
  let mut sql_fields = String::with_capacity(80 * <#=columns.length#> * 3 + 60);
  
  sql_fields += "id";<#
  if (hasCreateTime) {
  #>
  sql_fields += ",create_time";<#
  }
  #><#
  if (hasUpdateTime) {
  #>
  sql_fields += ",update_time";<#
  }
  #><#
  if (hasCreateUsrId) {
  #>
  sql_fields += ",create_usr_id";<#
  }
  #><#
  if (hasCreateUsrIdLbl) {
  #>
  sql_fields += ",create_usr_id_lbl";<#
  }
  #><#
  if (hasUpdateUsrId) {
  #>
  sql_fields += ",update_usr_id";<#
  }
  #><#
  if (hasUpdateUsrIdLbl) {
  #>
  sql_fields += ",update_usr_id_lbl";<#
  }
  #><#
  if (hasTenantId) {
  #>
  sql_fields += ",tenant_id";<#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    if (column_name === "id") continue;
    if (column_name === "create_usr_id") continue;
    if (column_name === "create_time") continue;
    if (column_name === "update_usr_id") continue;
    if (column_name === "update_time") continue;
    let data_type = column.DATA_TYPE;
    let column_type = column.COLUMN_TYPE;
    let column_comment = column.COLUMN_COMMENT || "";
    if (column_comment.indexOf("[") !== -1) {
      column_comment = column_comment.substring(0, column_comment.indexOf("["));
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const many2many = column.many2many;
    const column_name_mysql = mysqlKeyEscape(column_name);
    const modelLabel = column.modelLabel;
    const isEncrypt = column.isEncrypt;
  #><#
    if (modelLabel) {
  #>
  // <#=column_comment#>
  sql_fields += ",<#=modelLabel#>";<#
    }
  #><#
    if (column.isPassword) {
  #>
  // <#=column_comment#>
  sql_fields += ",<#=column_name_mysql#>";<#
    } else if (foreignKey && foreignKey.type === "many2many") {
  #><#
    } else if (isEncrypt && [ "varchar", "text" ].includes(data_type)) {
  #>
  // <#=column_comment#>
  sql_fields += ",<#=column_name_mysql#>";<#
    } else if (isEncrypt && [ "decimal" ].includes(data_type)) {
  #>
  // <#=column_comment#>
  sql_fields += ",<#=column_name_mysql#>";<#
    } else if (isEncrypt && [ "int" ].includes(data_type)) {
  #>
  // <#=column_comment#>
  sql_fields += ",<#=column_name_mysql#>";<#
    } else {
  #>
  // <#=column_comment#>
  sql_fields += ",<#=column_name_mysql#>";<#
    }
  #><#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    const column_comment = column.COLUMN_COMMENT || "";
    const redundLbl = column.redundLbl;
    if (!redundLbl) {
      continue;
    }
    const redundLblKeys = Object.keys(redundLbl);
    if (redundLblKeys.length === 0) {
      continue;
    }
  #><#
    for (const key of redundLblKeys) {
      const val = redundLbl[key];
  #>
  // <#=column_comment#>
  sql_fields += ",<#=val#>";<#
    }
  #><#
  }
  #>
  
  let inputs2_len = inputs2.len();
  let mut sql_values = String::with_capacity(((2 * <#=columns.length#> + 3) * inputs2_len) * 3);
  
  for (i, input) in inputs2
    .clone()
    .into_iter()
    .enumerate()
  {
    
    let id: <#=Table_Up#>Id = inputs2_ids[i];
    
    sql_values += "(?";
    args.push(id.into());<#
    if (hasCreateTime) {
    #>
    
    if !is_silent_mode {
      if let Some(create_time) = input.create_time {
        sql_values += ",?";
        args.push(create_time.into());
      } else if input.create_time_save_null == Some(true) {
        sql_values += ",null";
      } else {
        sql_values += ",?";
        args.push(get_now().into());
      }
    } else if let Some(create_time) = input.create_time {
      sql_values += ",?";
      args.push(create_time.into());
    } else {
      sql_values += ",null";
    }<#
    }
    #><#
    if (hasUpdateTime) {
    #>
    
    if let Some(update_time) = input.update_time {
      sql_values += ",?";
      args.push(update_time.into());
    } else {
      sql_values += ",null";
    }<#
    }
    #><#
    if (hasCreateUsrId && !hasCreateUsrIdLbl) {
    #>
    
    if !is_silent_mode {
      if let Some(create_usr_id) = input.create_usr_id {
        if !create_usr_id.is_empty() {
          sql_values += ",?";
          args.push(create_usr_id.into());
        } else {
          sql_values += ",default";
        }
      } else {
        let usr_id = get_auth_id();
        if let Some(usr_id) = usr_id {
          sql_values += ",?";
          args.push(usr_id.into());
        } else {
          sql_values += ",default";
        }
      }
    } else if let Some(create_usr_id) = input.create_usr_id {
      sql_values += ",?";
      args.push(create_usr_id.into());
    } else {
      sql_values += ",default";
    }<#
    } else if (hasCreateUsrId && hasCreateUsrIdLbl) {
    #>
    
    if !is_silent_mode {
      if input.create_usr_id.is_none() {
        let mut usr_id = get_auth_id();
        let mut usr_lbl = String::from("");
        if usr_id.is_some() {
          let usr_model = find_by_id_usr(
            usr_id.unwrap(),
            options,
          ).await?;
          if let Some(usr_model) = usr_model {
            usr_lbl = usr_model.lbl;
          } else {
            usr_id = None;
          }
        }
        if let Some(usr_id) = usr_id {
          sql_values += ",?";
          args.push(usr_id.into());
        } else {
          sql_values += ",default";
        }
        sql_values += ",?";
        args.push(usr_lbl.into());
      } else if input.create_usr_id.is_none_or(|s| s.is_empty()) {
        sql_values += ",default";
        sql_values += ",default";
      } else {
        let mut usr_id = input.create_usr_id;
        let mut usr_lbl = String::from("");
        let usr_model = find_by_id_usr(
          usr_id.unwrap(),
          options,
        ).await?;
        if let Some(usr_model) = usr_model {
          usr_lbl = usr_model.lbl;
        } else {
          usr_id = None;
        }
        if let Some(usr_id) = usr_id {
          sql_values += ",?";
          args.push(usr_id.into());
        } else {
          sql_values += ",default";
        }
        sql_values += ",?";
        args.push(usr_lbl.into());
      }
    } else {
      if let Some(create_usr_id) = input.create_usr_id {
        sql_values += ",?";
        args.push(create_usr_id.into());
      } else {
        sql_values += ",default";
      }
      if let Some(create_usr_id_lbl) = input.create_usr_id_lbl {
        sql_values += ",?";
        args.push(create_usr_id_lbl.into());
      } else {
        sql_values += ",default";
      }
    }<#
    }
    #><#
    if (hasUpdateUsrId) {
    #>
    
    if let Some(update_usr_id) = input.update_usr_id {
      sql_values += ",?";
      args.push(update_usr_id.into());
    } else {
      sql_values += ",default";
    }<#
    }
    #><#
    if (hasUpdateUsrIdLbl) {
    #>
    
    if let Some(update_usr_id_lbl) = input.update_usr_id_lbl {
      sql_values += ",?";
      args.push(update_usr_id_lbl.into());
    } else {
      sql_values += ",default";
    }<#
    }
    #><#
    if (hasTenantId) {
    #>
    
    if let Some(tenant_id) = input.tenant_id {
      sql_values += ",?";
      args.push(tenant_id.into());
    } else if let Some(tenant_id) = get_auth_tenant_id() {
      sql_values += ",?";
      args.push(tenant_id.into());
    } else {
      sql_values += ",default";
    }<#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
      if (column_name === "id") continue;
      if (column_name === "create_usr_id") continue;
      if (column_name === "create_time") continue;
      if (column_name === "update_usr_id") continue;
      if (column_name === "update_time") continue;
      const is_nullable = column.IS_NULLABLE === "YES";
      const data_type = column.DATA_TYPE;
      const column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const many2many = column.many2many;
      const column_name_mysql = mysqlKeyEscape(column_name);
      const modelLabel = column.modelLabel;
      const isEncrypt = column.isEncrypt;
    #><#
      if (modelLabel) {
    #>
    // <#=column_comment#>
    if let Some(<#=modelLabel#>) = input.<#=modelLabel#> {
      sql_values += ",?";
      args.push(<#=modelLabel#>.into());
    } else {
      sql_values += ",default";
    }<#
      }
    #><#
      if (column.isPassword) {
    #>
    // <#=column_comment#>
    if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
      if !<#=column_name_rust#>.is_empty() {
        sql_values += ",?";
        args.push(get_password(<#=column_name_rust#>)?.into());
      } else {
        sql_values += ",default";
      }
    } else {
      sql_values += ",default";
    }<#
      } else if (foreignKey && foreignKey.type === "many2many") {
    #><#
      } else if (isEncrypt && [ "varchar", "text" ].includes(data_type)) {
    #>
    // <#=column_comment#>
    if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
      sql_values += ",?";
      args.push(encrypt(&<#=column_name_rust#>).into());
    } else {
      sql_values += ",default";
    }<#
      } else if (isEncrypt && [ "decimal" ].includes(data_type)) {
    #>
    // <#=column_comment#>
    if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
      sql_values += ",?";
      args.push(encrypt(&<#=column_name_rust#>.to_string()).into());
    } else {
      sql_values += ",default";
    }<#
      } else if (isEncrypt && [ "int" ].includes(data_type)) {
    #>
    // <#=column_comment#>
    if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
      sql_values += ",?";
      args.push(encrypt(&<#=column_name_rust#>.to_string()).into());
    } else {
      sql_values += ",default";
    }<#
      } else if (is_nullable && [ "date", "datetime" ].includes(data_type)) {
    #>
    // <#=column_comment#>
    if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
      sql_values += ",?";
      args.push(<#=column_name_rust#>.into());
    } else if input.<#=column_name#>_save_null == Some(true) {
      sql_values += ",null";
    } else {
      sql_values += ",default";
    }<#
      } else {
    #>
    // <#=column_comment#>
    if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
      sql_values += ",?";
      args.push(<#=column_name_rust#>.into());
    } else {
      sql_values += ",default";
    }<#
      }
    #><#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      if (column_name === "id") continue;
      const column_comment = column.COLUMN_COMMENT || "";
      const redundLbl = column.redundLbl;
      if (!redundLbl) {
        continue;
      }
      const redundLblKeys = Object.keys(redundLbl);
      if (redundLblKeys.length === 0) {
        continue;
      }
    #><#
      for (const key of redundLblKeys) {
        const val = redundLbl[key];
    #>
    // <#=column_comment#>
    if let Some(<#=rustKeyEscape(val)#>) = input.<#=rustKeyEscape(val)#> {
      sql_values += ",?";
      args.push(<#=rustKeyEscape(val)#>.into());
    } else {
      sql_values += ",default";
    }<#
      }
    #><#
    }
    #>
    
    sql_values.push(')');
    if i < inputs2_len - 1 {
      sql_values.push(',');
    }
    
  }
  
  let sql = format!("insert into {table} ({sql_fields}) values {sql_values}");
  
  let args: Vec<_> = args.into();<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  let affected_rows = execute(
    sql,
    args,
    options,
  ).await?;<#
  if (opts?.isUseDynPageFields) {
  #>
  
  // 更新动态字段
  let page_path = get_page_path_<#=table#>();
  
  let dyn_page_model = find_one_dyn_page(
    Some(DynPageSearch {
      code: Some(page_path.clone()),
      is_enabled: Some(vec![1]),
      ..Default::default()
    }),
    None,
    options,
  ).await?;
  
  if let Some(dyn_page_model) = dyn_page_model {
    let dyn_page_field_models = dyn_page_model.dyn_page_field;
    
    if !dyn_page_field_models.is_empty() {
      // 查询所有已存在的动态字段值
      let dyn_page_val_models = find_all_dyn_page_val(
        Some(DynPageValSearch {
          ref_code: Some(page_path.clone()),
          ref_ids: Some(
            inputs2_ids
              .iter()
              .map(|id| id.as_str().to_string())
              .collect::<Vec<String>>()
          ),
          ..Default::default()
        }),
        None,
        None,
        options,
      ).await?;
      
      for (i, input) in inputs2.clone()
        .into_iter()
        .enumerate()
      {
        let id = inputs2_ids[i];
        let dyn_page_data = input.dyn_page_data.clone();
        
        let dyn_page_data = match dyn_page_data {
          Some(data) => data,
          None => continue,
        };
        
        for dyn_page_field_model in dyn_page_field_models.clone() {
          
          let field_code = dyn_page_field_model.code;
          let field_type = dyn_page_field_model.r#type;
          let new_value0 = dyn_page_data.0.get(&field_code.to_string());
          let new_value: String = if [
            "CustomCheckbox",
            "CustomInputNumber",
            "CustomSwitch",
          ].contains(&field_type.as_str()) {
            // 数字类型字段
            if let Some(new_value0) = new_value0 && !new_value0.is_null() {
              if let Some(num) = new_value0.as_i64() {
                num.to_string()
              } else if let Some(num) = new_value0.as_u64() {
                num.to_string()
              } else if let Some(num) = new_value0.as_f64() {
                num.to_string()
              } else if let Some(s) = new_value0.as_str() {
                s.parse::<i64>().unwrap_or_default().to_string()
              } else {
                String::new()
              }
            } else {
              String::new()
            }
          } else {
            // 字符串类型字段
            if let Some(new_value0) = new_value0 && !new_value0.is_null() {
              if let Some(s) = new_value0.as_str() {
                s.to_string()
              } else {
                new_value0.to_string()
              }
            } else {
              String::new()
            }
          };
          
          let old_value_model = dyn_page_val_models.iter()
            .find(|m| m.ref_id == id.as_str() && m.code == field_code);
          
          if let Some(old_value_model) = old_value_model {
            let old_value = old_value_model.lbl.as_str();
            if new_value.as_str() != old_value {
              update_by_id_dyn_page_val(
                old_value_model.id,
                DynPageValInput {
                  lbl: Some(new_value.clone()),
                  ..Default::default()
                },
                options,
              ).await?;
            }
          } else {
            create_dyn_page_val(
              DynPageValInput {
                ref_code: Some(page_path.clone()),
                ref_id: Some(id.as_str().to_string()),
                code: Some(field_code),
                lbl: Some(new_value.clone()),
                ..Default::default()
              },
              options,
            ).await?;
          }
          
        }
      }
    }
  }<#
  }
  #><#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  if affected_rows != inputs2_len as u64 {
    return Err(eyre!("affectedRows: {affected_rows} != {inputs2_len}"));
  }<#
  if (opts.langTable && isUseI18n) {
  #>
  for (input, id) in inputs2.iter().zip(inputs2_ids.iter()) {
    let mut input = input.clone();
    input.id = Some(*id);
    refresh_lang_by_input(
      &input,
      options,
    ).await?;
  }<#
  }
  #><#
  let hasMany2manyInputs2 = false;
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    let data_type = column.DATA_TYPE;
    let column_type = column.COLUMN_TYPE;
    let column_comment = column.COLUMN_COMMENT || "";
    if (column_comment.indexOf("[") !== -1) {
      column_comment = column_comment.substring(0, column_comment.indexOf("["));
    }
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const many2many = column.many2many;
    if (foreignKey && foreignKey.type === "many2many") {
      if (column.inlineMany2manyTab) continue;
      hasMany2manyInputs2 = true;
      break;
    }
    if (inlineForeignTabs.length > 0) {
      hasMany2manyInputs2 = true;
      break;
    }
    if (column.inlineMany2manyTab) {
      hasMany2manyInputs2 = true;
      break;
    }
  }
  #><#
  if (hasMany2manyInputs2) {
  #>
  
  for (i, input) in inputs2
    .into_iter()
    .enumerate()
  {
    let id = inputs2_ids.get(i).unwrap().clone();<#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
      if (column_name === "id") continue;
      if (column_name === "create_usr_id") continue;
      if (column_name === "create_time") continue;
      let data_type = column.DATA_TYPE;
      let column_type = column.COLUMN_TYPE;
      const column_comment = column.COLUMN_COMMENT || "";
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const many2many = column.many2many;
      const modelLabel = column.modelLabel;
    #><#
    if (foreignKey && foreignKey.type === "many2many") {
      if (column.inlineMany2manyTab) continue;
    #>
    
    // <#=column_comment#>
    if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
      many2many_update(
        id.into(),
        <#=column_name_rust#>
          .into_iter()
          .map(|item| item.into())
          .collect(),
        ManyOpts {
          r#mod: "<#=many2many.mod#>",
          table: "<#=many2many.table#>",
          column1: "<#=many2many.column1#>",
          column2: "<#=many2many.column2#>",
        },
      ).await?;
    }<#
    }
    #><#
    }
    #><#
    for (const inlineForeignTab of inlineForeignTabs) {
      const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
      const table = inlineForeignTab.table;
      const mod = inlineForeignTab.mod;
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const inline_column_name = inlineForeignTab.column_name;
      const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
      const inline_column = inlineForeignSchema.columns.find(function(item) {
        return item.COLUMN_NAME === inlineForeignTab.column;
      });
      if (!inline_column) {
        throw `inlineForeignTab 中的 column: ${ inlineForeignTab.column } 在表 ${ mod }_${ table } 中不存在`;
        process.exit(1);
      }
      const inline_column_modelLabel = inline_column.modelLabel;
    #><#
      if (inline_foreign_type === "one2many") {
    #>
    
    // <#=inlineForeignTab.label#>
    if let Some(<#=inline_column_name#>) = input.<#=inline_column_name#> {
      for mut model in <#=inline_column_name#> {
        model.<#=inlineForeignTab.column#> = Some(id);<#
        if (inline_column_modelLabel && opts?.lbl_field) {
        #>
        model.<#=inline_column_modelLabel#> = input.<#=opts?.lbl_field#>.clone();<#
        }
        #>
        create_<#=table#>(
          model,
          options,
        ).await?;
      }
    }<#
      } else if (inline_foreign_type === "one2one") {
    #>
    
    // <#=inlineForeignTab.label#>
    if let Some(mut <#=inline_column_name#>) = input.<#=inline_column_name#> {
      <#=inline_column_name#>.<#=inlineForeignTab.column#> = Some(id);<#
      if (inline_column_modelLabel && opts?.lbl_field) {
      #>
      <#=inline_column_name#>.<#=inline_column_modelLabel#> = input.<#=opts?.lbl_field#>.clone();<#
      }
      #>
      create_<#=table#>(
        <#=inline_column_name#>,
        options,
      ).await?;
    }<#
      }
    #><#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      let is_nullable = column.IS_NULLABLE === "YES";
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      let data_type = column.DATA_TYPE;
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      if (!column.inlineMany2manyTab) continue;
      const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      const table = many2many.table;
      const mod = many2many.mod;
      if (!inlineMany2manySchema) {
        throw `inlineMany2manyTab 中的表: ${ mod }_${ table } 不存在`;
        process.exit(1);
      }
      const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
      const Table_Up = tableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const modelLabel = column.modelLabel;
    #>
    
    // <#=column_comment#>
    if let Some(<#=column_name#>_<#=table#>_models) = input.<#=column_name#>_<#=table#>_models {
      for input2 in <#=column_name#>_<#=table#>_models {
        let mut input2 = input2;
        input2.<#=many2many.column1#> = Some(id);<#
        if (modelLabel && opts?.lbl_field) {
        #>
        input2.<#=many2many.column1#>_lbl = input.<#=opts?.lbl_field#>.clone();<#
        }
        #>
        create_<#=table#>(
          input2,
          options,
        ).await?;
      }
    }<#
    }
    #>
  }<#
  }
  #>
  
  // Update 模式下, 同批次内的重复数据在此更新(后出现的覆盖先出现的)
  for (id, input) in pending_updates.drain(..) {
    update_by_id_<#=table#>(
      id,
      input,
      options,
    ).await?;
  }
  
  Ok(ids2)
}<#
const dateSeq = autoCodeColumn?.autoCode?.dateSeq;
if (autoCodeColumn && !dateSeq) {
#>

// MARK: find_auto_code_<#=table#>
/// 获得 <#=table_comment#> 自动编码
pub async fn find_auto_code_<#=table#>(
  num: u32,
  options: Option<Options>,
) -> Result<Vec<(u32, String)>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_auto_code_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let model = find_one_<#=table#>(
    None,
    Some(vec![
      SortInput {
        prop: "<#=autoCodeColumn.autoCode.seq#>".into(),
        order: SortOrderEnum::Desc,
      },
    ]),
    options,
  ).await?;
  
  let <#=autoCodeColumn.autoCode.seq#> = model
    .as_ref()
    .map_or(0, |item| item.<#=autoCodeColumn.autoCode.seq#>) + 1;<#
  if (hasIsDeleted) {
  #>
  
  let model_deleted = find_one_<#=table#>(
    Some(<#=Table_Up#>Search {
      is_deleted: Some(1),
      ..Default::default()
    }),
    Some(vec![
      SortInput {
        prop: "<#=autoCodeColumn.autoCode.seq#>".into(),
        order: SortOrderEnum::Desc,
      },
    ]),
    options,
  ).await?;
  
  let <#=autoCodeColumn.autoCode.seq#>_deleted = model_deleted
    .as_ref()
    .map_or(0, |item| item.<#=autoCodeColumn.autoCode.seq#>) + 1;
  
  let <#=autoCodeColumn.autoCode.seq#> = if <#=autoCodeColumn.autoCode.seq#>_deleted > <#=autoCodeColumn.autoCode.seq#> {
    <#=autoCodeColumn.autoCode.seq#>_deleted
  } else {
    <#=autoCodeColumn.autoCode.seq#>
  };<#
  }
  #>
  
  let mut <#=autoCodeColumn.autoCode.seq#>_vec = Vec::with_capacity(num as usize);
  for i in 0..num {
    let <#=autoCodeColumn.autoCode.seq#>_seq_i = <#=autoCodeColumn.autoCode.seq#> + i;
    let <#=autoCodeColumn.autoCode.seq#> = format!("<#=autoCodeColumn.autoCode.prefix#>{<#=autoCodeColumn.autoCode.seq#>_seq_i:0<#=autoCodeColumn.autoCode.seqPadStart0#>}<#=autoCodeColumn.autoCode.suffix#>");
    <#=autoCodeColumn.autoCode.seq#>_vec.push((<#=autoCodeColumn.autoCode.seq#>_seq_i, String::from(&<#=autoCodeColumn.autoCode.seq#>)));
  }
  Ok(<#=autoCodeColumn.autoCode.seq#>_vec)
}<#
} else if (autoCodeColumn && dateSeq) {
  const dateSeqColumn = columns.find(function(item) {
    return item.COLUMN_NAME === dateSeq;
  });
#>

// MARK: find_auto_code_<#=table#>
/// 获得 <#=table_comment#> 自动编码
pub async fn find_auto_code_<#=table#>(
  num: u32,
  options: Option<Options>,
) -> Result<Vec<(<#
if (dateSeqColumn.DATA_TYPE.toLowerCase() === "date") {
#>chrono::NaiveDate<#
} else if (dateSeqColumn.DATA_TYPE.toLowerCase() === "datetime") {
#>chrono::NaiveDateTime<#
}
#>, u32, String)>> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_auto_code_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let model = find_one_<#=table#>(
    None,
    Some(vec![
      SortInput {
        prop: "<#=dateSeq#>".into(),
        order: SortOrderEnum::Desc,
      },
      SortInput {
        prop: "<#=autoCodeColumn.autoCode.seq#>".into(),
        order: SortOrderEnum::Desc,
      },
    ]),
    options,
  ).await?;
  
  let now = get_now();
  let <#=dateSeq#> = now.format("%Y%m%d").to_string();
  
  let <#=dateSeq#>_old = model
    .as_ref()
    .map(|item|
      item.<#=dateSeq#>.format("%Y%m%d").to_string()
    );
  
  // 今天未删除记录中的最大序号
  let seq_from_normal = if <#=dateSeq#>_old.as_deref() == Some(<#=dateSeq#>.as_str()) {
    model.as_ref().map_or(0, |item| item.<#=autoCodeColumn.autoCode.seq#>)
  } else {
    0
  };<#
  if (hasIsDeleted) {
  #>
  
  // 今天已删除记录中的最大序号
  let model_deleted = find_one_<#=table#>(
    Some(<#=Table_Up#>Search {
      <#=dateSeq#>: Some([<#
  if (dateSeqColumn.DATA_TYPE.toLowerCase() === "date") {
  #>Some(now.date()), Some(now.date())<#
  } else if (dateSeqColumn.DATA_TYPE.toLowerCase() === "datetime") {
  #>Some(now), Some(now)<#
  }
  #>]),
      is_deleted: Some(1),
      ..Default::default()
    }),
    Some(vec![
      SortInput {
        prop: "<#=dateSeq#>".into(),
        order: SortOrderEnum::Desc,
      },
      SortInput {
        prop: "<#=autoCodeColumn.autoCode.seq#>".into(),
        order: SortOrderEnum::Desc,
      },
    ]),
    options,
  ).await?;
  
  let seq_from_deleted = model_deleted
    .as_ref()
    .map_or(0, |item| item.<#=autoCodeColumn.autoCode.seq#>);
  
  let <#=autoCodeColumn.autoCode.seq#>: u32 = seq_from_normal.max(seq_from_deleted) + 1;<#
  } else {
  #>
  
  let <#=autoCodeColumn.autoCode.seq#>: u32 = seq_from_normal + 1;<#
  }
  #>
  
  let auto_code_date = now<#
  if (dateSeqColumn.DATA_TYPE.toLowerCase() === "date") {
  #>.date()<#
  }
  #>;
  let mut <#=autoCodeColumn.autoCode.seq#>_vec = Vec::with_capacity(num as usize);
  for i in 0..num {
    let <#=autoCodeColumn.autoCode.seq#>_seq_i = <#=autoCodeColumn.autoCode.seq#> + i;
    let <#=autoCodeColumn.COLUMN_NAME#> = format!("<#=autoCodeColumn.autoCode.prefix#>{<#=dateSeq#>}{<#=autoCodeColumn.autoCode.seq#>_seq_i:0<#=autoCodeColumn.autoCode.seqPadStart0#>}<#=autoCodeColumn.autoCode.suffix#>");
    <#=autoCodeColumn.autoCode.seq#>_vec.push((auto_code_date.clone(), <#=autoCodeColumn.autoCode.seq#>_seq_i, String::from(&<#=autoCodeColumn.COLUMN_NAME#>)));
  }
  Ok(<#=autoCodeColumn.autoCode.seq#>_vec)
}<#
}
#>

// MARK: create_return_<#=table#>
/// 创建<#=table_comment#>并返回
#[allow(dead_code)]
pub async fn create_return_<#=table#>(
  #[allow(unused_mut)]
  mut input: <#=tableUP#>Input,
  options: Option<Options>,
) -> Result<<#=Table_Up#>Model> {
  
  let id = create_<#=table#>(
    input.clone(),
    options,
  ).await?;
  
  let model_<#=table#> = find_by_id_<#=table#>(
    id,
    options,
  ).await?;
  
  let model_<#=table#> = match model_<#=table#> {
    Some(model) => model,
    None => {
      let err_msg = "create_return_<#=table#>: model_<#=table#>.is_none()";
      return Err(eyre!(
        ServiceException {
          message: err_msg.into(),
          trace: true,
          ..Default::default()
        },
      ));
    }
  };
  
  Ok(model_<#=table#>)
}

// MARK: create_<#=table#>
/// 创建<#=table_comment#>
#[allow(dead_code)]
pub async fn create_<#=table#>(
  #[allow(unused_mut)]
  mut input: <#=tableUP#>Input,
  options: Option<Options>,
) -> Result<<#=Table_Up#>Id> {
  
  let table = get_table_name_<#=table#>();
  let method = "create_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" input: {input:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let ids = _creates(
    vec![input],
    options,
  ).await?;
  
  if ids.is_empty() {
    return Err(eyre!("_creates: Create failed in dao: {table}"));
  }
  let id = ids[0].clone();
  
  Ok(id)
}<#
if (hasTenantId) {
#>

// MARK: update_tenant_by_id_<#=table#>
/// <#=table_comment#>根据id修改租户id
pub async fn update_tenant_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  tenant_id: TenantId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_<#=table#>();
  let method = "update_tenant_by_id_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    msg += &format!(" tenant_id: {tenant_id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut args = QueryArgs::new();
  
  args.push(tenant_id.into());
  args.push(id.into());
  
  let sql = format!("update {table} set tenant_id=? where id=?");
  
  let args: Vec<_> = args.into();
  
  let num = execute(
    sql,
    args,
    options,
  ).await?;
  
  Ok(num)
}<#
}
#><#
if (
  (hasCreateUsrId && hasCreateUsrIdLbl)
  || (hasUpdateUsrId && hasUpdateUsrIdLbl)
  || (hasDeleteUsrId && hasDeleteUsrIdLbl)
) {
#>

// MARK: sync_usr_lbl_by_usr_id_<#=table#>
/// 根据 usr_id 同步创建人/更新人/删除人标签
pub async fn sync_usr_lbl_by_usr_id_<#=table#>(
  usr_id: UsrId,
  options: Option<Options>,
) -> Result<u64> {
  let table = get_table_name_<#=table#>();
  let method = "sync_usr_lbl_by_usr_id_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" usr_id: {usr_id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if usr_id.is_empty() {
    return Ok(0);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let usr_model = find_by_id_usr(
    usr_id,
    options,
  ).await?;
  
  let Some(usr_model) = usr_model else {
    return Ok(0);
  };
  
  let usr_lbl = usr_model.lbl;
  let mut sql_fields = String::with_capacity(540);
  let mut where_querys = Vec::with_capacity(3);
  let mut args = QueryArgs::new();<#
  if (hasCreateUsrId && hasCreateUsrIdLbl) {
  #>
  
  sql_fields += "create_usr_id_lbl=case when create_usr_id=? then ? else create_usr_id_lbl end,";
  args.push(usr_id.into());
  args.push(usr_lbl.clone().into());
  where_querys.push("create_usr_id=?");<#
  }
  #><#
  if (hasUpdateUsrId && hasUpdateUsrIdLbl) {
  #>
  
  sql_fields += "update_usr_id_lbl=case when update_usr_id=? then ? else update_usr_id_lbl end,";
  args.push(usr_id.into());
  args.push(usr_lbl.clone().into());
  where_querys.push("update_usr_id=?");<#
  }
  #><#
  if (hasDeleteUsrId && hasDeleteUsrIdLbl) {
  #>
  
  sql_fields += "delete_usr_id_lbl=case when delete_usr_id=? then ? else delete_usr_id_lbl end,";
  args.push(usr_id.into());
  args.push(usr_lbl.clone().into());
  where_querys.push("delete_usr_id=?");<#
  }
  #>
  
  if sql_fields.ends_with(',') {
    sql_fields.pop();
  }<#
  if (hasCreateUsrId && hasCreateUsrIdLbl) {
  #>
  
  args.push(usr_id.into());<#
  }
  #><#
  if (hasUpdateUsrId && hasUpdateUsrIdLbl) {
  #>
  args.push(usr_id.into());<#
  }
  #><#
  if (hasDeleteUsrId && hasDeleteUsrIdLbl) {
  #>
  args.push(usr_id.into());<#
  }
  #>
  let where_query = where_querys.join(" or ");
  
  let sql = format!("update {table} set {sql_fields} where {where_query}");
  
  let args: Vec<_> = args.into();
  
  let num = execute(
    sql,
    args,
    options,
  ).await?;<#
  if (cache) {
  #>
  
  if num > 0 {
    del_cache_<#=table#>().await?;
  }<#
  }
  #>
  
  Ok(num)
}<#
}
#><#
if (hasVersion) {
#>

// MARK: get_version_by_id_<#=table#>
pub async fn get_version_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  options: Option<Options>,
) -> Result<Option<u32>> {
  
  let <#=table#>_model = find_by_id_<#=table#>(
    id,
    options,
  ).await?;
  
  if let Some(<#=table#>_model) = <#=table#>_model {
    return Ok(<#=table#>_model.version.into());
  }
  
  Ok(0.into())
}<#
}
#><#
if (hasDataPermit() && hasCreateUsrId) {
#>

// MARK: get_editable_data_permits_by_ids_<#=table#>
/// 根据 ids 获取<#=table_comment#>是否可编辑数据权限
pub async fn get_editable_data_permits_by_ids_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  options: Option<Options>,
) -> Result<Vec<u8>> {
  if ids.is_empty() {
    return Ok(vec![]);
  }
  
  let options = Options::from(options)
    .set_has_data_permit(true);
  let options = options.set_is_debug(Some(false));
  let options = Some(options);
  
  let data_permit_models = get_data_permits(
    get_page_path_<#=table#>(),
    options.as_ref(),
  ).await?;
  
  let has_create_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Create && item.r#type == DataPermitType::Editable);
  let has_role_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Role && item.r#type == DataPermitType::Editable);
  let has_dept_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Dept && item.r#type == DataPermitType::Editable);
  let has_dept_parent_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::DeptParent && item.r#type == DataPermitType::Editable);
  let has_tenant_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Tenant && item.r#type == DataPermitType::Editable);
  
  let mut editable_data_permits = vec![];
  
  let models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      ids: ids.clone().into(),
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  for id in ids {
    let model = models.iter()
      .find(|item| item.id == id);
    
    let model = match model {
      Some(model) => model,
      None => {
        editable_data_permits.push(0);
        continue;
      }
    };
    
    if model.create_usr_id.is_empty() {
      editable_data_permits.push(1);
      continue;
    }
    
    if !has_tenant_permit && !has_dept_permit && !has_dept_parent_permit && !has_role_permit && !has_create_permit {
      let usr_id = get_auth_id();
      
      let usr_id = match usr_id {
        Some(usr_id) => usr_id,
        None => {
          editable_data_permits.push(0);
          continue;
        }
      };
      
      if usr_id == model.create_usr_id {
        editable_data_permits.push(1);
      } else {
        editable_data_permits.push(0);
      }
    } else if !has_tenant_permit && has_dept_parent_permit {
      let dept_ids = get_auth_and_parents_dept_ids().await?;
      let model_dept_ids = get_parents_dept_ids(
        Some(model.create_usr_id),
      ).await?;
      if model_dept_ids.iter().any(|item| dept_ids.contains(item)) {
        editable_data_permits.push(1);
      } else {
        editable_data_permits.push(0);
      }
    } else if !has_tenant_permit && has_dept_permit {
      let dept_ids = get_auth_dept_ids().await?;
      let model_dept_ids = get_dept_ids(
        model.create_usr_id,
      ).await?;
      if model_dept_ids.iter().any(|item| dept_ids.contains(item)) {
        editable_data_permits.push(1);
      } else {
        editable_data_permits.push(0);
      }
    }
    
    if !has_tenant_permit && has_role_permit {
      let role_ids = get_auth_role_ids().await?;
      let model_role_ids = get_role_ids(
        model.create_usr_id,
      ).await?;
      if model_role_ids.iter().any(|item| role_ids.contains(item)) {
        editable_data_permits.push(1);
      } else {
        editable_data_permits.push(0);
      }
    }
  }
  
  Ok(editable_data_permits)
}<#
}
#><#
if (opts.langTable && isUseI18n) {
#>

#[allow(unused_variables)]
async fn refresh_lang_by_input(
  input: &<#=tableUP#>Input,
  options: Option<Options>,
) -> Result<()> {
  
  let server_i18n_enable = get_server_i18n_enable();
  
  if !server_i18n_enable {
    return Ok(());
  }
  
  if input.id.is_none() || input.id.as_ref().unwrap().is_empty() {
    return Err(eyre!("refresh_lang_by_input: input.id is empty"));
  }<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (column_name === "create_usr_id") continue;
    if (column_name === "create_time") continue;
    if (column_name === "update_usr_id") continue;
    if (column_name === "update_time") continue;
    const is_nullable = column.IS_NULLABLE === "YES";
    const data_type = column.DATA_TYPE;
    const column_type = column.COLUMN_TYPE;
    const column_comment = column.COLUMN_COMMENT || "";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const ForeighTableUp = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const modelLabel = column.modelLabel;
    if (!modelLabel) continue;
    if (!langTableRecords.some((item) => item.COLUMN_NAME === modelLabel)) {
      continue;
    }
    let foreignSchema = undefined;
    const foreignLangTableRecords = [ ];
    if (foreignKey) {
      foreignSchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      for (let i = 0; i < (foreignSchema.opts.langTable?.records?.length || 0); i++) {
        const record = foreignSchema.opts.langTable.records[i];
        const column_name = record.COLUMN_NAME;
        if (
          langTableExcludeArr.includes(column_name)
        ) continue;
        foreignLangTableRecords.push(record);
      }
    }
  #>
  
  // <#=column_comment#>
  {
    #[derive(Serialize, Deserialize, sqlx::FromRow)]
    struct ResultTmp {
      lang_id: String,
      <#=foreignKey.lbl#>: String,
    }
    #[derive(Serialize, Deserialize, sqlx::FromRow)]
    struct ResultTmp2 {
      lang_id: String,
      <#=modelLabel#>: String,
    }
    let sql = "select lang_id,<#=foreignKey.lbl#> from <#=foreignSchema.opts.langTable.opts.table_name#> where <#=foreignTable#>_id=?".to_owned();
    let mut args = QueryArgs::new();
    args.push(input.<#=column_name#>.clone().into());
    let models = query::<ResultTmp>(
      sql,
      args.into(),
      options,
    ).await?;
    for model in models {
      let sql = "select id,<#=modelLabel#> from <#=opts.langTable.opts.table_name#> where lang_id=? and <#=table#>_id=?";
      let mut args = QueryArgs::new();
      args.push(model.lang_id.into());
      args.push(input.id.unwrap_or_default().into());
      let lang_model = query_one::<ResultTmp2>(
        sql,
        args.into(),
        options,
      ).await?;
      let lang_id: Option<LangId> = lang_model.map(|item| item.lang_id.unwrap_or_default()).into();
      if lang_id.is_none() {
        let lang_sql = "insert into <#=opts.langTable.opts.table_name#>(id,lang_id,<#=table#>_id,<#=modelLabel#>)values(?,?,?,?)".to_owned();
        let mut lang_args = QueryArgs::new();
        let id: LangId = get_short_uuid().into();
        lang_args.push(id.into());
        lang_args.push(model.lang_id.into());
        lang_args.push(input.id.unwrap_or_default().into());
        lang_args.push(model.<#=foreignKey.lbl#>.into());
        execute(
          lang_sql,
          lang_args.into(),
          options,
        ).await?;
        continue;
      }
      let lang_id = lang_id.unwrap();
      let lang_model = lang_model.unwrap();
      if lang_model.<#=modelLabel#> != model.<#=foreignKey.lbl#> {
        let lang_sql = "update <#=opts.langTable.opts.table_name#> set <#=modelLabel#>=? where id=?";
        let mut lang_args = QueryArgs::new();
        lang_args.push(model.<#=foreignKey.lbl#>.into());
        lang_args.push(lang_id.into());
        execute(
          lang_sql,
          lang_args.into(),
          options,
        ).await?;
      }
    }
  }<#
  }
  #>
  #[derive(Serialize, Deserialize, sqlx::FromRow)]
  struct ResultTmp {
    id: String,
  }
  let lang_sql = "select id from <#=opts.langTable.opts.table_name#> where lang_id=? and <#=table#>_id=?".to_owned();
  let mut lang_args = QueryArgs::new();
  lang_args.push(get_lang_id().await?.unwrap_or_default().to_string().into());
  lang_args.push(input.id.unwrap_or_default().into());
  let model = query_one::<ResultTmp>(
    lang_sql,
    lang_args.into(),
    options,
  ).await?;
  let lang_id: Option<LangId> = model.map(|item| item.id).map(|item| item.into());
  if let Some(lang_id) = lang_id {
    let mut lang_sql = "update <#=opts.langTable.opts.table_name#> set ".to_owned();
    let mut lang_args = QueryArgs::new();<#
    for (let i = 0; i < langTableRecords.length; i++) {
      const record = langTableRecords[i];
      const column_name = record.COLUMN_NAME;
      const column_name_rust = rustKeyEscape(column_name);
      const column_name_mysql = mysqlKeyEscape(column_name);
      const column_comment = record.COLUMN_COMMENT || "";
    #>
    // <#=column_comment#>
    if input.<#=column_name_rust#>.is_some() {
      lang_sql += "<#=column_name_mysql#>=?,";
      lang_args.push(input.<#=column_name_rust#>.clone().unwrap_or_default().into());
    }<#
    }
    #>
    lang_sql.pop();
    lang_sql += " where id=?";
    lang_args.push(lang_id.into());
    execute(
      lang_sql,
      lang_args.into(),
      options,
    ).await?;
  } else {
    let mut sql_fields: Vec<&'static str> = vec![];
    let mut lang_args = QueryArgs::new();
    let id: LangId = get_short_uuid().into();
    lang_args.push(id.into());
    lang_args.push(get_lang_id().await?.unwrap_or_default().to_string().into());
    lang_args.push(input.id.unwrap_or_default().clone().into());<#
    for (let i = 0; i < langTableRecords.length; i++) {
      const record = langTableRecords[i];
      const column_name = record.COLUMN_NAME;
      const column_name_rust = rustKeyEscape(column_name);
      const column_name_mysql = mysqlKeyEscape(column_name);
      const column_comment = record.COLUMN_COMMENT || "";
    #>
    // <#=column_comment#>
    if input.<#=column_name_rust#>.is_some() {
      sql_fields.push("<#=column_name_mysql#>");
      lang_args.push(input.<#=column_name_rust#>.clone().unwrap_or_default().into());
    }<#
    }
    #>
    let mut lang_sql = "insert into <#=opts.langTable.opts.table_name#>(id,lang_id,<#=table#>_id".to_owned();
    let sql_fields_len = sql_fields.len();
    for sql_field in sql_fields {
      lang_sql += ",";
      lang_sql += sql_field;
    }
    lang_sql += ")values(?,?,?";
    for _ in 0..sql_fields_len {
      lang_sql += ",?";
    }
    lang_sql += ")";
    execute(
      lang_sql,
      lang_args.into(),
      options,
    ).await?;
  }
  
  Ok(())
}<#
}
#>

// MARK: update_by_id_<#=table#>
/// 根据 id 修改<#=table_comment#>
#[allow(unused_mut)]
#[allow(unused_variables)]
pub async fn update_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  mut input: <#=tableUP#>Input,
  options: Option<Options>,
) -> Result<<#=Table_Up#>Id> {
  
  let table = get_table_name_<#=table#>();
  let method = "update_by_id_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());<#
  if (hasVersion || hasUpdateUsrId || hasUpdateTime) {
  #>
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());<#
  }
  #>
  let is_creating = get_is_creating(options.as_ref());<#
  if (opts.langTable && isUseI18n) {
  #>
  
  let server_i18n_enable = get_server_i18n_enable();<#
  }
  #>
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    msg += &format!(" input: {input:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);<#
  if (mod === "base" && table === "role") {
  #>
  
  if input.menu_ids.is_some() {
    input.menu_ids = crate::common::tenant::tenant_dao::filter_menu_ids_by_tenant(
      input.menu_ids.unwrap(),
    ).await?.into();
  }<#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (column_name === "create_usr_id") continue;
    if (column_name === "create_time") continue;
    if (column_name === "update_usr_id") continue;
    if (column_name === "update_time") continue;
    const data_type = column.DATA_TYPE;
    const column_type = column.COLUMN_TYPE;
    const column_comment = column.COLUMN_COMMENT || "";
    const isIcon = column.isIcon;
    if (!isIcon) continue;
  #>
  // <#=column_comment#>
  if input.<#=column_name#>.is_none() || input.<#=column_name#>.as_ref().unwrap().is_empty() {
    if let Some(<#=column_name#>_lbl) = input.<#=column_name#>_lbl.as_ref().filter(|<#=column_name#>_lbl| !<#=column_name#>_lbl.is_empty()) {
      let mut hash = sha2::Sha256::new();
      hash.update(<#=column_name#>_lbl.clone().as_bytes());
      let hash = hash.finalize();
      let bytes = hash.as_slice();
      let <#=column_name#> = general_purpose::STANDARD.encode(bytes);
      let <#=column_name#> = String::from(<#=column_name#>.get(0..22).unwrap_or_default());
      let stat = head_object(&<#=column_name#>).await?;
      if stat.is_none() {
        let content_type = <#=column_name#>_lbl
          .get(<#=column_name#>_lbl.find("data:").unwrap_or_default() + 5..<#=column_name#>_lbl.find(";").unwrap_or(<#=column_name#>.len()))
          .unwrap_or_default();
        if !content_type.starts_with("image/") {
          error!(
            "{req_id} <#=column_name#>_lbl is not image: {<#=column_name#>_lbl}",
            req_id = get_req_id(),
          );
          return Err(eyre!("<#=column_name#>_lbl is not image"));
        }<#
        if (hasTenant_id) {
        #>
        let tenant_id = {
          if input.tenant_id.is_some() {
            input.tenant_id
          } else {
            get_auth_tenant_id()
          }
        };<#
        }
        #>
        put_object(
          &<#=column_name#>,
          <#=column_name#>_lbl.clone().as_bytes(),
          content_type,
          &<#=column_name#>,<#
          if (column.isPublicAtt) {
          #>
          Some("1"),<#
          } else {
          #>
          Some("0"),<#
          }
          #><#
          if (hasTenant_id) {
          #>
          tenant_id,<#
          } else {
          #>
          None,<#
          }
          #>
          Some("<#=table_name#>.<#=column_name#>"),
          Some(&<#=column_name#>),
        ).await?;
      }
      input.<#=column_name#> = Some(<#=column_name#>);
    }
  }<#
  }
  #><#

  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (
      [
        "tenant_id",
        "is_sys",
        "is_deleted",
      ].includes(column_name)
    ) continue;
    if (
      [
        "create_usr_id",
        "create_time",
        "update_usr_id",
        "update_time",
      ].includes(column_name)
    ) continue;
    const column_name_rust = rustKeyEscape(column_name);
    const column_comment = column.COLUMN_COMMENT || "";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    let daoStr = "";
    if (foreignKey && foreignTable) {
      if (foreignTable !== table) {
        daoStr = `crate::${ foreignKey.mod }::${ foreignTable }::${ foreignTable }_dao::`;
      }
    }
    const modelLabel = column.modelLabel;
  #><#
    if (foreignKey && foreignKey.type !== "many2many" && !foreignKey.multiple && foreignKey.lbl && modelLabel) {
  #>

  // <#=column_comment#>
  if (input.<#=rustKeyEscape(modelLabel)#>.is_none() || input.<#=rustKeyEscape(modelLabel)#>.as_ref().unwrap().is_empty())
    && input.<#=column_name_rust#>.is_some()
    && !input.<#=column_name_rust#>.as_ref().unwrap().is_empty()
  {
    let <#=foreignTable#>_model = <#=daoStr#>find_by_id_<#=foreignTable#>(
      input.<#=column_name_rust#>.clone().unwrap(),
      Some(Options::new().set_is_debug(Some(false))),
    ).await?;
    if let Some(<#=foreignTable#>_model) = <#=foreignTable#>_model {
      input.<#=rustKeyEscape(modelLabel)#> = <#=foreignTable#>_model.<#=rustKeyEscape(foreignKey.lbl)#>.into();
    }
  }<#
    }
  #><#
  }
  #>
  
  let old_model = find_by_id_<#=table#>(
    id,
    options,
  ).await?;
  
  let old_model = match old_model {
    Some(model) => model,
    None => {
      return Ok(id);
    }
  };<#
  if (hasVersion || hasUpdateUsrId || hasUpdateTime) {
  #>
  
  if !is_silent_mode {
    info!(
      "{} {}.{}: {}",
      get_req_id(),
      table,
      method,
      serde_json::to_string(&old_model)?,
    );
  }<#
  }
  #><#
  if (hasDataPermit() && hasCreateUsrId) {
  #>
  
  let data_permit_models = get_data_permits(
    get_page_path_<#=table#>(),
    options.as_ref(),
  ).await?;
  
  let has_create_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Create && item.r#type == DataPermitType::Editable);
  let has_role_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Role && item.r#type == DataPermitType::Editable);
  let has_dept_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Dept && item.r#type == DataPermitType::Editable);
  let has_dept_parent_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::DeptParent && item.r#type == DataPermitType::Editable);
  let has_tenant_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Tenant && item.r#type == DataPermitType::Editable);
  
  async fn get_not_permit_err_fn() -> Result<<#=Table_Up#>Id> {<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      "<#=table_comment#>".to_owned(),
      None,
    ).await?;
    let map = HashMap::from([
      ("0".to_owned(), table_comment),
    ]);
    let err_msg = i18n_dao::ns(
      "没有权限编辑此 {0}".to_owned(),
      map.into(),
    ).await?;<#
    } else {
    #>
    let err_msg = "没有权限编辑此 <#=table_comment#>";<#
    }
    #>
    Err(eyre!(err_msg))
  }
  
  if !data_permit_models.is_empty() && !has_tenant_permit && !has_dept_permit && !has_dept_parent_permit && !has_role_permit && !has_create_permit {
    return get_not_permit_err_fn().await;
  } else if !has_tenant_permit && has_dept_parent_permit {
    let dept_ids = get_auth_and_parents_dept_ids().await?;
    let model_dept_ids = get_parents_dept_ids(
      old_model.create_usr_id.into(),
    ).await?;
    if !dept_ids.iter().any(|item| model_dept_ids.contains(item)) {
      return get_not_permit_err_fn().await;
    }
  } else if !has_tenant_permit && has_dept_permit {
    let dept_ids = get_auth_dept_ids().await?;
    let model_dept_ids = get_dept_ids(
      old_model.create_usr_id,
    ).await?;
    if !model_dept_ids.iter().any(|item| dept_ids.contains(item)) {
      return get_not_permit_err_fn().await;
    }
  }
  
  if !has_tenant_permit && has_role_permit {
    let role_ids = get_auth_role_ids().await?;
    let model_role_ids = get_role_ids(
      old_model.create_usr_id,
    ).await?;
    if !model_role_ids.iter().any(|item| role_ids.contains(item)) {
      return get_not_permit_err_fn().await;
    }
  }<#
  }
  #><#
  if (hasIsSys && opts.sys_fields && opts.sys_fields.length > 0) {
  #>
  
  // 不能修改系统记录的系统字段
  if old_model.is_sys == 1 {<#
    for (let i = 0; i < opts.sys_fields.length; i++) {
      const sys_field = opts.sys_fields[i];
      const column = columns.find(item => item.COLUMN_NAME === sys_field);
      if (!column) {
        throw new Error(`${ mod }_${ table }: sys_fields 字段 ${ sys_field } 不存在`);
      }
      const column_comment = column.COLUMN_COMMENT;
      if (column_comment.endsWith("multiple")) {
        _data_type = "[String]";
      }
      const foreignKey = column.foreignKey;
    #><#
      if (!foreignKey && !column.dict && !column.dictbiz
        && column.DATA_TYPE !== "date" && !column.DATA_TYPE === "datetime"
      ) {
    #>
    // <#=column_comment#>
    input.<#=rustKeyEscape(sys_field)#> = None;<#
      } else if (column.DATA_TYPE === "date" || column.DATA_TYPE === "datetime") {
    #>
    // <#=column_comment#>
    input.<#=rustKeyEscape(sys_field)#> = None;
    input.<#=sys_field#>_lbl = None;<#
      } else if (foreignKey || column.dict || column.dictbiz) {
    #>
    // <#=column_comment#>
    input.<#=rustKeyEscape(sys_field)#> = None;
    input.<#=sys_field#>_lbl = None;<#
      } else {
    #>
    // <#=column_comment#>
    input.<#=rustKeyEscape(sys_field)#> = None;<#
      }
    #><#
    }
    #>
  }<#
  }
  #><#
  if (opts.langTable && isUseI18n) {
  #>
  
  if server_i18n_enable {
    let mut input = input.clone();
    input.id = Some(id);
    refresh_lang_by_input(
      &input,
      options,
    ).await?;
  }<#
  }
  #>
  
  {
    let mut input = input.clone();
    input.id = None;<#
    for (const unique of selfFkUniqueColumns) {
      const unique_rust = rustKeyEscape(unique);
      const uniqueColumn = columns.find((item) => item.COLUMN_NAME === unique);
      const is_nullable = uniqueColumn.IS_NULLABLE === "YES";
    #>
    if input.<#=unique_rust#>.is_none() {
      input.<#=unique_rust#> = <#=is_nullable ? `old_model.${ unique_rust }.clone()` : `Some(old_model.${ unique_rust }.clone())`#>;
    }<#
    }
    #>
    
    let models = find_by_unique_<#=table#>(
      input.into(),
      None,
      options,
    ).await?;
    
    let models = models.into_iter()
      .filter(|item| 
        item.id != id
      )
      .collect::<Vec<<#=tableUP#>Model>>();
    
    if !models.is_empty() {
      let unique_type = options
        .as_ref()
        .and_then(|item| item.get_unique_type())
        .unwrap_or(UniqueType::Throw);
      if unique_type == UniqueType::Throw {<#
        if (isUseI18n) {
        #>
        let table_comment = i18n_dao::ns(
          "<#=table_comment#>".to_owned(),
          None,
        ).await?;
        let map = HashMap::from([
          ("0".to_owned(), table_comment),
        ]);
        let err_msg = i18n_dao::ns(
          "{0} 重复".to_owned(),
          map.into(),
        ).await?;<#
        } else {
        #>
        let err_msg = "<#=table_comment#> 重复";<#
        }
        #>
        return Err(eyre!(err_msg));
      } else if unique_type == UniqueType::Ignore {
        return Ok(id);
      }
    }
  }
  
  let mut args = QueryArgs::new();
  
  let mut sql_fields = String::with_capacity((80 * <#=columns.length#> + 20) * 3);
  
  let mut field_num: usize = 0;<#
  if (cascadeUpdateFields.length > 0) {
  #>
  
  let mut sql_set_flds: Vec<String> = vec![];
  let mut sql_set_fld_input: <#=tableUP#>Input = <#=tableUP#>Input {
    ..Default::default()
  };<#
  }
  #><#
  if (hasTenantId) {
  #>
  
  if let Some(tenant_id) = input.tenant_id {
    field_num += 1;
    sql_fields += "tenant_id=?,";
    args.push(tenant_id.into());
  }<#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    if ([ "id", "create_usr_id", "create_time", "update_usr_id", "update_time" ].includes(column_name)) continue;
    const is_nullable = column.IS_NULLABLE === "YES";
    const data_type = column.DATA_TYPE;
    const column_type = column.COLUMN_TYPE;
    const column_comment = column.COLUMN_COMMENT || "";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const many2many = column.many2many;
    if (column_name === "tenant_id") {
      continue;
    }
    const column_name_mysql = mysqlKeyEscape(column_name);
    const modelLabel = column.modelLabel;
    const isEncrypt = column.isEncrypt;
  #><#
    if (modelLabel) {
  #>
  // <#=column_comment#>
  if let Some(<#=modelLabel#>) = input.<#=modelLabel#><#
    if (inline_column_modelLabels.length > 0 && modelLabel === opts?.lbl_field) {
  #>.clone()<#
    }
  #> {
    field_num += 1;<#
    if (cascadeUpdateFieldWatchColumns.includes(modelLabel)) {
    #>
    sql_set_flds.push(String::from("<#=modelLabel#>"));
    sql_set_fld_input.<#=modelLabel#> = Some(<#=modelLabel#>.clone());<#
    }
    #><#
    if (!langTableRecords.some((item) => item.COLUMN_NAME === modelLabel)) {
    #>
    sql_fields += "<#=modelLabel#>=?,";
    args.push(<#=modelLabel#>.into());<#
    } else {
    #><#
    if (isUseI18n) {
    #>
    if !server_i18n_enable {
      sql_fields += "<#=modelLabel#>=?,";
      args.push(<#=modelLabel#>.into());
    }<#
    } else {
    #>
    sql_fields += "<#=modelLabel#>=?,";
    args.push(<#=modelLabel#>.into());<#
    }
    #><#
    }
    #>
  }<#
    }
  #><#
    if (column.isPassword) {
  #>
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
    if !<#=column_name_rust#>.is_empty() {
      field_num += 1;
      sql_fields += "<#=column_name_mysql#>=?,";
      args.push(get_password(<#=column_name_rust#>)?.into());
    }
  }<#
    } else if (foreignKey && foreignKey.type === "many2many") {
  #><#
    } else if (isEncrypt && [ "varchar", "text" ].includes(data_type)) {
  #>
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#>.clone() {
    field_num += 1;
    sql_fields += "<#=column_name_mysql#>=?,";
    args.push(encrypt(&<#=column_name_rust#>).into());
  }<#
    } else if (isEncrypt && [ "decimal" ].includes(data_type)) {
  #>
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
    field_num += 1;
    sql_fields += "<#=column_name_mysql#>=?,";
    args.push(encrypt(&<#=column_name_rust#>.to_string()).into());
  }<#
    } else if (isEncrypt && [ "int" ].includes(data_type)) {
  #>
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
    field_num += 1;
    sql_fields += "<#=column_name_mysql#>=?,";
    args.push(encrypt(&<#=column_name_rust#>.to_string()).into());
  }<#
    } else if (is_nullable && [ "date", "datetime" ].includes(data_type)) {
  #>
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
    field_num += 1;<#
    if (cascadeUpdateFieldWatchColumns.includes(column_name)) {
    #>
    sql_set_flds.push(String::from("<#=column_name#>"));
    sql_set_fld_input.<#=column_name#> = Some(<#=column_name#>.clone());<#
    }
    #>
    sql_fields += "<#=column_name_mysql#>=?,";
    args.push(<#=column_name_rust#>.into());
  } else if input.<#=column_name#>_save_null == Some(true) {
    field_num += 1;<#
    if (cascadeUpdateFieldWatchColumns.includes(column_name)) {
    #>
    sql_set_flds.push(String::from("<#=column_name#>"));
    sql_set_fld_input.<#=column_name#> = Some(<#=column_name#>.clone());<#
    }
    #>
    sql_fields += "<#=column_name_mysql#>=null,";
  }<#
    } else {
      const is_sys_dict = (function() {
        if (!column.dict && !column.dictbiz) {
          return false;
        }
        const columnDictModels = [
        ...dictModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
        ...dictbizModels.filter(function(item) {
          return item.code === column.dict || item.code === column.dictbiz;
        }),
      ];
      if (![ "int", "decimal", "tinyint" ].includes(data_type) && columnDictModels.length > 0) {
        return true;
      }
      return false;
    })();
  #>
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#><#
    if (inline_column_modelLabels.length > 0 && column_name === opts?.lbl_field
      || ([ "varchar", "text" ].includes(data_type) && !foreignKey && !is_sys_dict)
    ) {
  #>.clone()<#
    }
  #> {
    field_num += 1;<#
    if (cascadeUpdateFieldWatchColumns.includes(column_name)) {
    #>
    sql_set_flds.push(String::from("<#=column_name#>"));
    sql_set_fld_input.<#=column_name#> = Some(<#=column_name#>.clone());<#
    }
    #><#
      if (!langTableRecords.some((item) => item.COLUMN_NAME === column_name)) {
    #>
    sql_fields += "<#=column_name_mysql#>=?,";
    args.push(<#=column_name_rust#>.into());<#
      } else {
    #><#
    if (isUseI18n) {
    #>
    if !server_i18n_enable {
      sql_fields += "<#=column_name_mysql#>=?,";
      args.push(<#=column_name_rust#>.into());
    }<#
    } else {
    #>
    sql_fields += "<#=column_name_mysql#>=?,";
    args.push(<#=column_name_rust#>.into());<#
    }
    #><#
      }
    #>
  }<#
  }
  #><#
  }
  #><#
  if (opts?.isUseDynPageFields) {
  #>
  
  // 更新动态字段
  let dyn_page_data = input.dyn_page_data.clone();
  if let Some(dyn_page_data) = dyn_page_data {
    
    let page_path = get_page_path_<#=table#>();
    
    let dyn_page_model = find_one_dyn_page(
      Some(DynPageSearch {
        code: Some(page_path.clone()),
        is_enabled: Some(vec![1]),
        ..Default::default()
      }),
      None,
      options,
    ).await?;
    
    if let Some(dyn_page_model) = dyn_page_model {
      
      let dyn_page_field_models = dyn_page_model.dyn_page_field;
      
      let dyn_page_val_models = find_all_dyn_page_val(
        Some(DynPageValSearch {
          ref_code: Some(page_path.clone()),
          ref_ids: Some(vec![ String::from(id.as_str()) ]),
          ..Default::default()
        }),
        None,
        None,
        options,
      ).await?;
      
      for dyn_page_field_model in dyn_page_field_models {
        
        let field_code = dyn_page_field_model.code;
        let field_type = dyn_page_field_model.r#type;
        let new_value0 = dyn_page_data.0.get(&field_code.to_string());
        let new_value: String = if [
          "CustomCheckbox",
          "CustomInputNumber",
          "CustomSwitch",
        ].contains(&field_type.as_str()) {
          // 数字类型字段
          if let Some(new_value0) = new_value0 && !new_value0.is_null() {
            if let Some(num) = new_value0.as_i64() {
              num.to_string()
            } else if let Some(num) = new_value0.as_u64() {
              num.to_string()
            } else if let Some(num) = new_value0.as_f64() {
              num.to_string()
            } else if let Some(s) = new_value0.as_str() {
              s.parse::<i64>().unwrap_or_default().to_string()
            } else {
              String::new()
            }
          } else {
            String::new()
          }
        } else {
          // 字符串类型字段
          if let Some(new_value0) = new_value0 && !new_value0.is_null() {
            if let Some(s) = new_value0.as_str() {
              s.to_string()
            } else {
              new_value0.to_string()
            }
          } else {
            String::new()
          }
        };
        
        let old_value_model = dyn_page_val_models.iter()
          .find(|m| m.code == field_code);
        
        if let Some(old_value_model) = old_value_model {
          let old_value = old_value_model.lbl.as_str();
          if new_value.as_str() != old_value {
            update_by_id_dyn_page_val(
              old_value_model.id,
              DynPageValInput {
                lbl: Some(String::from(new_value.clone())),
                ..Default::default()
              },
              options,
            ).await?;
            field_num += 1;
          }
        } else {
          create_dyn_page_val(
            DynPageValInput {
              ref_code: Some(page_path.clone()),
              ref_id: Some(String::from(id.as_str())),
              code: Some(field_code),
              lbl: Some(String::from(new_value.clone())),
              ..Default::default()
            },
            options,
          ).await?;
          field_num += 1;
        }
        
      }
      
    }
    
  }<#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    const column_comment = column.COLUMN_COMMENT || "";
    const redundLbl = column.redundLbl;
    if (!redundLbl) {
      continue;
    }
    const redundLblKeys = Object.keys(redundLbl);
    if (redundLblKeys.length === 0) {
      continue;
    }
  #><#
    for (const key of redundLblKeys) {
      const val = redundLbl[key];
      const val_mysql = mysqlKeyEscape(val);
  #>
  // <#=column_comment#>
  if let Some(<#=rustKeyEscape(val)#>) = input.<#=rustKeyEscape(val)#> {
    field_num += 1;<#
    if (cascadeUpdateFieldWatchColumns.includes(val)) {
    #>
    sql_set_flds.push(String::from("<#=val#>"));
    sql_set_fld_input.<#=val#> = Some(<#=val#>.clone());<#
    }
    #><#
      if (!langTableRecords.some((item) => item.COLUMN_NAME === val)) {
    #>
    sql_fields += "<#=val_mysql#>=?,";
    args.push(<#=rustKeyEscape(val)#>.into());<#
      } else {
    #><#
    if (isUseI18n) {
    #>
    if !server_i18n_enable {
      sql_fields += "<#=val_mysql#>=?,";
      args.push(<#=rustKeyEscape(val)#>.into());
    }<#
    } else {
    #>
    sql_fields += "<#=val_mysql#>=?,";
    args.push(<#=rustKeyEscape(val)#>.into());<#
    }
    #><#
      }
    #>
  }<#
    }
  #><#
  }
  #><#
  for (const inlineForeignTab of inlineForeignTabs) {
    const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
    const table = inlineForeignTab.table;
    const mod = inlineForeignTab.mod;
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const inline_column_name = inlineForeignTab.column_name;
    const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
    const inline_column = inlineForeignSchema.columns.find(function(item) {
      return item.COLUMN_NAME === inlineForeignTab.column;
    });
    const inline_column_modelLabel = inline_column.modelLabel;
    const hasIsDeleted = inlineForeignSchema.columns.some(function(item) {
      return item.COLUMN_NAME === "is_deleted";
    });
  #><#
    if (inline_foreign_type === "one2many") {
  #><#
  if (inline_column_modelLabel && opts?.lbl_field) {
  #>
  
  let <#=inline_column_modelLabel#> = input.<#=opts?.lbl_field#>.clone();<#
  }
  #>
  
  // <#=inlineForeignTab.label#>
  if let Some(<#=inline_column_name#>_input) = input.<#=inline_column_name#> {
    let <#=inline_column_name#>_models = find_all_<#=table#>(
      Some(<#=Table_Up#>Search {
        <#=inlineForeignTab.column#>: Some(vec![id]),<#
        if (hasIsDeleted) {
        #>
        is_deleted: Some(0),<#
        }
        #>
        ..Default::default()
      }),
      None,
      None,
      options,
    ).await?;
    if !<#=inline_column_name#>_models.is_empty() && !<#=inline_column_name#>_input.is_empty() {
      field_num += 1;
    }
    for model in <#=inline_column_name#>_models.clone() {
      if <#=inline_column_name#>_input
        .iter()
        .filter(|item| item.id.is_some())
        .any(|item| item.id == Some(model.id))
      {
        continue;
      }
      delete_by_ids_<#=table#>(
        vec![model.id],
        options,
      ).await?;
    }
    for mut input2 in <#=inline_column_name#>_input {
      if input2.id.is_none() {
        input2.<#=inlineForeignTab.column#> = Some(id);<#
        if (inline_column_modelLabel && opts?.lbl_field) {
        #>
        input2.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
        }
        #>
        create_<#=table#>(
          input2,
          options,
        ).await?;
        continue;
      }
      let id2 = input2.id.unwrap_or_default();<#
      if (hasIsDeleted) {
      #>
      if !<#=inline_column_name#>_models
        .iter()
        .any(|item| item.id == id2)
      {
        revert_by_ids_<#=table#>(
          vec![id2],
          options,
        ).await?;
      }
      input2.id = None;
      input2.<#=inlineForeignTab.column#> = Some(id);<#
      if (inline_column_modelLabel && opts?.lbl_field) {
      #>
      input2.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
      }
      #>
      update_by_id_<#=table#>(
        id2,
        input2,
        options,
      ).await?;<#
      } else {
      #>
      if !<#=inline_column_name#>_models
        .iter()
        .any(|item| item.id == id2)
      {
        input2.id = None;
        input2.<#=inlineForeignTab.column#> = Some(id);<#
        if (inline_column_modelLabel && opts?.lbl_field) {
        #>
        input2.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
        }
        #>
        create_<#=table#>(
          input2,
          options,
        ).await?;
      } else {
        input2.id = None;
        input2.<#=inlineForeignTab.column#> = Some(id);<#
        if (inline_column_modelLabel && opts?.lbl_field) {
        #>
        input2.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
        }
        #>
        update_by_id_<#=table#>(
          id2,
          input2,
          options,
        ).await?;
      }<#
      }
      #>
    }
  }<#
    } else if (inline_foreign_type === "one2one") {
  #><#
  if (inline_column_modelLabel && opts?.lbl_field) {
  #>
  
  let <#=inline_column_modelLabel#> = input.<#=opts?.lbl_field#>.clone();<#
  }
  #>
  
  // <#=inlineForeignTab.label#>
  if let Some(<#=inline_column_name#>_input) = input.<#=inline_column_name#> {
    field_num += 1;
    let <#=inline_column_name#>_models = find_all_<#=table#>(
      Some(<#=Table_Up#>Search {
        <#=inlineForeignTab.column#>: Some(vec![id]),<#
        if (hasIsDeleted) {
        #>
        is_deleted: Some(0),<#
        }
        #>
        ..Default::default()
      }),
      None,
      None,
      options,
    ).await?;
    for model in <#=inline_column_name#>_models.clone() {
      if <#=inline_column_name#>_input.id == model.id.into() {
        continue;
      }
      delete_by_ids_<#=table#>(
        vec![model.id],
        options,
      ).await?;
    }
    if let Some(id2) = <#=inline_column_name#>_input.id {<#
      if (hasIsDeleted) {
      #>
      if !<#=inline_column_name#>_models
        .iter()
        .any(|item| item.id == id2)
      {
        revert_by_ids_<#=table#>(
          vec![id2],
          options,
        ).await?;
      }
      let mut <#=inline_column_name#>_input = <#=inline_column_name#>_input;
      <#=inline_column_name#>_input.id = None;
      <#=inline_column_name#>_input.<#=inlineForeignTab.column#> = Some(id);<#
      if (inline_column_modelLabel && opts?.lbl_field) {
      #>
      <#=inline_column_name#>_input.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
      }
      #>
      update_by_id_<#=table#>(
        id2,
        <#=inline_column_name#>_input,
        options,
      ).await?;<#
      } else {
      #>
      if !<#=inline_column_name#>_models
        .iter()
        .any(|item| item.id == id2)
      {
        let mut <#=inline_column_name#>_input = <#=inline_column_name#>_input;
        <#=inline_column_name#>_input.id = None;
        <#=inline_column_name#>_input.<#=inlineForeignTab.column#> = Some(id);<#
        if (inline_column_modelLabel && opts?.lbl_field) {
        #>
        <#=inline_column_name#>_input.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
        }
        #>
        create_<#=table#>(
          <#=inline_column_name#>_input,
          options,
        ).await?;
      } else {
        let mut <#=inline_column_name#>_input = <#=inline_column_name#>_input;
        <#=inline_column_name#>_input.id = None;<#
        if (inline_column_modelLabel && opts?.lbl_field) {
        #>
        <#=inline_column_name#>_input.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
        }
        #>
        update_by_id_<#=table#>(
          id2,
          <#=inline_column_name#>_input,
          options,
        ).await?;
      }<#
      }
      #>
    } else {
      let mut <#=inline_column_name#>_input = <#=inline_column_name#>_input;
      <#=inline_column_name#>_input.<#=inlineForeignTab.column#> = Some(id);<#
      if (inline_column_modelLabel && opts?.lbl_field) {
      #>
      <#=inline_column_name#>_input.<#=inline_column_modelLabel#> = <#=inline_column_modelLabel#>.clone();<#
      }
      #>
      create_<#=table#>(
        <#=inline_column_name#>_input,
        options,
      ).await?;
    }
  }<#
    }
  #><#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_comment = column.COLUMN_COMMENT;
    let is_nullable = column.IS_NULLABLE === "YES";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    let data_type = column.DATA_TYPE;
    const many2many = column.many2many;
    if (!many2many || !foreignKey) continue;
    if (!column.inlineMany2manyTab) continue;
    const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
    const table = many2many.table;
    const mod = many2many.mod;
    if (!inlineMany2manySchema) {
      throw `inlineMany2manyTab 中的表: ${ mod }_${ table } 不存在`;
      process.exit(1);
    }
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
  #>
  
  // <#=column_comment#>
  {
    let <#=table#>_models = find_all_<#=table#>(
      <#=Table_Up#>Search {
        <#=many2many.column1#>: vec![id].into(),
        ..Default::default()
      }.into(),
      None,
      None,
      options,
    ).await?;
    
    struct UpdateModel {
      id: <#=Table_Up#>Id,
      input: <#=Table_Up#>Input,
    }
    
    let mut <#=table#>_create_models = vec![];
    let mut <#=table#>_update_models = vec![];
    let mut <#=table#>_delete_ids = vec![];
    
    let mut <#=column_name#>_<#=table#>_models = input.<#=column_name#>_<#=table#>_models
      .clone()
      .unwrap_or_default();
    
    for <#=table#>_model in &<#=table#>_models {
      let mut has_in = false;
      for <#=table#>_input in &<#=column_name#>_<#=table#>_models {
        let is_equals = equals_by_unique_<#=table#>(
          <#=table#>_input,
          <#=table#>_model,
        );
        if is_equals {
          has_in = true;
          break;
        }
      }
      if !has_in {
        <#=table#>_delete_ids.push(<#=table#>_model.id);
      }
    }
    
    for (i, input) in <#=column_name#>_<#=table#>_models
      .into_iter()
      .enumerate()
    {
      let mut input = input;
      let i: u32 = i.try_into()?;
      input.order_by = Some(i + 1);
      let mut old_id: Option<<#=Table_Up#>Id> = None;
      for model in &<#=table#>_models {
        let is_equals = equals_by_unique_<#=table#>(
          &input,
          model,
        );
        if is_equals {
          old_id = Some(model.id);
          break;
        }
      }
      if let Some(old_id) = old_id {
        <#=table#>_update_models.push(UpdateModel {
          id: old_id,
          input,
        });
      } else {
        <#=table#>_create_models.push(input);
      }
    }
    
    for input in <#=table#>_create_models {
      let mut input = input;
      input.<#=many2many.column1#> = id.into();
      create_<#=table#>(
        input,
        options,
      ).await?;
    }
    
    for UpdateModel { id, input } in <#=table#>_update_models {
      let mut input = input;
      input.id = None;
      update_by_id_<#=table#>(
        id,
        input,
        options,
      ).await?;
    }
    
    delete_by_ids_<#=table#>(
      <#=table#>_delete_ids.clone(),
      options,
    ).await?;
    
    force_delete_by_ids_<#=table#>(
      <#=table#>_delete_ids,
      options,
    ).await?;
    
    field_num += 1;
  }<#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    if (column_name === "id") continue;
    if (column_name === "create_usr_id") continue;
    if (column_name === "create_time") continue;
    const column_comment = column.COLUMN_COMMENT || "";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const many2many = column.many2many;
  #><#
  if (foreignKey && foreignKey.type === "many2many") {
    if (column.inlineMany2manyTab) continue;
  #>
  
  // <#=column_comment#>
  if input.<#=column_name_rust#>.is_some() {
    field_num += 1;
  }<#
  }
  #><#
  }
  #><#
  if (cache) {
  #>
  
  if field_num > 0 {
    del_cache_<#=table#>().await?;
  }<#
  }
  #>
  
  if field_num > 0 {<#
    if (hasVersion) {
    #>
    if !is_silent_mode {
      if let Some(version) = input.version {
        if version > 0 {
          let version2 = get_version_by_id_<#=table#>(id, options).await?;
          if let Some(version2) = version2 {
            if version2 > version {<#
              if (isUseI18n) {
              #>
              let table_comment = i18n_dao::ns(
                "<#=table_comment#>".to_owned(),
                None,
              ).await?;
              let map = HashMap::from([
                ("0".to_owned(), table_comment),
              ]);
              let err_msg = i18n_dao::ns(
                "此 {0} 已被修改，请刷新后重试".to_owned(),
                map.into(),
              ).await?;<#
              } else {
              #>
              let err_msg = "此 <#=table_comment#> 已被修改，请刷新后重试";<#
              }
              #>
              return Err(eyre!(err_msg));
            }
          }
          sql_fields += "version=?,";
          args.push((version + 1).into());
        }
      }
    } else if let Some(version) = input.version {
      sql_fields += "version=?,";
      args.push((version).into());
    }<#
    }
    #><#
    if (hasUpdateUsrId && !hasUpdateUsrIdLbl) {
    #>
    if !is_silent_mode && !is_creating {
      if let Some(update_usr_id) = input.update_usr_id {
        if !update_usr_id.is_empty() {
          sql_fields += "update_usr_id=?,";
          args.push(update_usr_id.into());
        }
      } else {
        let usr_id = get_auth_id();
        if let Some(usr_id) = usr_id {
          sql_fields += "update_usr_id=?,";
          args.push(usr_id.into());
        }
      }
    } else if let Some(update_usr_id) = input.update_usr_id {
      if !update_usr_id.is_empty() {
        sql_fields += "update_usr_id=?,";
        args.push(update_usr_id.into());
      }
    }<#
    } else if (hasUpdateUsrId && hasUpdateUsrIdLbl) {
    #>
    if !is_silent_mode && !is_creating {
      if input.update_usr_id.is_none() {
        let mut usr_id = get_auth_id();
        let mut usr_id_lbl = String::from("");
        if usr_id.is_some() {
          let usr_model = find_by_id_usr(
            usr_id.unwrap(),
            options,
          ).await?;
          if let Some(usr_model) = usr_model {
            usr_id_lbl = usr_model.lbl;
          } else {
            usr_id = None;
          }
        }
        if let Some(usr_id) = usr_id {
          sql_fields += "update_usr_id=?,";
          args.push(usr_id.into());
        }
        if !usr_id_lbl.is_empty() {
          sql_fields += "update_usr_id_lbl=?,";
          args.push(usr_id_lbl.into());
        }
      } else if input.update_usr_id.is_some_and(
        |s| !s.is_empty()
      ) {
        let mut usr_id = input.update_usr_id;
        let mut usr_id_lbl = String::from("");
        if usr_id.is_some() {
          let usr_model = find_by_id_usr(
            usr_id.unwrap(),
            options,
          ).await?;
          if let Some(usr_model) = usr_model {
            usr_id_lbl = usr_model.lbl;
          } else {
            usr_id = None;
          }
        }
        if let Some(usr_id) = usr_id {
          sql_fields += "update_usr_id=?,";
          args.push(usr_id.into());
          sql_fields += "update_usr_id_lbl=?,";
          args.push(usr_id_lbl.into());
        }
      }
    } else {
      if input.update_usr_id.is_some_and(
        |s| !s.is_empty()
      ) {
        let usr_id = input.update_usr_id;
        if let Some(usr_id) = usr_id {
          sql_fields += "update_usr_id=?,";
          args.push(usr_id.into());
        }
      }
      if let Some(update_usr_id_lbl) = input.update_usr_id_lbl {
        sql_fields += "update_usr_id_lbl=?,";
        args.push(update_usr_id_lbl.into());
      }
    }<#
    }
    #><#
    if (hasUpdateTime) {
    #>
    if !is_silent_mode && !is_creating {
      if let Some(update_time) = input.update_time {
        sql_fields += "update_time=?,";
        args.push(update_time.into());
      } else {
        sql_fields += "update_time=?,";
        args.push(get_now().into());
      }
    } else if let Some(update_time) = input.update_time {
      sql_fields += "update_time=?,";
      args.push(update_time.into());
    }<#
    }
    #>
    
    if sql_fields.ends_with(',') {
      sql_fields.pop();
    }
    
    let sql_where = "id=?";
    args.push(id.into());
    
    let sql = format!("update {table} set {sql_fields} where {sql_where} limit 1");
    
    let args: Vec<_> = args.into();
    
    execute(
      sql,
      args,
      options,
    ).await?;<#
    if (cascadeUpdateFieldWatchColumns.length > 0) {
    #>
    
    if <#
      for (let i = 0; i < cascadeUpdateFieldWatchColumns.length; i++) {
        const fld = cascadeUpdateFieldWatchColumns[i];
      #>
      sql_set_flds.contains(&String::from("<#=fld#>"))<#
      if (i < cascadeUpdateFieldWatchColumns.length - 1) {
      #> ||<#
      }
      #><#
      }
      #>
    {<#
      for (const cascadeUpdateFieldTable of cascadeUpdateFieldTables) {
        const table = cascadeUpdateFieldTable.table;
        const mod = cascadeUpdateFieldTable.mod;
        const tableName = `${mod}_${table}`;
        const tableSchema = optTables[tableName];
        if (!tableSchema) {
          throw `cascadeUpdateFieldTables 中的表: ${ tableName } 不存在`;
          process.exit(1);
        }
        const hasIsDeleted = tableSchema.columns.some((item) => item.COLUMN_NAME === "is_deleted");
        const hasCache = !!tableSchema.opts?.cache;
        const cacheKey1s = [ `dao.sql.${tableName}` ];
        for (const column of tableSchema.columns) {
          if (column.ignoreCodegen) continue;
          if (column.isVirtual) continue;
          const column_name = column.COLUMN_NAME;
          if (column_name === "id") continue;
          if (column_name === "create_usr_id") continue;
          if (column_name === "create_time") continue;
          const foreignKey = column.foreignKey;
          if (!foreignKey) continue;
          const foreignTable = foreignKey.table;
          if ([ "usr" ].includes(foreignTable) || foreignKey.modelLabel) continue;
          const cacheKey1 = `dao.sql.${foreignKey.mod}_${foreignTable}`;
          if (!cacheKey1s.includes(cacheKey1)) {
            cacheKey1s.push(cacheKey1);
          }
        }
        if (
          hasCache &&
          (
            (mod === "base" && table === "tenant") ||
            (mod === "base" && table === "role") ||
            (mod === "base" && table === "menu") ||
            (mod === "base" && table === "usr")
          )
        ) {
          cacheKey1s.push("dao.sql.base_menu._getMenus");
        }
        const cascadeUpdateFields2 = cascadeUpdateFields.filter((item) => item.mod === mod && item.table === table);
      #>
      
      {
        let mut cascade_args = QueryArgs::new();
        let mut cascade_sql_fields = String::with_capacity(120<#
        if (cascadeUpdateFields2.length > 1) {
        #> * <#=cascadeUpdateFields2.length#><#
        }
        #> * 3);
        let mut cascade_field_num: usize = 0;<#
        for (const item of cascadeUpdateFields2) {
          const columnMysql = mysqlKeyEscape(item.column);
        #>
        if sql_set_flds.contains(&String::from("<#=item.watchColumn#>")) {
          if let Some(<#=item.watchColumn#>) = sql_set_fld_input.<#=item.watchColumn#>.clone() {
            cascade_field_num += 1;
            cascade_sql_fields += "<#=columnMysql#>=?,";
            cascade_args.push(<#=item.watchColumn#>.into());
          }
        }<#
        }
        #>
        if cascade_field_num > 0 {
          if cascade_sql_fields.ends_with(',') {
            cascade_sql_fields.pop();
          }
          cascade_args.push(id.into());
          let sql = format!("update <#=tableName#> set {cascade_sql_fields} where <#=mysqlKeyEscape(cascadeUpdateFieldTable.idColumn)#>=?<#
          if (hasIsDeleted) {
          #> and is_deleted=0<#
          }
          #>");
          let affected_rows = execute(
            sql,
            cascade_args.into(),
            options,
          ).await?;<#
          if (hasCache) {
          #>
          if affected_rows > 0 {
            del_caches([
              <#
              for (const cacheKey1 of cacheKey1s) {
              #>"<#=cacheKey1#>",<#
              #><#
              }
              #>
            ].as_slice()).await?;
          }<#
          }
          #>
        }
      }<#
      }
      #>
    }<#
    }
    #><#
    if (cache) {
    #>
    
    del_cache_<#=table#>().await?;<#
    }
    #>
    
  }<#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    if (column_name === "id") continue;
    if (column_name === "create_usr_id") continue;
    if (column_name === "create_time") continue;
    const column_comment = column.COLUMN_COMMENT || "";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const many2many = column.many2many;
  #><#
  if (foreignKey && foreignKey.type === "many2many") {
    if (column.inlineMany2manyTab) continue;
  #>
  
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#> {
    many2many_update(
      id.into(),
      <#=column_name_rust#>
        .into_iter()
        .map(|item| item.into())
        .collect(),
      ManyOpts {
        r#mod: "<#=many2many.mod#>",
        table: "<#=many2many.table#>",
        column1: "<#=many2many.column1#>",
        column2: "<#=many2many.column2#>",
      },
    ).await?;
  }<#
  }
  #><#
  }
  #><#
  if (opts?.history_table) {
    const historyTable = opts.history_table;
    const historyTableUp = historyTable.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
  #>
  
  if field_num > 0 {
    let old_model = match find_by_id_<#=table#>(
      id,
      options,
    ).await? {
      Some(model) => model,
      None => {
        return Err(eyre!(
          "<#=table_comment#> historyTable.create id: {id}",
        ));
      },
    };
    crate::<#=mod#>::<#=historyTable#>::<#=historyTable#>_dao::create(
      old_model.into(),
      None,
    ).await?;
  }<#
  }
  #><#
  if (false) {
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (column_name === "create_usr_id") continue;
    if (column_name === "create_time") continue;
    if (column_name === "update_usr_id") continue;
    if (column_name === "update_time") continue;
    const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
    const column_comment = column.COLUMN_COMMENT;
    const isAtt = column.isAtt;
    const isImg = column.isImg;
    const isFluentEditor = column.isFluentEditor;
    if (!isAtt && !isImg && !isFluentEditor) continue;
  #>
  
  // <#=column_comment#>
  if let Some(<#=column_name_rust#>) = input.<#=column_name_rust#>.as_ref() && <#=column_name_rust#> != &old_model.<#=column_name_rust#> {
    let res = crate::common::oss::oss_dao::delete_object(
      old_model.<#=column_name_rust#>.as_str(),
    ).await;
    if let Err(err) = res {
      info!(
        "{} {table}.{method}: 删除对象失败, <#=column_name#>: {}, err: {err}",
        get_req_id(),
        old_model.<#=column_name_rust#>,
      );
    }
  }<#
  }
  #><#
  }
  #>
  
  Ok(id)
}

// MARK: update_by_id_return_<#=table#>
/// 根据 id 更新<#=table_comment#>, 并返回更新后的数据
#[allow(dead_code)]
pub async fn update_by_id_return_<#=table#>(
  id: <#=Table_Up#>Id,
  input: <#=Table_Up#>Input,
  options: Option<Options>,
) -> Result<<#=Table_Up#>Model> {
  
  update_by_id_<#=table#>(
    id,
    input,
    options,
  ).await?;
  
  let model = find_by_id_<#=table#>(
    id,
    options,
  ).await?;
  
  match model {
    Some(model) => Ok(model),
    None => Err(eyre!(
      "<#=table_comment#> update_by_id_return_<#=table#> id: {id}",
    )),
  }
}<#
if (cache) {
#>

/// 获取需要清空缓存的表名
#[allow(dead_code)]
fn get_cache_tables() -> Vec<&'static str> {
  let table = get_table_name_<#=table#>();
  vec![
    table,<#
    /** 模板 dao 的 del_cache 函数在清空缓存时, 也要清空关联这张表的对应的dao的 find_all 的缓存 */
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      const column_name_rust = rustKeyEscape(column.COLUMN_NAME);
      if (column_name === "id") continue;
      if (column_name === "create_usr_id") continue;
      if (column_name === "create_time") continue;
      const column_comment = column.COLUMN_COMMENT || "";
      const foreignKey = column.foreignKey;
      if (!foreignKey) continue;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const many2many = column.many2many;
      if (
        [
          "usr",
        ].includes(foreignTable) ||
        foreignKey.modelLabel
      ) continue;
    #>
    "<#=foreignKey.mod#>_<#=foreignTable#>",<#
    }
    #>
  ]
}

// MARK: del_cache_<#=table#>
/// 清空缓存
#[allow(dead_code)]
pub async fn del_cache_<#=table#>() -> Result<()> {
  
  let cache_key1s = get_cache_tables();
  
  let cache_key1s = cache_key1s
    .into_iter()
    .map(|x|
      format!("dao.sql.{x}")
    )<#
    if (
      cache &&
      (mod === "base" && table === "tenant") ||
      (mod === "base" && table === "role") ||
      (mod === "base" && table === "menu") ||
      (mod === "base" && table === "usr")
    ) {
    #>
    .chain(vec!["dao.sql.base_menu._getMenus".to_string()])<#
    }
    #>
    .collect::<Vec<String>>();
  
  let cache_key1s_str = cache_key1s
    .iter()
    .map(|item| item.as_str())
    .collect::<Vec<&str>>();
  
  del_caches(
    cache_key1s_str.as_slice(),
  ).await?;
  
  Ok(())
}<#
}
#>

// MARK: delete_by_ids_<#=table#>
/// 根据 ids 删除<#=table_comment#>
#[allow(unused_variables)]
pub async fn delete_by_ids_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_<#=table#>();
  let method = "delete_by_ids_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());
  let is_creating = get_is_creating(options.as_ref());<#
  if (opts.langTable && isUseI18n) {
  #>
  let server_i18n_enable = get_server_i18n_enable();<#
  }
  #>
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }
  
  if ids.len() as u64 > MAX_SAFE_INTEGER {
    return Err(eyre!("ids.len(): {} > MAX_SAFE_INTEGER", ids.len()));
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #><#
  if (hasDataPermit() && hasCreateUsrId) {
  #>
  
  let data_permit_models = get_data_permits(
    get_page_path_<#=table#>(),
    options.as_ref(),
  ).await?;
  
  let has_create_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Create && item.r#type == DataPermitType::Editable);
  let has_role_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Role && item.r#type == DataPermitType::Editable);
  let has_dept_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Dept && item.r#type == DataPermitType::Editable);
  let has_dept_parent_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::DeptParent && item.r#type == DataPermitType::Editable);
  let has_tenant_permit = data_permit_models.iter()
    .any(|item| item.scope == DataPermitScope::Tenant && item.r#type == DataPermitType::Editable);
  
  async fn get_not_permit_err_fn() -> Result<u64> {<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      "<#=table_comment#>".to_owned(),
      None,
    ).await?;
    let map = HashMap::from([
      ("0".to_owned(), table_comment),
    ]);
    let err_msg = i18n_dao::ns(
      "没有权限删除此 {0}".to_owned(),
      map.into(),
    ).await?;<#
    } else {
    #>
    let err_msg = "没有权限删除此 <#=table_comment#>";<#
    }
    #>
    Err(eyre!(err_msg))
  }
  
  if !data_permit_models.is_empty() && !has_tenant_permit && !has_dept_permit && !has_dept_parent_permit && !has_role_permit && !has_create_permit {
    return get_not_permit_err_fn().await;
  }<#
  }
  #>
  
  let old_models = find_by_ids_<#=table#>(
    ids.clone(),
    options,
  ).await?;
  
  let mut num = 0;
  for old_model in old_models {
    
    let id = old_model.id;
    
    if !is_silent_mode {
      info!(
        "{} {}.{}: {}",
        get_req_id(),
        table,
        method,
        serde_json::to_string(&old_model)?,
      );
    }<#
    if (hasIsSys) {
    #>
    
    if old_model.is_sys == 1 {<#
      if (isUseI18n) {
      #>
      let err_msg = i18n_dao::ns("不能删除系统记录".to_owned(), None).await?;<#
      } else {
      #>
      let err_msg = "不能删除系统记录";<#
      }
      #>
      return Err(eyre!(err_msg));
    }<#
    }
    #><#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    
    if !has_tenant_permit && !has_dept_permit && !has_dept_parent_permit && !has_role_permit && has_create_permit {
      let usr_id = get_auth_id().unwrap_or_default();
      if old_model.create_usr_id != usr_id {
        return get_not_permit_err_fn().await;
      }
    } else if !has_tenant_permit && has_dept_parent_permit {
      let dept_ids = get_auth_and_parents_dept_ids().await?;
      let model_dept_ids = get_parents_dept_ids(
        old_model.create_usr_id.into(),
      ).await?;
      if !dept_ids.iter().any(|item| model_dept_ids.contains(item)) {
        return get_not_permit_err_fn().await;
      }
    } else if !has_tenant_permit && has_dept_permit {
      let dept_ids = get_auth_dept_ids().await?;
      let model_dept_ids = get_dept_ids(
        old_model.create_usr_id,
      ).await?;
      if !model_dept_ids.iter().any(|item| dept_ids.contains(item)) {
        return get_not_permit_err_fn().await;
      }
    }
    
    if !has_tenant_permit && has_role_permit {
      let role_ids = get_auth_role_ids().await?;
      let model_role_ids = get_role_ids(
        old_model.create_usr_id,
      ).await?;
      if !model_role_ids.iter().any(|item| role_ids.contains(item)) {
        return get_not_permit_err_fn().await;
      }
    }<#
    }
    #>
    
    let mut args = QueryArgs::new();<#
    if (hasIsDeleted) {
    #>
    
    let mut sql_fields = String::with_capacity(90);
    sql_fields.push_str("is_deleted=1,");<#
    if (hasDeleteUsrId || hasDeleteUsrIdLbl) {
    #>
    let mut usr_id = get_auth_id();
    let mut usr_lbl = String::from("");
    if usr_id.is_some() {
      let usr_model = find_by_id_usr(
        usr_id.unwrap(),
        options,
      ).await?;
      if let Some(usr_model) = usr_model {
        usr_lbl = usr_model.lbl;
      } else {
        usr_id = None;
      }
    }<#
    }
    #><#
    if (hasDeleteUsrId) {
    #>
    
    if !is_silent_mode && !is_creating && let Some(usr_id) = usr_id {
      sql_fields.push_str("delete_usr_id=?,");
      args.push(usr_id.into());
    }<#
    }
    #><#
    if (hasDeleteUsrIdLbl) {
    #>
    
    if !is_silent_mode && !is_creating {
      sql_fields.push_str("delete_usr_id_lbl=?,");
      args.push(usr_lbl.into());
    }<#
    }
    #><#
    if (hasDeleteTime) {
    #>
    
    if !is_silent_mode && !is_creating {
      sql_fields.push_str("delete_time=?,");
      args.push(get_now().into());
    }<#
    }
    #>
    
    if sql_fields.ends_with(',') {
      sql_fields.pop();
    }
    
    let sql = format!("update {table} set {sql_fields} where id=? limit 1");<#
    } else {
    #>
    
    let sql = format!("delete from {table} where id=? limit 1");<#
    }
    #>
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;<#
    if (opts?.isUseDynPageFields) {
    #>
    
    // 删除动态页面值<#
      if (hasIsDeleted) {
    #>
    {
      let mut args = QueryArgs::new();
      args.push(id.into());
      let sql = "update base_dyn_page_val set is_deleted=1 where ref_id=? and is_deleted=0".to_owned();
      execute(
        sql,
        args.into(),
        options,
      ).await?;
    }<#
      } else {
    #>
    {
      let mut args = QueryArgs::new();
      args.push(id.into());
      let sql = "delete from base_dyn_page_val where ref_id=?".to_owned();
      execute(
        sql,
        args.into(),
        options,
      ).await?;
    }<#
      }
    #><#
    }
    #><#
    if (opts.langTable && isUseI18n) {
    #>
    
    if server_i18n_enable {<#
      if (hasIsDeleted) {
      #>
      let sql = "update <#=opts.langTable.opts.table_name#> set is_deleted=1 where <#=table#>_id=?".to_owned();<#
      } else {
      #>
      let sql = "delete from <#=opts.langTable.opts.table_name#> where <#=table#>_id=?".to_owned();<#
      }
      #>
      let mut args = QueryArgs::new();
      args.push(id.into());
      execute(
        sql,
        args.into(),
        options,
      ).await?;
    }<#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      if (column.inlineMany2manyTab) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      const many2many_no_cascade_delete = foreignKey.many2many_no_cascade_delete;
      const many2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      if (!many2manySchema) {
        throw `many2many 中的表: ${ foreignKey.mod }_${ foreignKey.table } 不存在`;
        process.exit(1);
      }
    #>
    {
      let <#=column_name#> = old_model.<#=column_name#>.clone();
      if !<#=column_name#>.is_empty() {
        let mut args = QueryArgs::new();<#
        if (!many2many_no_cascade_delete) {
        #><#
        if (hasIsDeleted) {
        #>
        let mut sql = "update <#=mod#>_<#=many2many.table#> set is_deleted=1 where <#=many2many.column1#>=? and".to_owned();
        args.push(id.into());
        let arg = {
          let mut items = Vec::with_capacity(<#=column_name#>.len());
          for item in <#=column_name#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        };
        sql.push_str(" <#=many2many.column2#> in (");
        sql.push_str(&arg);
        sql.push(')');
        sql.push_str(" and is_deleted=0");
        let sql = sql;<#
        } else {
        #>
        let mut sql = "delete from <#=mod#>_<#=many2many.table#> where <#=many2many.column1#>=? and".to_owned();
        args.push(id.into());
        let arg = {
          let mut items = Vec::with_capacity(<#=column_name#>.len());
          for item in <#=column_name#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        };
        sql.push_str(" <#=many2many.column2#> in (");
        sql.push_str(&arg);
        sql.push(')');<#
        }
        #>
        let args: Vec<_> = args.into();
        execute(
          sql,
          args,
          options,
        ).await?;<#
        } else {
        #>
        let mut sql = "select count(id) as total from <#=mod#>_<#=many2many.table#> where <#=many2many.column1#>=? and".to_owned();
        args.push(id.into());
        let arg = {
          let mut items = Vec::with_capacity(<#=column_name#>.len());
          for item in <#=column_name#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        };
        sql.push_str(" <#=many2many.column2#> in (");
        sql.push_str(&arg);
        sql.push(')');
        sql.push_str(" and is_deleted=0");
        let args: Vec<_> = args.into();
        let res: Option<CountModel> = query_one(
          sql,
          args,
          options,
        ).await?;
        
        let total = res
          .map(|item| item.total)
          .unwrap_or_default();
        
        if total <= 0 {<#
          if (isUseI18n) {
          #>
          let err_msg = i18n_dao::ns(
            "请先删除关联数据".to_owned(),
            None,
          ).await?;<#
          } else {
          #>
          let err_msg = "请先删除关联数据";<#
          }
          #>
          return Err(eyre!(err_msg));
        }<#
        }
        #>
      }
    }<#
    }
    #><#
    for (const table_name of table_names) {
    const optTable = optTables[table_name];
    const hasIsDeleted = optTable.columns.some((column) => column.COLUMN_NAME === "is_deleted");
    for (const column of optTable.columns) {
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      if (column.inlineMany2manyTab) continue;
      const foreignKey = column.foreignKey;
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      if (foreignKey.mod !== mod || foreignKey.table !== table) continue;
      const many2many_no_cascade_delete = foreignKey.many2many_no_cascade_delete;
    #>
    {
      let mut args = QueryArgs::new();<#
      if (!many2many_no_cascade_delete) {
      #><#
      if (hasIsDeleted) {
      #>
      let sql = "update <#=mod#>_<#=many2many.table#> set is_deleted=1 where <#=many2many.column2#>=? and is_deleted=0".to_owned();
      args.push(id.into());<#
      } else {
      #>
      let sql = "delete from <#=mod#>_<#=many2many.table#> where <#=many2many.column2#>=? and is_deleted=0".to_owned();
      args.push(id.into());<#
      }
      #>
      let args: Vec<_> = args.into();
      execute(
        sql,
        args,
        options,
      ).await?;<#
      } else {
      #>
      let sql = "select count(id) as total from <#=mod#>_<#=many2many.table#> where <#=many2many.column2#>=? and is_deleted=0".to_owned();
      let args: Vec<_> = args.into();
      let res: Option<CountModel> = query_one(
        sql,
        args,
        options,
      ).await?;
        
      let total = res
        .map(|item| item.total)
        .unwrap_or_default();
      
      if total <= 0 {<#
        if (isUseI18n) {
        #>
        let err_msg = i18n_dao::ns(
          "请先删除关联数据".to_owned(),
          None,
        ).await?;<#
        } else {
        #>
        let err_msg = "请先删除关联数据";<#
        }
        #>
        return Err(eyre!(err_msg));
      }<#
      }
      #>
    }<#
    }
    #><#
    }
    #><#
    if (false && !hasIsDeleted) {
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      const isAtt = column.isAtt;
      const isImg = column.isImg;
      const isFluentEditor = column.isFluentEditor;
      if (!isAtt && !isImg && !isFluentEditor) continue;
    #>
    
    // <#=column_comment#>
    let res = crate::common::oss::oss_dao::delete_object(
      old_model.<#=column_name_rust#>.as_str(),
    ).await;
    if let Err(err) = res {
      info!(
        "{} {table}.{method}: 删除对象失败, <#=column_name#>: {}, err: {err}",
        get_req_id(),
        old_model.<#=column_name_rust#>,
      );
    }<#
    }
    #><#
    }
    #>
  }<#
  for (const inlineForeignTab of inlineForeignTabs) {
    const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
    if (!inlineForeignSchema) {
      throw new Error(`Inline foreign schema not found for ${inlineForeignTab.mod}_${inlineForeignTab.table}`);
    }
    const table = inlineForeignTab.table;
    const mod = inlineForeignTab.mod;
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const inline_column_name = inlineForeignTab.column_name;
    const hasIsDeleted = inlineForeignSchema.columns.some(col => col.COLUMN_NAME === "is_deleted");
  #>
  
  // <#=inlineForeignTab.label#>
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=inlineForeignTab.column#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 0.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  delete_by_ids_<#=table#>(
    <#=table#>_models.into_iter()
      .map(|item| item.id)
      .collect::<Vec<<#=Table_Up#>Id>>(),
    options,
  ).await?;<#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_comment = column.COLUMN_COMMENT;
    let is_nullable = column.IS_NULLABLE === "YES";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    let data_type = column.DATA_TYPE;
    const many2many = column.many2many;
    if (!many2many || !foreignKey) continue;
    if (!column.inlineMany2manyTab) continue;
    const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
    const table = many2many.table;
    const mod = many2many.mod;
    if (!inlineMany2manySchema) {
      throw `inlineMany2manyTab 中的表: ${ mod }_${ table } 不存在`;
      process.exit(1);
    }
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const hasIsDeleted = inlineMany2manySchema.columns.some(col => col.COLUMN_NAME === "is_deleted");
  #>
  
  // <#=column_comment#>
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=many2many.column1#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 1.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  force_delete_by_ids_<#=table#>(
    <#=table#>_models
      .into_iter()
      .map(|item| item.id)
      .collect::<Vec<_>>(),
    options,
  ).await?;
  
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=many2many.column1#>: ids.clone().into(),
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  delete_by_ids_<#=table#>(
    <#=table#>_models
      .into_iter()
      .map(|item| item.id)
      .collect::<Vec<_>>(),
    options,
  ).await?;<#
  }
  #><#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  if num > MAX_SAFE_INTEGER {
    return Err(eyre!("num: {} > MAX_SAFE_INTEGER", num));
  }
  
  Ok(num)
}<#
if (hasDefault) {
#>

// MARK: default_by_id_<#=table#>
/// 根据 id 设置默认<#=table_comment#>
pub async fn default_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_<#=table#>();
  let method = "default_by_id_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" id: {id:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_default=0 where is_default=1 and id!=?");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    execute(
      sql,
      args,
      options,
    ).await?;
  }
  
  let mut num = 0;
  
  let mut args = QueryArgs::new();
    
  let sql = format!("update {table} set is_default=1 where id=?");
  
  args.push(id.into());
  
  let args: Vec<_> = args.into();
  
  num += execute(
    sql,
    args,
    options,
  ).await?;<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  Ok(num)
}<#
}
#><#
if (hasEnabled) {
#>

// MARK: get_is_enabled_by_id_<#=table#>
/// 根据 id 查找<#=table_comment#>是否已启用
/// 记录不存在则返回 false
pub async fn get_is_enabled_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  options: Option<Options>,
) -> Result<bool> {
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let model = find_by_id_<#=table#>(
    id,
    options,
  ).await?;
  
  let is_enabled = {
    if let Some(model) = model {
      model.is_enabled == 1
    } else {
      false
    }
  };
  
  Ok(is_enabled)
}

// MARK: enable_by_ids_<#=table#>
/// 根据 ids 启用或者禁用<#=table_comment#>
pub async fn enable_by_ids_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  is_enabled: u8,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_<#=table#>();
  let method = "enable_by_ids_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    msg += &format!(" is_enabled: {is_enabled:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_enabled=? where id=? limit 1");
    
    args.push(is_enabled.into());
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
  }<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  Ok(num)
}<#
}
#><#
if (hasLocked) {
#>

// MARK: get_is_locked_by_id_<#=table#>
/// 根据 id 查找<#=table_comment#>是否已锁定
/// 已锁定的记录不能修改和删除
/// 记录不存在则返回 false
pub async fn get_is_locked_by_id_<#=table#>(
  id: <#=Table_Up#>Id,
  options: Option<Options>,
) -> Result<bool> {
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let model = find_by_id_<#=table#>(
    id,
    options,
  ).await?;
  
  let is_locked = {
    if let Some(model) = model {
      model.is_locked == 1
    } else {
      false
    }
  };
  
  Ok(is_locked)
}

// MARK: lock_by_ids_<#=table#>
/// 根据 ids 锁定或者解锁<#=table_comment#>
pub async fn lock_by_ids_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  is_locked: u8,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_<#=table#>();
  let method = "lock_by_ids_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    msg += &format!(" is_locked: {is_locked:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_locked=? where id=? limit 1");
    
    args.push(is_locked.into());
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;
  }<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  Ok(num)
}<#
}
#><#
if (hasIsDeleted) {
#>

// MARK: revert_by_ids_<#=table#>
/// 根据 ids 还原<#=table_comment#>
pub async fn revert_by_ids_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_<#=table#>();
  let method = "revert_by_ids_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());<#
  if (opts.langTable && isUseI18n) {
  #>
  let server_i18n_enable = get_server_i18n_enable();<#
  }
  #>
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut num = 0;
  for id in ids.clone() {
    let mut args = QueryArgs::new();
    
    let sql = format!("update {table} set is_deleted=0 where id=? limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    let mut old_model = find_one_<#=table#>(
      <#=tableUP#>Search {
        id: Some(id),
        is_deleted: Some(1),
        ..Default::default()
      }.into(),
      None,
      options,
    ).await?;
    
    if old_model.is_none() {
      old_model = find_by_id_<#=table#>(
        id,
        options,
      ).await?;
    }
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    {
      let mut input: <#=tableUP#>Input = old_model.clone().into();
      input.id = None;
      
      let models = find_by_unique_<#=table#>(
        input.into(),
        None,
        options,
      ).await?;
      
      let models: Vec<<#=tableUP#>Model> = models
        .into_iter()
        .filter(|item| 
          item.id != id
        )
        .collect();
      
      if !models.is_empty() {<#
        if (isUseI18n) {
        #>
        let table_comment = i18n_dao::ns(
          "<#=table_comment#>".to_owned(),
          None,
        ).await?;
        let map = HashMap::from([
          ("0".to_owned(), table_comment),
        ]);
        let err_msg = i18n_dao::ns(
          "{0} 重复".to_owned(),
          map.into(),
        ).await?;<#
        } else {
        #>
        let err_msg = "<#=table_comment#> 重复";<#
        }
        #>
        return Err(eyre!(err_msg));
      }
    }
    
    num += execute(
      sql,
      args,
      options,
    ).await?;<#
    if (opts?.isUseDynPageFields) {
    #>
    // 还原动态页面值
    {
      let mut args = QueryArgs::new();
      args.push(id.into());
      let sql = "update base_dyn_page_val set is_deleted=0 where ref_id=? and is_deleted=1".to_owned();
      execute(
        sql,
        args.into(),
        options,
      ).await?;
    }<#
    }
    #><#
    if (opts.langTable && isUseI18n) {
    #>
    
    if server_i18n_enable {
      let sql = "update <#=opts.langTable.opts.table_name#> set is_deleted=0 where <#=table#>_id=?".to_owned();
      let mut args = QueryArgs::new();
      args.push(id.into());
      execute(
        sql,
        args.into(),
        options,
      ).await?;
    }<#
    }
    #><#
    let has_many2many_no_cascade_delete_revert = false;
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      if (column.inlineMany2manyTab) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      const many2many_no_cascade_delete = foreignKey.many2many_no_cascade_delete;
      const many2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      if (!many2manySchema) {
        throw `many2many 中的表: ${ foreignKey.mod }_${ foreignKey.table } 不存在`;
        process.exit(1);
      }
      if (many2many_no_cascade_delete) continue;
      has_many2many_no_cascade_delete_revert = true;
    }
    #><#
    if (has_many2many_no_cascade_delete_revert) {
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      if (column.inlineMany2manyTab) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      const many2many_no_cascade_delete = foreignKey.many2many_no_cascade_delete;
      const many2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      if (!many2manySchema) {
        throw `many2many 中的表: ${ foreignKey.mod }_${ foreignKey.table } 不存在`;
        process.exit(1);
      }
      if (many2many_no_cascade_delete) continue;
    #>
    {
      let <#=column_name#> = old_model.<#=column_name#>.clone();
      if !<#=column_name#>.is_empty() {
        let mut args = QueryArgs::new();
        let mut sql = "update <#=mod#>_<#=many2many.table#> set is_deleted=0 where <#=many2many.column1#>=? and".to_owned();
        args.push(id.into());
        let arg = {
          let mut items = Vec::with_capacity(<#=column_name#>.len());
          for item in <#=column_name#> {
            args.push(item.into());
            items.push("?");
          }
          items.join(",")
        };
        sql.push_str(" <#=many2many.column2#> in (");
        sql.push_str(&arg);
        sql.push(')');
        sql.push_str(" and is_deleted=1");
        let sql = sql;
        let args: Vec<_> = args.into();
        execute(
          sql,
          args,
          options,
        ).await?;
      }
    }<#
    }
    #><#
    }
    #>
    
  }<#
  for (const inlineForeignTab of inlineForeignTabs) {
    const table = inlineForeignTab.table;
    const mod = inlineForeignTab.mod;
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const inline_column_name = inlineForeignTab.column_name;
    const inline_foreign_type = inlineForeignTab.foreign_type || "one2many";
    const inlineMany2manySchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
    if (!inlineMany2manySchema) {
      throw `inline many2many 中的表: ${ inlineForeignTab.mod }_${ inlineForeignTab.table } 不存在`;
      process.exit(1);
    }
    const hasIsDeleted = inlineMany2manySchema.columns.some(col => col.COLUMN_NAME === "is_deleted");
  #><#
    if (inline_foreign_type === "one2many") {
  #><#
    if (hasIsDeleted) {
  #>
  
  // <#=inlineForeignTab.label#>
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=inlineForeignTab.column#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 1.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  revert_by_ids_<#=table#>(
    <#=table#>_models
      .into_iter()
      .map(|item| item.id)
      .collect::<Vec<<#=Table_Up#>Id>>(),
    options,
  ).await?;<#
    }
  #><#
    } else if (inline_foreign_type === "one2one") {
  #><#
    if (hasIsDeleted) {
  #>
  
  // <#=inlineForeignTab.label#>
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=inlineForeignTab.column#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 1.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  revert_by_ids_<#=table#>(
    <#=table#>_models
      .into_iter()
      .take(1)
      .map(|item| item.id)
      .collect::<Vec<<#=Table_Up#>Id>>(),
    options,
  ).await?;<#
    }
  #><#
    }
  #><#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_comment = column.COLUMN_COMMENT;
    let is_nullable = column.IS_NULLABLE === "YES";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    let data_type = column.DATA_TYPE;
    const many2many = column.many2many;
    if (!many2many || !foreignKey) continue;
    if (!column.inlineMany2manyTab) continue;
    const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
    const table = many2many.table;
    const mod = many2many.mod;
    if (!inlineMany2manySchema) {
      throw `inlineMany2manyTab 中的表: ${ mod }_${ table } 不存在`;
      process.exit(1);
    }
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const hasIsDeleted = inlineMany2manySchema.columns.some(col => col.COLUMN_NAME === "is_deleted");
  #><#
  if (hasIsDeleted) {
  #>
  
  // <#=column_comment#>
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=many2many.column1#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 1.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  revert_by_ids_<#=table#>(
    <#=table#>_models
      .into_iter()
      .map(|item| item.id)
      .collect::<Vec<_>>(),
    options,
  ).await?;<#
  }
  #><#
  }
  #><#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  Ok(num)
}<#
}
#><#
if (hasIsDeleted) {
#>

// MARK: force_delete_by_ids_<#=table#>
/// 根据 ids 彻底删除<#=table_comment#>
#[allow(unused_variables)]
pub async fn force_delete_by_ids_<#=table#>(
  ids: Vec<<#=Table_Up#>Id>,
  options: Option<Options>,
) -> Result<u64> {
  
  let table = get_table_name_<#=table#>();
  let method = "force_delete_by_ids_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  let is_silent_mode = get_is_silent_mode(options.as_ref());<#
  if (opts.langTable && isUseI18n) {
  #>
  let server_i18n_enable = get_server_i18n_enable();<#
  }
  #>
  
  if is_debug {
    let mut msg = format!("{table}.{method}:");
    msg += &format!(" ids: {ids:?}");
    if let Some(options) = &options {
      msg += &format!(" options: {options:?}");
    }
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  if ids.is_empty() {
    return Ok(0);
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);<#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  let mut num = 0;
  for id in ids.clone() {
    
    let old_model = find_one_<#=table#>(
      Some(<#=tableUP#>Search {
        id: Some(id),<#
        if (hasIsDeleted) {
        #>
        is_deleted: Some(1),<#
        }
        #>
        ..Default::default()
      }),
      None,
      options,
    ).await?;
    
    let old_model = match old_model {
      Some(model) => model,
      None => continue,
    };
    
    if !is_silent_mode {
      info!(
        "{} {}.{}: {}",
        get_req_id(),
        table,
        method,
        serde_json::to_string(&old_model)?,
      );
    }
    
    let mut args = QueryArgs::new();
    
    let sql = format!("delete from {table} where id=?<#
    if (hasIsDeleted) {
    #> and is_deleted=1<#
    }
    #> limit 1");
    
    args.push(id.into());
    
    let args: Vec<_> = args.into();
    
    num += execute(
      sql,
      args,
      options,
    ).await?;<#
    if (opts?.isUseDynPageFields) {
    #>
    // 彻底删除动态页面值
    {
      let mut args = QueryArgs::new();
      args.push(id.into());
      let sql = "delete from base_dyn_page_val where ref_id=?".to_owned();
      execute(
        sql,
        args.into(),
        options,
      ).await?;
    }<#
    }
    #><#
    if (opts.langTable && isUseI18n) {
    #>
    
    if server_i18n_enable {
      let sql = "delete from <#=opts.langTable.opts.table_name#> where <#=table#>_id=?".to_owned();
      let mut args = QueryArgs::new();
      args.push(id.into());
      execute(
        sql,
        args.into(),
        options,
      ).await?;
    }<#
    }
    #><#
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      if (column.inlineMany2manyTab) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      const foreignKey = column.foreignKey;
      const foreignTable = foreignKey && foreignKey.table;
      const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
      const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
        return item.substring(0, 1).toUpperCase() + item.substring(1);
      }).join("");
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      const many2many_no_cascade_delete = foreignKey.many2many_no_cascade_delete;
      const many2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
      if (!many2manySchema) {
        throw `many2many 中的表: ${ foreignKey.mod }_${ foreignKey.table } 不存在`;
        process.exit(1);
      }
    #>
    {
      let <#=column_name#> = old_model.<#=column_name#>.clone();
      if !<#=column_name#>.is_empty() {
        let mut args = QueryArgs::new();
        let mut sql = "delete from <#=mod#>_<#=many2many.table#> where <#=many2many.column1#>=? and".to_owned();
        args.push(id.into());
        let mut items = Vec::with_capacity(<#=column_name#>.len());
        for item in <#=column_name#> {
          items.push("?");
          args.push(item.clone().into());
        }
        sql.push_str(" <#=many2many.column2#> in (");
        sql.push_str(&items.join(","));
        sql.push(')');
        let args: Vec<_> = args.into();
        execute(
          sql,
          args,
          options,
        ).await?;
      }
    }<#
    }
    #><#
    for (const table_name of table_names) {
    const optTable = optTables[table_name];
    const hasIsDeleted = optTable.columns.some((column) => column.COLUMN_NAME === "is_deleted");
    for (const column of optTable.columns) {
      if (column.inlineMany2manyTab) continue;
      const foreignKey = column.foreignKey;
      const many2many = column.many2many;
      if (!many2many || !foreignKey) continue;
      if (foreignKey.mod !== mod || foreignKey.table !== table) continue;
      const many2many_no_cascade_delete = foreignKey.many2many_no_cascade_delete;
    #>
    {
      let mut args = QueryArgs::new();
      let sql = "delete from <#=mod#>_<#=many2many.table#> where <#=many2many.column2#>=?".to_owned();
      args.push(id.into());
      let args: Vec<_> = args.into();
      execute(
        sql,
        args,
        options,
      ).await?;
    }<#
    }
    #><#
    }
    #><#
    if (false) {
    for (let i = 0; i < columns.length; i++) {
      const column = columns[i];
      if (column.ignoreCodegen) continue;
      if (column.isVirtual) continue;
      const column_name = column.COLUMN_NAME;
      const column_comment = column.COLUMN_COMMENT;
      const isAtt = column.isAtt;
      const isImg = column.isImg;
      const isFluentEditor = column.isFluentEditor;
      if (!isAtt && !isImg && !isFluentEditor) continue;
    #>
    
    // <#=column_comment#>
    crate::common::oss::oss_dao::delete_object(
      old_model.<#=column_name#>.as_str(),
    ).await?;<#
    }
    #><#
    }
    #>
  }<#
  for (const inlineForeignTab of inlineForeignTabs) {
    const table = inlineForeignTab.table;
    const mod = inlineForeignTab.mod;
    const inlineForeignSchema = optTables[inlineForeignTab.mod + "_" + inlineForeignTab.table];
    if (!inlineForeignSchema) {
      throw new Error(`Inline foreign schema not found for ${inlineForeignTab.mod}_${inlineForeignTab.table}`);
    }
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const inline_column_name = inlineForeignTab.column_name;
    const hasIsDeleted = inlineForeignSchema.columns.some(col => col.COLUMN_NAME === "is_deleted");
  #><#
  if (hasIsDeleted) {
  #>
  
  // <#=inlineForeignTab.label#>
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=inlineForeignTab.column#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 0.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  force_delete_by_ids_<#=table#>(
    <#=table#>_models.into_iter()
      .map(|item| item.id)
      .collect::<Vec<<#=Table_Up#>Id>>(),
    options,
  ).await?;<#
  }
  #><#
  }
  #><#
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    if (column.isVirtual) continue;
    const column_name = column.COLUMN_NAME;
    const column_comment = column.COLUMN_COMMENT;
    let is_nullable = column.IS_NULLABLE === "YES";
    const foreignKey = column.foreignKey;
    const foreignTable = foreignKey && foreignKey.table;
    const foreignTableUp = foreignTable && foreignTable.substring(0, 1).toUpperCase()+foreignTable.substring(1);
    const foreignTable_Up = foreignTableUp && foreignTableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    let data_type = column.DATA_TYPE;
    const many2many = column.many2many;
    if (!many2many || !foreignKey) continue;
    if (!column.inlineMany2manyTab) continue;
    const inlineMany2manySchema = optTables[foreignKey.mod + "_" + foreignKey.table];
    const table = many2many.table;
    const mod = many2many.mod;
    if (!inlineMany2manySchema) {
      throw `inlineMany2manyTab 中的表: ${ mod }_${ table } 不存在`;
      process.exit(1);
    }
    const tableUp = table.substring(0, 1).toUpperCase()+table.substring(1);
    const Table_Up = tableUp.split("_").map(function(item) {
      return item.substring(0, 1).toUpperCase() + item.substring(1);
    }).join("");
    const hasIsDeleted = inlineMany2manySchema.columns.some(col => col.COLUMN_NAME === "is_deleted");
  #>
  // <#=column_comment#>
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=many2many.column1#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 0.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  delete_by_ids_<#=table#>(
    <#=table#>_models
      .into_iter()
      .map(|item| item.id)
      .collect::<Vec<_>>(),
    options,
  ).await?;<#
  if (hasIsDeleted) {
  #>
  
  let <#=table#>_models = find_all_<#=table#>(
    <#=Table_Up#>Search {
      <#=many2many.column1#>: ids.clone().into(),<#
      if (hasIsDeleted) {
      #>
      is_deleted: 1.into(),<#
      }
      #>
      ..Default::default()
    }.into(),
    None,
    None,
    options,
  ).await?;
  
  force_delete_by_ids_<#=table#>(
    <#=table#>_models
      .into_iter()
      .map(|item| item.id)
      .collect::<Vec<_>>(),
    options,
  ).await?;<#
  }
  #><#
  }
  #><#
  if (cache) {
  #>
  
  del_cache_<#=table#>().await?;<#
  }
  #>
  
  Ok(num)
}<#
}
#><#
if (hasSummary) {
#>

// MARK: find_summary_<#=table#>
pub async fn find_summary_<#=table#>(
  search: Option<<#=Table_Up#>Search>,
  options: Option<Options>,
) -> Result<<#=tableUP#>Summary> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_summary_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let msg = format!("{table}.{method}:");
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut args = QueryArgs::new();<#
  const findSummaryColumns = [ ];
  for (let i = 0; i < columns.length; i++) {
    const column = columns[i];
    if (column.ignoreCodegen) continue;
    const column_name = column.COLUMN_NAME;
    if (column_name === "id") continue;
    if (column.showSummary) {
      findSummaryColumns.push(column);
    }
  }
  #>
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())<#=fromQueryIsAsync ? ".await" : ""#>?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())<#=whereQueryIsAsync ? ".await" : ""#>?;
  
  let sql = format!(r#"select <#=findSummaryColumns.map(function(column) { return "sum(s." + column.COLUMN_NAME + ") as " + mysqlKeyEscape(column.COLUMN_NAME); }).join(", ")#>
  from (select distinct t.id<#=findSummaryColumns.map(function(column) { return ",t." + column.COLUMN_NAME; }).join("")#> from {from_query} where {where_query}) as s"#);
  
  let args: Vec<_> = args.into();<#
  if (cache) {
  #>
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let summary = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: <#=tableUP#>Summary;
      let res = serde_json::from_str::<<#=tableUP#>Summary>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = <#=tableUP#>Summary::default();
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let summary: <#=tableUP#>Summary = if let Some(summary) = summary {
    summary
  } else {
    let summary = query_one::<<#=tableUP#>Summary>(
      sql,
      args,
      options,
    ).await?.unwrap_or_default();
    if cache_enabled {
      let str = serde_json::to_string(&summary)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    summary
  };<#
  } else {
  #>
  
  let summary = query_one::<<#=tableUP#>Summary>(
    sql,
    args,
    options,
  ).await?.unwrap_or_default();<#
  }
  #>
  
  Ok(summary)
}<#
}
#><#
if (hasOrderBy) {
#>

// MARK: find_last_order_by_<#=table#>
/// 查找 <#=table_comment#> order_by 字段的最大值
pub async fn find_last_order_by_<#=table#>(
  search: Option<<#=tableUP#>Search>,
  options: Option<Options>,
) -> Result<u32> {
  
  let table = get_table_name_<#=table#>();
  let method = "find_last_order_by_<#=table#>";
  
  let is_debug = get_is_debug(options.as_ref());
  
  if is_debug {
    let msg = format!("{table}.{method}:");
    info!(
      "{req_id} {msg}",
      req_id = get_req_id(),
    );
  }
  
  let options = Options::from(options)
    .set_is_debug(Some(false));
  let options = Some(options);
  
  let mut args = QueryArgs::new();
  
  let from_query = get_from_query(&mut args, search.as_ref(), options.as_ref())<#=fromQueryIsAsync ? ".await" : ""#>?;
  let where_query = get_where_query(&mut args, search.as_ref(), options.as_ref())<#=whereQueryIsAsync ? ".await" : ""#>?;
  
  let sql = format!(r#"select f.order_by from (select t.order_by
  from {from_query} where {where_query} group by t.id order by t.order_by desc limit 1) f"#);
  
  let args: Vec<_> = args.into();<#
  if (cache) {
  #>
  
  let cache_enabled = cache_dao::get_cache_enabled();
  
  let (
    cache_key1,
    cache_key2,
  ) = if cache_enabled {
    (
      format!("dao.sql.{table}"),
      crate::common::util::string::hash(serde_json::json!([ &sql, args ]).to_string().as_bytes()),
    )
  } else {
    (
      String::new(),
      String::new(),
    )
  };
  
  let order_by = if cache_enabled {
    let str = cache_dao::get_cache(&cache_key1, &cache_key2).await?;
    if let Some(str) = str {
      let res2: u32;
      let res = serde_json::from_str::<u32>(&str);
      if let Ok(res) = res {
        res2 = res;
      } else {
        res2 = 0;
        cache_dao::del_cache(&cache_key1).await?;
      }
      Some(res2)
    } else {
      None
    }
  } else {
    None
  };
  
  let order_by: u32 = if let Some(order_by) = order_by {
    order_by
  } else {
    let model = query_one::<OrderByModel>(
      sql,
      args,
      options,
    ).await?;
    let order_by = {
      if let Some(model) = model {
        model.order_by
      } else {
        0
      }
    };
    if cache_enabled {
      let str = serde_json::to_string(&order_by)?;
      cache_dao::set_cache(&cache_key1, &cache_key2, &str).await?;
    }
    order_by
  };<#
  } else {
  #>
  
  let model = query_one::<OrderByModel>(
    sql,
    args,
    options,
  ).await?;
  
  let order_by = {
    if let Some(model) = model {
      model.order_by
    } else {
      0
    }
  };<#
  }
  #>
  
  Ok(order_by)
}<#
}
#><#
if (hasEnabled) {
#>

// MARK: validate_is_enabled_<#=table#>
/// 校验<#=table_comment#>是否启用
#[allow(dead_code)]
pub async fn validate_is_enabled_<#=table#>(
  model: &<#=tableUP#>Model,
) -> Result<()> {
  if model.is_enabled == 0 {<#
    if (isUseI18n) {
    #>
    let table_comment = i18n_dao::ns(
      String::from("<#=table_comment#>"),
      None,
    ).await?;
    let msg1 = i18n_dao::ns(
      String::from("已禁用"),
      None,
    ).await?;
    let err_msg = format!("{table_comment}{msg1}");<#
    } else {
    #>
    let err_msg = String::from("<#=table_comment#>已禁用");<#
    }
    #>
    return Err(eyre!(err_msg));
  }
  Ok(())
}<#
}
#>

// MARK: validate_option_<#=table#>
/// 校验<#=table_comment#>是否存在
#[allow(dead_code)]
pub async fn validate_option_<#=table#>(
  model: Option<<#=tableUP#>Model>,
) -> Result<<#=tableUP#>Model> {
  
  let model = match model {
    Some(model) => model,
    None => {<#
      if (isUseI18n) {
      #>
      let table_comment = i18n_dao::ns(
        String::from("<#=table_comment#>"),
        None,
      ).await?;
      let msg1 = i18n_dao::ns(
        String::from("不存在"),
        None,
      ).await?;
      let err_msg = format!("{table_comment}{msg1}");<#
      } else {
      #>
      let err_msg = String::from("<#=table_comment#>不存在");<#
      }
      #>
      error!(
        "{req_id} {err_msg}",
        req_id = get_req_id(),
      );
      return Err(eyre!(
        ServiceException {
          message: err_msg,
          trace: true,
          ..Default::default()
        },
      ));
    },
  };
  
  Ok(model)
}<#

// ---------- 校验(validate_xxx): 同步函数, 函数体内不允许出现 .await ----------
// 字符串类型: 用 chars_max_length / chars_min_length 校验
const validateStringDataTypes = [ "varchar", "char", "text", "tinytext", "mediumtext", "longtext", "enum", "set" ];
// 整数类型: 用 maximum / minimum / multiple_of 校验
const validateIntDataTypes = [ "int", "integer", "tinyint", "smallint", "mediumint", "bigint" ];
// 小数类型: 只支持 maximum / minimum(multiple_of 不支持 Decimal)
const validateDecimalDataTypes = [ "decimal", "numeric" ];
// 必填校验排除的系统字段和自动维护字段
const validateRequiredSkipColumnNames = [
  "id",
  "org_id",
  "tenant_id",
  "is_sys",
  "is_deleted",
  "is_hidden",
  "is_locked",
  "is_enabled",
  "order_by",
  "version",
  "create_usr_id",
  "update_usr_id",
  "create_time",
  "update_time",
];
// 新增时需要校验必填的字段
const validateRequiredColumns = columns.filter(function(column) {
  if (column.ignoreCodegen) return false;
  if (column.onlyCodegenDeno && !column.onlyCodegenDenoButApi) return false;
  if (validateRequiredSkipColumnNames.includes(column.COLUMN_NAME)) return false;
  if (column.COLUMN_NAME.startsWith("is_")) return false;
  if (column.isPassword) return false;
  if (column.require !== true) return false;
  if (column.noAdd) return false;
  if (column.noDetail) return false;
  if (column.readonly) return false;
  if (column.isVirtual) return false;
  return true;
});
// rust 字符串字面量
const validateRustStr = function(str) {
  return "\"" + String(str)
    .replace(/\\/g, "\\\\")
    .replace(/"/g, "\\\"")
    .replace(/\r/g, "\\r")
    .replace(/\n/g, "\\n")
    .replace(/\t/g, "\\t") + "\"";
};
// 是否生成了 <字段>_lbl 字段
const validateHasColumnLbl = function(column) {
  if (column.modelLabel) return true;
  if (column.dict || column.dictbiz) return true;
  if ([ "date", "datetime" ].includes(column.DATA_TYPE)) return true;
  if (column.foreignKey && column.foreignKey.lbl) return true;
  return false;
};
// 必填判空表达式: 空字符串/空数组/空id 都视为未填写
const validateRequiredEmptyExpr = function(column) {
  const column_name = column.COLUMN_NAME;
  const column_name_rust = rustKeyEscape(column_name);
  const foreignKey = column.foreignKey;
  if (foreignKey && foreignKey.multiple) {
    if (!validateHasColumnLbl(column)) {
      return `input.${ column_name_rust }.as_ref().filter(|v| !v.is_empty()).is_none()`;
    }
    return `input.${ column_name_rust }.as_ref().filter(|v| !v.is_empty()).is_none() && input.${ column_name }_lbl.as_ref().filter(|v| !v.is_empty()).is_none()`;
  }
  if (column_name === "id" || foreignKey) {
    return `input.${ column_name_rust }.filter(|v| !v.is_empty()).is_none()`;
  }
  if (column.dict || column.dictbiz) {
    return `input.${ column_name_rust }.is_none()`;
  }
  if (validateStringDataTypes.includes(column.DATA_TYPE)) {
    return `input.${ column_name_rust }.as_ref().filter(|s| !s.is_empty()).is_none()`;
  }
  return `input.${ column_name_rust }.is_none()`;
};
// 数值字面量(decimal 需要转成 Decimal)
const validateNumberLiteral = function(column, num) {
  if (validateDecimalDataTypes.includes(column.DATA_TYPE)) {
    return `rust_decimal::Decimal::from(${ String(num) })`;
  }
  return String(num);
};
// 用到的校验器
const validateUsedValidators = new Set();
const validateBodyLines = [ ];
const validatePushLines = function(lines) {
  validateBodyLines.push("  ");
  for (let i = 0; i < lines.length; i++) {
    validateBodyLines.push(lines[i]);
  }
};
// 新增时校验必填
if (validateRequiredColumns.length > 0) {
  validateUsedValidators.add("required");
  validateBodyLines.push("  // 新增时校验必填");
  validateBodyLines.push("  if mode == ValidateMode::Create {");
  for (let i = 0; i < validateRequiredColumns.length; i++) {
    const column = validateRequiredColumns[i];
    const column_comment = column.COLUMN_COMMENT || "";
    validatePushLines([
      "    // " + column_comment,
      "    required(",
      "      " + validateRequiredEmptyExpr(column) + ",",
      "      " + validateRustStr(column_comment) + ",",
      "    )?;",
    ]);
  }
  validateBodyLines.push("  }");
}
// 按字段生成校验
for (let i = 0; i < columns.length; i++) {
  const column = columns[i];
  if (column.ignoreCodegen) continue;
  if (column.onlyCodegenDeno && !column.onlyCodegenDenoButApi) continue;
  if (column.isVirtual) continue;
  if (column.isPassword) continue;
  const column_name = column.COLUMN_NAME;
  if ([ "is_sys", "is_deleted", "tenant_id" ].includes(column_name)) continue;
  const column_name_rust = rustKeyEscape(column_name);
  const data_type = column.DATA_TYPE;
  const column_comment = column.COLUMN_COMMENT || "";
  const label = validateRustStr(column_comment);
  const foreignKey = column.foreignKey;
  const validators = column.validators || [ ];
  if (validators.length === 0) continue;
  // id 的长度由 Id 类型(scalar 解析)保证, 外键单值同理, 不再校验 chars_*
  if (column_name === "id" || (foreignKey && !foreignKey.multiple)) continue;
  if (foreignKey && foreignKey.multiple) {
    const has_column_lbl = validateHasColumnLbl(column);
    for (let j = 0; j < validators.length; j++) {
      const validator = validators[j];
      if (validator.max_items != null) {
        validateUsedValidators.add("max_items");
        const lines = [
          "  // " + column_comment,
          "  max_items(",
          "    input." + column_name_rust + ".as_ref(),",
          "    " + String(validator.max_items) + ",",
          "    " + label + ",",
          "  )?;",
        ];
        if (has_column_lbl) {
          lines.push("  max_items(");
          lines.push("    input." + column_name + "_lbl.as_ref(),");
          lines.push("    " + String(validator.max_items) + ",");
          lines.push("    " + label + ",");
          lines.push("  )?;");
        }
        validatePushLines(lines);
      }
      if (validator.min_items != null) {
        validateUsedValidators.add("min_items");
        const lines = [
          "  // " + column_comment,
          "  min_items(",
          "    input." + column_name_rust + ".as_ref(),",
          "    " + String(validator.min_items) + ",",
          "    " + label + ",",
          "  )?;",
        ];
        if (has_column_lbl) {
          lines.push("  min_items(");
          lines.push("    input." + column_name + "_lbl.as_ref(),");
          lines.push("    " + String(validator.min_items) + ",");
          lines.push("    " + label + ",");
          lines.push("  )?;");
        }
        validatePushLines(lines);
      }
    }
    continue;
  }
  for (let j = 0; j < validators.length; j++) {
    const validator = validators[j];
    if (validator.maximum != null && (validateIntDataTypes.includes(data_type) || validateDecimalDataTypes.includes(data_type))) {
      validateUsedValidators.add("maximum");
      validatePushLines([
        "  // " + column_comment,
        "  maximum(",
        "    input." + column_name_rust + ",",
        "    " + validateNumberLiteral(column, validator.maximum) + ",",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.minimum != null && (validateIntDataTypes.includes(data_type) || validateDecimalDataTypes.includes(data_type))) {
      validateUsedValidators.add("minimum");
      validatePushLines([
        "  // " + column_comment,
        "  minimum(",
        "    input." + column_name_rust + ",",
        "    " + validateNumberLiteral(column, validator.minimum) + ",",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.multiple_of != null && validateIntDataTypes.includes(data_type)) {
      validateUsedValidators.add("multiple_of");
      validatePushLines([
        "  // " + column_comment,
        "  multiple_of(",
        "    input." + column_name_rust + ",",
        "    " + String(validator.multiple_of) + ",",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.chars_max_length != null && validateStringDataTypes.includes(data_type)) {
      validateUsedValidators.add("chars_max_length");
      validatePushLines([
        "  // " + column_comment,
        "  chars_max_length(",
        "    input." + column_name_rust + ".clone(),",
        "    " + String(validator.chars_max_length) + ",",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.chars_min_length != null && validateStringDataTypes.includes(data_type)) {
      validateUsedValidators.add("chars_min_length");
      validatePushLines([
        "  // " + column_comment,
        "  chars_min_length(",
        "    input." + column_name_rust + ".clone(),",
        "    " + String(validator.chars_min_length) + ",",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.regex != null && validateStringDataTypes.includes(data_type)) {
      validateUsedValidators.add("regex");
      validatePushLines([
        "  // " + column_comment,
        "  regex(",
        "    input." + column_name_rust + ".clone(),",
        "    " + validateRustStr(validator.regex) + ",",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.email != null && validateStringDataTypes.includes(data_type)) {
      validateUsedValidators.add("email");
      validatePushLines([
        "  // " + column_comment,
        "  email(",
        "    input." + column_name_rust + ".clone(),",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.url != null && validateStringDataTypes.includes(data_type)) {
      validateUsedValidators.add("url");
      validatePushLines([
        "  // " + column_comment,
        "  url(",
        "    input." + column_name_rust + ".clone(),",
        "    " + label + ",",
        "  )?;",
      ]);
    }
    if (validator.ip != null && validateStringDataTypes.includes(data_type)) {
      validateUsedValidators.add("ip");
      validatePushLines([
        "  // " + column_comment,
        "  ip(",
        "    input." + column_name_rust + ".clone(),",
        "    " + label + ",",
        "  )?;",
      ]);
    }
  }
}
const validateImportLines = [
  "required",
  "max_items",
  "min_items",
  "maximum",
  "minimum",
  "multiple_of",
  "chars_max_length",
  "chars_min_length",
  "regex",
  "email",
  "url",
  "ip",
].filter(function(name) {
  return validateUsedValidators.has(name);
}).map(function(name) {
  return "  use crate::common::validators::" + name + "::" + name + ";";
}).join("\n");
const validateSections = [ ];
if (validateImportLines) {
  validateSections.push(validateImportLines);
}
if (validateBodyLines.length > 0) {
  // 去掉首行的空行, 空行由分节时的分隔行提供
  validateSections.push(validateBodyLines.join("\n").replace(/^ {2}\n/, ""));
}
validateSections.push("  Ok(())");
const validateFnBody = validateSections.join("\n  \n");
#>

// MARK: validate_<#=table#>
/// 校验<#=table_comment#>增加和修改时的输入
/// 注意: 必须保持同步函数(不要加 async), 函数体内不允许出现 .await
/// 需要异步资源的提示文案(i18n 翻译/动态页面字段)请在 service 层处理
#[allow(unused_variables, unused_imports, dead_code)]
pub fn validate_<#=table#>(
  input: &<#=tableUP#>Input,
  mode: ValidateMode,
) -> Result<()> {
  
<#=validateFnBody#>
}
