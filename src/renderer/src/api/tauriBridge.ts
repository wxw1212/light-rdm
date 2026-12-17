import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog'
import type {
  CliResult,
  ConnectionConfig,
  ConnectionTestResult,
  CreateKeyPayload,
  DbInfo,
  KeyDetail,
  MonitorEvent,
  PubSubMessage,
  ScanKeysParams,
  ScanKeysResult,
  ServerStatusSnapshot,
  SlowLogEntry
} from '@shared/types'

export const windowApi = {
  minimize: async (): Promise<void> => {
    await getCurrentWindow().minimize()
  },
  toggleMaximize: async (): Promise<boolean> => {
    const win = getCurrentWindow()
    await win.toggleMaximize()
    return win.isMaximized()
  },
  close: async (): Promise<void> => {
    await getCurrentWindow().close()
  },
  isMaximized: async (): Promise<boolean> => {
    return getCurrentWindow().isMaximized()
  }
}

export const redisApi = {
  pickTextFile: async (): Promise<string | null> => {
    const selected = await openDialog({
      multiple: false,
      title: '选择私钥文件'
    })
    if (!selected || Array.isArray(selected)) return null
    return invoke<string>('read_text_file', { path: selected })
  },

  exportConnections: async (): Promise<boolean> => {
    const path = await saveDialog({
      title: '导出连接配置',
      defaultPath: 'lightrdm-connections.json',
      filters: [{ name: 'JSON', extensions: ['json'] }]
    })
    if (!path) return false
    return invoke<boolean>('export_connections_to_file', { path })
  },

  importConnections: async (): Promise<ConnectionConfig[] | null> => {
    const selected = await openDialog({
      multiple: false,
      title: '导入连接配置',
      filters: [{ name: 'JSON', extensions: ['json'] }]
    })
    if (!selected || Array.isArray(selected)) return null
    return invoke<ConnectionConfig[]>('import_connections_from_file', { path: selected })
  },

  listConnections: (): Promise<ConnectionConfig[]> => invoke('list_connections'),
  saveConnection: (config: ConnectionConfig): Promise<ConnectionConfig[]> =>
    invoke('save_connection', { config }),
  deleteConnection: (id: string): Promise<ConnectionConfig[]> => invoke('delete_connection', { id }),
  testConnection: (config: ConnectionConfig): Promise<ConnectionTestResult> =>
    invoke('test_connection', { config }),
  connect: (config: ConnectionConfig): Promise<void> => invoke('connect_redis', { config }),
  disconnect: (id: string): Promise<void> => invoke('disconnect_redis', { id }),

  getDatabases: (connectionId: string): Promise<DbInfo[]> =>
    invoke('get_databases', { connectionId }),
  scanKeys: (params: ScanKeysParams): Promise<ScanKeysResult> => invoke('scan_keys', { params }),
  getKeyDetail: (connectionId: string, db: number, key: string): Promise<KeyDetail | null> =>
    invoke('get_key_detail', { connectionId, db, key }),
  createKey: (payload: CreateKeyPayload): Promise<void> => invoke('create_key', { payload }),
  updateString: (connectionId: string, db: number, key: string, value: string): Promise<void> =>
    invoke('update_string', { connectionId, db, key, value }),
  setHashField: (
    connectionId: string,
    db: number,
    key: string,
    field: string,
    value: string
  ): Promise<void> => invoke('set_hash_field', { connectionId, db, key, field, value }),
  delHashField: (connectionId: string, db: number, key: string, field: string): Promise<void> =>
    invoke('del_hash_field', { connectionId, db, key, field }),
  addListItem: (
    connectionId: string,
    db: number,
    key: string,
    value: string,
    direction: 'lpush' | 'rpush'
  ): Promise<void> => invoke('add_list_item', { connectionId, db, key, value, direction }),
  setListItem: (
    connectionId: string,
    db: number,
    key: string,
    index: number,
    value: string
  ): Promise<void> => invoke('set_list_item', { connectionId, db, key, index, value }),
  delListItem: (connectionId: string, db: number, key: string, index: number): Promise<void> =>
    invoke('del_list_item', { connectionId, db, key, index }),
  addSetMember: (connectionId: string, db: number, key: string, member: string): Promise<void> =>
    invoke('add_set_member', { connectionId, db, key, member }),
  delSetMember: (connectionId: string, db: number, key: string, member: string): Promise<void> =>
    invoke('del_set_member', { connectionId, db, key, member }),
  setZSetMember: (
    connectionId: string,
    db: number,
    key: string,
    member: string,
    score: number
  ): Promise<void> => invoke('set_zset_member', { connectionId, db, key, member, score }),
  delZSetMember: (connectionId: string, db: number, key: string, member: string): Promise<void> =>
    invoke('del_zset_member', { connectionId, db, key, member }),
  setTtl: (connectionId: string, db: number, key: string, ttl: number): Promise<void> =>
    invoke('set_ttl', { connectionId, db, key, ttl }),
  renameKey: (connectionId: string, db: number, oldKey: string, newKey: string): Promise<void> =>
    invoke('rename_key', { connectionId, db, oldKey, newKey }),
  deleteKeys: (connectionId: string, db: number, keys: string[]): Promise<number> =>
    invoke('delete_keys', { connectionId, db, keys }),

  getStatus: (connectionId: string): Promise<ServerStatusSnapshot> =>
    invoke('get_status', { connectionId }),
  getSlowLog: (connectionId: string, count?: number): Promise<SlowLogEntry[]> =>
    invoke('get_slow_log', { connectionId, count }),
  runCli: (connectionId: string, db: number, rawCommand: string): Promise<CliResult> =>
    invoke('run_cli', { connectionId, db, rawCommand }),

  startMonitor: (connectionId: string): Promise<void> => invoke('start_monitor', { connectionId }),
  stopMonitor: (connectionId: string): Promise<void> => invoke('stop_monitor', { connectionId }),
  subscribe: (connectionId: string, channel: string): Promise<string[]> =>
    invoke('subscribe_channel', { connectionId, channel }),
  unsubscribe: (connectionId: string, channel: string): Promise<string[]> =>
    invoke('unsubscribe_channel', { connectionId, channel }),
  publish: (connectionId: string, channel: string, message: string): Promise<number> =>
    invoke('publish_message', { connectionId, channel, message }),

  onMonitorEvent: (cb: (evt: MonitorEvent) => void): (() => void) => {
    let unlistenFn: (() => void) | null = null
    let cancelled = false
    listen<MonitorEvent>('redis:monitorEvent', (event) => cb(event.payload)).then((fn) => {
      if (cancelled) fn()
      else unlistenFn = fn
    })
    return () => {
      cancelled = true
      unlistenFn?.()
    }
  },

  onPubSubMessage: (cb: (msg: PubSubMessage) => void): (() => void) => {
    let unlistenFn: (() => void) | null = null
    let cancelled = false
    listen<PubSubMessage>('redis:pubsubMessage', (event) => cb(event.payload)).then((fn) => {
      if (cancelled) fn()
      else unlistenFn = fn
    })
    return () => {
      cancelled = true
      unlistenFn?.()
    }
  }
}

export type WindowApi = typeof windowApi
export type RedisApi = typeof redisApi

export function installTauriBridge(): void {
  window.windowApi = windowApi
  window.redisApi = redisApi
}
