import {
  createRouter,
  createWebHashHistory,
  type RouteRecordRaw,
} from "vue-router";

import { routesGen } from "./gen.ts";

import {
  getMenuRoutesFromStorage,
} from "./menu_routes.ts";

import Layout1 from "@/layout/layout1/index.vue";

import { handleMessageReadFromQuery } from "@/utils/message_read";

const routes: Array<RouteRecordRaw> = [
  ...routesGen,
  ...getMenuRoutesFromStorage(),
  {
    path: "",
    redirect: "/index",
  },
  {
    path: "/empty",
    component: Layout1,
    children: [
      {
        path: "",
        component: () => import("@/layout/Empty.vue"),
      },
    ],
  },
  {
    path: "/index",
    component: Layout1,
    children: [
      {
        path: "",
        name: "首页",
        component: () => import("@/views/Index.vue"),
        meta: {
          closeable: true,
          icon: "iconfont-home-fill",
        },
      },
    ],
  },
  {
    path: "/agent",
    component: Layout1,
    children: [
      {
        path: "",
        name: "智能助手",
        component: () => import("@/views/agent/Index.vue"),
      },
    ],
  },
  {
    path: "/base",
    component: Layout1,
    children: [
      {
        path: "intro",
        name: "企业级全栈开发平台",
        component: () => import("@/views/base/Intro.vue"),
        meta: {
          isIndex: true,
        },
      },
    ],
  },
  {
    path: "/comp_cnf",
    component: Layout1,
    children: [
      {
        path: "website_edit",
        name: "网站编辑",
        component: () => import("@/views/nuxt/comp_cnf/WebsiteEdit.vue"),
        meta: {
          name: "网站编辑",
        },
      },
    ],
  },
];

const router = createRouter({
  history: createWebHashHistory(),
  strict: true,
  routes,
});

router.beforeEach((to) => {
  // 企微消息落地: URL 带 _message_id 时异步标记已读, 不阻塞导航
  handleMessageReadFromQuery(to.query as Record<string, unknown>);

  const agentEnabled = String(import.meta.env.VITE_AGENT_ENABLED ?? "").trim().toLowerCase() === "true";
  if (to.path === "/agent" && !agentEnabled) {
    return { path: "/index" };
  }
  return true;
});

// router.beforeEach((to, from) => {
//   const tabsStore = useTabsStore();
//   if (tabsStore.actTab?._hasPermit) {
//     return true;
//   }
//   if (to.path === "/index" || to.path === "/" || to.path === "") {
//     return true;
//   }
//   const menuStore = useMenuStore();
//   const menu = menuStore.getMenuByPath(to.path);
//   if (!menu) {
//     tabsStore.activeTab({ path: from.path });
//     alert("无权限打开此菜单!");
//     return false;
//   }
//   if (tabsStore.actTab) {
//     tabsStore.actTab._hasPermit = true;
//   }
//   return true;
// });

export default router;
