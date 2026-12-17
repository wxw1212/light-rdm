<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import {
  CheckSquare,
  ChevronsDownUp,
  ChevronsUpDown,
  Loader2,
  Plus,
  RefreshCw,
  Search,
  Trash2,
  X
} from 'lucide-vue-next'
import type { KeyItem, RedisDataType } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'
import { useTabsStore } from '@renderer/stores/tabs'
import { useThemeStore } from '@renderer/stores/theme'
import KeyTreeNode, { type TreeNodeData } from './KeyTreeNode.vue'

const props = defineProps<{
  tab: ConnectionTabState
}>()

const emit = defineEmits<{
  (e: 'openAddKey', prefix?: string): void
}>()

const tabsStore = useTabsStore()
const themeStore = useThemeStore()
const expandedIds = ref<Set<string>>(new Set())

const separator = computed(() => props.tab.config.separator || themeStore.separator || ':')

function buildTree(items: KeyItem[], sep: string): { roots: TreeNodeData[]; folderIds: string[] } {
  interface MutableNode {
    id: string
    name: string
    fullKey?: string
    prefixPath: string
    isFolder: boolean
    type?: RedisDataType
    leafCount: number
    childrenMap: Map<string, MutableNode>
  }

  const rootMap = new Map<string, MutableNode>()
  const folderIds: string[] = []

  for (const item of items) {
    const parts = sep ? item.key.split(sep) : [item.key]
    let currentMap = rootMap
    let pathAcc = ''

    for (let i = 0; i < parts.length; i++) {
      const part = parts[i]
      const isLast = i === parts.length - 1
      pathAcc = i === 0 ? part : `${pathAcc}${sep}${part}`

      if (isLast) {
        const leafId = `k:${item.key}`
        currentMap.set(leafId, {
          id: leafId,
          name: part || '(empty)',
          fullKey: item.key,
          prefixPath: pathAcc,
          isFolder: false,
          type: item.type,
          leafCount: 1,
          childrenMap: new Map()
        })
      } else {
        const folderId = `f:${pathAcc}`
        let folder = currentMap.get(folderId)
        if (!folder) {
          folder = {
            id: folderId,
            name: part || '(empty)',
            prefixPath: `${pathAcc}${sep}`,
            isFolder: true,
            leafCount: 0,
            childrenMap: new Map()
          }
          currentMap.set(folderId, folder)
          folderIds.push(folderId)
        }
        currentMap = folder.childrenMap
      }
    }
  }

  function finalize(map: Map<string, MutableNode>): TreeNodeData[] {
    const list: TreeNodeData[] = []
    for (const n of map.values()) {
      const children = finalize(n.childrenMap)
      const leafCount = n.isFolder
        ? children.reduce((sum, c) => sum + c.leafCount, 0)
        : 1
      list.push({
        id: n.id,
        name: n.name,
        fullKey: n.fullKey,
        prefixPath: n.prefixPath,
        isFolder: n.isFolder,
        type: n.type,
        leafCount,
        children
      })
    }
    list.sort((a, b) => {
      if (a.isFolder !== b.isFolder) return a.isFolder ? -1 : 1
      return a.name.localeCompare(b.name)
    })
    return list
  }

  return { roots: finalize(rootMap), folderIds }
}

const treeData = computed(() => buildTree(props.tab.keys, separator.value))

// Auto expand folders when searching, or expand top folder on initial load
watch(
  () => [props.tab.keys.length, props.tab.keyword],
  () => {
    if (props.tab.keyword.trim()) {
      expandedIds.value = new Set(treeData.value.folderIds)
    } else if (expandedIds.value.size === 0 && treeData.value.roots.length > 0) {
      const firstFolder = treeData.value.roots.find((r) => r.isFolder)
      if (firstFolder) expandedIds.value.add(firstFolder.id)
    }
  },
  { immediate: true }
)

function toggleFolder(id: string) {
  const next = new Set(expandedIds.value)
  if (next.has(id)) next.delete(id)
  else next.add(id)
  expandedIds.value = next
}

function expandAll() {
  expandedIds.value = new Set(treeData.value.folderIds)
}

function collapseAll() {
  expandedIds.value = new Set()
}

let searchTimer: number | null = null

function clearSearchTimer() {
  if (searchTimer !== null) {
    clearTimeout(searchTimer)
    searchTimer = null
  }
}

watch(
  () => props.tab.keyword,
  (nextVal, oldVal) => {
    if (nextVal === oldVal) return
    clearSearchTimer()
    searchTimer = window.setTimeout(() => {
      searchTimer = null
      tabsStore.scanKeys(props.tab, true)
    }, 250)
  }
)

onBeforeUnmount(() => {
  clearSearchTimer()
})

function handleSearch() {
  clearSearchTimer()
  tabsStore.scanKeys(props.tab, true)
}

function clearSearch() {
  props.tab.keyword = ''
  handleSearch()
}

function toggleExact() {
  props.tab.exactMatch = !props.tab.exactMatch
  handleSearch()
}

function toggleCheck(key: string) {
  const idx = props.tab.checkedKeys.indexOf(key)
  if (idx >= 0) props.tab.checkedKeys.splice(idx, 1)
  else props.tab.checkedKeys.push(key)
}

async function handleDeleteSingle(key: string) {
  if (confirm(`确定删除键 "${key}" 吗？`)) {
    await tabsStore.deleteKeys(props.tab, [key])
  }
}

async function handleDeleteChecked() {
  const count = props.tab.checkedKeys.length
  if (count === 0) return
  if (confirm(`确定批量删除已选中的 ${count} 个键吗？`)) {
    await tabsStore.deleteKeys(props.tab, [...props.tab.checkedKeys])
    props.tab.multiSelectMode = false
  }
}
</script>

<template>
  <div class="key-browser">
    <div class="search-toolbar">
      <select v-model="tab.typeFilter" class="type-select" title="按数据类型筛选" @change="handleSearch">
        <option value="all">全部</option>
        <option value="string">S String</option>
        <option value="hash">H Hash</option>
        <option value="list">L List</option>
        <option value="set">SE Set</option>
        <option value="zset">Z ZSet</option>
      </select>

      <div class="search-input-wrap">
        <input
          v-model="tab.keyword"
          class="search-input"
          spellcheck="false"
          :placeholder="tab.exactMatch ? '精确/通配符匹配...' : '实时模糊搜索 Key (*关键词*)...'"
          @keyup.enter="handleSearch"
        />
        <button
          v-if="tab.keyword"
          class="clear-search-btn"
          title="清空搜索"
          @click="clearSearch"
        >
          <X :size="12" />
        </button>
        <button
          class="match-mode-btn"
          :class="{ active: tab.exactMatch }"
          :title="tab.exactMatch ? '当前：精确/自定义通配符（点击切回模糊匹配）' : '当前：自动模糊匹配 *kw*（点击切换精确匹配）'"
          @click="toggleExact"
        >
          Aa
        </button>
      </div>

      <button class="btn btn-icon btn-sm" title="搜索 (Enter)" @click="handleSearch">
        <Search :size="14" />
      </button>
      <button class="btn btn-icon btn-sm" title="刷新 Key 列表" @click="tabsStore.scanKeys(tab, true)">
        <RefreshCw :size="14" :class="{ spin: tab.scanning }" />
      </button>
      <button
        class="btn btn-primary btn-icon btn-sm"
        title="新增键值对 (Ctrl+N)"
        @click="emit('openAddKey', '')"
      >
        <Plus :size="15" />
      </button>
    </div>

    <div v-if="tab.multiSelectMode" class="batch-bar">
      <span>已选 {{ tab.checkedKeys.length }} 项</span>
      <div class="batch-ops">
        <button
          class="btn btn-sm btn-danger"
          :disabled="tab.checkedKeys.length === 0"
          @click="handleDeleteChecked"
        >
          <Trash2 :size="12" /> 批量删除
        </button>
        <button class="btn btn-sm" @click="tab.multiSelectMode = false; tab.checkedKeys = []">
          取消
        </button>
      </div>
    </div>

    <div class="tree-scroll">
      <div v-if="tab.connecting" class="empty-hint">
        <Loader2 :size="18" class="spin" />
        <span>正在连接服务器...</span>
      </div>
      <div v-else-if="tab.error" class="empty-hint error">
        <span>{{ tab.error }}</span>
        <button class="btn btn-sm" @click="tabsStore.reconnectTab(tab)">重试连接</button>
      </div>
      <div v-else-if="treeData.roots.length === 0 && !tab.scanning" class="empty-hint">
        <span>暂无匹配的键</span>
        <button class="btn btn-sm btn-primary" @click="emit('openAddKey', '')">
          <Plus :size="13" /> 新建键值对
        </button>
      </div>
      <template v-else>
        <KeyTreeNode
          v-for="node in treeData.roots"
          :key="node.id"
          :node="node"
          :depth="0"
          :expanded-ids="expandedIds"
          :selected-key="tab.selectedKey"
          :keyword="tab.keyword"
          :multi-select-mode="tab.multiSelectMode"
          :checked-keys="tab.checkedKeys"
          @toggle-folder="toggleFolder"
          @select-key="tabsStore.selectKey(tab, $event)"
          @delete-key="handleDeleteSingle"
          @add-in-folder="emit('openAddKey', $event)"
          @toggle-check="toggleCheck"
        />
      </template>

      <div v-if="!tab.finished && tab.keys.length > 0" class="load-more-wrap">
        <button class="btn btn-sm" :disabled="tab.scanning" @click="tabsStore.scanKeys(tab, false)">
          {{ tab.scanning ? '扫描中...' : '加载更多 Key' }}
        </button>
      </div>
    </div>

    <div class="browser-footer">
      <select
        :value="tab.db"
        class="db-select"
        :disabled="tab.config.mode === 'cluster'"
        @change="tabsStore.switchDb(tab, Number(($event.target as HTMLSelectElement).value))"
      >
        <option v-for="d in tab.databases" :key="d.db" :value="d.db">
          db{{ d.db }} ({{ d.keys }}) {{ d.isCluster ? 'Cluster' : '' }}
        </option>
      </select>

      <div class="footer-ops">
        <button class="btn btn-icon btn-sm" title="全部展开" @click="expandAll">
          <ChevronsUpDown :size="13" />
        </button>
        <button class="btn btn-icon btn-sm" title="全部折叠" @click="collapseAll">
          <ChevronsDownUp :size="13" />
        </button>
        <button
          class="btn btn-icon btn-sm"
          :class="{ 'btn-primary': tab.multiSelectMode }"
          title="批量多选删除"
          @click="tab.multiSelectMode = !tab.multiSelectMode"
        >
          <CheckSquare :size="13" />
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.key-browser {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
}

.search-toolbar {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 8px;
  border-bottom: 1px solid var(--border-light);
}

.type-select {
  width: 60px;
  height: 28px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-input);
  font-size: 12px;
  padding: 0 4px;
  outline: none;
}

.search-input-wrap {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  height: 28px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-input);
  padding: 0 4px 0 8px;
}

.search-input-wrap:focus-within {
  border-color: var(--accent);
}

.search-input {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  outline: none;
  font-size: 12.5px;
}

.clear-search-btn {
  border: none;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  padding: 2px;
  border-radius: 4px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.clear-search-btn:hover {
  color: var(--text-primary);
  background: var(--bg-hover);
}

.match-mode-btn {
  border: none;
  background: transparent;
  color: var(--text-muted);
  font-size: 11px;
  font-weight: 700;
  cursor: pointer;
  padding: 2px 4px;
  border-radius: 4px;
}

.match-mode-btn.active {
  background: var(--accent-soft);
  color: var(--accent);
}

.batch-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 10px;
  background: var(--accent-soft);
  border-bottom: 1px solid var(--accent-border);
  font-size: 12px;
}

.batch-ops {
  display: flex;
  gap: 6px;
}

.tree-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 4px 0;
}

.empty-hint {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 40px 16px;
  color: var(--text-muted);
  text-align: center;
}

.empty-hint.error {
  color: var(--danger);
}

.load-more-wrap {
  display: flex;
  justify-content: center;
  padding: 8px;
}

.browser-footer {
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 0 8px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-subtle);
}

.db-select {
  flex: 1;
  height: 26px;
  border: 1px solid var(--border-color);
  border-radius: 5px;
  background: var(--bg-input);
  font-size: 12px;
  padding: 0 6px;
  outline: none;
}

.footer-ops {
  display: flex;
  align-items: center;
  gap: 3px;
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
