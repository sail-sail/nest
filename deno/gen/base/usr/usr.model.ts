import type {
  UsrInput as UsrInputType,
  UsrModel as UsrModelType,
  UsrSearch as UsrSearchType,
  UsrFieldComment as UsrFieldCommentType,
  // 类型
  UsrType,
  SortInput,
} from "/gen/types.ts";

import {
  SortOrderEnum,
} from "/gen/types.ts";

export function getPagePathUsr() {
  return "/base/usr";
}

export function getTableNameUsr() {
  return "base_usr";
}

declare const usrId: unique symbol;

declare global {
  
  /** 用户 */
  type UsrId = Distinct<string, typeof usrId>;
  
  /** 用户 */
  interface UsrSearch extends UsrSearchType {
    /** 头像 */
    img?: string;
    img_like?: string;
    /** 类型 */
    type?: UsrType[] | null;
    /** 拒收消息 */
    is_reject_msg?: number[] | null;
    /** 锁定 */
    is_locked?: number[] | null;
    /** 排序 */
    order_by?: [(number|undefined|null), (number|undefined|null)];
    /** 隐藏 */
    is_hidden?: number[] | null;
    /** 创建时间 */
    create_time?: [(string|undefined|null), (string|undefined|null)];
    /** 更新时间 */
    update_time?: [(string|undefined|null), (string|undefined|null)];
    tenant_id?: TenantId | null;
  }

  interface UsrModel extends UsrModelType {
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

  interface UsrInput extends UsrInputType {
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

  interface UsrFieldComment extends UsrFieldCommentType {
  }
  
}

/** 用户 前端允许排序的字段 */
export const canSortInApiUsr = {
  // 用户名
  "username": true,
  // 排序
  "order_by": true,
  // 创建时间
  "create_time": true,
  // 更新时间
  "update_time": true,
};

/** 用户 检测字段是否允许前端排序 */
export function checkSortUsr(sort?: SortInput[]) {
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
      throw new Error(`checkSortUsr: ${ JSON.stringify(item) }`);
    }
    if (!item.prop) {
      continue;
    }
    const prop = item.prop as keyof typeof canSortInApiUsr;
    if (!canSortInApiUsr[prop]) {
      throw new Error(`checkSortUsr: ${ JSON.stringify(item) }`);
    }
  }
}

export function intoInputUsr(
  input?: UsrInput,
) {
  
  if (!input) {
    return;
  }
}
