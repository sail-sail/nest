<template>
<div
  un-flex="~ [1_0_0] col"
  un-overflow-hidden
  un-w="full"
  un-h="full"
  un-p="l-1.5 r-1.5 t-1.5"
  un-box-border
>
  <div
    un-m="x-1.5"
    un-overflow-auto
  >
    <el-form
      ref="searchFormRef"
      
      size="default"
      :model="search"
      inline-message
      label-width="auto"
      
      un-grid="~ cols-[repeat(auto-fill,340px)]"
      un-gap="x-1.5 y-1.5"
      un-justify-items-end
      un-items-center
      
      @submit.prevent
      @keydown.enter="onSearch(true)"
    >
      
      <el-form-item
        label="关键字"
        prop="keyword"
      >
        <CustomInput
          v-model="search.keyword"
          placeholder="请输入 关键字"
          @clear="onSearchClear"
        ></CustomInput>
      </el-form-item>
      
      <template v-if="(showBuildIn || builtInSearch?.menu_ids == null)">
        <el-form-item
          label="菜单权限"
          prop="menu_ids"
        >
          <CustomTreeSelect
            v-model="menu_ids_search"
            :method="getTreeMenu"
            :options-map="((item: MenuModel) => {
              return {
                label: item.lbl,
                value: item.id,
              };
            })"
            placeholder="请选择 菜单权限"
            multiple
            @change="onSearch(false)"
          ></CustomTreeSelect>
        </el-form-item>
      </template>
      
      <template v-if="(showBuildIn || builtInSearch?.is_enabled == null)">
        <el-form-item
          label="启用"
          prop="is_enabled"
        >
          <DictSelect
            :model-value="is_enabled_search[0]"
            code="is_enabled"
            placeholder="请选择 启用"
            @update:model-value="($event != null && $event !== '') ? is_enabled_search = [ $event ] : is_enabled_search = [ ]"
            @change="onSearch(false)"
          ></DictSelect>
        </el-form-item>
      </template>
      
      <div
        class="search-ids-checked"
      >
        <div
          un-flex="~ nowrap"
          un-justify-evenly
          un-w="full"
        >
          <div
            un-flex="~ nowrap"
            un-items-center
            un-gap="x-1.5"
            un-min="w-31.5"
          >
            <el-checkbox
              v-model="idsChecked"
              :false-value="0"
              :true-value="1"
              :disabled="selectedIds.length === 0"
              @change="onIdsChecked"
            >
              <span>已选择</span>
              <span
                v-if="selectedIds.length > 0"
                un-m="l-0.5"
                un-text="blue"
              >
                {{ selectedIds.length }}
              </span>
            </el-checkbox>
            <el-icon
              v-show="selectedIds.length > 0"
              title="清空已选择"
              un-cursor-pointer
              un-text="hover:red"
              @click="onEmptySelected"
            >
              <ElIconRemove />
            </el-icon>
          </div>
          
          <el-checkbox
            v-if="!isLocked"
            v-model="search.is_deleted"
            :set="search.is_deleted = search.is_deleted ?? 0"
            :false-value="0"
            :true-value="1"
            @change="onRecycle"
          >
            <span>回收站</span>
          </el-checkbox>
        </div>
      </div>
      
      <div
        class="search-buttons"
      >
        
        <el-button
          un-m="l-3"
          plain
          type="primary"
          @click="onSearch(true)"
        >
          <template #icon>
            <ElIconSearch />
          </template>
          <span>查询</span>
        </el-button>
        
        <el-button
          plain
          @click="onSearchReset"
        >
          <template #icon>
            <ElIconDelete />
          </template>
          <span>重置</span>
        </el-button>
        
        <div
          un-m="l-2"
          un-flex="~"
          un-items-end
          un-h="full"
          un-gap="x-2"
        >
          
          <TableSearchStaging
            :search="search"
            :page-path="pagePath"
            :filename="__filename"
            @search="onSearchStaging"
          ></TableSearchStaging>
          
        </div>
        
      </div>
      
    </el-form>
  </div>
  <div
    un-m="x-1.5 t-1.5"
    un-flex="~ wrap"
    un-items-center
    un-gap="y-2"
  >
    <template v-if="search.is_deleted !== 1">
      
      <el-button
        v-if="permit('add', '新增') && !isLocked"
        plain
        type="primary"
        @click="openAdd"
      >
        <template #icon>
          <ElIconCirclePlus />
        </template>
        <span>新增</span>
      </el-button>
      
      <el-button
        v-if="permit('add', '复制') && !isLocked"
        plain
        type="primary"
        @click="openCopy"
      >
        <template #icon>
          <ElIconCopyDocument />
        </template>
        <span>复制</span>
      </el-button>
      
      <el-button
        v-if="permit('edit', '编辑') && !isLocked"
        plain
        type="primary"
        @click="openEdit"
      >
        <template #icon>
          <ElIconEdit />
        </template>
        <span>编辑</span>
      </el-button>
      
      <el-button
        v-if="permit('delete', '删除') && !isLocked"
        plain
        type="danger"
        @click="onDeleteByIds"
      >
        <template #icon>
          <ElIconCircleClose />
        </template>
        <span>删除</span>
      </el-button>
      
      <el-button
        plain
        @click="openView"
      >
        <template #icon>
          <ElIconReading />
        </template>
        <span>查看</span>
      </el-button>
      
      <el-button
        plain
        @click="onRefresh"
      >
        <template #icon>
          <ElIconRefresh />
        </template>
        <span>刷新</span>
      </el-button>
      
      <el-dropdown
        trigger="click"
        un-m="x-3"
      >
        
        <el-button
          plain
        >
          <span
            v-if="exportExcel.workerStatus === 'RUNNING'"
            un-text="red"
          >
            正在导出
          </span>
          <span
            v-else-if="exportExcel.loading"
            un-text="red"
          >
            正在为导出加载数据
          </span>
          <span
            v-else
          >
            更多操作
          </span>
          <el-icon
            un-m="l-1"
          >
            <ElIconArrowDown />
          </el-icon>
        </el-button>
        <template #dropdown>
          <el-dropdown-menu
            un-min="w-20"
            un-whitespace-nowrap
          >
            
            <el-dropdown-item
              v-if="permit('export', '导出') && exportExcel.workerStatus !== 'RUNNING' && !exportExcel.loading"
              un-justify-center
              @click="onExport"
            >
              <span>导出</span>
            </el-dropdown-item>
            
            <el-dropdown-item
              v-else-if="permit('export', '导出') && !exportExcel.loading"
              un-justify-center
              @click="onCancelExport"
            >
              <span un-text="red">取消导出</span>
            </el-dropdown-item>
            
            <el-dropdown-item
              v-if="permit('add', '新增') && permit('import', '导入') && !isLocked"
              un-justify-center
              @click="onImportExcel"
            >
              <span>导入</span>
            </el-dropdown-item>
            
            <el-dropdown-item
              v-if="permit('edit', '编辑') && !isLocked"
              un-justify-center
              @click="onEnableByIds(1)"
            >
              <span>启用</span>
            </el-dropdown-item>
            
            <el-dropdown-item
              v-if="permit('edit', '编辑') && !isLocked"
              un-justify-center
              @click="onEnableByIds(0)"
            >
              <span>禁用</span>
            </el-dropdown-item>
            
            <el-dropdown-item
              v-if="permit('edit', '编辑') && !isLocked"
              un-justify-center
              @click="onLockByIds(1)"
            >
              <span>锁定</span>
            </el-dropdown-item>
            
            <el-dropdown-item
              v-if="permit('edit', '编辑') && !isLocked"
              un-justify-center
              @click="onLockByIds(0)"
            >
              <span>解锁</span>
            </el-dropdown-item>
            
          </el-dropdown-menu>
        </template>
      </el-dropdown>
      
    </template>
    
    <template v-else>
      
      <el-button
        v-if="permit('delete', '还原') && !isLocked"
        plain
        type="primary"
        @click="onRevertByIds"
      >
        <template #icon>
          <ElIconCircleCheck />
        </template>
        <span>还原</span>
      </el-button>
      
      <el-button
        v-if="permit('force_delete', '彻底删除') && !isLocked"
        plain
        type="danger"
        @click="onForceDeleteByIds"
      >
        <template #icon>
          <ElIconCircleClose />
        </template>
        <span>彻底删除</span>
      </el-button>
      
      <el-button
        plain
        @click="openView"
      >
        <template #icon>
          <ElIconReading />
        </template>
        <span>查看</span>
      </el-button>
      
      <el-button
        plain
        @click="onSearch(true)"
      >
        <template #icon>
          <ElIconRefresh />
        </template>
        <span>刷新</span>
      </el-button>
      
      <el-dropdown
        v-if="permit('export', '导出')"
        trigger="click"
        un-m="x-3"
      >
        
        <el-button
          plain
        >
          <span
            v-if="exportExcel.workerStatus === 'RUNNING'"
          >
            正在导出
          </span>
          <span
            v-else-if="exportExcel.loading"
            un-text="red"
          >
            正在为导出加载数据
          </span>
          <span
            v-else
          >
            更多操作
          </span>
          <el-icon>
            <ElIconArrowDown />
          </el-icon>
        </el-button>
        <template #dropdown>
          <el-dropdown-menu
            un-min="w-20"
            un-whitespace-nowrap
          >
            
            <el-dropdown-item
              v-if="exportExcel.workerStatus !== 'RUNNING' && !exportExcel.loading"
              un-justify-center
              @click="onExport"
            >
              <span>导出</span>
            </el-dropdown-item>
            
            <el-dropdown-item
              v-else-if="!exportExcel.loading"
              un-justify-center
              @click="onCancelExport"
            >
              <span un-text="red">取消导出</span>
            </el-dropdown-item>
            
          </el-dropdown-menu>
        </template>
      </el-dropdown>
      
    </template>
    
    <div
      un-flex="[1_0_0]"
      un-overflow-hidden
    >
    </div>
    
    <TableShowColumns
      :table-columns="tableColumns"
      @reset-columns="resetColumns"
      @store-columns="storeColumns"
    >
      列操作
    </TableShowColumns>
    
  </div>
  <div
    un-flex="~ [1_0_0] col"
    un-overflow-hidden
    un-m="t-1.5"
  >
    <div
      un-flex="~ [1_0_0] col"
      un-overflow-hidden
    >
      <el-table
        ref="tableRef"
        v-header-order-drag="() => ({ tableColumns, storeColumns })"
        :data="tableData"
        :row-class-name="rowClassName"
        border
        size="small"
        height="100%"
        row-key="id"
        :default-sort="defaultSort"
        :empty-text="inited ? undefined : '加载中...'"
        @select="onSelect"
        @select-all="onSelect"
        @row-click="onRow"
        @sort-change="onSortChange"
        @header-dragend="headerDragend"
        @row-dblclick="onRowDblclick"
        @keydown.escape="onEmptySelected"
        @keydown.ctrl.delete.stop="onDeleteByIds"
        @keydown.enter="onRowEnter"
        @keydown.up="onRowUp"
        @keydown.down="onRowDown"
        @keydown.left="onRowLeft"
        @keydown.right="onRowRight"
        @keydown.home="onRowHome"
        @keydown.end="onRowEnd"
        @keydown.page-up="onPageUp"
        @keydown.page-down="onPageDown"
        @keydown.ctrl.i="onInsert"
      >
        
        <el-table-column
          prop="id"
          type="selection"
          align="center"
          width="50"
        ></el-table-column>
        
        <template
          v-for="col in tableColumns"
          :key="col.prop"
        >
          
          <!-- 编码 -->
          <template v-if="'code' === col.prop && (showBuildIn || builtInSearch?.code == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
          <!-- 名称 -->
          <template v-else-if="'lbl' === col.prop && (showBuildIn || builtInSearch?.lbl == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
          <!-- 首页 -->
          <template v-else-if="'home_url' === col.prop">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                {{ row.home_url_lbl }}
              </template>
            </el-table-column>
          </template>
          
          <!-- 菜单权限 -->
          <template v-else-if="'menu_ids_lbl' === col.prop && (showBuildIn || builtInSearch?.menu_ids == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <el-link
                  type="primary"
                  un-min="w-7.5"
                  @click="onMenu_ids(row)"
                >
                  {{ row.menu_ids?.length || 0 }}
                </el-link>
              </template>
            </el-table-column>
          </template>
          
          <!-- 按钮权限 -->
          <template v-else-if="'permit_ids_lbl' === col.prop && (showBuildIn || builtInSearch?.permit_ids == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <el-link
                  type="primary"
                  un-min="w-7.5"
                  @click="onPermit_ids(row)"
                >
                  {{ row.permit_ids?.length || 0 }}
                </el-link>
              </template>
            </el-table-column>
          </template>
          
          <!-- 数据权限 -->
          <template v-else-if="'data_permit_ids_lbl' === col.prop && (showBuildIn || builtInSearch?.data_permit_ids == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <el-link
                  type="primary"
                  un-min="w-7.5"
                  @click="onData_permit_ids(row)"
                >
                  {{ row.data_permit_ids?.length || 0 }}
                </el-link>
              </template>
            </el-table-column>
          </template>
          
          <!-- 字段权限 -->
          <template v-else-if="'field_permit_ids_lbl' === col.prop && (showBuildIn || builtInSearch?.field_permit_ids == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <el-link
                  type="primary"
                  un-min="w-7.5"
                  @click="onField_permit_ids(row)"
                >
                  {{ row.field_permit_ids?.length || 0 }}
                </el-link>
              </template>
            </el-table-column>
          </template>
          
          <!-- 接收审核消息 -->
          <template v-else-if="'is_audit_msg_lbl' === col.prop">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <CustomSwitch
                  v-if="permit('edit', '编辑') && row.is_locked !== 1 && row.is_deleted !== 1 && !isLocked"
                  v-model="row.is_audit_msg"
                  @change="onIs_audit_msg(row.id, row.is_audit_msg)"
                ></CustomSwitch>
              </template>
            </el-table-column>
          </template>
          
          <!-- 锁定 -->
          <template v-else-if="'is_locked_lbl' === col.prop">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <CustomSwitch
                  v-if="permit('edit', '编辑') && row.is_deleted !== 1 && !isLocked"
                  v-model="row.is_locked"
                  @change="onIs_locked(row.id, row.is_locked)"
                ></CustomSwitch>
              </template>
            </el-table-column>
          </template>
          
          <!-- 启用 -->
          <template v-else-if="'is_enabled_lbl' === col.prop && (showBuildIn || builtInSearch?.is_enabled == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <CustomSwitch
                  v-if="permit('edit', '编辑') && row.is_locked !== 1 && row.is_deleted !== 1 && !isLocked"
                  v-model="row.is_enabled"
                  @change="onIs_enabled(row.id, row.is_enabled)"
                ></CustomSwitch>
              </template>
            </el-table-column>
          </template>
          
          <!-- 排序 -->
          <template v-else-if="'order_by' === col.prop">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
              <template #default="{ row }">
                <CustomInputNumber
                  v-if="permit('edit', '编辑') && row.is_locked !== 1 && row.is_deleted !== 1 && !isLocked"
                  v-model="row.order_by"
                  :min="0"
                  @change="updateByIdRole(
                    row.id,
                    {
                      order_by: row.order_by,
                    },
                    { notLoading: true },
                  )"
                  @keydown.stop
                  @dblclick.stop
                  @keydown.enter="() => tableFocus()"
                ></CustomInputNumber>
              </template>
            </el-table-column>
          </template>
          
          <!-- 备注 -->
          <template v-else-if="'rem' === col.prop && (showBuildIn || builtInSearch?.rem == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
          <!-- 创建人 -->
          <template v-else-if="'create_usr_id_lbl' === col.prop && (showBuildIn || builtInSearch?.create_usr_id == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
          <!-- 创建时间 -->
          <template v-else-if="'create_time_lbl' === col.prop">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
          <!-- 更新人 -->
          <template v-else-if="'update_usr_id_lbl' === col.prop && (showBuildIn || builtInSearch?.update_usr_id == null)">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
          <!-- 更新时间 -->
          <template v-else-if="'update_time_lbl' === col.prop">
            <!-- @vue-generic {RoleModel} -->
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
          <template v-else>
            <el-table-column
              v-if="col.hide !== true"
              v-bind="col"
            >
            </el-table-column>
          </template>
          
        </template>
        
      </el-table>
    </div>
    <div
      un-flex="~"
      un-justify="end"
      un-items="center"
      un-h="10"
    >
      <el-pagination
        v-if="isPagination"
        :page-sizes="pageSizes"
        :page-size="page.size"
        layout="total, sizes, prev, pager, next, jumper"
        :current-page="page.current"
        :total="page.total"
        @size-change="pgSizeChg"
        @current-change="pgCurrentChg"
      ></el-pagination>
      <el-pagination
        v-else
        layout="total"
        :total="page.total"
      ></el-pagination>
    </div>
  </div>
  
  <!-- 菜单权限 -->
  <ListSelectDialog
    ref="menu_idsListSelectDialogRef"
    v-slot="listSelectProps"
    :is-locked="isLocked"
  >
    <MenuTreeList
      :tenant_ids="[ usrStore.tenant_id ]"
      :is_current_tenant="1"
      is_enabled="1"
      :is_hidden="[0,1]"
      :props-not-reset="[ 'is_enabled' ]"
      v-bind="listSelectProps"
    ></MenuTreeList>
  </ListSelectDialog>
  
  <!-- 按钮权限 -->
  <ListSelectDialog
    ref="permit_idsListSelectDialogRef"
    v-slot="listSelectProps"
    :is-locked="isLocked"
  >
    <PermitTreeList
      :is_current_tenant="1"
      is_enabled="1"
      :is_hidden="[0,1]"
      :props-not-reset="[ 'is_enabled' ]"
      v-bind="listSelectProps"
    ></PermitTreeList>
  </ListSelectDialog>
  
  <!-- 数据权限 -->
  <ListSelectDialog
    ref="data_permit_idsListSelectDialogRef"
    v-slot="listSelectProps"
    :is-locked="isLocked"
  >
    <DataPermitTreeList
      :is_current_tenant="1"
      is_enabled="1"
      :props-not-reset="[ 'is_enabled' ]"
      v-bind="listSelectProps"
    ></DataPermitTreeList>
  </ListSelectDialog>
  
  <!-- 字段权限 -->
  <ListSelectDialog
    ref="field_permit_idsListSelectDialogRef"
    v-slot="listSelectProps"
    :is-locked="isLocked"
  >
    <FieldPermitTreeList
      :is_current_tenant="1"
      is_enabled="1"
      :props-not-reset="[ 'is_enabled' ]"
      v-bind="listSelectProps"
    ></FieldPermitTreeList>
  </ListSelectDialog>
  
  <Detail
    ref="detailRef"
  ></Detail>
  
  <UploadFileDialog
    ref="uploadFileDialogRef"
    @download-import-template="onDownloadImportTemplate"
  ></UploadFileDialog>
  
  <ImportPercentageDialog
    :percentage="importPercentage"
    :dialog-visible="isImporting"
    @stop="stopImport"
  ></ImportPercentageDialog>
  
</div>
</template>

<script lang="ts" setup>
import Detail from "./Detail.vue";

import MenuTreeList from "../menu/TreeList.vue";

import PermitTreeList from "../permit/TreeList.vue";

import DataPermitTreeList from "../data_permit/TreeList.vue";

import FieldPermitTreeList from "../field_permit/TreeList.vue";

import {
  getPagePathRole,
  findAllRole,
  findCountRole,
  revertByIdsRole,
  deleteByIdsRole,
  forceDeleteByIdsRole,
  enableByIdsRole,
  lockByIdsRole,
  useExportExcelRole,
  updateByIdRole,
  importModelsRole,
  useDownloadImportTemplateRole,
} from "./Api.ts";

import {
  getTreeMenu,
} from "@/views/base/menu/Api.ts";

defineOptions({
  name: "角色",
});

const pagePath = getPagePathRole();
// @ts-ignore
const __filename = new URL(import.meta.url).pathname;
const pageName = getCurrentInstance()?.type?.name as string;
const usrStore = useUsrStore();
const permitStore = usePermitStore();
const dirtyStore = useDirtyStore();

const clearDirty = dirtyStore.onDirty(onRefresh, pageName);

const {
  permit,
  permitAsync,
} = permitStore.getPermit(pagePath);

let inited = $ref(false);

const emit = defineEmits<{
  selectedIdsChg: [ RoleId[] ],
  add: [ RoleId[] ],
  edit: [ RoleId[] ],
  remove: [ number ],
  revert: [ number ],
  refresh: [ ],
  beforeSearchReset: [ ],
  rowEnter: [ KeyboardEvent? ],
  rowDblclick: [ RoleModel ],
}>();

const props = defineProps<{
  is_deleted?: string;
  showBuildIn?: string;
  isPagination?: string;
  isLocked?: string;
  isFocus?: string;
  propsNotReset?: string[];
  isListSelectDialog?: string;
  ids?: string[]; //ids
  selectedIds?: RoleId[]; //已选择行的id列表
  isMultiple?: string; //是否多选
  id?: RoleId; // ID
  code?: string; // 编码
  code_like?: string; // 编码
  lbl?: string; // 名称
  lbl_like?: string; // 名称
  menu_ids?: string|string[]; // 菜单权限
  menu_ids_lbl?: string[]; // 菜单权限
  permit_ids?: string|string[]; // 按钮权限
  permit_ids_lbl?: string[]; // 按钮权限
  data_permit_ids?: string|string[]; // 数据权限
  data_permit_ids_lbl?: string[]; // 数据权限
  field_permit_ids?: string|string[]; // 字段权限
  field_permit_ids_lbl?: string[]; // 字段权限
  is_enabled?: string|string[]; // 启用
  rem?: string; // 备注
  rem_like?: string; // 备注
}>();

const builtInSearchType: { [key: string]: string } = {
  is_deleted: "0|1",
  showBuildIn: "0|1",
  isPagination: "0|1",
  isMultiple: "0|1",
  isLocked: "0|1",
  isFocus: "0|1",
  isListSelectDialog: "0|1",
  ids: "string[]",
  menu_ids: "string[]",
  menu_ids_lbl: "string[]",
  permit_ids: "string[]",
  permit_ids_lbl: "string[]",
  data_permit_ids: "string[]",
  data_permit_ids_lbl: "string[]",
  field_permit_ids: "string[]",
  field_permit_ids_lbl: "string[]",
  is_enabled: "number[]",
  is_enabled_lbl: "string[]",
  create_usr_id: "string[]",
  create_usr_id_lbl: "string[]",
  update_usr_id: "string[]",
  update_usr_id_lbl: "string[]",
};

const propsNotInSearch: string[] = [
  "selectedIds",
  "isMultiple",
  "showBuildIn",
  "isPagination",
  "isLocked",
  "isFocus",
  "propsNotReset",
  "isListSelectDialog",
];

/** 内置查询条件 */
const builtInSearch: RoleSearch = $(initBuiltInSearch(
  props,
  builtInSearchType,
  propsNotInSearch,
));

/** 内置变量 */
const builtInModel: RoleModel = $(initBuiltInModel(
  props,
  builtInSearchType,
  propsNotInSearch,
));

/** 是否多选 */
const multiple = $computed(() => props.isMultiple !== "0");
/** 是否显示内置变量 */
const showBuildIn = $computed(() => props.showBuildIn === "1");
/** 是否分页 */
const isPagination = $computed(() => !props.isPagination || props.isPagination === "1");
/** 是否只读模式 */
const isLocked = $computed(() => props.isLocked === "1");
/** 是否 focus, 默认为 true */
const isFocus = $computed(() => props.isFocus !== "0");
const isListSelectDialog = $computed(() => props.isListSelectDialog === "1");

/** 表格 */
const tableRef = $(useTemplateRef("tableRef"));

/** 查询 */
function initSearch() {
  const search = {
    is_deleted: 0,
  } as RoleSearch;
  props.propsNotReset?.forEach((key) => {
    search[key] = builtInSearch[key];
  });
  return search;
}

let search = $ref<RoleSearch>(initSearch());

// 菜单权限
const menu_ids_search = $computed({
  get() {
    return search.menu_ids || [ ];
  },
  set(val) {
    if (!val || val.length === 0) {
      search.menu_ids = undefined;
    } else {
      search.menu_ids = val;
    }
  },
});

// 启用
const is_enabled_search = $computed({
  get() {
    return search.is_enabled || [ ];
  },
  set(val) {
    if (!val || val.length === 0) {
      search.is_enabled = undefined;
    } else {
      search.is_enabled = val;
    }
  },
});

/** 回收站 */
async function onRecycle() {
  tableFocus();
  selectedIds = [ ];
  await dataGrid(true);
}

/** 查询 */
async function onSearch(isFocus: boolean) {
  if (isFocus) {
    tableFocus();
  }
  page.current = 1;
  await dataGrid(true);
}

/** 暂存查询 */
async function onSearchStaging(searchStaging?: RoleSearch) {
  if (!searchStaging) {
    return;
  }
  search = searchStaging;
  await onSearch(true);
}

/** 刷新 */
async function onRefresh() {
  tableFocus();
  emit("refresh");
  await dataGrid(true);
}

let isSearchReset = $ref(false);

/** 重置查询 */
async function onSearchReset() {
  tableFocus();
  isSearchReset = true;
  search = initSearch();
  idsChecked = 0;
  resetSelectedIds();
  emit("beforeSearchReset");
  await nextTick();
  await dataGrid(true);
  isSearchReset = false;
}

/** 清空查询框事件 */
async function onSearchClear() {
  tableFocus();
  await dataGrid(true);
}

/** 点击已选择 */
async function onIdsChecked() {
  tableFocus();
  await dataGrid(true);
}

/** 分页功能 */
const {
  page,
  pageSizes,
  pgSizeChg,
  pgCurrentChg,
  onPageUp,
  onPageDown,
} = $(usePage(
  dataGrid,
  {
    isPagination,
  },
));

/** 表格选择功能 */
const tableSelected = useSelect(
  $$(tableRef),
  {
    multiple: $$(multiple),
    isListSelectDialog,
  },
);

const {
  onSelect,
  rowClassName,
  onRow,
  onRowUp,
  onRowDown,
  onRowLeft,
  onRowRight,
  onRowHome,
  onRowEnd,
  tableFocus,
} = $(tableSelected);

let selectedIds = $(tableSelected.selectedIds as unknown as RoleId[]);

watch(
  () => selectedIds,
  (newVal, oldVal) => {
    if (!inited) {
      return;
    }
    if (oldVal.length === newVal.length && oldVal.every((v, i) => v === newVal[i])) {
      return;
    }
    emit("selectedIdsChg", selectedIds);
  },
  {
    deep: true,
  },
);

function resetSelectedIds() {
  selectedIds = [ ];
}

/** 取消已选择筛选 */
async function onEmptySelected() {
  tableFocus();
  resetSelectedIds();
  if (idsChecked === 1) {
    idsChecked = 0;
    await dataGrid(true);
  }
}

/** 若传进来的参数或者url有selectedIds，则使用传进来的选中行 */
watch(
  () => props.selectedIds,
  (val) => {
    if (Array.isArray(val)) {
      selectedIds = val;
    } else if (val) {
      selectedIds = [ val ];
    } else {
      selectedIds = [ ];
    }
  },
  {
    immediate: true,
  },
);

let idsChecked = $ref<0|1>(0);

/** 表格数据 */
let tableData = $ref<RoleModel[]>([ ]);

function getTableColumns(): ColumnType[] {
  return [
    {
      label: "编码",
      prop: "code",
      width: 100,
      sortable: "custom",
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: true,
      fixed: "left",
    },
    {
      label: "名称",
      prop: "lbl",
      width: 200,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: true,
      fixed: "left",
    },
    {
      label: "首页",
      prop: "home_url",
      width: 180,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: true,
    },
    {
      label: "菜单权限",
      prop: "menu_ids_lbl",
      sortBy: "menu_ids_lbl",
      width: 80,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "按钮权限",
      prop: "permit_ids_lbl",
      sortBy: "permit_ids_lbl",
      width: 80,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "数据权限",
      prop: "data_permit_ids_lbl",
      sortBy: "data_permit_ids_lbl",
      width: 80,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "字段权限",
      prop: "field_permit_ids_lbl",
      sortBy: "field_permit_ids_lbl",
      width: 80,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "接收审核消息",
      prop: "is_audit_msg_lbl",
      sortBy: "is_audit_msg",
      width: 140,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "锁定",
      prop: "is_locked_lbl",
      sortBy: "is_locked",
      width: 85,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "启用",
      prop: "is_enabled_lbl",
      sortBy: "is_enabled",
      width: 85,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "排序",
      prop: "order_by",
      width: 100,
      sortable: "custom",
      align: "right",
      headerAlign: "center",
      showOverflowTooltip: false,
    },
    {
      label: "备注",
      prop: "rem",
      width: 280,
      align: "left",
      headerAlign: "center",
      showOverflowTooltip: true,
    },
    {
      label: "创建人",
      prop: "create_usr_id_lbl",
      sortBy: "create_usr_id_lbl",
      width: 120,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: true,
    },
    {
      label: "创建时间",
      prop: "create_time_lbl",
      sortBy: "create_time",
      width: 160,
      sortable: "custom",
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: true,
    },
    {
      label: "更新人",
      prop: "update_usr_id_lbl",
      sortBy: "update_usr_id_lbl",
      width: 120,
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: true,
    },
    {
      label: "更新时间",
      prop: "update_time_lbl",
      sortBy: "update_time",
      width: 160,
      sortable: "custom",
      align: "center",
      headerAlign: "center",
      showOverflowTooltip: true,
    },
  ];
}

/** 表格列 */
let tableColumns = $ref<ColumnType[]>(getTableColumns());

/** 表格列 */
const {
  headerDragend,
  resetColumns,
  storeColumns,
  initColumns,
} = $(useTableColumns<RoleModel>(
  $$(tableColumns),
  {
    persistKey: __filename,
  },
));

watch(
  () => [
    showBuildIn,
    builtInSearch,
  ],
  () => {
    if (showBuildIn) {
      tableColumns = getTableColumns();
      search = {
        ...search,
        ...builtInSearch,
      };
      return;
    }
    const keys = Object.keys(builtInSearch);
    for (const col of tableColumns) {
      if ((col.prop && keys.includes(col.prop)) || (col.sortBy && keys.includes(col.sortBy))) {
        col.hide = true;
        col.forceHide = true;
      }
    }
  },
  {
    deep: true,
    immediate: true,
  },
);

const detailRef = $(useTemplateRef("detailRef"));

/** 刷新表格 */
async function dataGrid(
  isCount = false,
  opt?: GqlOpt,
) {
  clearDirty();
  const search = getDataSearch();
  if (isCount) {
    await Promise.all([
      useFindAll(search, opt),
      useFindCount(search, opt),
    ]);
  } else {
    await useFindAll(search, opt);
  }
}

function getDataSearch() {
  const is_deleted = search.is_deleted;
  const search2 = {
    ...search,
    idsChecked: undefined,
  };
  if (!showBuildIn) {
    Object.assign(search2, builtInSearch);
  }
  search2.is_deleted = is_deleted;
  if (idsChecked) {
    search2.ids = selectedIds;
  }
  return search2;
}

async function useFindAll(
  search: RoleSearch,
  opt?: GqlOpt,
) {
  if (isPagination) {
    const pgSize = page.size;
    const pgOffset = (page.current - 1) * page.size;
    tableData = await findAllRole(
      search,
      {
        pgSize,
        pgOffset,
      },
      [
        sort,
      ],
      opt,
    );
  } else {
    tableData = await findAllRole(
      search,
      undefined,
      [
        sort,
      ],
      opt,
    );
  }
}

async function useFindCount(
  search: RoleSearch,
  opt?: GqlOpt,
) {
  page.total = await findCountRole(
    search,
    opt,
  );
}

const _defaultSort: Sort = {
  prop: "code",
  order: "descending",
};

const defaultSort: Sort = $computed(() => {
  if (_defaultSort.prop === "") {
    return _defaultSort;
  }
  const sort2: Sort = {
    ..._defaultSort,
  };
  const column = tableColumns.find((item) => item.sortBy === _defaultSort.prop);
  if (column) {
    sort2.prop = column.prop;
  }
  return sort2;
});

let sort = $ref<Sort>({
  ..._defaultSort,
});

/** 排序 */
async function onSortChange(
  { prop, order, column }: {
    column: TableColumnCtx<RoleModel>;
    prop: string | null;
    order: TableSortOrder | null;
  },
) {
  if (!order) {
    sort = {
      ..._defaultSort,
    };
    await dataGrid();
    return;
  }
  let prop2 = "";
  if (Array.isArray(column.sortBy)) {
    prop2 = column.sortBy[0];
  } else {
    prop2 = (column.sortBy as string) || prop || "";
  }
  sort.prop = prop2;
  sort.order = order || "ascending";
  await dataGrid();
}

const exportExcel = $ref(useExportExcelRole());

/** 导出Excel */
async function onExport() {
  if (!await permitAsync("export")) {
    ElMessage.warning("无权限");
    return;
  }
  const search2 = getDataSearch();
  await exportExcel.workerFn(
    toExcelColumns(tableColumns),
    search2,
    [ sort ],
  );
}

/** 取消导出Excel */
async function onCancelExport() {
  exportExcel.workerTerminate();
}

/** 打开新增页面 */
async function openAdd() {
  if (isLocked) {
    return;
  }
  if (!detailRef) {
    return;
  }
  if (!await permitAsync("add")) {
    ElMessage.warning("无权限");
    return;
  }
  const {
    changedIds,
  } = await detailRef.showDialog({
    title: "新增 角色",
    action: "add",
    builtInModel,
    showBuildIn: $$(showBuildIn),
  });
  tableFocus();
  if (changedIds.length === 0) {
    return;
  }
  selectedIds = [
    ...changedIds,
  ];
  await dirtyStore.fireDirty(pageName);
  await dataGrid(true);
  emit("add", changedIds);
}

/** 打开复制页面 */
async function openCopy() {
  if (isLocked) {
    return;
  }
  if (!detailRef) {
    return;
  }
  if (!await permitAsync("add")) {
    ElMessage.warning("无权限");
    return;
  }
  if (selectedIds.length === 0) {
    ElMessage.warning("请选择需要 复制 的 角色");
    return;
  }
  const id = selectedIds[selectedIds.length - 1];
  const ids = [ id ];
  const {
    changedIds,
  } = await detailRef.showDialog({
    title: "复制 角色",
    action: "copy",
    builtInModel,
    showBuildIn: $$(showBuildIn),
    model: {
      ids,
    },
  });
  tableFocus();
  if (changedIds.length === 0) {
    return;
  }
  selectedIds = [
    ...changedIds,
  ];
  await dirtyStore.fireDirty(pageName);
  await dataGrid(true);
  emit("add", changedIds);
}

/** 打开新增或复制页面, 未选择任何行则为新增, 选中一行为复制此行 */
async function onInsert() {
  if (isLocked) {
    return;
  }
  await openAdd();
}

const uploadFileDialogRef = $(useTemplateRef("uploadFileDialogRef"));

let importPercentage = $ref(0);
let isImporting = $ref(false);
let isStopImport = $ref(false);

const downloadImportTemplate = $ref(useDownloadImportTemplateRole());

/**
 * 下载导入模板
 */
async function onDownloadImportTemplate() {
  await downloadImportTemplate.workerFn();
}

/** 弹出导入窗口 */
async function onImportExcel() {
  if (isLocked) {
    return;
  }
  if (!await permitAsync("add") || !await permitAsync("import")) {
    ElMessage.warning("无权限");
    return;
  }
  if (!uploadFileDialogRef) {
    return;
  }
  const header: { [key: string]: string } = {
    [ "名称" ]: "lbl",
    [ "首页" ]: "home_url",
    [ "菜单权限" ]: "menu_ids_lbl",
    [ "按钮权限" ]: "permit_ids_lbl",
    [ "数据权限" ]: "data_permit_ids_lbl",
    [ "字段权限" ]: "field_permit_ids_lbl",
    [ "接收审核消息" ]: "is_audit_msg_lbl",
    [ "锁定" ]: "is_locked_lbl",
    [ "启用" ]: "is_enabled_lbl",
    [ "排序" ]: "order_by",
    [ "备注" ]: "rem",
  };
  const file = await uploadFileDialogRef.showDialog({
    title: "批量导入",
    accept: ".xlsx",
  });
  tableFocus();
  if (!file) {
    return;
  }
  isStopImport = false;
  isImporting = true;
  importPercentage = 0;
  let msg: VNode | undefined = undefined;
  let succNum = 0;
  try {
    const messageHandler = ElMessage.info("正在导入...");
    const models = await getExcelData<RoleInput>(
      file,
      header,
      {
        key_types: {
          "lbl": "string",
          "home_url": "string",
          "menu_ids_lbl": "string[]",
          "permit_ids_lbl": "string[]",
          "data_permit_ids_lbl": "string[]",
          "field_permit_ids_lbl": "string[]",
          "is_audit_msg_lbl": "string",
          "is_locked_lbl": "string",
          "is_enabled_lbl": "string",
          "order_by": "number",
          "rem": "string",
        },
      },
    );
    messageHandler.close();
    const res = await importModelsRole(
      models,
      $$(importPercentage),
      $$(isStopImport),
    );
    msg = res.msg;
    succNum = res.succNum;
  } finally {
    isImporting = false;
  }
  if (msg) {
    ElMessageBox.alert(msg)
  }
  if (succNum > 0) {
    await dirtyStore.fireDirty(pageName);
    await dataGrid(true);
  }
}

/** 取消导入 */
async function stopImport() {
  isStopImport = true;
  isImporting = false;
}

/** 接收审核消息 */
async function onIs_audit_msg(id: RoleId, is_audit_msg: number) {
  if (isLocked) {
    return;
  }
  const notLoading = true;
  await updateByIdRole(
    id,
    {
      is_audit_msg,
    },
    {
      notLoading,
    },
  );
  await dirtyStore.fireDirty(pageName);
  await dataGrid(
    true,
    {
      notLoading,
    },
  );
}

/** 锁定 */
async function onIs_locked(id: RoleId, is_locked: number) {
  if (isLocked) {
    return;
  }
  const notLoading = true;
  await lockByIdsRole(
    [ id ],
    is_locked,
    {
      notLoading,
    },
  );
  await dirtyStore.fireDirty(pageName);
  await dataGrid(
    true,
    {
      notLoading,
    },
  );
}

/** 启用 */
async function onIs_enabled(id: RoleId, is_enabled: number) {
  if (isLocked) {
    return;
  }
  const notLoading = true;
  await enableByIdsRole(
    [ id ],
    is_enabled,
    {
      notLoading,
    },
  );
  await dirtyStore.fireDirty(pageName);
  await dataGrid(
    true,
    {
      notLoading,
    },
  );
}

/** 打开编辑页面 */
async function openEdit() {
  if (isLocked) {
    return;
  }
  if (!detailRef) {
    return;
  }
  if (!await permitAsync("edit")) {
    ElMessage.warning("无权限");
    return;
  }
  if (selectedIds.length === 0) {
    ElMessage.warning("请选择需要编辑的 角色");
    return;
  }
  const ids = selectedIds;
  const {
    changedIds,
  } = await detailRef.showDialog({
    title: "编辑 角色",
    action: "edit",
    builtInModel,
    showBuildIn: $$(showBuildIn),
    isReadonly: $$(isLocked),
    isLocked: $$(isLocked),
    model: {
      ids,
    },
  });
  tableFocus();
  if (changedIds.length === 0) {
    return;
  }
  await dirtyStore.fireDirty(pageName);
  await dataGrid();
  emit("edit", changedIds);
}

/** 键盘回车按键 */
async function onRowEnter(e: KeyboardEvent) {
  if (props.selectedIds != null) {
    emit("rowEnter", e);
    return;
  }
  if (e.ctrlKey) {
    await openEdit();
  } else if (e.shiftKey) {
    await openCopy();
  } else {
    await openView();
  }
}

/** 双击行 */
async function onRowDblclick(
  row: RoleModel,
  column: TableColumnCtx<RoleModel> | null,
) {
  if (column?.type === "selection") {
    return;
  }
  if (isListSelectDialog) {
    emit("rowDblclick", row);
    return;
  }
  await openView();
}

/** 打开查看 */
async function openView() {
  tableFocus();
  if (!detailRef) {
    return;
  }
  if (selectedIds.length === 0) {
    ElMessage.warning("请选择需要查看的 角色");
    return;
  }
  const search = getDataSearch();
  const is_deleted = search.is_deleted;
  const ids = selectedIds;
  const {
    changedIds,
  } = await detailRef.showDialog({
    title: "查看 角色",
    action: "view",
    builtInModel,
    showBuildIn: $$(showBuildIn),
    isLocked: $$(isLocked),
    model: {
      ids,
      is_deleted,
    },
  });
  tableFocus();
  if (changedIds.length === 0) {
    return;
  }
  await dirtyStore.fireDirty(pageName);
  await dataGrid();
  emit("edit", changedIds);
}

/** 点击删除 */
async function onDeleteByIds() {
  tableFocus();
  if (isLocked) {
    return;
  }
  if (!await permitAsync("delete")) {
    ElMessage.warning("无权限");
    return;
  }
  if (selectedIds.length === 0) {
    ElMessage.warning("请选择需要删除的 角色");
    return;
  }
  try {
    await ElMessageBox.confirm(`确定删除已选择的 ${ selectedIds.length } 角色?`, {
      confirmButtonText: "确定",
      cancelButtonText: "取消",
      type: "warning",
    });
  } catch (err) {
    return;
  }
  const num = await deleteByIdsRole(selectedIds);
  tableData = tableData.filter((item) => !selectedIds.includes(item.id));
  selectedIds = [ ];
  await dirtyStore.fireDirty(pageName);
  await dataGrid(true);
  ElMessage.success(`删除 ${ num } 角色 成功`);
  emit("remove", num);
}

/** 点击彻底删除 */
async function onForceDeleteByIds() {
  tableFocus();
  if (isLocked) {
    return;
  }
  if (!await permitAsync("force_delete")) {
    ElMessage.warning("无权限");
    return;
  }
  if (selectedIds.length === 0) {
    ElMessage.warning("请选择需要 彻底删除 的 角色");
    return;
  }
  try {
    await ElMessageBox.confirm(`确定 彻底删除 已选择的 ${ selectedIds.length } 角色?`, {
      confirmButtonText: "确定",
      cancelButtonText: "取消",
      type: "warning",
    });
  } catch (err) {
    return;
  }
  const num = await forceDeleteByIdsRole(selectedIds);
  if (num) {
    selectedIds = [ ];
    ElMessage.success(`彻底删除 ${ num } 角色 成功`);
    await dirtyStore.fireDirty(pageName);
    await dataGrid(true);
  }
}

/** 点击启用或者禁用 */
async function onEnableByIds(is_enabled: number) {
  tableFocus();
  if (isLocked) {
    return;
  }
  if (await permitAsync("edit") === false) {
    ElMessage.warning("无权限");
    return;
  }
  if (selectedIds.length === 0) {
    let msg = "";
    if (is_enabled === 1) {
      msg = "请选择需要 启用 的 角色";
    } else {
      msg = "请选择需要 禁用 的 角色";
    }
    ElMessage.warning(msg);
    return;
  }
  const num = await enableByIdsRole(selectedIds, is_enabled);
  if (num > 0) {
    let msg = "";
    if (is_enabled === 1) {
      msg = `启用 ${ num } 角色 成功`;
    } else {
      msg = `禁用 ${ num } 角色 成功`;
    }
    ElMessage.success(msg);
    await dirtyStore.fireDirty(pageName);
    await dataGrid(true);
  }
}

/** 点击锁定或者解锁 */
async function onLockByIds(is_locked: number) {
  tableFocus();
  if (isLocked) {
    return;
  }
  if (await permitAsync("edit") === false) {
    ElMessage.warning("无权限");
    return;
  }
  if (selectedIds.length === 0) {
    let msg = "";
    if (is_locked === 1) {
      msg = "请选择需要 锁定 的 角色";
    } else {
      msg = "请选择需要 解锁 的 角色";
    }
    ElMessage.warning(msg);
    return;
  }
  const num = await lockByIdsRole(selectedIds, is_locked);
  if (num > 0) {
    let msg = "";
    if (is_locked === 1) {
      msg = `锁定 ${ num } 角色 成功`;
    } else {
      msg = `解锁 ${ num } 角色 成功`;
    }
    ElMessage.success(msg);
    await dirtyStore.fireDirty(pageName);
    await dataGrid(true);
  }
}

/** 点击还原 */
async function onRevertByIds() {
  tableFocus();
  if (isLocked) {
    return;
  }
  if (await permitAsync("delete") === false) {
    ElMessage.warning("无权限");
    return;
  }
  if (selectedIds.length === 0) {
    ElMessage.warning("请选择需要还原的 角色");
    return;
  }
  try {
    await ElMessageBox.confirm(`确定还原已选择的 ${ selectedIds.length } 角色?`, {
      confirmButtonText: "确定",
      cancelButtonText: "取消",
      type: "warning",
    });
  } catch (err) {
    return;
  }
  const num = await revertByIdsRole(selectedIds);
  if (num) {
    search.is_deleted = 0;
    await dirtyStore.fireDirty(pageName);
    await dataGrid(true);
    ElMessage.success(`还原 ${ num } 角色 成功`);
    emit("revert", num);
  }
}

async function focus() {
  const tableWrapper = tableRef?.context?.refs.tableWrapper
  if (!inited || !tableWrapper) {
    return;
  }
  tableWrapper.focus();
}

watch(
  () => [
    props.isFocus,
    inited,
  ],
  () => {
    const tableWrapper = tableRef?.context?.refs.tableWrapper
    if (!inited || !isFocus || !tableWrapper) {
      return;
    }
    tableWrapper.focus();
  },
);

async function initFrame() {
  initColumns(tableColumns);
  await Promise.all([
    dataGrid(true),
  ]);
  inited = true;
}

watch(
  computed(() => {
    const {
      selectedIds,
      isMultiple,
      showBuildIn,
      isPagination,
      isLocked,
      isFocus,
      propsNotReset,
      isListSelectDialog,
      ...rest
    // oxlint-disable-next-line @typescript-eslint/no-explicit-any
    } = builtInSearch as any;
    return rest;
  }),
  async function(newVal, oldVal) {
    if (!inited) {
      return;
    }
    if (isSearchReset) {
      return;
    }
    if (deepCompare(newVal, oldVal)) {
      return;
    }
    await dataGrid(true);
  },
  {
    deep: true,
    immediate: true,
  },
);

initFrame();

const menu_idsListSelectDialogRef = $(useTemplateRef("menu_idsListSelectDialogRef"));

async function onMenu_ids(row: RoleModel) {
  if (!menu_idsListSelectDialogRef) {
    return;
  }
  row.menu_ids = row.menu_ids || [ ];
  const res = await menu_idsListSelectDialogRef.showDialog({
    title: "选择 菜单",
    selectedIds: row.menu_ids,
    isLocked: row.is_locked == 1 || row.is_deleted == 1,
  });
  if (isLocked) {
    return;
  }
  const action = res.action;
  if (action !== "select") {
    return;
  }
  const selectedIds2 = res.selectedIds || [ ];
  let isEqual = true;
  if (selectedIds2.length === row.menu_ids.length) {
    for (let i = 0; i < selectedIds2.length; i++) {
      const item = selectedIds2[i];
      if (!row.menu_ids.includes(item)) {
        isEqual = false;
        break;
      }
    }
  } else {
    isEqual = false;
  }
  if (isEqual) {
    return;
  }
  row.menu_ids = selectedIds2;
  await updateByIdRole(row.id, { menu_ids: selectedIds2 });
  await dirtyStore.fireDirty(pageName);
  await dataGrid();
}

const permit_idsListSelectDialogRef = $(useTemplateRef("permit_idsListSelectDialogRef"));

async function onPermit_ids(row: RoleModel) {
  if (!permit_idsListSelectDialogRef) {
    return;
  }
  row.permit_ids = row.permit_ids || [ ];
  const res = await permit_idsListSelectDialogRef.showDialog({
    title: "选择 按钮权限",
    selectedIds: row.permit_ids,
    isLocked: row.is_locked == 1 || row.is_deleted == 1,
  });
  if (isLocked) {
    return;
  }
  const action = res.action;
  if (action !== "select") {
    return;
  }
  const selectedIds2 = res.selectedIds || [ ];
  let isEqual = true;
  if (selectedIds2.length === row.permit_ids.length) {
    for (let i = 0; i < selectedIds2.length; i++) {
      const item = selectedIds2[i];
      if (!row.permit_ids.includes(item)) {
        isEqual = false;
        break;
      }
    }
  } else {
    isEqual = false;
  }
  if (isEqual) {
    return;
  }
  row.permit_ids = selectedIds2;
  await updateByIdRole(row.id, { permit_ids: selectedIds2 });
  await dirtyStore.fireDirty(pageName);
  await dataGrid();
}

const data_permit_idsListSelectDialogRef = $(useTemplateRef("data_permit_idsListSelectDialogRef"));

async function onData_permit_ids(row: RoleModel) {
  if (!data_permit_idsListSelectDialogRef) {
    return;
  }
  row.data_permit_ids = row.data_permit_ids || [ ];
  const res = await data_permit_idsListSelectDialogRef.showDialog({
    title: "选择 数据权限",
    selectedIds: row.data_permit_ids,
    isLocked: row.is_locked == 1 || row.is_deleted == 1,
  });
  if (isLocked) {
    return;
  }
  const action = res.action;
  if (action !== "select") {
    return;
  }
  const selectedIds2 = res.selectedIds || [ ];
  let isEqual = true;
  if (selectedIds2.length === row.data_permit_ids.length) {
    for (let i = 0; i < selectedIds2.length; i++) {
      const item = selectedIds2[i];
      if (!row.data_permit_ids.includes(item)) {
        isEqual = false;
        break;
      }
    }
  } else {
    isEqual = false;
  }
  if (isEqual) {
    return;
  }
  row.data_permit_ids = selectedIds2;
  await updateByIdRole(row.id, { data_permit_ids: selectedIds2 });
  await dirtyStore.fireDirty(pageName);
  await dataGrid();
}

const field_permit_idsListSelectDialogRef = $(useTemplateRef("field_permit_idsListSelectDialogRef"));

async function onField_permit_ids(row: RoleModel) {
  if (!field_permit_idsListSelectDialogRef) {
    return;
  }
  row.field_permit_ids = row.field_permit_ids || [ ];
  const res = await field_permit_idsListSelectDialogRef.showDialog({
    title: "选择 字段权限",
    selectedIds: row.field_permit_ids,
    isLocked: row.is_locked == 1 || row.is_deleted == 1,
  });
  if (isLocked) {
    return;
  }
  const action = res.action;
  if (action !== "select") {
    return;
  }
  const selectedIds2 = res.selectedIds || [ ];
  let isEqual = true;
  if (selectedIds2.length === row.field_permit_ids.length) {
    for (let i = 0; i < selectedIds2.length; i++) {
      const item = selectedIds2[i];
      if (!row.field_permit_ids.includes(item)) {
        isEqual = false;
        break;
      }
    }
  } else {
    isEqual = false;
  }
  if (isEqual) {
    return;
  }
  row.field_permit_ids = selectedIds2;
  await updateByIdRole(row.id, { field_permit_ids: selectedIds2 });
  await dirtyStore.fireDirty(pageName);
  await dataGrid();
}

defineExpose({
  refresh: onRefresh,
  focus,
});
</script>
