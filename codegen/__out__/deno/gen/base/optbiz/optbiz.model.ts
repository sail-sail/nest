import type {
  OptbizInput as OptbizInputType,
  OptbizModel as OptbizModelType,
  OptbizSearch as OptbizSearchType,
  OptbizFieldComment as OptbizFieldCommentType,
  SortInput,
} from "/gen/types.ts";

import {
  SortOrderEnum,
} from "/gen/types.ts";

export function getPagePathOptbiz() {
  return "/base/optbiz";
}

export function getTableNameOptbiz() {
  return "base_optbiz";
}

declare const optbizId: unique symbol;

declare global {
  
  /** 业务选项 */
  type OptbizId = Distinct<string, typeof optbizId>;
  
  /** 业务选项 */
  interface OptbizSearch extends OptbizSearchType {
    /** 锁定 */
    is_locked?: number[] | null;
    /** 排序 */
    order_by?: [(number|undefined|null), (number|undefined|null)];
    /** 创建时间 */
    create_time?: [(string|undefined|null), (string|undefined|null)];
    /** 更新时间 */
    update_time?: [(string|undefined|null), (string|undefined|null)];
    tenant_id?: TenantId | null;
  }

  interface OptbizModel extends OptbizModelType {
    /** 系统字段 */
    is_sys: number;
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

  interface OptbizInput extends OptbizInputType {
    /** 系统字段 */
    is_sys?: number | null;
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

  interface OptbizFieldComment extends OptbizFieldCommentType {
  }
  
}

/** 业务选项 前端允许排序的字段 */
export const canSortInApiOptbiz = {
  // 排序
  "order_by": true,
  // 创建时间
  "create_time": true,
  // 更新时间
  "update_time": true,
};

/** 业务选项 检测字段是否允许前端排序 */
export function checkSortOptbiz(sort?: SortInput[]) {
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
      throw new Error(`checkSortOptbiz: ${ JSON.stringify(item) }`);
    }
    if (!item.prop) {
      continue;
    }
    const prop = item.prop as keyof typeof canSortInApiOptbiz;
    if (!canSortInApiOptbiz[prop]) {
      throw new Error(`checkSortOptbiz: ${ JSON.stringify(item) }`);
    }
  }
}

export function intoInputOptbiz(
  input?: OptbizInput,
) {
  
  if (!input) {
    return;
  }
}
