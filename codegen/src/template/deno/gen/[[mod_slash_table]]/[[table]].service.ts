<#
const hasOrderBy = columns.some((column) => column.COLUMN_NAME === 'order_by');
const hasLocked = columns.some((column) => column.COLUMN_NAME === "is_locked");
const hasEnabled = columns.some((column) => column.COLUMN_NAME === "is_enabled");
const hasDefault = columns.some((column) => column.COLUMN_NAME === "is_default");
const hasIsSys = columns.some((column) => column.COLUMN_NAME === "is_sys");
const hasIsHidden = columns.some((column) => column.COLUMN_NAME === "is_hidden");
const hasIsDeleted = columns.some((column) => column.COLUMN_NAME === "is_deleted");
let Table_Up = tableUp.split("_").map(function(item) {
  return item.substring(0, 1).toUpperCase() + item.substring(1);
}).join("");
let modelName = "";
let fieldCommentName = "";
let inputName = "";
let searchName = "";
if (/^[A-Za-z]+$/.test(Table_Up.charAt(Table_Up.length - 1))
  && !/^[A-Za-z]+$/.test(Table_Up.charAt(Table_Up.length - 2))
) {
  modelName = Table_Up + "Model";
  fieldCommentName = Table_Up + "FieldComment";
  inputName = Table_Up + "Input";
  searchName = Table_Up + "Search";
} else {
  modelName = Table_Up + "Model";
  fieldCommentName = Table_Up + "FieldComment";
  inputName = Table_Up + "Input";
  searchName = Table_Up + "Search";
}

// 审核
const hasAudit = !!opts?.audit;
let hasReviewed = false;
let auditColumn = "";
let auditMod = "";
let auditTable = "";
let auditModelLabel = "";
let auditTableIdColumn = undefined;
let auditTableSchema = undefined;
if (hasAudit) {
  auditColumn = opts.audit.column;
  auditMod = opts.audit.auditMod;
  auditTable = opts.audit.auditTable;
  // 是否有复核
  hasReviewed = opts?.audit?.hasReviewed;
}
const auditColumnUp = auditColumn.substring(0,1).toUpperCase() + auditColumn.substring(1);
const auditTableUp = auditTable.substring(0, 1).toUpperCase()+auditTable.substring(1);
const auditTable_Up = auditTableUp.split("_").map(function(item) {
  return item.substring(0, 1).toUpperCase() + item.substring(1);
}).join("");
if (hasAudit) {
  auditTableSchema = opts?.audit?.auditTableSchema;
  auditTableIdColumn = auditTableSchema.columns.find(item => item.COLUMN_NAME === `${ table }_id`);
  if (!auditTableIdColumn) {
    throw new Error(`${ auditMod }_${ auditTable }: ${ auditTable }_id 字段不存在`);
  }
  auditModelLabel = auditTableIdColumn.modelLabel;
}

#><#
const hasSummary = columns.some((column) => column.showSummary);
#>import {
  UniqueType,
} from "/gen/types.ts";

import type {
  PageInput,
  SortInput,
} from "/gen/types.ts";<#
if (hasAudit) {
#>

import {
  reqDate,
} from "/lib/context.ts";<#
}
#><#
if (hasLocked || hasIsSys) {
#><#
if (isUseI18n) {
#>

import {
  ns,
} from "/src/base/i18n/i18n.ts";<#
}
#><#
}
#><#
if (
  (opts.filterDataByCreateUsr || hasOrgId) ||
  hasAudit
) {
#>

import {
  get_usr_id,<#
  if (hasOrgId) {
  #>
  get_org_id,<#
  }
  #>
} from "/lib/auth/auth.dao.ts";

import {
  findByIdOkUsr,
} from "/gen/base/usr/usr.dao.ts";<#
}
#><#
if (hasSummary) {
#>

import {
  <#=Table_Up#>Summary,
} from "/gen/types.ts";<#
}
#><#
if (mod === "base" && table === "i18n") {
#>
  
import {
  update_i18n_version,
} from "/src/base/options/options.dao.ts";<#
}
#><#
if (mod === "base" && table === "usr") {
#>

import {
  syncUsrLblByUsrId,
} from "./usr_sync.dao.ts";<#
}
#><#
if (
  (hasAudit && auditTable_Up) ||
  opts.filterDataByCreateUsr
) {
#>

import {
  isAdmin,
} from "/src/base/usr/usr.dao.ts";<#
}
#><#
if (hasAudit && opts?.audit?.sendAuditMessage) {
#>

import {
  getPagePath<#=Table_Up#>,
} from "./<#=table#>.model.ts";

import {
  getAuditReceiverUsrIds,
} from "/src/base/permit/permit.service.ts";

import {
  sendMessage,
} from "/src/base/message/message.service.ts";<#
}
#><#
if (hasAudit && auditTable_Up) {
#>

import {
  findAll as findAll<#=auditTable_Up#>,
  create as create<#=auditTable_Up#>,
  deleteByIds as deleteByIds<#=auditTable_Up#>,<#
  if (hasIsDeleted) {
  #>
  revertByIds as revertByIds<#=auditTable_Up#>,
  forceDeleteByIds as forceDeleteByIds<#=auditTable_Up#>,<#
  }
  #>
} from "/gen/<#=auditMod#>/<#=auditTable#>/<#=auditTable#>.dao.ts";

import {
  <#=Table_Up#><#=auditColumnUp#>,
  <#=auditTable_Up#>Audit,
} from "/gen/types.ts"<#
}
#><#
if (hasAudit) {
#>

import dayjs from "dayjs";<#
}
#>

import * as <#=table#>Dao from "./<#=table#>.dao.ts";

async function setSearchQuery(<#
  if (opts.filterDataByCreateUsr || hasOrgId || hasIsHidden || hasAudit) {
  #>
  search: <#=searchName#>,<#
  } else {
  #>
  _search: <#=searchName#>,<#
  }
  #>
) {<#
  if (hasIsHidden) {
  #>
  if (search.is_hidden == null) {
    search.is_hidden = [ 0 ];
  }<#
  }
  #><#
  if (opts.filterDataByCreateUsr || hasOrgId || hasAudit) {
  #>
  
  const usr_id = search.auth_usr_id || await get_usr_id(false);<#
  if (hasOrgId) {
  #>
  const org_id = await get_org_id();
  const usr_model = await findByIdOkUsr(usr_id);
  const org_ids: OrgId[] = [ ];
  if (!search.auth_usr_id && org_id) {
    org_ids.push(org_id);
  } else {
    org_ids.push(...usr_model.org_ids);
    org_ids.push("" as OrgId);
  }<#
  }
  #><#
  }
  #><#
  if (opts.filterDataByCreateUsr) {
  #>
  
  if (!await isAdmin(usr_id)) {
    search.create_usr_id = [ usr_id ];
  }<#
  } else if (hasOrgId) {
  #>
  
  search.org_id = org_ids;<#
  }
  #>
  
}<#
if (hasAudit) {
#>

function getReverse<#=auditColumnUp#>Status(
  audit: <#=Table_Up#><#=auditColumnUp#>,
): [<#=Table_Up#><#=auditColumnUp#>, <#=auditTable_Up#>Audit] {<#
  if (hasReviewed) {
  #>
  switch (audit) {
    case <#=Table_Up#><#=auditColumnUp#>.Reviewed:
      return [<#=Table_Up#><#=auditColumnUp#>.Audited, <#=auditTable_Up#>Audit.Audited];
    case <#=Table_Up#><#=auditColumnUp#>.Audited:
      return [<#=Table_Up#><#=auditColumnUp#>.Unaudited, <#=auditTable_Up#>Audit.Unaudited];
    case <#=Table_Up#><#=auditColumnUp#>.Unaudited:
      return [<#=Table_Up#><#=auditColumnUp#>.Unsubmited, <#=auditTable_Up#>Audit.Unsubmited];
    case <#=Table_Up#><#=auditColumnUp#>.Unsubmited:
    case <#=Table_Up#><#=auditColumnUp#>.Rejected:
      throw "只有待审核、已审核、已复核的 <#=table_comment#> 才能 反审核";
  }
<#
  } else {
  #>
  switch (audit) {
    case <#=Table_Up#><#=auditColumnUp#>.Audited:
      return [<#=Table_Up#><#=auditColumnUp#>.Unaudited, <#=auditTable_Up#>Audit.Unaudited];
    case <#=Table_Up#><#=auditColumnUp#>.Unaudited:
      return [<#=Table_Up#><#=auditColumnUp#>.Unsubmited, <#=auditTable_Up#>Audit.Unsubmited];
    case <#=Table_Up#><#=auditColumnUp#>.Unsubmited:
    case <#=Table_Up#><#=auditColumnUp#>.Rejected:
      throw "只有待审核、已审核的 <#=table_comment#> 才能 反审核";
  }
<#
  }
  #>
}<#
}
#><#
if (hasAudit && opts?.audit?.sendAuditMessage) {
#>

async function getAuditNotifyReceiverUsrIds(
  code: string,
  audit_usr_id: UsrId,
  <#=table#>_id: <#=Table_Up#>Id,
): Promise<UsrId[]> {
  let receiver_usr_ids = await getAuditReceiverUsrIds(
    getPagePath<#=Table_Up#>(),
    code,
  );

  receiver_usr_ids = receiver_usr_ids
    .filter((item) => item && item !== audit_usr_id);

  receiver_usr_ids = Array.from(new Set(receiver_usr_ids));

  const receiver_usr_ids2: UsrId[] = [ ];
  for (const receiver_usr_id of receiver_usr_ids) {
    if (await isAdmin(receiver_usr_id)) {
      continue;
    }
    const has_permit = await exists<#=Table_Up#>({
      id: <#=table#>_id,
      auth_usr_id: receiver_usr_id,
    });
    if (!has_permit) {
      continue;
    }
    receiver_usr_ids2.push(receiver_usr_id);
  }

  return receiver_usr_ids2;
}<#
if (opts?.audit?.hasReverse) {
#>

function getAuditReverseNotifyInfo(
  audit: <#=Table_Up#><#=auditColumnUp#>,
): {
  title: string;
  action: string;
  code?: string;
  toCreator?: boolean;
} {<#
  if (hasReviewed) {
  #>
  if (audit === <#=Table_Up#><#=auditColumnUp#>.Audited) {
    return {
      title: "<#=table_comment#>待复核",
      action: "复核",
      code: "audit_review",
    };
  }<#
  }
  #>
  if (audit === <#=Table_Up#><#=auditColumnUp#>.Unaudited) {
    return {
      title: "<#=table_comment#>待审核",
      action: "审核",
      code: "audit_pass",
    };
  }
  if (audit === <#=Table_Up#><#=auditColumnUp#>.Unsubmited) {
    return {
      title: "<#=table_comment#>待提交",
      action: "提交审核",
      toCreator: true,
    };
  }
  throw new Error(`Unsupported audit status: ${ audit }`);
}<#
}
#><#
}
#>

/**
 * 根据条件查找<#=table_comment#>总数
 */
export async function findCount<#=Table_Up#>(
  search?: <#=searchName#>,
): Promise<number> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const <#=table#>_num = await <#=table#>Dao.findCount<#=Table_Up#>(search<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_num;
}

/**
 * 根据搜索条件和分页查找<#=table_comment#>列表
 */
export async function findAll<#=Table_Up#>(
  search?: <#=searchName#>,
  page?: PageInput,
  sort?: SortInput[],
): Promise<<#=modelName#>[]> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const <#=table#>_models = await <#=table#>Dao.findAll<#=Table_Up#>(search, page, sort<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_models;
}

/**
 * 根据 lbl 翻译业务字典, 外键关联 id, 日期
 */
export async function setIdByLbl<#=Table_Up#>(
  input: <#=inputName#>,
): Promise<void> {
  await <#=table#>Dao.setIdByLbl<#=Table_Up#>(input);
}<#
if (hasSummary) {
#>

/**
 * 根据搜索条件查找<#=table_comment#>合计
 */
export async function findSummary<#=Table_Up#>(
  search?: <#=searchName#>,
): Promise<<#=Table_Up#>Summary> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const <#=table#>_summary = await <#=table#>Dao.findSummary<#=Table_Up#>(search<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_summary;
}<#
}
#>

/**
 * 根据条件查找第一个<#=table_comment#>
 */
export async function findOne<#=Table_Up#>(
  search?: <#=searchName#>,
  sort?: SortInput[],
): Promise<<#=modelName#> | undefined> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const <#=table#>_model = await <#=table#>Dao.findOne<#=Table_Up#>(search, sort<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_model;
}

/**
 * 根据条件查找第一个<#=table_comment#>, 如果不存在则抛错
 */
export async function findOneOk<#=Table_Up#>(
  search?: <#=searchName#>,
  sort?: SortInput[],
): Promise<<#=modelName#>> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const <#=table#>_model = await <#=table#>Dao.findOneOk<#=Table_Up#>(search, sort<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_model;
}

/**
 * 根据 id 查找<#=table_comment#>
 */
export async function findById<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
): Promise<<#=modelName#> | undefined> {
  
  const <#=table#>_model = await <#=table#>Dao.findById<#=Table_Up#>(<#=table#>_id<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_model;
}

/**
 * 根据 id 查找<#=table_comment#>, 如果不存在则抛错
 */
export async function findByIdOk<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
): Promise<<#=modelName#>> {
  
  const <#=table#>_model = await <#=table#>Dao.findByIdOk<#=Table_Up#>(<#=table#>_id<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_model;
}

/**
 * 根据 ids 查找<#=table_comment#>
 */
export async function findByIds<#=Table_Up#>(
  <#=table#>_ids: <#=Table_Up#>Id[],
): Promise<<#=modelName#>[]> {
  
  const <#=table#>_models = await <#=table#>Dao.findByIds<#=Table_Up#>(<#=table#>_ids<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_models;
}

/**
 * 根据 ids 查找<#=table_comment#>, 出现查询不到的 id 则报错
 */
export async function findByIdsOk<#=Table_Up#>(
  <#=table#>_ids: <#=Table_Up#>Id[],
): Promise<<#=modelName#>[]> {
  
  const <#=table#>_models = await <#=table#>Dao.findByIdsOk<#=Table_Up#>(<#=table#>_ids<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_models;
}

/**
 * 根据搜索条件查找<#=table_comment#>是否存在
 */
export async function exists<#=Table_Up#>(
  search?: <#=searchName#>,
): Promise<boolean> {
  
  search = search || { };
  
  await setSearchQuery(search);
  
  const <#=table#>_exist = await <#=table#>Dao.exists<#=Table_Up#>(search<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_exist;
}

/**
 * 根据 id 查找<#=table_comment#>是否存在
 */
export async function existById<#=Table_Up#>(
  <#=table#>_id?: <#=Table_Up#>Id | null,
): Promise<boolean> {
  
  const <#=table#>_exist = await <#=table#>Dao.existById<#=Table_Up#>(<#=table#>_id<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);
  
  return <#=table#>_exist;
}

/**
 * 增加和修改时校验<#=table_comment#>
 */
export async function validate<#=Table_Up#>(
  input: <#=inputName#>,
  options?: {
    /** create: 校验必填; update: 只校验已传字段 */
    mode?: "create" | "update";
  },
): Promise<void> {
  await <#=table#>Dao.validate<#=Table_Up#>(input, options);
}

/**
 * 批量创建<#=table_comment#>
 */
export async function creates<#=Table_Up#>(
  inputs: <#=inputName#>[],
  options?: {
    uniqueType?: UniqueType;
  },
): Promise<<#=Table_Up#>Id[]> {
  
  // uniqueType=update 时, 唯一键命中已有记录走的是修改, 未传入的字段表示不修改,
  // 不能再按新增校验必填, 否则只更新部分字段的导入会失败
  const validate_mode = options?.uniqueType === UniqueType.Update ? "update" : "create";
  for (const input of inputs) {
    await validate<#=Table_Up#>(input, { mode: validate_mode });
  }<#
  if (hasAudit) {
  #>
  
  for(const input of inputs) {
    input.<#=auditColumn#> = <#=Table_Up#>Audit.Unsubmited;
  }<#
  }
  #>
  const <#=table#>_ids = await <#=table#>Dao.creates<#=Table_Up#>(inputs, options);<#
  if (mod === "base" && table === "i18n") {
  #>
  
  await update_i18n_version();<#
  }
  #>
  
  return <#=table#>_ids;
}<#
if (hasVersion) {
#>

/**
 * 根据 id 获取<#=table_comment#>版本号
 */
export async function getVersionById<#=Table_Up#>(id: <#=Table_Up#>Id) {
  const version = await <#=table#>Dao.getVersionById<#=Table_Up#>(id);
  return version;
}<#
}
#><#
if (hasDataPermit() && hasCreateUsrId) {
#>

/**
 * 根据 ids 获取<#=table_comment#>是否可编辑数据权限
 */
export async function getEditableDataPermitsByIds<#=Table_Up#>(
  <#=table#>_ids: <#=Table_Up#>Id[],
) {
  const data = await <#=table#>Dao.getEditableDataPermitsByIds<#=Table_Up#>(<#=table#>_ids);
  return data;
}<#
}
#>

/**
 * 根据 id 修改<#=table_comment#>
 */
export async function updateById<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
  input: <#=inputName#>,
): Promise<<#=Table_Up#>Id> {
  
  await validate<#=Table_Up#>(input, { mode: "update" });<#
  if (
    (hasIsSys && opts.sys_fields && opts.sys_fields.length > 0) ||
    hasAudit
  ) {
  #>
  
  const old_model = await <#=table#>Dao.findByIdOk<#=Table_Up#>(<#=table#>_id<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
      if (hasDataPermit() && hasCreateUsrId) {
      #>
      hasDataPermit: true,<#
      }
      #>
    }<#
    }
  #>);<#
  }
  #><#
  if (hasAudit) {
  #>
  
  const usr_id = await get_usr_id(true);
  if (
    !isAdmin(usr_id) &&
    old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Unsubmited &&
    old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Rejected &&
    old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Unaudited
  ) {<#
    if (isUseI18n) {
    #>
    throw await ns("只有待提交或待审核的 {0} 才能编辑", await ns("<#=table_comment#>"));<#
    } else {
    #>
    throw "只有待提交或待审核的 <#=table_comment#> 才能编辑";<#
    }
    #>
  }<#
  }
  #><#
  if (hasLocked) {
  #>
  
  const is_locked = await <#=table#>Dao.getIsLockedById<#=Table_Up#>(<#=table#>_id);
  if (is_locked) {<#
    if (isUseI18n) {
    #>
    throw await ns("不能修改已经锁定的 {0}", await ns("<#=table_comment#>"));<#
    } else {
    #>
    throw "不能修改已经锁定的 <#=table_comment#>";<#
    }
    #>
  }<#
  }
  #>
  
  <#=table#>_id = await <#=table#>Dao.updateById<#=Table_Up#>(<#=table#>_id, input<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);<#
  if (mod === "base" && table === "usr") {
  #>
  
  if (input.lbl != null) {
    await syncUsrLblByUsrId(
      <#=table#>_id,
    );
  }<#
  }
  #><#
  if (mod === "base" && table === "i18n") {
  #>
  
  await update_i18n_version();<#
  }
  #>
  
  return <#=table#>_id;
}

/** 校验<#=table_comment#>是否存在 */
export async function validateOption<#=Table_Up#>(
  model0?: <#=modelName#>,
): Promise<<#=modelName#>> {
  const <#=table#>_model = await <#=table#>Dao.validateOption<#=Table_Up#>(model0);
  return <#=table#>_model;
}<#
if (hasAudit) {
#>

/** <#=table_comment#> 审核提交 */
export async function auditSubmit<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
) {
  
  const old_model = await <#=table#>Dao.validateOption<#=Table_Up#>(
    await <#=table#>Dao.findById<#=Table_Up#>(<#=table#>_id),
  );
  
  if (
    old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Unsubmited &&
    old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Rejected
  ) {<#
    if (isUseI18n) {
    #>
    const table_comment = await ns("<#=table_comment#>");
    throw await ns("只有待提交或者审核拒绝的 {0} 才能 审核提交", table_comment);<#
    } else {
    #>
    throw "只有待提交或者审核拒绝的 <#=table_comment#> 才能 审核提交";<#
    }
    #>
  }<#
  if (auditTable_Up) {
  #><#
  if (opts?.lbl_field) {
  #>
  
  const <#=auditModelLabel#> = old_model.<#=opts?.lbl_field#> ?? "";<#
  } else {
  #>
  
  const <#=auditModelLabel#> = "";<#
  }
  #><#
  }
  #>
  
  await <#=table#>Dao.updateById<#=Table_Up#>(
    <#=table#>_id,
    {
      <#=auditColumn#>: <#=Table_Up#><#=auditColumnUp#>.Unaudited,
    },
  );<#
  if (auditTable_Up) {
  #>
  
  const audit_usr_id = await get_usr_id();
  const audit_time = dayjs(reqDate()).format("YYYY-MM-DD HH:mm:ss");
  
  const audit_usr_model = await findByIdOkUsr(audit_usr_id);
  
  const audit_usr_id_lbl = audit_usr_model.lbl;
  
  await create<#=auditTable_Up#>({
    <#=table#>_id,<#
    if (auditModelLabel) {
    #>
    <#=auditModelLabel#>,<#
    }
    #>
    audit: <#=auditTable_Up#>Audit.Unaudited,
    audit_usr_id,
    audit_usr_id_lbl,
    audit_time,
  });<#
  if (opts?.audit?.sendAuditMessage) {
  #>

  const next_message = {
    title: "<#=table_comment#>待审核",
    content: `<#=table_comment#> ${ <#=auditModelLabel#> } 已提交审核，请尽快处理`,
    route_path: getPagePath<#=Table_Up#>(),
    route_query: `id=${ <#=table#>_id }`,<#
    if (hasTenant_id) {
    #>
    tenant_id: old_model.tenant_id,
    <#
    }
    #>
    is_sys_msg: 1,
  };

  const receiver_usr_ids = await getAuditNotifyReceiverUsrIds(
    "audit_pass",
    audit_usr_id,
    <#=table#>_id,
  );

  if (receiver_usr_ids.length > 0) {
    await sendMessage(next_message, receiver_usr_ids);
  }<#
  }
  #><#
  }
  #>
  
  return true;
}

/** <#=table_comment#> 审核通过 */
export async function auditPass<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
) {
  
  const old_model = await <#=table#>Dao.validateOption<#=Table_Up#>(
    await <#=table#>Dao.findById<#=Table_Up#>(<#=table#>_id),
  );
  
  if (old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Unaudited) {<#
    if (isUseI18n) {
    #>
    const table_comment = await ns("<#=table_comment#>");
    throw await ns("只有未审核的 {0} 才能 审核通过", table_comment);<#
    } else {
    #>
    throw "只有未审核的 <#=table_comment#> 才能 审核通过";<#
    }
    #>
  }<#
  if (auditTable_Up) {
  #><#
  if (opts?.lbl_field) {
  #>
  
  const <#=auditModelLabel#> = old_model.<#=opts?.lbl_field#> ?? "";<#
  } else {
  #>
  
  const <#=auditModelLabel#> = "";<#
  }
  #><#
  }
  #>
  
  await <#=table#>Dao.updateById<#=Table_Up#>(
    <#=table#>_id,
    {
      <#=auditColumn#>: <#=Table_Up#><#=auditColumnUp#>.Audited,
    },
  );<#
  if (auditTable_Up) {
  #>
  
  const audit_usr_id = await get_usr_id();
  const audit_time = dayjs(reqDate()).format("YYYY-MM-DD HH:mm:ss");
  
  const audit_usr_model = await findByIdOkUsr(audit_usr_id);
  
  const audit_usr_id_lbl = audit_usr_model.lbl;
  
  await create<#=auditTable_Up#>({
    <#=table#>_id,<#
    if (auditModelLabel) {
    #>
    <#=auditModelLabel#>,<#
    }
    #>
    audit: <#=auditTable_Up#>Audit.Audited,
    audit_usr_id,
    audit_usr_id_lbl,
    audit_time,
  });<#
  if (hasReviewed) {
    if (opts?.audit?.sendAuditMessage) {
    #>

  const next_message = {
    title: "<#=table_comment#>待复核",
    content: `<#=table_comment#> ${ <#=auditModelLabel#> } 已审核通过，请继续复核`,
    route_path: getPagePath<#=Table_Up#>(),
    route_query: `id=${ <#=table#>_id }`,<#
    if (hasTenant_id) {
    #>
    tenant_id: old_model.tenant_id,
    <#
    }
    #>
    is_sys_msg: 1,
  };

  const receiver_usr_ids = await getAuditNotifyReceiverUsrIds(
    "audit_review",
    audit_usr_id,
    <#=table#>_id,
  );

  if (receiver_usr_ids.length > 0) {
    await sendMessage(next_message, receiver_usr_ids);
  }<#
    }
  } else if (opts?.audit?.sendAuditMessage) {
    if (hasCreateUsrId) {
    #>

  if (old_model.create_usr_id) {
    await sendMessage({
      title: "<#=table_comment#>已审核通过",
      content: `<#=table_comment#> ${ <#=auditModelLabel#> } 已审核通过`,
      route_path: getPagePath<#=Table_Up#>(),
      route_query: `id=${ <#=table#>_id }`,<#
      if (hasTenant_id) {
      #>
      tenant_id: old_model.tenant_id,
      <#
      }
      #>
      is_sys_msg: 1,
    }, [ old_model.create_usr_id ]);
  }<#
    }
  }
  #><#
  }
  #>
  
  return true;
}

/** <#=table_comment#> 审核拒绝 */
export async function auditReject<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
  audit_input: <#=auditTable_Up#>Input,
) {
  
  const old_model = await <#=table#>Dao.validateOption<#=Table_Up#>(
    await <#=table#>Dao.findById<#=Table_Up#>(<#=table#>_id),
  );
  
  if (
    old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Unaudited<#
    if (hasReviewed) {
    #> &&
    old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Audited<#
    }
    #>
  ) {<#
    if (isUseI18n) {
    #>
    const table_comment = await ns("<#=table_comment#>");
    throw await ns("只有未审核的 {0} 才能 审核拒绝");<#
    } else {
    #>
    throw "只有未审核的 <#=table_comment#> 才能 审核拒绝";<#
    }
    #>
  }<#
  if (auditTable_Up) {
  #><#
  if (opts?.lbl_field) {
  #>
  
  const <#=auditModelLabel#> = old_model.<#=opts?.lbl_field#> ?? "";<#
  } else {
  #>
  
  const <#=auditModelLabel#> = "";<#
  }
  #><#
  }
  #>
  
  await <#=table#>Dao.updateById<#=Table_Up#>(
    <#=table#>_id,
    {
      <#=auditColumn#>: <#=Table_Up#><#=auditColumnUp#>.Rejected,
    },
  );<#
  if (auditTable_Up) {
  #>
  
  const audit_usr_id = await get_usr_id();
  const audit_time = dayjs(reqDate()).format("YYYY-MM-DD HH:mm:ss");
  
  const audit_usr_model = await findByIdOkUsr(audit_usr_id);
  
  const audit_usr_id_lbl = audit_usr_model.lbl;
  
  await create<#=auditTable_Up#>({
    <#=table#>_id,<#
    if (auditModelLabel) {
    #>
    <#=auditModelLabel#>,<#
    }
    #>
    audit: <#=auditTable_Up#>Audit.Rejected,
    audit_usr_id,
    audit_usr_id_lbl,
    audit_time,
    rem: audit_input.rem,
  });<#
  if (hasCreateUsrId && opts?.audit?.sendAuditMessage) {
  #>

  if (old_model.create_usr_id) {
    await sendMessage({
      title: "<#=table_comment#>已被拒绝",
      content: `<#=table_comment#> ${ <#=auditModelLabel#> } 已被拒绝，请重新提交审核`,
      route_path: getPagePath<#=Table_Up#>(),
      route_query: `id=${ <#=table#>_id }`,<#
      if (hasTenant_id) {
      #>
      tenant_id: old_model.tenant_id,
      <#
      }
      #>
      is_sys_msg: 1,
    }, [ old_model.create_usr_id ]);
  }<#
  }
  #><#
  }
  #>
  
  return true;
}<#
if (opts?.audit?.hasReverse) {
#>

/** <#=table_comment#> 反审核 */
export async function auditReverse<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
) {
  
  const old_model = await <#=table#>Dao.validateOption<#=Table_Up#>(
    await <#=table#>Dao.findById<#=Table_Up#>(<#=table#>_id),
  );
  
  const [audit, audit_log] = getReverse<#=auditColumnUp#>Status(old_model.<#=auditColumn#>);<#
  if (auditTable_Up) {
  #><#
  if (opts?.lbl_field) {
  #>
  
  const <#=auditModelLabel#> = old_model.<#=opts?.lbl_field#> ?? "";<#
  } else {
  #>
  
  const <#=auditModelLabel#> = "";<#
  }
  #><#
  }
  #>
  
  await <#=table#>Dao.updateById<#=Table_Up#>(
    <#=table#>_id,
    {
      <#=auditColumn#>: audit,
    },
  );<#
  if (auditTable_Up) {
  #>
  
  const audit_usr_id = await get_usr_id();
  const audit_time = dayjs(reqDate()).format("YYYY-MM-DD HH:mm:ss");
  
  const audit_usr_model = await findByIdOkUsr(audit_usr_id);
  
  const audit_usr_id_lbl = audit_usr_model.lbl;
  
  await create<#=auditTable_Up#>({
    <#=table#>_id,<#
    if (auditModelLabel) {
    #>
    <#=auditModelLabel#>,<#
    }
    #>
    audit: audit_log,
    audit_usr_id,
    audit_usr_id_lbl,
    audit_time,
    rem: "反审核",
  });<#
  if (opts?.audit?.sendAuditMessage) {
  #>

  const reverse_notify = getAuditReverseNotifyInfo(audit);
  if (reverse_notify.toCreator) {<#
    if (hasCreateUsrId) {
    #>
    if (old_model.create_usr_id) {
      await sendMessage({
        title: reverse_notify.title,
        content: `<#=table_comment#> ${ <#=auditModelLabel#> } 已被反审核，请重新${ reverse_notify.action }`,
        route_path: getPagePath<#=Table_Up#>(),
        route_query: `id=${ <#=table#>_id }`,<#
        if (hasTenant_id) {
        #>
        tenant_id: old_model.tenant_id,
        <#
        }
        #>
        is_sys_msg: 1,
      }, [ old_model.create_usr_id ]);
    }<#
    }
    #>
  } else if (reverse_notify.code) {
    const receiver_usr_ids = await getAuditNotifyReceiverUsrIds(
      reverse_notify.code,
      audit_usr_id,
      <#=table#>_id,
    );
    if (receiver_usr_ids.length > 0) {
      await sendMessage({
        title: reverse_notify.title,
        content: `<#=table_comment#> ${ <#=auditModelLabel#> } 已被反审核，请重新${ reverse_notify.action }`,
        route_path: getPagePath<#=Table_Up#>(),
        route_query: `id=${ <#=table#>_id }`,<#
        if (hasTenant_id) {
        #>
        tenant_id: old_model.tenant_id,
        <#
        }
        #>
        is_sys_msg: 1,
      }, receiver_usr_ids);
    }
  }<#
  }
  #><#
  }
  #>
  
  return true;
}<#
}
#><#
if (hasReviewed) {
#>

/** <#=table_comment#> 复核通过 */
export async function auditReview<#=Table_Up#>(
  <#=table#>_id: <#=Table_Up#>Id,
) {
  
  const old_model = await <#=table#>Dao.validateOption<#=Table_Up#>(
    await <#=table#>Dao.findById<#=Table_Up#>(<#=table#>_id),
  );
  
  if (old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Audited) {<#
    if (isUseI18n) {
    #>
    const table_comment = await ns("<#=table_comment#>");
    throw await ns("只有已审核的 {0} 才能 复核通过");<#
    } else {
    #>
    throw "只有已审核的 <#=table_comment#> 才能 复核通过";<#
    }
    #>
  }<#
  if (auditTable_Up) {
  #><#
  if (opts?.lbl_field) {
  #>
  
  const <#=auditModelLabel#> = old_model.<#=opts?.lbl_field#> ?? "";<#
  } else {
  #>
  
  const <#=auditModelLabel#> = "";<#
  }
  #><#
  }
  #>
  
  await <#=table#>Dao.updateById<#=Table_Up#>(
    <#=table#>_id,
    {
      <#=auditColumn#>: <#=Table_Up#><#=auditColumnUp#>.Reviewed,
    },
  );<#
  if (auditTable_Up) {
  #>
  
  const audit_usr_id = await get_usr_id();
  const audit_time = dayjs(reqDate()).format("YYYY-MM-DD HH:mm:ss");
  
  const audit_usr_model = await findByIdOkUsr(audit_usr_id);
  
  const audit_usr_id_lbl = audit_usr_model.lbl;
  
  await create<#=auditTable_Up#>({
    <#=table#>_id,<#
    if (auditModelLabel) {
    #>
    <#=auditModelLabel#>,<#
    }
    #>
    audit: <#=auditTable_Up#>Audit.Reviewed,
    audit_usr_id,
    audit_usr_id_lbl,
    audit_time,
  });<#
  if (hasCreateUsrId && opts?.audit?.sendAuditMessage) {
  #>

  if (old_model.create_usr_id) {
    await sendMessage({
      title: "<#=table_comment#>已复核通过",
      content: `<#=table_comment#> ${ <#=auditModelLabel#> } 已复核通过`,
      route_path: getPagePath<#=Table_Up#>(),
      route_query: `id=${ <#=table#>_id }`,<#
      if (hasTenant_id) {
      #>
      tenant_id: old_model.tenant_id,
      <#
      }
      #>
      is_sys_msg: 1,
    }, [ old_model.create_usr_id ]);
  }<#
  }
  #><#
  }
  #>
  
  return true;
}<#
}
#><#
}
#>

/**
 * 根据 ids 删除<#=table_comment#>
 */
export async function deleteByIds<#=Table_Up#>(
  <#=table#>_ids: <#=Table_Up#>Id[],
): Promise<number> {<#
  if (hasLocked || hasAudit) {
  #>
  
  const old_models = await <#=table#>Dao.findByIds<#=Table_Up#>(<#=table#>_ids);<#
  }
  #><#
  if (hasLocked) {
  #>
  
  for (const old_model of old_models) {
    if (old_model.is_locked === 1) {<#
      if (isUseI18n) {
      #>
      throw await ns("不能删除已经锁定的 {0}", await ns("<#=table_comment#>"));<#
      } else {
      #>
      throw "不能删除已经锁定的 <#=table_comment#>";<#
      }
      #>
    }
  }<#
  }
  #><#
  if (hasAudit) {
  #>
  
  const usr_id = await get_usr_id(true);
  if (!await isAdmin(usr_id)) {
    for (const old_model of old_models) {
      if (old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Unsubmited &&
        old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Rejected &&
        old_model.<#=auditColumn#> !== <#=Table_Up#><#=auditColumnUp#>.Unaudited
      ) {<#
        if (isUseI18n) {
        #>
        throw await ns("只有待提交或待审核的 {0} 才能删除", await ns("<#=table_comment#>"));<#
        } else {
        #>
        throw "只有待提交或待审核的 <#=table_comment#> 才能删除";<#
        }
        #>
      }
    }
  }<#
  }
  #>
  
  const <#=table#>_num = await <#=table#>Dao.deleteByIds<#=Table_Up#>(<#=table#>_ids<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>, {<#
    if (hasDataPermit() && hasCreateUsrId) {
    #>
    hasDataPermit: true,<#
    }
    #>
  }<#
    }
  #>);<#
  if (mod === "base" && table === "i18n") {
  #>
  
  await update_i18n_version();<#
  }
  #><#
  if (hasAudit && auditTable_Up) {
  #>
  
  // 级联删除审核记录
  const <#=auditTable#>_models = await findAll<#=auditTable_Up#>({
    <#=table#>_id: <#=table#>_ids,
  });
  
  const <#=auditTable#>_ids = <#=auditTable#>_models.map(item => item.id);
  
  await deleteByIds<#=auditTable_Up#>(<#=auditTable#>_ids);<#
  }
  #>
  return <#=table#>_num;
}<#
  if (hasDefault) {
#>

/**
 * 根据 id 设置默认<#=table_comment#>
 */
export async function defaultById<#=Table_Up#>(
  id: <#=Table_Up#>Id,
): Promise<number> {
  const <#=table#>_num = await <#=table#>Dao.defaultById<#=Table_Up#>(id);
  return <#=table#>_num;
}<#
  }
#><#
  if (hasEnabled) {
#>

/**
 * 根据 ids 启用或者禁用<#=table_comment#>
 */
export async function enableByIds<#=Table_Up#>(
  ids: <#=Table_Up#>Id[],
  is_enabled: 0 | 1,
): Promise<number> {
  const <#=table#>_num = await <#=table#>Dao.enableByIds<#=Table_Up#>(ids, is_enabled);
  return <#=table#>_num;
}<#
  }
#><#
  if (hasLocked) {
#>

/**
 * 根据 ids 锁定或者解锁<#=table_comment#>
 */
export async function lockByIds<#=Table_Up#>(
  <#=table#>_ids: <#=Table_Up#>Id[],
  is_locked: 0 | 1,
): Promise<number> {
  const <#=table#>_num = await <#=table#>Dao.lockByIds<#=Table_Up#>(<#=table#>_ids, is_locked);
  return <#=table#>_num;
}<#
  }
#><#
if (hasIsDeleted) {
#>

/**
 * 根据 ids 还原<#=table_comment#>
 */
export async function revertByIds<#=Table_Up#>(
  <#=table#>_ids: <#=Table_Up#>Id[],
): Promise<number> {<#
  if (hasAudit && auditTable_Up) {
  #>
  
   // 级联还原审核记录
  const <#=auditTable#>_models = await findAll<#=auditTable_Up#>({
    <#=table#>_id: <#=table#>_ids,
    is_deleted: 1,
  });
  
  const <#=auditTable#>_ids = <#=auditTable#>_models.map(item => item.id);
  
  await revertByIds<#=auditTable_Up#>(<#=auditTable#>_ids);<#
  }
  #>
  
  const <#=table#>_num = await <#=table#>Dao.revertByIds<#=Table_Up#>(<#=table#>_ids);
  
  return <#=table#>_num;
}<#
}
#><#
if (hasIsDeleted) {
#>

/**
 * 根据 ids 彻底删除<#=table_comment#>
 */
export async function forceDeleteByIds<#=Table_Up#>(
  <#=table#>_ids: <#=Table_Up#>Id[],
): Promise<number> {<#
  if (hasAudit && auditTable_Up) {
  #>
  
  // 级联彻底删除审核记录
  const <#=auditTable#>_models = await findAll<#=auditTable_Up#>({
    <#=table#>_id: <#=table#>_ids,
    is_deleted: 1,
  });
  
  const <#=auditTable#>_ids = <#=auditTable#>_models.map(item => item.id);
  
  await forceDeleteByIds<#=auditTable_Up#>(<#=auditTable#>_ids);<#
  }
  #>
  
  const <#=table#>_num = await <#=table#>Dao.forceDeleteByIds<#=Table_Up#>(<#=table#>_ids);
  
  return <#=table#>_num;
}<#
}
#>

/**
 * 获取<#=table_comment#>字段注释
 */
export async function getFieldComments<#=Table_Up#>(): Promise<<#=fieldCommentName#>> {
  const <#=table#>_fields = await <#=table#>Dao.getFieldComments<#=Table_Up#>();
  return <#=table#>_fields;
}<#
if (hasOrderBy) {
#>

/**
 * 查找 <#=table_comment#> order_by 字段的最大值
 */
export async function findLastOrderBy<#=Table_Up#>(
  search?: <#=searchName#>,
): Promise<number> {
  
  const order_by = await <#=table#>Dao.findLastOrderBy<#=Table_Up#>(search);
  
  return order_by;
}<#
}
#>
