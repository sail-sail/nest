import type {
  DictbizInput as DictbizInputType,
  DictbizModel as DictbizModelType,
  DictbizSearch as DictbizSearchType,
  DictbizFieldComment as DictbizFieldCommentType,
  // 数据类型
  DictbizType,
  SortInput,
} from "/gen/types.ts";

import {
  SortOrderEnum,
} from "/gen/types.ts";

import {
  intoInputDictbizDetail,
} from "/gen/base/dictbiz_detail/dictbiz_detail.model.ts";

export function getPagePathDictbiz() {
  return "/base/dictbiz";
}

export function getTableNameDictbiz() {
  return "base_dictbiz";
}

declare const dictbizId: unique symbol;

declare global {
  
  /** 业务字典 */
  type DictbizId = Distinct<string, typeof dictbizId>;
  
  /** 业务字典 */
  interface DictbizSearch extends DictbizSearchType {
    /** 可新增 */
    is_add?: number;
    is_add_like?: number;
    /** 数据类型 */
    type?: DictbizType[] | null;
    /** 排序 */
    order_by?: [(number|undefined|null), (number|undefined|null)];
    /** 创建时间 */
    create_time?: [(string|undefined|null), (string|undefined|null)];
    /** 更新时间 */
    update_time?: [(string|undefined|null), (string|undefined|null)];
    tenant_id?: TenantId | null;
  }

  interface DictbizModel extends DictbizModelType {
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

  interface DictbizInput extends DictbizInputType {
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

  interface DictbizFieldComment extends DictbizFieldCommentType {
  }
  
}

/** 业务字典 前端允许排序的字段 */
export const canSortInApiDictbiz = {
  // 排序
  "order_by": true,
  // 创建时间
  "create_time": true,
  // 更新时间
  "update_time": true,
};

/** 业务字典 检测字段是否允许前端排序 */
export function checkSortDictbiz(sort?: SortInput[]) {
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
      throw new Error(`checkSortDictbiz: ${ JSON.stringify(item) }`);
    }
    if (!item.prop) {
      continue;
    }
    const prop = item.prop as keyof typeof canSortInApiDictbiz;
    if (!canSortInApiDictbiz[prop]) {
      throw new Error(`checkSortDictbiz: ${ JSON.stringify(item) }`);
    }
  }
}

export function intoInputDictbiz(
  input?: DictbizInput,
) {
  
  if (!input) {
    return;
  }
  
  // 业务字典明细
  input?.dictbiz_detail?.map(intoInputDictbizDetail);
}
