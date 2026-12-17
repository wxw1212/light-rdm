import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { ConnectionConfig, ConnectionTestResult } from '@shared/types'

export const useConnectionsStore = defineStore('connections', () => {
  const list = ref<ConnectionConfig[]>([])
  const loading = ref(false)

  async function loadConnections() {
    loading.value = true
    try {
      list.value = await window.redisApi.listConnections()
    } finally {
      loading.value = false
    }
  }

  async function saveConnection(config: ConnectionConfig) {
    list.value = await window.redisApi.saveConnection(JSON.parse(JSON.stringify(config)))
  }

  async function deleteConnection(id: string) {
    list.value = await window.redisApi.deleteConnection(id)
  }

  async function testConnection(config: ConnectionConfig): Promise<ConnectionTestResult> {
    return window.redisApi.testConnection(JSON.parse(JSON.stringify(config)))
  }

  async function exportConnections() {
    return window.redisApi.exportConnections()
  }

  async function importConnections() {
    const next = await window.redisApi.importConnections()
    if (next) list.value = next
    return next
  }

  return {
    list,
    loading,
    loadConnections,
    saveConnection,
    deleteConnection,
    testConnection,
    exportConnections,
    importConnections
  }
})
