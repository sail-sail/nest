
import type {
  Query,
} from "#/types.ts";

/** 小程序升级检测 */
export function appCheckUpgrade() {
  const updateManager = uni.getUpdateManager?.();
  
  if (!updateManager) {
    return;
  }

  updateManager.onCheckForUpdate(function (res) {
    // 请求完新版本信息的回调
    // console.log(res.hasUpdate);
  });

  updateManager.onUpdateReady(async function (res) {
    updateManager.applyUpdate();
  });

}

/** 授权 */
export async function authorize(
  scope: string,
  lbl: string,
) {
  
  console.log(await uni.getSetting());
  
  const {
    authSetting,
  } = await uni.getSetting();
  
  if (authSetting[scope]) {
    return true;
  }
  
  try {
    await uni.authorize({
      scope,
    });
  } catch (e) {
    console.error(e);
    const {
      confirm,
    } = await uni.showModal({
      content: "请允许授权" + lbl,
    });
    if (!confirm) {
      uni.showToast({
        title: `请允许授权${ lbl }后再试`,
        icon: "none",
      });
      return false;
    }
    await uni.openSetting();
    try {
      await uni.authorize({
        scope,
      });
    } catch (e2) {
      return false;
    }
  }
  return true;
}

export async function getDict(
  codes: string[],
  opt?: GqlOpt,
) {
  if (!codes || codes.length === 0) {
    return [ ];
  }
  opt = opt || { };
  opt.notLoading = true;
  const data: {
    getDict: Query["getDict"];
  } = await query({
    query: /* GraphQL */ `
      query($codes: [String!]!) {
        getDict(codes: $codes) {
          id
          code
          type
          lbl
          val
        }
      }
    `,
    variables: {
      codes,
    },
  }, opt);
  const result = data.getDict;
  return result;
}

export async function getDictbiz(
  codes: string[],
  opt?: GqlOpt,
) {
  if (!codes || codes.length === 0) {
    return [ ];
  }
  opt = opt || { };
  opt.notLoading = true;
  const data: {
    getDictbiz: Query["getDictbiz"];
  } = await query({
    query: /* GraphQL */ `
      query($codes: [String!]!) {
        getDictbiz(codes: $codes) {
          id
          code
          type
          lbl
          val
        }
      }
    `,
    variables: {
      codes,
    },
  }, opt);
  const result = data?.getDictbiz || [ ];
  return result;
}

export function list2tree<
  R extends {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    id: any;
    lbl: string;
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    parent_id: any;
  },
>(
  list: R[],
) {
  type T = R & {
    children: T[];
  };
  const treeData: T[] = [ ];
  function treeFn(parent_id: string, children: T[]) {
    for (let i = 0; i < list.length; i++) {
      const item = list[i];
      const children2: T[] = [ ];
      if (item.parent_id === parent_id) {
        children.push({
          ...item,
          children: children2,
        });
      }
    }
    for (let i = 0; i < children.length; i++) {
      const item = children[i];
      item.children = item.children || [ ];
      treeFn(item.id, item.children);
    }
  }
  treeFn("", treeData);
  return treeData as T[];
}

export function formatTimeRange(
  range: [string | null, string | null],
): [string | null, string | null] {
  if (!range || !Array.isArray(range)) {
    return [null, null];
  }
  const [start, end] = range;
	return [
		start ? dayjs(start).startOf('day').format('YYYY-MM-DDTHH:mm:ss') : null,
		end ? dayjs(end).endOf('day').format('YYYY-MM-DDTHH:mm:ss') : null,
	];
}

export function buildPageQuery(
  query?: Record<string, string | number | boolean | null | undefined>,
) {
  const params = Object.entries(query || { })
    .filter(([, value]) => value != null && value !== "")
    .map(([key, value]) => {
      return `${ key }=${ encodeURIComponent(String(value)) }`;
    });
  if (params.length === 0) {
    return "";
  }
  return `?${ params.join("&") }`;
}
