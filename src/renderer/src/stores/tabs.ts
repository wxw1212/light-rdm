import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import type {
  ConnectionConfig,
  DbInfo,
  KeyDetail,
  KeyItem,
  RedisDataType
} from '@shared/types'
import { useThemeStore } from './theme'

export type WorkspaceSubTab = 'status' | 'detail' | 'cli' | 'slowlog' | 'monitor' | 'pubsub'

export interface ConnectionTabState {
  connectionId: string
  config: ConnectionConfig
  connected: boolean
  connecting: boolean
  error?: string
  activeSubTab: WorkspaceSubTab
  db: number
  databases: DbInfo[]
  keys: KeyItem[]
  cursor: string
  finished: boolean
  totalDbKeys: number
  keyword: string
  exactMatch: boolean
  typeFilter: RedisDataType | 'all'
  scanning: boolean
  selectedKey: string | null
  selectedDetail: KeyDetail | null
  detailLoading: boolean
  multiSelectMode: boolean
  checkedKeys: string[]
}

export const useTabsStore = defineStore('tabs', () => {
  const tabs = ref<ConnectionTabState[]>([])
  const activeConnectionId = ref<string | null>(null)

  const activeTab = computed(
    () => tabs.value.find((t) => t.connectionId === activeConnectionId.value) ?? null
  )

  async function openConnection(config: ConnectionConfig) {
    const themeStore = useThemeStore()
    const existing = tabs.value.find((t) => t.connectionId === config.id)
    if (existing) {
      activeConnectionId.value = existing.connectionId
      if (!existing.connected && !existing.connecting) {
        await reconnectTab(existing)
      }
      return
    }

    const tab: ConnectionTabState = {
      connectionId: config.id,
      config: { ...config },
      connected: false,
      connecting: true,
      activeSubTab: 'status',
      db: config.mode === 'cluster' ? 0 : config.db || 0,
      databases: [],
      keys: [],
      cursor: '0',
      finished: false,
      totalDbKeys: 0,
      keyword: '',
      exactMatch: false,
      typeFilter: 'all',
      scanning: false,
      selectedKey: null,
      selectedDetail: null,
      detailLoading: false,
      multiSelectMode: false,
      checkedKeys: []
    }
    tabs.value.push(tab)
    activeConnectionId.value = config.id
    const reactiveTab = tabs.value[tabs.value.length - 1]
    await reconnectTab(reactiveTab)
    if (reactiveTab.connected) {
      themeStore.addLog(config.name, '连接服务器', `${config.host}:${config.port} (${config.mode})`, true)
    }
  }

  async function reconnectTab(tab: ConnectionTabState) {
    const themeStore = useThemeStore()
    tab.connecting = true
    tab.error = undefined
    try {
      await window.redisApi.connect(JSON.parse(JSON.stringify(tab.config)))
      tab.connected = true
      await refreshDatabases(tab)
      await scanKeys(tab, true)
    } catch (err) {
      tab.connected = false
      tab.error = err instanceof Error ? err.message : String(err)
      themeStore.addLog(tab.config.name, '连接失败', tab.error, false)
    } finally {
      tab.connecting = false
    }
  }

  async function closeTab(connectionId: string) {
    const idx = tabs.value.findIndex((t) => t.connectionId === connectionId)
    if (idx < 0) return
    tabs.value.splice(idx, 1)
    await window.redisApi.disconnect(connectionId).catch(() => undefined)
    if (activeConnectionId.value === connectionId) {
      activeConnectionId.value = tabs.value[idx]?.connectionId ?? tabs.value[idx - 1]?.connectionId ?? null
    }
  }

  async function refreshDatabases(tab: ConnectionTabState) {
    tab.databases = await window.redisApi.getDatabases(tab.connectionId)
  }

  const scanSeqMap = new Map<string, number>()

  async function scanKeys(tab: ConnectionTabState, reset = true) {
    const themeStore = useThemeStore()
    if (!tab.connected) return
    const nextSeq = (scanSeqMap.get(tab.connectionId) ?? 0) + 1
    scanSeqMap.set(tab.connectionId, nextSeq)
    tab.scanning = true
    try {
      const res = await window.redisApi.scanKeys({
        connectionId: tab.connectionId,
        db: tab.db,
        keyword: tab.keyword,
        exactMatch: tab.exactMatch,
        typeFilter: tab.typeFilter,
        cursor: reset ? '' : tab.cursor,
        count: themeStore.scanCount
      })
      if (scanSeqMap.get(tab.connectionId) !== nextSeq) return
      if (reset) {
        tab.keys = res.keys
      } else {
        const map = new Map<string, KeyItem>()
        for (const k of tab.keys) map.set(k.key, k)
        for (const k of res.keys) map.set(k.key, k)
        tab.keys = Array.from(map.values())
      }
      tab.cursor = res.cursor
      tab.finished = res.finished
      tab.totalDbKeys = res.totalDbKeys
    } finally {
      if (scanSeqMap.get(tab.connectionId) === nextSeq) {
        tab.scanning = false
      }
    }
  }

  async function selectKey(tab: ConnectionTabState, key: string) {
    tab.selectedKey = key
    tab.activeSubTab = 'detail'
    await reloadKeyDetail(tab)
  }

  async function reloadKeyDetail(tab: ConnectionTabState) {
    if (!tab.selectedKey) {
      tab.selectedDetail = null
      return
    }
    tab.detailLoading = true
    try {
      tab.selectedDetail = await window.redisApi.getKeyDetail(tab.connectionId, tab.db, tab.selectedKey)
    } finally {
      tab.detailLoading = false
    }
  }

  async function switchDb(tab: ConnectionTabState, nextDb: number) {
    if (tab.config.mode === 'cluster') return
    tab.db = nextDb
    tab.selectedKey = null
    tab.selectedDetail = null
    tab.checkedKeys = []
    await scanKeys(tab, true)
  }

  async function deleteKeys(tab: ConnectionTabState, keys: string[]) {
    if (keys.length === 0) return
    const themeStore = useThemeStore()
    const deleted = await window.redisApi.deleteKeys(tab.connectionId, tab.db, keys)
    themeStore.addLog(tab.config.name, '删除键', `删除 ${deleted} 个键 (${keys.slice(0, 3).join(', ')})`, true)
    const delSet = new Set(keys)
    tab.keys = tab.keys.filter((k) => !delSet.has(k.key))
    tab.checkedKeys = tab.checkedKeys.filter((k) => !delSet.has(k))
    if (tab.selectedKey && delSet.has(tab.selectedKey)) {
      tab.selectedKey = null
      tab.selectedDetail = null
      tab.activeSubTab = 'status'
    }
    await refreshDatabases(tab)
  }

  return {
    tabs,
    activeConnectionId,
    activeTab,
    openConnection,
    reconnectTab,
    closeTab,
    refreshDatabases,
    scanKeys,
    selectKey,
    reloadKeyDetail,
    switchDb,
    deleteKeys
  }
})
