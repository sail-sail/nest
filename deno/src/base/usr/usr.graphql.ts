import { defineGraphql } from "/lib/context.ts";

import * as usr_resolver from "./usr.resolver.ts";

defineGraphql(usr_resolver, /* GraphQL */ `

  type GetLoginInfoOrgIdModels {
    id: OrgId!
    lbl: String!
  }

  type GetLoginInfo {
    "用户 ID"
    usr_id: UsrId!
    lbl: String!
    username: String!
    role_codes: [String!]!
    lang: String
    tenant_id: TenantId!
    org_id: OrgId
    org_id_models: [GetLoginInfoOrgIdModels!]!
  }
  
  type LoginModel {
    usr_id: UsrId!
    username: String!
    tenant_id: TenantId!
    org_id: OrgId
    authorization: String!
    lang: String
    lbl: String!
    role_codes: [String!]!
    org_id_models: [GetLoginInfoOrgIdModels!]!
  }
  
  input LoginInput {
    username: String!
    password: String!
    tenant_id: TenantId!
    org_id: OrgId
  }
  
  input ChangePasswordInput {
    oldPassword: String!
    password: String!
    confirmPassword: String!
  }
  
  type Mutation {
    "登录"
    login(input: LoginInput!): LoginModel!
    "切换语言"
    selectLang(lang: String!): String!
    "修改密码"
    changePassword(
      input: ChangePasswordInput!
    ): Boolean!
  }
  
  type Query {
    "获取登录信息"
    getLoginInfo: GetLoginInfo!
  }
  
`);
