<script setup lang="ts">
import { computed, ref } from 'vue'
import { Check, Clock, Copy, Edit3, RefreshCw, Trash2, X } from 'lucide-vue-next'
import type { ConnectionTabState } from '@renderer/stores/tabs'
import { useTabsStore } from '@renderer/stores/tabs'
import StringEditor from './editors/StringEditor.vue'
import HashEditor from './editors/HashEditor.vue'
import ListEditor from './editors/ListEditor.vue'
import SetEditor from './editors/SetEditor.vue'
import ZSetEditor from './editors/ZSetEditor.vue'

const props = defineProps<{
  tab: ConnectionTabState
}>()

const tabsStore = useTabsStore()

const renaming = ref(false)
const renameDraft = ref('')
const editingTtl = ref(false)
const ttlDraft = ref(-1)
const copiedKey = ref(false)

const formattedTtl = computed(() => {
  const ttl = props.tab.selectedDetail?.ttl ?? -1
  if (ttl < 0) return '永不过期'
  const days = Math.floor(ttl / 86400)
  const hours = Math.floor((ttl % 86400) / 3600)
  const mins = Math.floor((ttl % 3600) / 60)
  const secs = ttl % 60
  const hms = `${String(hours).padStart(2, '0')}:${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`
  return days > 0 ? `${days}天 ${hms}` : hms
})

async function copyKeyName() {
  if (!props.tab.selectedKey) return
  await navigator.clipboard.writeText(props.tab.selectedKey)
  copiedKey.value = true
  setTimeout(() => (copiedKey.value = false), 1500)
}

function startRename() {
  if (!props.tab.selectedKey) return
  renameDraft.value = props.tab.selectedKey
  renaming.value = true
}

async function confirmRename() {
  const oldKey = props.tab.selectedKey
  const nextKey = renameDraft.value.trim()
  if (!oldKey || !nextKey || oldKey === nextKey) {
    renaming.value = false
    return
  }
  await window.redisApi.renameKey(props.tab.connectionId, props.tab.db, oldKey, nextKey)
  renaming.value = false
  props.tab.selectedKey = nextKey
  await tabsStore.scanKeys(props.tab, true)
  await tabsStore.reloadKeyDetail(props.tab)
}

function startEditTtl() {
  ttlDraft.value = props.tab.selectedDetail?.ttl ?? -1
  editingTtl.value = true
}

async function confirmTtl() {
  if (!props.tab.selectedKey) return
  await window.redisApi.setTtl(props.tab.connectionId, props.tab.db, props.tab.selectedKey, Number(ttlDraft.value))
  editingTtl.value = false
  await tabsStore.reloadKeyDetail(props.tab)
}

async function handleDelete() {
  if (!props.tab.selectedKey) return
  if (confirm(`确定删除键 "${props.tab.selectedKey}" 吗？`)) {
    await tabsStore.deleteKeys(props.tab, [props.tab.selectedKey])
  }
}
</script>

<template>
  <div class="detail-panel">
    <div v-if="!tab.selectedKey" class="empty-detail">
      请在左侧选择任意键查看详情，或点击顶部 <strong>+</strong> 新增键值对
    </div>

    <template v-else-if="tab.selectedDetail">
      <div class="detail-header">
        <span class="type-badge lg" :class="tab.selectedDetail.type">
          {{ tab.selectedDetail.type.toUpperCase() }}
        </span>

        <div class="key-name-box">
          <template v-if="renaming">
            <input v-model="renameDraft" class="input" @keyup.enter="confirmRename" />
            <button class="btn btn-icon btn-sm" @click="confirmRename"><Check :size="14" /></button>
            <button class="btn btn-icon btn-sm" @click="renaming = false"><X :size="14" /></button>
          </template>
          <template v-else>
            <span class="key-name selectable" :title="tab.selectedDetail.key">{{ tab.selectedDetail.key }}</span>
          </template>
        </div>

        <div class="header-actions">
          <button class="btn btn-icon btn-sm" title="刷新" @click="tabsStore.reloadKeyDetail(tab)">
            <RefreshCw :size="14" :class="{ spin: tab.detailLoading }" />
          </button>
          <button class="btn btn-icon btn-sm" title="复制键名" @click="copyKeyName">
            <Check v-if="copiedKey" :size="14" />
            <Copy v-else :size="14" />
          </button>

          <div v-if="editingTtl" class="ttl-inline">
            <input v-model.number="ttlDraft" type="number" class="input ttl-num" title="秒 (-1 永不过期)" />
            <button class="btn btn-icon btn-sm" @click="confirmTtl"><Check :size="13" /></button>
            <button class="btn btn-icon btn-sm" @click="editingTtl = false"><X :size="13" /></button>
          </div>
          <button v-else class="btn btn-sm" title="点击修改 TTL" @click="startEditTtl">
            <Clock :size="13" /> {{ formattedTtl }}
          </button>

          <button class="btn btn-icon btn-sm" title="重命名键" @click="startRename">
            <Edit3 :size="14" />
          </button>
          <button class="btn btn-icon btn-sm btn-danger" title="删除键" @click="handleDelete">
            <Trash2 :size="14" />
          </button>
        </div>
      </div>

      <div class="detail-body">
        <StringEditor
          v-if="tab.selectedDetail.type === 'string'"
          :tab="tab"
          :detail="tab.selectedDetail"
          @saved="tabsStore.reloadKeyDetail(tab)"
        />
        <HashEditor
          v-else-if="tab.selectedDetail.type === 'hash'"
          :tab="tab"
          :detail="tab.selectedDetail"
          @refresh="tabsStore.reloadKeyDetail(tab)"
        />
        <ListEditor
          v-else-if="tab.selectedDetail.type === 'list'"
          :tab="tab"
          :detail="tab.selectedDetail"
          @refresh="tabsStore.reloadKeyDetail(tab)"
        />
        <SetEditor
          v-else-if="tab.selectedDetail.type === 'set'"
          :tab="tab"
          :detail="tab.selectedDetail"
          @refresh="tabsStore.reloadKeyDetail(tab)"
        />
        <ZSetEditor
          v-else-if="tab.selectedDetail.type === 'zset'"
          :tab="tab"
          :detail="tab.selectedDetail"
          @refresh="tabsStore.reloadKeyDetail(tab)"
        />
        <div v-else class="empty-detail">暂不支持的数据类型：{{ tab.selectedDetail.type }}</div>
      </div>
    </template>

    <div v-else class="empty-detail">键不存在或已过期</div>
  </div>
</template>

<style scoped>
.detail-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
}

.empty-detail {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-muted);
  gap: 6px;
}

.detail-header {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-surface);
}

.key-name-box {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 6px;
}

.key-name {
  font-weight: 600;
  font-size: 13.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.ttl-inline {
  display: flex;
  align-items: center;
  gap: 4px;
}

.ttl-num {
  width: 90px;
  height: 26px;
}

.detail-body {
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
