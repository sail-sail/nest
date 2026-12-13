import type {
  PermitInput as PermitInputType,
  PermitModel as PermitModelType,
  PermitSearch as PermitSearchType,
  PermitFieldComment as PermitFieldCommentType,
  SortInput,
} from "/gen/types.ts";

import {
  SortOrderEnum,
} from "/gen/types.ts";

export function getPagePathPermit() {
  return "/base/permit";
}

export function getTableNamePermit() {
  return "base_permit";
}

declare const permitId: unique symbol;

declare global {
  
  /** 按钮权限 */
  type PermitId = Distinct<string, typeof permitId>;
  
  /** 按钮权限 */
  interface PermitSearch extends PermitSearchType {
    /** 排序 */
    order_by?: [(number|undefined|null), (number|undefined|null)];
    /** 备注 */
    rem?: string;
    rem_like?: string;
  }

  interface PermitModel extends PermitModelType {
    /** 系统字段 */
    is_sys: number;
  }

  interface PermitInput extends PermitInputType {
    /** 系统字段 */
    is_sys?: number | null;
  }

  interface PermitFieldComment extends PermitFieldCommentType {
  }
  
}

/** 按钮权限 前端允许排序的字段 */
export const canSortInApiPermit = {
  // 排序
  "order_by": true,
};

/** 按钮权限 检测字段是否允许前端排序 */
export function checkSortPermit(sort?: SortInput[]) {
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
      throw new Error(`checkSortPermit: ${ JSON.stringify(item) }`);
    }
    if (!item.prop) {
      continue;
    }
    const prop = item.prop as keyof typeof canSortInApiPermit;
    if (!canSortInApiPermit[prop]) {
      throw new Error(`checkSortPermit: ${ JSON.stringify(item) }`);
    }
  }
}

export function intoInputPermit(
  input?: PermitInput,
) {
  
  if (!input) {
    return;
  }
}
