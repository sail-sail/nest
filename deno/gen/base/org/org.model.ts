import type {
  OrgInput as OrgInputType,
  OrgModel as OrgModelType,
  OrgSearch as OrgSearchType,
  OrgFieldComment as OrgFieldCommentType,
  SortInput,
} from "/gen/types.ts";

import {
  SortOrderEnum,
} from "/gen/types.ts";

export function getPagePathOrg() {
  return "/base/org";
}

export function getTableNameOrg() {
  return "base_org";
}

declare const orgId: unique symbol;

declare global {
  
  /** 组织 */
  type OrgId = Distinct<string, typeof orgId>;
  
  /** 组织 */
  interface OrgSearch extends OrgSearchType {
    /** 锁定 */
    is_locked?: number[] | null;
    /** 排序 */
    order_by?: [(number|undefined|null), (number|undefined|null)];
    /** 备注 */
    rem?: string;
    rem_like?: string;
    /** 创建时间 */
    create_time?: [(string|undefined|null), (string|undefined|null)];
    /** 更新时间 */
    update_time?: [(string|undefined|null), (string|undefined|null)];
    tenant_id?: TenantId | null;
  }

  interface OrgModel extends OrgModelType {
    create_usr_id: UsrId;
    create_usr_id_lbl: string;
    create_time?: string | null;
    create_time_lbl: string;
    update_usr_id: UsrId;
    update_usr_id_lbl: string;
    update_time?: string | null;
    update_time_lbl: string;
    tenant_id: TenantId;
  }

  interface OrgInput extends OrgInputType {
    create_usr_id?: UsrId | null;
    create_usr_id_lbl?: string | null;
    create_time?: string | null;
    create_time_lbl?: string | null;
    create_time_save_null?: boolean | null;
    update_usr_id?: UsrId | null;
    update_usr_id_lbl?: string | null;
    update_time?: string | null;
    update_time_lbl?: string | null;
    update_time_save_null?: boolean | null;
    is_deleted?: number | null;
    tenant_id?: TenantId | null;
  }

  interface OrgFieldComment extends OrgFieldCommentType {
  }
  
}

/** 组织 前端允许排序的字段 */
export const canSortInApiOrg = {
  // 排序
  "order_by": true,
  // 创建时间
  "create_time": true,
  // 更新时间
  "update_time": true,
};

/** 组织 检测字段是否允许前端排序 */
export function checkSortOrg(sort?: SortInput[]) {
  if (!sort) {
    return;
  }
  for (const item of sort) {
    // MCP/AI 常传全大写(ASC/DESC), 这里按小写归一化后校验
    const order = String(item.order ?? "").toLowerCase();
    if (
      order !== "asc" && order !== "desc" &&
      order !== "ascending" && order !== "descending"
    ) {
      throw new Error(`checkSortOrg: ${ JSON.stringify(item) }`);
    }
    if (!item.prop) {
      continue;
    }
    const prop = item.prop as keyof typeof canSortInApiOrg;
    if (!canSortInApiOrg[prop]) {
      throw new Error(`checkSortOrg: ${ JSON.stringify(item) }`);
    }
  }
}

export function intoInputOrg(
  input?: OrgInput,
) {
  
  if (!input) {
    return;
  }
}
