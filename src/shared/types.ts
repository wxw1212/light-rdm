export type RedisDataType = 'string' | 'hash' | 'list' | 'set' | 'zset' | 'other'
export type RedisConnectionMode = 'standalone' | 'cluster'
export type ThemeMode = 'light' | 'dark'

export interface SshTunnelConfig {
  enabled: boolean
  host: string
  port: number
  username: string
  authType: 'password' | 'privateKey'
  password?: string
  privateKey?: string
  passphrase?: string
}

export interface ConnectionConfig {
  id: string
  name: string
  mode: RedisConnectionMode
  host: string
  port: number
  clusterNodes?: string[] // e.g. ["10.1.8.175:7001", "10.1.8.175:7002"]
  username?: string
  password?: string
  db: number
  tls?: boolean
  connectTimeout?: number
  separator?: string
  markColor?: string
  ssh?: SshTunnelConfig
  isDemo?: boolean
  createdAt: number
  updatedAt: number
}

export interface ConnectionTestResult {
  ok: boolean
  latencyMs?: number
  version?: string
  mode?: string
  error?: string
}

export interface KeyItem {
  key: string
  type: RedisDataType
  ttl?: number
}

export interface ScanKeysParams {
  connectionId: string
  db: number
  keyword: string
  exactMatch: boolean
  typeFilter: RedisDataType | 'all'
  cursor: string
  count: number
}

export interface ScanKeysResult {
  keys: KeyItem[]
  cursor: string
  finished: boolean
  totalDbKeys: number
  scannedCount: number
}

export interface DbInfo {
  db: number
  keys: number
  isCluster?: boolean
}

export interface HashEntry {
  field: string
  value: string
}

export interface ListEntry {
  index: number
  value: string
}

export interface ZSetEntry {
  member: string
  score: number
}

export interface KeyDetail {
  key: string
  type: RedisDataType
  ttl: number // -1 永不过期, -2 不存在
  memoryUsage?: number
  length: number
  stringValue?: string
  hashEntries?: HashEntry[]
  listEntries?: ListEntry[]
  setMembers?: string[]
  zsetEntries?: ZSetEntry[]
}

export interface CreateKeyPayload {
  connectionId: string
  db: number
  key: string
  type: Exclude<RedisDataType, 'other'>
  ttl: number // -1 for never expire, >0 for seconds
  stringValue?: string
  hashEntries?: HashEntry[]
  listValues?: string[]
  listDirection?: 'lpush' | 'rpush'
  setMembers?: string[]
  zsetEntries?: ZSetEntry[]
}

export interface ClusterNodeInfo {
  id: string
  address: string
  flags: string
  masterId: string
  linkState: string
  slots: string
}

export interface ServerStatusSnapshot {
  timestamp: number
  host: string
  version: string
  mode: string
  role: string
  uptimeDays: number
  uptimeSeconds: number
  connectedClients: number
  totalKeys: number
  usedMemoryBytes: number
  usedMemoryHuman: string
  opsPerSec: number
  netInputKbps: number
  netOutputKbps: number
  infoSections: Record<string, Record<string, string>>
  clusterNodes?: ClusterNodeInfo[]
}

export interface SlowLogEntry {
  id: number
  timestamp: number
  durationUs: number
  command: string
  clientAddr: string
}

export interface CliResult {
  ok: boolean
  output: string
  durationMs: number
}

export interface MonitorEvent {
  connectionId: string
  timestamp: string
  db: string
  client: string
  command: string
}

export interface PubSubMessage {
  connectionId: string
  channel: string
  message: string
  timestamp: number
}

export interface OperationLogItem {
  id: string
  timestamp: number
  connectionName: string
  action: string
  detail: string
  ok: boolean
}
