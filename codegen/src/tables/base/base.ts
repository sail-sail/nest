import { defineConfig } from "../../config.ts";

export default defineConfig({
  // 角色
  base_role: {
    opts: {
      cache: true,
      uniques: [
        [ "lbl" ],
      ],
      searchByKeyword: {
        prop: "keyword",
        fields: [ "code", "lbl", "rem" ],
        lbl: "关键字",
        placeholder: "关键字",
        showInPcList: true,
      },
      hasSelectInput: true,
      isUniApi: true,
    },
    columns: [
      {
        COLUMN_NAME: "code_seq",
        onlyCodegenDeno: true,
      },
      {
        COLUMN_NAME: "code",
        align: "center",
        search: false,
        width: 100,
        readonly: true,
        readonlyPlaceholder: "(自动生成)",
        autoCode: {
          prefix: "JS",
          seq: "code_seq",
          seqPadStart0: 3,
        },
        searchByArray: true,
      },
      {
        COLUMN_NAME: "lbl",
        align: "center",
        search: false,
      },
      {
        COLUMN_NAME: "home_url",
        width: 180,
      },
      {
        COLUMN_NAME: "menu_ids",
        require: false,
        COLUMN_COMMENT: "菜单权限",
        search: true,
        foreignKey: {
          showType: "dialog",
        },
      },
      {
        COLUMN_NAME: "permit_ids",
        require: false,
        COLUMN_COMMENT: "按钮权限",
        foreignKey: {
          showType: "dialog",
        },
      },
      {
        COLUMN_NAME: "data_permit_ids",
        require: false,
        COLUMN_COMMENT: "数据权限",
        foreignKey: {
          showType: "dialog",
          mod: "base",
          table: "data_permit",
          column: "id",
          multiple: true,
          notSetIdByLbl: true,
        },
      },
      {
        COLUMN_NAME: "field_permit_ids",
        require: false,
        COLUMN_COMMENT: "字段权限",
        foreignKey: {
          showType: "dialog",
        },
      },
      {
        COLUMN_NAME: "is_audit_msg",
        width: 140,
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 租户
  base_tenant: {
    opts: {
      cache: true,
      uniques: [
        [ "lbl" ],
      ],
      searchByKeyword: {
        prop: "keyword",
        fields: [ "code", "lbl" ],
        lbl: "关键字",
        placeholder: "关键字",
      },
      isUniApi: true,
    },
    columns: [
      {
        COLUMN_NAME: "code_seq",
        onlyCodegenDeno: true,
      },
      {
        COLUMN_NAME: "code",
        align: "center",
        width: 100,
        readonly: true,
        readonlyPlaceholder: "(自动生成)",
        autoCode: {
          prefix: "ZH",
          seq: "code_seq",
          seqPadStart0: 3,
        },
      },
      {
        COLUMN_NAME: "lbl",
        fixed: "left",
      },
      {
        COLUMN_NAME: "domain_ids",
        COLUMN_COMMENT: "所属域名",
        require: true,
        align: "left",
        width: 280,
        foreignKey: {
          hasSelectAdd: true,
          multipleSetDefault: true,
        },
      },
      {
        COLUMN_NAME: "menu_ids",
        require: false,
        COLUMN_COMMENT: "菜单权限",
        search: true,
        foreignKey: {
          showType: "dialog",
        },
      },
      {
        COLUMN_NAME: "title",
        width: 160,
      },
      {
        COLUMN_NAME: "info",
        width: 180,
        align: "left",
      },
      {
        COLUMN_NAME: "lang_id",
        align: "center",
        modelLabel: "lang_id_lbl",
        isCascadeUpdateModelLabel: true,
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 域名
  base_domain: {
    opts: {
      cache: true,
      uniques: [
        [ "lbl" ],
      ],
      isUniApi: true,
    },
    columns: [
      {
        COLUMN_NAME: "protocol",
        width: 100,
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
        width: 280,
        fixed: "left",
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 用户
  base_usr: {
    opts: {
      cache: true,
      ignoreCodegen: false,
      uniques: [
        [ "lbl" ],
        [ "username" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      searchByKeyword: {
        prop: "keyword",
        fields: [ "lbl", "username", "rem" ],
      },
      isUniApi: true,
      hasSelectInput: true,
    },
    columns: [
      {
        COLUMN_NAME: "img",
      },
      {
        COLUMN_NAME: "lbl",
        align: "center",
        fixed: false,
      },
      {
        COLUMN_NAME: "username",
        align: "center",
        require: true,
        search: true,
        sortable: true,
        width: 140,
      },
      {
        COLUMN_NAME: "password",
        noList: true,
        isPassword: true,
      },
      {
        COLUMN_NAME: "role_ids",
        COLUMN_COMMENT: "所属角色",
        search: true,
        width: 280,
        align: "left",
      },
      {
        COLUMN_NAME: "dept_ids",
        COLUMN_COMMENT: "所属部门",
        search: true,
        width: 240,
        align: "left",
      },
      {
        COLUMN_NAME: "org_ids",
        require: false,
        COLUMN_COMMENT: "所属组织",
        search: true,
        width: 280,
        align: "left",
        foreignKey: {
          mod: "base",
          table: "org",
          column: "id",
          lbl: "lbl",
          multiple: true,
          type: "many2many",
          defaultSort: {
            prop: "order_by",
            order: "ascending",
          },
          selectType: "select",
          isSearchBySelectInput: false,
        },
      },
      {
        COLUMN_NAME: "default_org_id",
        require: false,
        width: 240,
        foreignKey: {
          table: "org",
          column: "id",
          lbl: "lbl",
          multiple: false,
          defaultSort: {
            prop: "order_by",
            order: "ascending",
          },
        },
        align: "left",
      },
      {
        COLUMN_NAME: "type",
        width: 120,
      },
      {
        COLUMN_NAME: "is_reject_msg",
        width: 120,
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "is_hidden",
        dict: "yes_no",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 登录日志
  base_login_log: {
    opts: {
      noAdd: true,
      noEdit: true,
      noImport: true,
      noExport: true,
      defaultSort: {
        prop: "create_time",
        order: "descending",
      },
    },
    columns: [
      {
        COLUMN_NAME: "type",
        align: "center",
        require: true,
        search: true,
        width: 100,
      },
      {
        COLUMN_NAME: "username",
        align: "center",
        require: true,
        search: true,
        width: 140,
      },
      {
        COLUMN_NAME: "is_succ",
        width: 100,
        search: true,
      },
      {
        COLUMN_NAME: "ip",
        width: 140,
        search: true,
      },
      {
        COLUMN_NAME: "create_time",
        COLUMN_COMMENT: "登录时间",
        search: true,
      },
    ],
  },
  // 菜单
  base_menu: {
    opts: {
      cache: true,
      uniques: [
        [ "parent_id", "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      list_tree: true,
      isUniApi: true,
    },
    columns: [
      {
        COLUMN_NAME: "parent_id",
        require: false,
        search: true,
        sortable: true,
        foreignKey: {
          table: "menu",
          column: "id",
          lbl: "lbl",
          defaultSort: {
            prop: "order_by",
            order: "ascending",
          },
        },
        align: "center",
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
        width: 180,
        require: true,
        search: true,
        align: "left",
        fixed: "left",
      },
      {
        COLUMN_NAME: "route_path",
        align: "left",
        width: 280,
        canSearch: true,
      },
      {
        COLUMN_NAME: "route_query",
        align: "left",
        width: 160,
      },
      {
        COLUMN_NAME: "is_home_hide",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "is_dyn_page",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "is_hidden",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ]
  },
  // 语言
  base_lang: {
    opts: {
      cache: true,
      uniques: [
        [ "code" ],
        [ "lbl" ],
      ],
    },
    columns: [
      {
        COLUMN_NAME: "code",
        require: true,
        search: true,
        width: 140,
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
        require: true,
        search: true,
        width: 140,
        align: "left",
        fixed: "left",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 国际化
  base_i18n: {
    opts: {
      cache: true,
      uniques: [
        [ "lang_id", "menu_id", "code" ],
      ],
      list_tree: "menu_id",
    },
    columns: [
      {
        COLUMN_NAME: "lang_id",
        require: true,
        search: true,
      },
      {
        COLUMN_NAME: "menu_id",
        search: true,
        require: false,
      },
      {
        COLUMN_NAME: "code",
        require: true,
        search: true,
        align: "left",
        width: 300,
      },
      {
        COLUMN_NAME: "lbl",
        require: true,
        search: true,
        align: "left",
        width: 300,
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 按钮权限
  base_permit: {
    opts: {
      cache: true,
      uniques: [
        [ "menu_id", "code" ],
      ],
      sys_fields: [
        "menu_id",
        "code",
      ],
      list_tree: "menu_id",
      noAdd: true,
      noDelete: true,
      noExport: true,
      noForceDelete: true,
    },
    columns: [
      {
        COLUMN_NAME: "menu_id",
        require: true,
        search: true,
        foreignKey: {
          mod: "base",
          table: "menu",
        },
        readonly: true,
      },
      {
        COLUMN_NAME: "code",
        require: true,
        search: true,
        width: 160,
        align: "left",
        fixed: false,
        readonly: true,
      },
      {
        COLUMN_NAME: "lbl",
        require: true,
        search: true,
        width: 160,
        align: "left",
        fixed: false,
      },
      {
        COLUMN_NAME: "order_by",
        readonly: true,
      },
      {
        COLUMN_NAME: "rem",
      },
    ],
  },
  // 数据权限
  base_data_permit: {
    opts: {
      cache: true,
      uniques: [
        [ "menu_id", "scope" ],
      ],
      sys_fields: [
        "menu_id",
        "scope",
      ],
      list_tree: "menu_id",
    },
    columns: [
      {
        COLUMN_NAME: "menu_id",
        require: true,
        search: true,
        foreignKey: {
          mod: "base",
          table: "menu",
        },
      },
      {
        COLUMN_NAME: "scope",
        require: true,
        search: true,
        width: 140,
        align: "center",
      },
      {
        COLUMN_NAME: "type",
        require: true,
        width: 140,
        align: "center",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 字段权限
  base_field_permit: {
    opts: {
      cache: true,
      uniques: [
        [ "menu_id", "code" ],
      ],
      sys_fields: [
        "menu_id",
        "code",
      ],
      list_tree: "menu_id",
      noAdd: true,
      noDelete: true,
      noExport: true,
      noForceDelete: true,
    },
    columns: [
      {
        COLUMN_NAME: "menu_id",
        require: true,
        search: true,
        foreignKey: {
          mod: "base",
          table: "menu",
        },
      },
      {
        COLUMN_NAME: "code",
        require: true,
        search: true,
        width: 160,
        align: "left",
        fixed: false,
        readonly: true,
      },
      {
        COLUMN_NAME: "lbl",
        require: true,
        search: true,
        width: 160,
        align: "left",
        fixed: false,
      },
      {
        COLUMN_NAME: "order_by",
        readonly: true,
      },
      {
        COLUMN_NAME: "rem",
      },
    ],
  },
  // 系统选项
  base_options: {
    opts: {
      cache: true,
      uniques: [
        [ "lbl", "ky" ],
      ],
      sys_fields: [
        "lbl",
        "ky",
      ],
      isRealData: false,
      searchByKeyword: {
        prop: "keyword",
        fields: [ "lbl", "ky", "val", "rem" ],
        lbl: "关键字",
        placeholder: "关键字",
        showInPcList: true,
      },
    },
    columns: [
      {
        COLUMN_NAME: "lbl",
        search: false,
        width: 280,
        align: "left",
        fixed: "left",
      },
      {
        COLUMN_NAME: "ky",
        width: 140,
        align: "left",
      },
      {
        COLUMN_NAME: "val",
        search: false,
        width: 140,
        align: "left",
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 业务选项
  base_optbiz: {
    opts: {
      cache: true,
      uniques: [
        [ "lbl", "ky" ],
      ],
      sys_fields: [
        "lbl",
        "ky",
      ],
      isRealData: false,
      searchByKeyword: {
        prop: "keyword",
        fields: [ "lbl", "ky", "val", "rem" ],
        lbl: "关键字",
        placeholder: "关键字",
        showInPcList: true,
      },
    },
    columns: [
      {
        COLUMN_NAME: "lbl",
        search: false,
        width: 280,
        align: "left",
        fixed: "left",
      },
      {
        COLUMN_NAME: "ky",
        width: 240,
        align: "left",
        search: false,
      },
      {
        COLUMN_NAME: "val",
        search: false,
        width: 180,
        align: "left",
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 操作记录
  base_operation_record: {
    opts: {
      noAdd: true,
      noEdit: true,
      noImport: true,
      noExport: true,
      defaultSort: {
        prop: "create_time",
        order: "descending",
      },
    },
    columns: [
      {
        COLUMN_NAME: "module",
        width: 120,
        noList: true,
      },
      {
        COLUMN_NAME: "module_lbl",
        search: true,
        width: 180,
      },
      {
        COLUMN_NAME: "method",
        width: 120,
        noList: true,
      },
      {
        COLUMN_NAME: "method_lbl",
        search: true,
        width: 180,
      },
      {
        COLUMN_NAME: "lbl",
        search: true,
        width: 180,
        fixed: false,
        align: "center",
      },
      {
        COLUMN_NAME: "time",
      },
      {
        COLUMN_NAME: "old_data",
        align: "left",
        width: 100,
        noDetail: true,
      },
      {
        COLUMN_NAME: "new_data",
        align: "left",
        width: 100,
        noDetail: true,
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
        search: true,
      },
    ],
  },
  // 组织
  base_org: {
    opts: {
      cache: true,
      uniques: [
        [ "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      isUniApi: true,
    },
    columns: [
      {
        COLUMN_NAME: "lbl",
        width: 280,
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 部门
  base_dept: {
    opts: {
      cache: true,
      uniques: [
        [ "parent_id", "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      list_tree: true,
      hasSelectInput: true,
      isUniApi: true,
    },
    columns: [
      {
        COLUMN_NAME: "parent_id",
        require: false,
        foreignKey: {
          mod: "base",
          table: "dept",
          column: "id",
          lbl: "lbl",
          defaultSort: {
            prop: "order_by",
            order: "ascending",
          },
        },
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
        require: true,
        search: true,
        width: 180,
        align: "left",
        fixed: "left",
      },
      {
        COLUMN_NAME: "usr_ids",
        COLUMN_COMMENT: "部门负责人",
        width: 200,
      },
      {
        COLUMN_NAME: "is_locked",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "org_id",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 系统字典
  base_dict: {
    opts: {
      cache: true,
      uniques: [
        [ "code" ],
        [ "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      sys_fields: [
        "code",
        "type",
        "is_enabled",
      ],
      inlineForeignTabs: [
        {
          mod: "base",
          table: "dict_detail",
          label: "系统字典明细",
          column: "dict_id",
        },
      ],
      searchByKeyword: {
        prop: "keyword",
        fields: [ "code", "lbl", "rem" ],
        lbl: "关键字",
        placeholder: "关键字",
      },
    },
    columns: [
      {
        COLUMN_NAME: "code",
        align: "left",
        require: true,
        search: true,
        width: 240,
        foreignTabs: [
          {
            mod: "base",
            table: "dict_detail",
            label: "系统字典明细",
            column: "dict_id",
          },
        ],
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
        align: "left",
        require: true,
        search: true,
        width: 240,
        fixed: "left",
      },
      {
        COLUMN_NAME: "type",
        require: true,
        width: 100,
      },
      {
        COLUMN_NAME: "is_add",
        onlyCodegenDeno: true,
        onlyCodegenDenoButApi: true,
      },
      {
        COLUMN_NAME: "is_enabled",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 系统字典明细
  base_dict_detail: {
    opts: {
      cache: true,
      uniques: [
        [ "dict_id", "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      sys_fields: [
        "val",
      ],
    },
    columns: [
      {
        COLUMN_NAME: "dict_id",
        align: "left",
        require: true,
        search: true,
        width: 240,
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
        align: "left",
        require: true,
        search: true,
        width: 240,
        fixed: "left",
      },
      {
        COLUMN_NAME: "val",
        align: "left",
        require: true,
        search: true,
        width: 240,
      },
      {
        COLUMN_NAME: "is_enabled",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
        width: 220,
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 业务字典
  base_dictbiz: {
    opts: {
      cache: true,
      uniques: [
        [ "code" ],
        [ "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      inlineForeignTabs: [
        {
          mod: "base",
          table: "dictbiz_detail",
          label: "业务字典明细",
          column: "dictbiz_id",
        },
      ],
      searchByKeyword: {
        prop: "keyword",
        fields: [ "code", "lbl", "rem" ],
        lbl: "关键字",
        placeholder: "关键字",
      },
    },
    columns: [
      {
        COLUMN_NAME: "code",
        align: "left",
        require: true,
        search: true,
        width: 240,
        foreignTabs: [
          {
            mod: "base",
            table: "dictbiz_detail",
            label: "业务字典",
            column: "dictbiz_id",
          },
        ],
      },
      {
        COLUMN_NAME: "lbl",
        align: "left",
        require: true,
        search: true,
        width: 240,
      },
      {
        COLUMN_NAME: "is_add",
        onlyCodegenDeno: true,
        onlyCodegenDenoButApi: true,
      },
      {
        COLUMN_NAME: "type",
        require: true,
        width: 100,
      },
      {
        COLUMN_NAME: "is_enabled",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 业务字典明细
  base_dictbiz_detail: {
    opts: {
      cache: true,
      uniques: [
        [ "dictbiz_id", "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
    },
    columns: [
      {
        COLUMN_NAME: "dictbiz_id",
        align: "left",
        require: true,
        search: true,
        width: 240,
      },
      {
        COLUMN_NAME: "lbl",
        align: "left",
        require: true,
        search: true,
        width: 240,
      },
      {
        COLUMN_NAME: "val",
        align: "left",
        require: true,
        search: true,
        width: 240,
      },
      {
        COLUMN_NAME: "is_enabled",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
        width: 220,
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 图标库
  base_icon: {
    opts: {
      cache: true,
      uniques: [
        [ "code" ],
        [ "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
    },
    columns: [
      {
        COLUMN_NAME: "img",
        isIcon: true,
      },
      {
        COLUMN_NAME: "code",
        require: true,
        search: true,
        width: 120,
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
        width: 120,
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 动态页面
  base_dyn_page: {
    opts: {
      cache: true,
      uniques: [
        [ "lbl" ],
      ],
      inlineForeignTabs: [
        {
          mod: "base",
          table: "dyn_page_field",
          label: "动态页面字段",
          column: "dyn_page_id",
          uni_list_page_fields: [
            "code",
            "lbl",
            "type",
          ],
        },
      ],
      hasSelectInput: true,
      detailCustomDialogType: "large",
      isUniPage: {
        list_page: {
          search_fields: [ "lbl", "code" ],
          lbl_field: "lbl",
          lbl2_fields: [ "code" ],
          right_field: "create_time",
        },
      },
    },
    columns: [
      {
        COLUMN_NAME: "code_seq",
        onlyCodegenDeno: true,
      },
      {
        COLUMN_NAME: "code",
        width: 140,
        autoCode: {
          prefix: "/dyn/pg",
          seqPadStart0: 0,
          seq: "code_seq",
        },
        require: false,
        fixed: "left",
      },
      {
        COLUMN_NAME: "lbl",
      },
      {
        COLUMN_NAME: "parent_menu_id",
        COLUMN_COMMENT: "父菜单",
        width: 200,
        isVirtual: true,
        foreignKey: {
          mod: "base",
          table: "menu",
        },
      },
      {
        COLUMN_NAME: "role_ids",
        COLUMN_COMMENT: "所属角色",
        width: 200,
        require: false,
        isVirtual: true,
      },
      {
        COLUMN_NAME: "order_by",
      },
      {
        COLUMN_NAME: "is_enabled",
      },
      {
        COLUMN_NAME: "rem",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 动态页面字段
  base_dyn_page_field: {
    opts: {
      uniques: [
        [ "dyn_page_id", "lbl" ],
      ],
      defaultSort: {
        prop: "order_by",
        order: "ascending",
      },
      isUniPage: {
        list_page: {
          search_fields: [ "lbl", "code" ],
          lbl_field: "lbl",
          lbl2_fields: [ "code" ],
          right_field: "",
        },
      },
    },
    columns: [
      {
        COLUMN_NAME: "code_seq",
        onlyCodegenDeno: true,
      },
      {
        COLUMN_NAME: "code",
        width: 140,
        autoCode: {
          prefix: "fld_",
          seqPadStart0: 0,
          seq: "code_seq",
        },
        align: "center",
        fixed: "left",
        require: false,
      },
      {
        COLUMN_NAME: "dyn_page_id",
        require: true,
        search: true,
        foreignKey: {
          selectType: "selectInput",
          isSearchByLbl: true,
        },
      },
      {
        COLUMN_NAME: "lbl",
      },
      {
        COLUMN_NAME: "type",
        width: 120,
      },
      {
        COLUMN_NAME: "attrs",
        align: "center",
        width: 200,
      },
      {
        COLUMN_NAME: "formula",
        width: 180,
      },
      {
        COLUMN_NAME: "is_required",
        isCheckbox: true,
      },
      {
        COLUMN_NAME: "is_search",
        isCheckbox: true,
      },
      {
        COLUMN_NAME: "width",
      },
      {
        COLUMN_NAME: "align",
        width: 100,
      },
      {
        COLUMN_NAME: "is_mobile_list",
        isCheckbox: true,
        width: 100,
      },
      {
        COLUMN_NAME: "is_mobile_search",
        isCheckbox: true,
        width: 100,
      },
      {
        COLUMN_NAME: "is_enabled",
        isCheckbox: true,
      },
      {
        COLUMN_NAME: "order_by",
      },
    ],
  },
  // 动态页面值
  base_dyn_page_val: {
    opts: {
      uniques: [
        [ "ref_code", "ref_id", "code" ],
      ],
      onlyCodegenDeno: true,
    },
    columns: [
      {
        COLUMN_NAME: "ref_code",
      },
      {
        COLUMN_NAME: "ref_id",
        notForeignKeyById: true,
        canSearch: true,
        searchByArray: true,
      },
      {
        COLUMN_NAME: "code",
      },
      {
        COLUMN_NAME: "lbl",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 动态页面数据
  base_dyn_page_data: {
    opts: {
      isUseDynPageFields: true,
      isUniPage: {
        list_page: {
          search_fields: [ "ref_code" ],
          lbl_field: "ref_code",
          lbl2_fields: [ "ref_code" ],
          right_field: "",
        },
      },
    },
    columns: [
      {
        COLUMN_NAME: "ref_code",
        canSearch: true,
        noDetail: true,
        noList: true,
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 系统日志
  base_server_log: {
    opts: {
      noAdd: true,
      noCopy: true,
      noEdit: true,
      noDelete: true,
      noRevert: true,
      noForceDelete: true,
      noImport: true,
      noExport: true,
      defaultSort: {
        prop: "log_time",
        order: "descending",
      },
    },
    columns: [
      {
        COLUMN_NAME: "log_date",
        search: true,
        width: 110,
        align: "center",
      },
      {
        COLUMN_NAME: "log_time",
        width: 200,
        align: "center",
        sortable: true,
      },
      {
        COLUMN_NAME: "level",
        search: true,
        width: 80,
        align: "center",
      },
      {
        COLUMN_NAME: "module",
        search: true,
        width: 420,
        align: "left",
      },
      {
        COLUMN_NAME: "req_id",
        notForeignKeyById: true,
        search: true,
        width: 140,
        align: "center",
      },
      {
        COLUMN_NAME: "content",
        search: true,
        isTextarea: true,
        width: 500,
        align: "left",
        whitespacePre: true,
        showOverflowTooltip: true,
      },
    ],
  },
  // 消息
  base_message: {
    opts: {
      defaultSort: {
        prop: "create_time",
        order: "descending",
      },
      lbl_field: "content",
      searchByKeyword: {
        prop: "keyword",
        fields: [ "title", "content" ],
        lbl: "关键字",
        placeholder: "关键字",
      },
      isUniPage: {
        list_page: {
          search_fields: [ "keyword" ],
          lbl_field: "content",
          lbl2_fields: [ "title" ],
          right_field: "create_time",
        },
      },
    },
    columns: [
      {
        COLUMN_NAME: "category",
        align: "center",
        search: true,
        width: 120,
        dictHasSelectAdd: true,
      },
      {
        COLUMN_NAME: "channel",
        align: "center",
        width: 120,
        search: true,
      },
      {
        COLUMN_NAME: "title",
        require: true,
        search: true,
        width: 240,
        align: "left",
      },
      {
        COLUMN_NAME: "content",
        align: "left",
        width: 320,
        noList: true,
      },
      {
        COLUMN_NAME: "route_path",
        align: "left",
        width: 240,
        search: true,
      },
      {
        COLUMN_NAME: "route_query",
        align: "left",
        width: 240,
        noList: true,
      },
      {
        COLUMN_NAME: "sender_usr_id",
        modelLabel: "sender_usr_id_lbl",
        foreignKey: {
          mod: "base",
          table: "usr",
          column: "id",
          lbl: "lbl",
        },
        search: true,
      },
      {
        COLUMN_NAME: "is_sys_msg",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "is_pinned",
        isSwitch: false,
      },
      {
        COLUMN_NAME: "sys_message_id",
        notForeignKeyById: true,
        readonly: true,
        noList: true,
        noDetail: true,
      },
      {
        COLUMN_NAME: "org_id",
        require: false,
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
        search: true,
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
  // 消息接收人
  base_message_receiver: {
    opts: {
      defaultSort: {
        prop: "create_time",
        order: "descending",
      },
    },
    columns: [
      {
        COLUMN_NAME: "message_id",
        require: true,
        search: true,
        foreignKey: {
          lbl: "content",
          selectType: "selectInput",
          isSearchBySelectInput: true,
        },
      },
      {
        COLUMN_NAME: "receiver_usr_id",
        modelLabel: "receiver_usr_id_lbl",
        require: true,
        search: true,
        foreignKey: {
          mod: "base",
          table: "usr",
          column: "id",
          lbl: "lbl",
          selectType: "selectInput",
          isSearchBySelectInput: true,
        },
      },
      {
        COLUMN_NAME: "is_read",
        isSwitch: false,
        search: true,
        width: 100,
      },
      {
        COLUMN_NAME: "read_time",
        search: true,
      },
      {
        COLUMN_NAME: "org_id",
      },
      {
        COLUMN_NAME: "create_usr_id",
      },
      {
        COLUMN_NAME: "create_time",
        search: true,
      },
      {
        COLUMN_NAME: "update_usr_id",
      },
      {
        COLUMN_NAME: "update_time",
      },
    ],
  },
});
