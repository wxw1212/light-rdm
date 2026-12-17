import { defineStore } from 'pinia'
import { ref, watch } from 'vue'
import type { OperationLogItem, ThemeMode } from '@shared/types'

export const useThemeStore = defineStore('theme', () => {
  const mode = ref<ThemeMode>((localStorage.getItem('lightrdm:theme') as ThemeMode) || 'light')
  const separator = ref<string>(localStorage.getItem('lightrdm:separator') || ':')
  const scanCount = ref<number>(Number(localStorage.getItem('lightrdm:scanCount')) || 500)
  const statusPollSeconds = ref<number>(Number(localStorage.getItem('lightrdm:pollSec')) || 5)
  const operationLogs = ref<OperationLogItem[]>([])

  function applyTheme(next: ThemeMode) {
    document.documentElement.setAttribute('data-theme', next)
  }

  applyTheme(mode.value)

  watch(mode, (val) => {
    localStorage.setItem('lightrdm:theme', val)
    applyTheme(val)
  })

  watch(separator, (val) => localStorage.setItem('lightrdm:separator', val || ':'))
  watch(scanCount, (val) => localStorage.setItem('lightrdm:scanCount', String(val)))
  watch(statusPollSeconds, (val) => localStorage.setItem('lightrdm:pollSec', String(val)))

  function toggleTheme() {
    mode.value = mode.value === 'light' ? 'dark' : 'light'
  }

  function addLog(connectionName: string, action: string, detail: string, ok = true) {
    operationLogs.value.unshift({
      id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      timestamp: Date.now(),
      connectionName,
      action,
      detail,
      ok
    })
    if (operationLogs.value.length > 200) {
      operationLogs.value.pop()
    }
  }

  return {
    mode,
    separator,
    scanCount,
    statusPollSeconds,
    operationLogs,
    toggleTheme,
    addLog
  }
})
