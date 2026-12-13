import type {
  RoleInput as RoleInputType,
  RoleModel as RoleModelType,
  RoleSearch as RoleSearchType,
  RoleFieldComment as RoleFieldCommentType,
  SortInput,
} from "/gen/types.ts";

import {
  SortOrderEnum,
} from "/gen/types.ts";

export function getPagePathRole() {
  return "/base/role";
}

export function getTableNameRole() {
  return "base_role";
}

declare const roleId: unique symbol;

declare global {
  
  /** 角色 */
  type RoleId = Distinct<string, typeof roleId>;
  
  /** 角色 */
  interface RoleSearch extends RoleSearchType {
    /** 编码-序列号 */
    code_seq?: [(number|undefined|null), (number|undefined|null)];
    /** 首页 */
    home_url?: string;
    home_url_like?: string;
    /** 接收审核消息 */
    is_audit_msg?: number[] | null;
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

  interface RoleModel extends RoleModelType {
    /** 编码-序列号 */
    code_seq: number;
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

  interface RoleInput extends RoleInputType {
    /** 编码-序列号 */
    code_seq?: number | null;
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

  interface RoleFieldComment extends RoleFieldCommentType {
  }
  
}

/** 角色 前端允许排序的字段 */
export const canSortInApiRole = {
  // 编码
  "code": true,
  // 排序
  "order_by": true,
  // 创建时间
  "create_time": true,
  // 更新时间
  "update_time": true,
};

/** 角色 检测字段是否允许前端排序 */
export function checkSortRole(sort?: SortInput[]) {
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
      throw new Error(`checkSortRole: ${ JSON.stringify(item) }`);
    }
    if (!item.prop) {
      continue;
    }
    const prop = item.prop as keyof typeof canSortInApiRole;
    if (!canSortInApiRole[prop]) {
      throw new Error(`checkSortRole: ${ JSON.stringify(item) }`);
    }
  }
}

export function intoInputRole(
  input?: RoleInput,
) {
  
  if (!input) {
    return;
  }
}
