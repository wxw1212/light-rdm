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
  KeyItem,
  MonitorEvent,
  PubSubMessage,
  ScanKeysParams,
  ScanKeysResult,
  ServerStatusSnapshot,
  SlowLogEntry
} from '@shared/types'

function isTauriRuntime(): boolean {
  return Boolean((window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__)
}

export const windowApi = {
  minimize: async (): Promise<void> => {
    if (!isTauriRuntime()) return
    await getCurrentWindow().minimize()
  },
  toggleMaximize: async (): Promise<boolean> => {
    if (!isTauriRuntime()) return false
    const win = getCurrentWindow()
    await win.toggleMaximize()
    return win.isMaximized()
  },
  close: async (): Promise<void> => {
    if (!isTauriRuntime()) return
    await getCurrentWindow().close()
  },
  isMaximized: async (): Promise<boolean> => {
    if (!isTauriRuntime()) return false
    return getCurrentWindow().isMaximized()
  }
}

function createBrowserDemoRedisApi() {
  const demoConn: ConnectionConfig = {
    id: '__demo__',
    name: '10.1.8.175 (演示)',
    mode: 'standalone',
    host: '10.1.8.175',
    port: 6379,
    db: 1,
    separator: ':',
    markColor: '#e5484d',
    isDemo: true,
    createdAt: Date.now(),
    updatedAt: Date.now()
  }
  const db1 = new Map<string, KeyDetail>()
  const tenantJson = JSON.stringify(
    {
      assistRole: true,
      callRole: true,
      callSocketioUrl: 'http://10.1.7.10',
      clientInfo: 'mis2.0',
      clientInfoEnable: true,
      createby: 2,
      createtime: 1656656723000,
      id: 30,
      mediaRole: false,
      mediaSocketioUrl: 'http://10.1.7.211',
      socketioUrl: 'http://10.1.7.10',
      tenantId: '0006',
      tenantName: '开发',
      updateby: 1001402,
      updatetime: 1710371550000,
      webimSocketioUrl: 'http://10.1.7.211',
      workorder: 'flowable3.0',
      workorderClient: 'XING_YI',
      workorderEnable: true
    },
    null,
    2
  )
  db1.set('cloudcall:tenantconfig:0006', {
    key: 'cloudcall:tenantconfig:0006',
    type: 'string',
    ttl: 310360000,
    length: tenantJson.length,
    memoryUsage: tenantJson.length + 126,
    stringValue: tenantJson
  })
  for (const id of ['1129', '654012', '654051', '654101', 'hanlan']) {
    const val = JSON.stringify({ tenantId: id, tenantName: id === 'hanlan' ? '瀚蓝环境' : `租户_${id}`, callRole: true }, null, 2)
    db1.set(`cloudcall:tenantconfig:${id}`, {
      key: `cloudcall:tenantconfig:${id}`,
      type: 'string',
      ttl: 2592000,
      length: val.length,
      memoryUsage: val.length + 120,
      stringValue: val
    })
  }
  db1.set('cloudcall:funnel_limiter:api_gateway', {
    key: 'cloudcall:funnel_limiter:api_gateway',
    type: 'string',
    ttl: 3600,
    length: 48,
    stringValue: '{"capacity":1000,"leakingRate":50,"leftQuota":842}'
  })
  for (const idx of ['faq_01', 'faq_02', 'policy_01', 'guide_01']) {
    db1.set(`cloudcall:kbase:${idx}`, {
      key: `cloudcall:kbase:${idx}`,
      type: 'string',
      ttl: -1,
      length: 42,
      stringValue: JSON.stringify({ docId: idx, status: 'published', version: 3 }, null, 2)
    })
  }
  for (let i = 1; i <= 10; i++) {
    db1.set(`cloudcall:pbxhost:node_${String(i).padStart(2, '0')}`, {
      key: `cloudcall:pbxhost:node_${String(i).padStart(2, '0')}`,
      type: 'string',
      ttl: -1,
      length: 45,
      stringValue: JSON.stringify({ host: `10.1.8.${100 + i}`, port: 5060, activeCalls: i * 3 }, null, 2)
    })
  }
  for (let i = 1; i <= 24; i++) {
    db1.set(`cloudcall:tts-baidu:voice_cache_${String(i).padStart(3, '0')}`, {
      key: `cloudcall:tts-baidu:voice_cache_${String(i).padStart(3, '0')}`,
      type: 'string',
      ttl: 7200,
      length: 30,
      stringValue: `tts_audio_token_baidu_${i}_pcm_16k`
    })
  }
  db1.set('cloudcall:wrap_up_time:default', {
    key: 'cloudcall:wrap_up_time:default',
    type: 'string',
    ttl: -1,
    length: 2,
    stringValue: '30'
  })
  db1.set('cloudcall:conversationonfig', {
    key: 'cloudcall:conversationonfig',
    type: 'hash',
    ttl: -1,
    length: 3,
    hashEntries: [
      { field: 'maxIdleSeconds', value: '300' },
      { field: 'welcomeMessage', value: '您好，智能客服很高兴为您服务！' },
      { field: 'enableAiSummary', value: 'true' }
    ]
  })
  db1.set('cloudcall:phoneattribution', {
    key: 'cloudcall:phoneattribution',
    type: 'hash',
    ttl: -1,
    length: 2,
    hashEntries: [
      { field: '1380013', value: '{"province":"北京","city":"北京"}' },
      { field: '1391000', value: '{"province":"上海","city":"上海"}' }
    ]
  })
  db1.set('cloudcall:queue:outbound_tasks', {
    key: 'cloudcall:queue:outbound_tasks',
    type: 'list',
    ttl: 1800,
    length: 3,
    listEntries: [
      { index: 0, value: 'task_9001_hangzhou' },
      { index: 1, value: 'task_9002_shanghai' },
      { index: 2, value: 'task_9003_shenzhen' }
    ]
  })
  db1.set('cloudcall:agents:online', {
    key: 'cloudcall:agents:online',
    type: 'set',
    ttl: -1,
    length: 3,
    setMembers: ['agent_1001', 'agent_1002', 'agent_1008']
  })
  db1.set('cloudcall:metrics:agent_scores', {
    key: 'cloudcall:metrics:agent_scores',
    type: 'zset',
    ttl: -1,
    length: 3,
    zsetEntries: [
      { member: 'agent_1001', score: 98.5 },
      { member: 'agent_1008', score: 95.0 },
      { member: 'agent_1002', score: 91.2 }
    ]
  })

  let tick = 0
  return {
    pickTextFile: async (): Promise<string | null> => null,
    exportConnections: async (): Promise<boolean> => true,
    importConnections: async (): Promise<ConnectionConfig[] | null> => [demoConn],
    listConnections: async (): Promise<ConnectionConfig[]> => [demoConn],
    saveConnection: async (): Promise<ConnectionConfig[]> => [demoConn],
    deleteConnection: async (): Promise<ConnectionConfig[]> => [demoConn],
    testConnection: async (): Promise<ConnectionTestResult> => ({ ok: true, latencyMs: 1, version: '6.2.7', mode: 'standalone' }),
    connect: async (): Promise<void> => undefined,
    disconnect: async (): Promise<void> => undefined,
    getDatabases: async (): Promise<DbInfo[]> =>
      Array.from({ length: 16 }, (_, i) => ({ db: i, keys: i === 1 ? db1.size : 0 })),
    scanKeys: async (params: ScanKeysParams): Promise<ScanKeysResult> => {
      const kw = params.keyword.trim().toLowerCase().replace(/\*/g, '')
      const keys: KeyItem[] = []
      for (const [k, detail] of db1.entries()) {
        if (kw && !k.toLowerCase().includes(kw)) continue
        if (params.typeFilter !== 'all' && detail.type !== params.typeFilter) continue
        keys.push({ key: k, type: detail.type, ttl: detail.ttl })
      }
      keys.sort((a, b) => a.key.localeCompare(b.key))
      return { keys, cursor: '0', finished: true, totalDbKeys: db1.size, scannedCount: db1.size }
    },
    getKeyDetail: async (_cid: string, _db: number, key: string): Promise<KeyDetail | null> => db1.get(key) ?? null,
    createKey: async (payload: CreateKeyPayload): Promise<void> => {
      db1.set(payload.key, {
        key: payload.key,
        type: payload.type,
        ttl: payload.ttl,
        length: payload.stringValue?.length ?? 0,
        stringValue: payload.stringValue
      })
    },
    updateString: async (_cid: string, _db: number, key: string, value: string): Promise<void> => {
      const cur = db1.get(key)
      if (cur) cur.stringValue = value
    },
    setHashField: async (): Promise<void> => undefined,
    delHashField: async (): Promise<void> => undefined,
    addListItem: async (): Promise<void> => undefined,
    setListItem: async (): Promise<void> => undefined,
    delListItem: async (): Promise<void> => undefined,
    addSetMember: async (): Promise<void> => undefined,
    delSetMember: async (): Promise<void> => undefined,
    setZSetMember: async (): Promise<void> => undefined,
    delZSetMember: async (): Promise<void> => undefined,
    setTtl: async (_cid: string, _db: number, key: string, ttl: number): Promise<void> => {
      const cur = db1.get(key)
      if (cur) cur.ttl = ttl
    },
    renameKey: async (): Promise<void> => undefined,
    deleteKeys: async (_cid: string, _db: number, keys: string[]): Promise<number> => {
      let n = 0
      for (const k of keys) if (db1.delete(k)) n++
      return n
    },
    getStatus: async (): Promise<ServerStatusSnapshot> => {
      tick++
      const opsArr = [4, 7, 5, 11, 6, 8]
      const cliArr = [221, 223, 220, 224, 222, 225]
      return {
        timestamp: Date.now() + tick * 5000,
        host: '10.1.8.175:6379',
        version: 'v6.2.7',
        mode: 'standalone',
        role: 'master',
        uptimeDays: 28,
        uptimeSeconds: 2419200,
        connectedClients: cliArr[tick % cliArr.length],
        totalKeys: db1.size,
        usedMemoryBytes: 15393000 + (tick % 4) * 12000,
        usedMemoryHuman: '14.68 MB',
        opsPerSec: opsArr[tick % opsArr.length],
        netInputKbps: Number((0.18 + (tick % 4) * 0.09).toFixed(2)),
        netOutputKbps: Number((0.35 + (tick % 5) * 0.12).toFixed(2)),
        infoSections: {
          Server: { redis_version: '6.2.7', redis_mode: 'standalone', uptime_in_days: '28' },
          Memory: { used_memory_human: '14.68M', mem_fragmentation_ratio: '1.12' }
        }
      }
    },
    getSlowLog: async (): Promise<SlowLogEntry[]> => [
      { id: 104, timestamp: Math.floor(Date.now() / 1000) - 120, durationUs: 15420, command: 'SCAN 0 MATCH *cloudcall* COUNT 1000', clientAddr: '10.1.7.10:52314' }
    ],
    runCli: async (_cid: string, _db: number, rawCommand: string): Promise<CliResult> => {
      const cmd = rawCommand.trim().toUpperCase()
      if (cmd === 'PING') return { ok: true, output: 'PONG', durationMs: 1 }
      if (cmd.startsWith('KEYS')) {
        const matched = Array.from(db1.keys()).filter((k) => k.includes('tenant')).sort()
        return { ok: true, output: matched.map((k, i) => `${i + 1}) "${k}"`).join('\n'), durationMs: 1 }
      }
      return { ok: true, output: `OK (${rawCommand})`, durationMs: 1 }
    },
    startMonitor: async (): Promise<void> => undefined,
    stopMonitor: async (): Promise<void> => undefined,
    subscribe: async (_cid: string, ch: string): Promise<string[]> => [ch],
    unsubscribe: async (): Promise<string[]> => [],
    publish: async (): Promise<number> => 1,
    onMonitorEvent: (): (() => void) => () => undefined,
    onPubSubMessage: (): (() => void) => () => undefined
  }
}

const tauriRedisApi = {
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
export type RedisApi = typeof tauriRedisApi

export function installTauriBridge(): void {
  window.windowApi = windowApi
  window.redisApi = isTauriRuntime() ? tauriRedisApi : createBrowserDemoRedisApi()
}
