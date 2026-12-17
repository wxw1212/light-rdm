<script setup lang="ts">
import { Download, Edit3, Plus, Server, Shield, Trash2, Upload } from 'lucide-vue-next'
import type { ConnectionConfig } from '@shared/types'
import { useConnectionsStore } from '@renderer/stores/connections'
import { useTabsStore } from '@renderer/stores/tabs'

const emit = defineEmits<{
  (e: 'create'): void
  (e: 'edit', conn: ConnectionConfig): void
}>()

const connStore = useConnectionsStore()
const tabsStore = useTabsStore()

function handleOpen(conn: ConnectionConfig) {
  tabsStore.openConnection(conn)
}

async function handleDelete(conn: ConnectionConfig) {
  if (conn.isDemo) return
  if (confirm(`确定删除连接 "${conn.name}" 吗？`)) {
    await tabsStore.closeTab(conn.id)
    await connStore.deleteConnection(conn.id)
  }
}
</script>

<template>
  <div class="conn-sidebar">
    <div class="conn-header">
      <span class="conn-title">连接管理</span>
      <div class="conn-actions">
        <button class="btn btn-icon btn-sm" title="导入连接" @click="connStore.importConnections()">
          <Upload :size="14" />
        </button>
        <button class="btn btn-icon btn-sm" title="导出连接" @click="connStore.exportConnections()">
          <Download :size="14" />
        </button>
        <button class="btn btn-primary btn-sm" @click="emit('create')">
          <Plus :size="14" /> 新建
        </button>
      </div>
    </div>

    <div class="conn-list">
      <div
        v-for="conn in connStore.list"
        :key="conn.id"
        class="conn-item"
        :class="{ active: tabsStore.activeConnectionId === conn.id }"
        @click="handleOpen(conn)"
      >
        <div class="conn-item-main">
          <div class="conn-name-row">
            <Server :size="14" class="conn-icon" />
            <span class="conn-name">{{ conn.name }}</span>
            <span v-if="conn.isDemo" class="badge demo">演示</span>
            <span v-if="conn.mode === 'cluster'" class="badge cluster">Cluster</span>
            <span v-if="conn.ssh?.enabled" class="badge ssh" title="SSH 隧道">
              <Shield :size="10" /> SSH
            </span>
          </div>
          <div class="conn-meta">{{ conn.host }}:{{ conn.port }} · db{{ conn.db }}</div>
        </div>

        <div v-if="!conn.isDemo" class="conn-item-ops" @click.stop>
          <button class="op-btn" title="编辑连接" @click="emit('edit', conn)">
            <Edit3 :size="13" />
          </button>
          <button class="op-btn danger" title="删除连接" @click="handleDelete(conn)">
            <Trash2 :size="13" />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.conn-sidebar {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
}

.conn-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  border-bottom: 1px solid var(--border-light);
}

.conn-title {
  font-weight: 600;
  font-size: 13px;
}

.conn-actions {
  display: flex;
  align-items: center;
  gap: 5px;
}

.conn-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.conn-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 9px 10px;
  border-radius: 7px;
  border: 1px solid var(--border-light);
  cursor: pointer;
  transition: all 0.15s ease;
}

.conn-item:hover {
  background: var(--bg-hover);
}

.conn-item.active {
  background: var(--bg-active);
  border-color: var(--accent-border);
}

.conn-item-main {
  min-width: 0;
  flex: 1;
}

.conn-name-row {
  display: flex;
  align-items: center;
  gap: 6px;
}

.conn-icon {
  color: var(--accent);
  flex-shrink: 0;
}

.conn-name {
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.conn-meta {
  font-size: 11.5px;
  color: var(--text-muted);
  margin-top: 3px;
  padding-left: 20px;
}

.badge {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  font-size: 10px;
  padding: 1px 5px;
  border-radius: 4px;
  font-weight: 600;
  flex-shrink: 0;
}

.badge.demo {
  background: var(--type-h-bg);
  color: var(--type-h-fg);
}

.badge.cluster {
  background: var(--accent-soft);
  color: var(--accent);
}

.badge.ssh {
  background: var(--type-l-bg);
  color: var(--type-l-fg);
}

.conn-item-ops {
  display: flex;
  align-items: center;
  gap: 4px;
  opacity: 0;
  transition: opacity 0.15s ease;
}

.conn-item:hover .conn-item-ops {
  opacity: 1;
}

.op-btn {
  width: 24px;
  height: 24px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  border-radius: 4px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}

.op-btn:hover {
  background: var(--bg-surface);
  color: var(--text-primary);
}

.op-btn.danger:hover {
  color: var(--danger);
}
</style>
