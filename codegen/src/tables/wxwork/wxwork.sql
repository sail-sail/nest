-- 企微应用
drop table if exists `wxwork_wxw_app`;
CREATE TABLE if not exists `wxwork_wxw_app` (
  `id` varchar(22) NOT NULL COMMENT 'ID',
  `lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '应用名称',
  `corpid` varchar(18) NOT NULL DEFAULT '' COMMENT '企业ID',
  `agentid` varchar(7) NOT NULL DEFAULT '' COMMENT '应用ID',
  `domain_id` varchar(22) NOT NULL DEFAULT '' COMMENT '可信域名',
  `corpsecret` varchar(120) NOT NULL DEFAULT '' COMMENT '应用密钥',
  `notify_token` varchar(512) NOT NULL DEFAULT '' COMMENT '应用回调Token',
  `notify_aeskey` varchar(512) NOT NULL DEFAULT '' COMMENT '应用回调AESKey',
  `contactsecret` varchar(120) NOT NULL DEFAULT '' COMMENT '通讯录密钥',
  `contact_notify_token` varchar(512) NOT NULL DEFAULT '' COMMENT '通讯录回调Token',
  `contact_notify_aeskey` varchar(512) NOT NULL DEFAULT '' COMMENT '通讯录回调AESKey',
  `is_send_msg` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '发送企微消息,dict:yes_no',
  `is_locked` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '锁定,dict:is_locked',
  `is_enabled` tinyint unsigned NOT NULL DEFAULT 1 COMMENT '启用,dict:is_enabled',
  `order_by` int(11) unsigned NOT NULL DEFAULT 1 COMMENT '排序',
  `rem` varchar(100) NOT NULL DEFAULT '' COMMENT '备注',
  `org_id` varchar(22) NOT NULL DEFAULT '' COMMENT '所属组织',
  `org_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '所属组织',
  `tenant_id` varchar(22) NOT NULL DEFAULT '' COMMENT '租户',
  `create_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_time` datetime DEFAULT NULL COMMENT '创建时间',
  `update_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_time` datetime DEFAULT NULL COMMENT '更新时间',
  `is_deleted` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '删除,dict:is_deleted',
  `delete_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_time` datetime DEFAULT NULL COMMENT '删除时间',
  INDEX (`tenant_id`, `is_deleted`, `lbl`),
  INDEX (`tenant_id`, `is_deleted`, `corpid`, `agentid`),
  INDEX (`tenant_id`, `is_deleted`, `domain_id`),
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_as_cs COMMENT='企微应用';

-- 企微应用接口凭据
drop table if exists `wxwork_wxw_app_token`;
CREATE TABLE `wxwork_wxw_app_token` (
  `id` varchar(22) NOT NULL COMMENT 'ID',
  `wxw_app_id` varchar(22) NOT NULL DEFAULT '' COMMENT '企微应用',
  `type` varchar(10) NOT NULL DEFAULT 'corp' COMMENT '类型corp和contact',
  `corpid` varchar(18) NOT NULL DEFAULT '' COMMENT '企业ID',
  `corpsecret` varchar(120) NOT NULL DEFAULT '' COMMENT '密钥',
  `contactsecret` varchar(120) NOT NULL DEFAULT '' COMMENT '通讯录密钥',
  `access_token` varchar(600) NOT NULL DEFAULT '' COMMENT '令牌',
  `token_time` datetime DEFAULT NULL COMMENT '令牌创建时间',
  `expires_in` int unsigned NOT NULL DEFAULT 7200 COMMENT '令牌超时时间',
  `jsapi_ticket` varchar(600) NOT NULL DEFAULT '' COMMENT '企业jsapi_ticket',
  `jsapi_ticket_time` datetime DEFAULT NULL COMMENT '企业jsapi_ticket创建时间',
  `jsapi_ticket_expires_in` int unsigned NOT NULL DEFAULT 7200 COMMENT '企业jsapi_ticket超时时间',
  `jsapi_ticket_agent_config` varchar(600) NOT NULL DEFAULT '' COMMENT '应用jsapi_ticket',
  `jsapi_ticket_agent_config_time` datetime DEFAULT NULL COMMENT '应用jsapi_ticket创建时间',
  `jsapi_ticket_agent_config_expires_in` int unsigned NOT NULL DEFAULT 7200 COMMENT '应用jsapi_ticket超时时间',
  `tenant_id` varchar(22) NOT NULL DEFAULT '' COMMENT '租户',
  `create_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_time` datetime DEFAULT NULL COMMENT '创建时间',
  `update_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_time` datetime DEFAULT NULL COMMENT '更新时间',
  `is_deleted` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '删除,dict:is_deleted',
  `delete_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_time` datetime DEFAULT NULL COMMENT '删除时间',
  INDEX (`tenant_id`, `is_deleted`, `wxw_app_id`),
  INDEX (`tenant_id`, `is_deleted`, `access_token`),
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_as_cs COMMENT='企微应用接口凭据';

-- 企微用户
drop table if exists `wxwork_wxw_usr`;
CREATE TABLE `wxwork_wxw_usr` (
  `id` varchar(22) NOT NULL COMMENT 'ID',
  `wxw_app_id` varchar(22) NOT NULL DEFAULT '' COMMENT '企微应用',
  `corpid` varchar(18) NOT NULL DEFAULT '' COMMENT '企业ID',
  `agentid` varchar(7) NOT NULL DEFAULT '' COMMENT '应用ID',
  `lbl` varchar(44) NOT NULL DEFAULT '' COMMENT '姓名',
  `userid` varchar(64) NOT NULL DEFAULT '' COMMENT '企微用户',
  `mobile` varchar(11) NOT NULL DEFAULT '' COMMENT '手机号',
  `gender` varchar(1) NOT NULL DEFAULT '' COMMENT '性别',
  `email` varchar(64) NOT NULL DEFAULT '' COMMENT '邮箱',
  `biz_email` varchar(64) NOT NULL DEFAULT '' COMMENT '企业邮箱',
  `direct_leader` varchar(64) NOT NULL DEFAULT '' COMMENT '直属上级',
  `position` varchar(44) NOT NULL DEFAULT '' COMMENT '职位',
  `avatar` varchar(512) NOT NULL DEFAULT '' COMMENT '头像',
  `thumb_avatar` varchar(512) NOT NULL DEFAULT '' COMMENT '头像缩略图',
  `qr_code` varchar(512) NOT NULL DEFAULT '' COMMENT '个人二维码',
  `rem` varchar(100) NOT NULL DEFAULT '' COMMENT '备注',
  `tenant_id` varchar(22) NOT NULL DEFAULT '' COMMENT '租户',
  `create_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_time` datetime DEFAULT NULL COMMENT '创建时间',
  `update_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_time` datetime DEFAULT NULL COMMENT '更新时间',
  `is_deleted` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '删除,dict:is_deleted',
  `delete_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_time` datetime DEFAULT NULL COMMENT '删除时间',
  INDEX (`tenant_id`, `is_deleted`, `userid`),
  INDEX (`tenant_id`, `is_deleted`, `lbl`),
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_as_cs COMMENT='企微用户';

-- 企微消息
drop table if exists `wxwork_wxw_msg`;
CREATE TABLE `wxwork_wxw_msg` (
  `id` varchar(22) NOT NULL COMMENT 'ID',
  `wxw_app_id` varchar(22) NOT NULL DEFAULT '' COMMENT '企微应用',
  `errcode` varchar(5) NOT NULL DEFAULT '' COMMENT '发送状态,dict:wxw_msg_errcode',
  `touser` varchar(256) NOT NULL DEFAULT '' COMMENT '成员ID',
  `title` varchar(64) NOT NULL DEFAULT '' COMMENT '标题',
  `description` varchar(2048) NOT NULL DEFAULT '' COMMENT '描述',
  `url` varchar(1024) NOT NULL DEFAULT '' COMMENT '链接',
  `btntxt` varchar(4) NOT NULL DEFAULT '' COMMENT '按钮文字',
  `errmsg` varchar(256) NOT NULL DEFAULT '' COMMENT '错误信息',
  `msgid` varchar(255) NOT NULL DEFAULT '' COMMENT '消息ID',
  `tenant_id` varchar(22) NOT NULL DEFAULT '' COMMENT '租户',
  `create_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_time` datetime DEFAULT NULL COMMENT '创建时间',
  `update_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_time` datetime DEFAULT NULL COMMENT '更新时间',
  `is_deleted` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '删除,dict:is_deleted',
  `delete_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_time` datetime DEFAULT NULL COMMENT '删除时间',
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_as_cs COMMENT='企微消息';

-- 审批模板
drop table if exists `wxwork_wxw_oa_template`;
CREATE TABLE `wxwork_wxw_oa_template` (
  `id` varchar(22) NOT NULL COMMENT 'ID',
  `flow_img` varchar(22) NOT NULL DEFAULT '' COMMENT '流程图',
  `lbl` varchar(100) NOT NULL DEFAULT '' COMMENT '模板名称',
  `template_id` varchar(60) NOT NULL DEFAULT '' COMMENT '模板ID',
  `business_type` varchar(45) NOT NULL DEFAULT '' COMMENT '业务类型',
  `is_enabled` tinyint unsigned NOT NULL DEFAULT 1 COMMENT '启用,dict:is_enabled',
  `order_by` int unsigned NOT NULL DEFAULT 1 COMMENT '排序',
  `rem` varchar(100) NOT NULL DEFAULT '' COMMENT '备注',
  `org_id` varchar(22) NOT NULL DEFAULT '' COMMENT '组织',
  `org_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '组织',
  `tenant_id` varchar(22) NOT NULL DEFAULT '' COMMENT '租户',
  `create_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '创建人',
  `create_time` datetime DEFAULT NULL COMMENT '创建时间',
  `update_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '更新人',
  `update_time` datetime DEFAULT NULL COMMENT '更新时间',
  `is_deleted` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '删除,dict:is_deleted',
  `delete_usr_id` varchar(22) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_usr_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '删除人',
  `delete_time` datetime DEFAULT NULL COMMENT '删除时间',
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_as_cs COMMENT='审批模板';

-- https://developer.work.weixin.qq.com/document/path/91983
-- 审批申请详情
drop table if exists `wxwork_wxw_oa_approval_detail`;
CREATE TABLE if not exists `wxwork_wxw_oa_approval_detail` (
  `id` varchar(22) NOT NULL COMMENT 'ID',
  `sp_no` varchar(45) NOT NULL DEFAULT '' COMMENT '审批编号',
  `sp_name` varchar(100) NOT NULL DEFAULT '' COMMENT '审批申请类型名称',
  -- 申请单状态：1-审批中；2-已通过；3-已驳回；4-已撤销；6-通过后撤销；7-已删除；10-已支付 (is_sys=0, is_add=0)
  `sp_status` tinyint unsigned NOT NULL DEFAULT 0 COMMENT '审批申请状态,dict:wxw_oa_approval_detail_sp_status',
  `template_id` varchar(60) NOT NULL DEFAULT '' COMMENT '模板ID',
  `apply_time` datetime DEFAULT NULL COMMENT '审批申请提交时间',
  `applyer_userid` varchar(60) NOT NULL DEFAULT '' COMMENT '申请人',
  `batch_applyer_userid` varchar(60) NOT NULL DEFAULT '' COMMENT '批量申请人',
  `raw_data` text DEFAULT NULL COMMENT '原始数据',
  `org_id` varchar(22) NOT NULL DEFAULT '' COMMENT '组织',
  `org_id_lbl` varchar(45) NOT NULL DEFAULT '' COMMENT '组织',
  `tenant_id` varchar(22) NOT NULL DEFAULT '' COMMENT '租户',
  INDEX (`tenant_id`, `org_id`, `sp_no`),
  INDEX (`tenant_id`, `org_id`, `template_id`),
  INDEX (`tenant_id`, `org_id`, `apply_time`),
  INDEX (`tenant_id`, `org_id`, `applyer_userid`),
  PRIMARY KEY (`id`)
 ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_as_cs COMMENT='审批申请详情';