<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Eraser, Play, Search, Square } from 'lucide-vue-next'
import type { MonitorEvent } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'

const props = defineProps<{
  tab: ConnectionTabState
}>()

const running = ref(false)
const filterText = ref('')
const events = ref<MonitorEvent[]>([])
let unsub: (() => void) | null = null

const filtered = computed(() => {
  const kw = filterText.value.trim().toLowerCase()
  if (!kw) return events.value
  return events.value.filter(
    (e) => e.command.toLowerCase().includes(kw) || e.client.toLowerCase().includes(kw)
  )
})

async function toggleMonitor() {
  if (running.value) {
    await window.redisApi.stopMonitor(props.tab.connectionId)
    running.value = false
  } else {
    await window.redisApi.startMonitor(props.tab.connectionId)
    running.value = true
  }
}

onMounted(() => {
  unsub = window.redisApi.onMonitorEvent((evt) => {
    if (evt.connectionId !== props.tab.connectionId) return
    events.value.unshift(evt)
    if (events.value.length > 500) events.value.pop()
  })
})

onBeforeUnmount(async () => {
  if (unsub) unsub()
  if (running.value) {
    await window.redisApi.stopMonitor(props.tab.connectionId).catch(() => undefined)
  }
})
</script>

<template>
  <div class="monitor-panel">
    <div class="panel-bar">
      <button class="btn btn-sm" :class="running ? 'btn-danger' : 'btn-primary'" @click="toggleMonitor">
        <Square v-if="running" :size="12" />
        <Play v-else :size="12" />
        {{ running ? '停止监控' : '开始监控 (MONITOR)' }}
      </button>
      <div class="filter-box">
        <Search :size="13" />
        <input v-model="filterText" placeholder="过滤命令或客户端..." />
      </div>
      <span class="count-tip">已捕获 {{ events.length }} 条</span>
      <button class="btn btn-sm" @click="events = []">
        <Eraser :size="13" /> 清空
      </button>
    </div>

    <div class="table-wrap selectable">
      <table class="data-table">
        <thead>
          <tr>
            <th style="width: 95px">时间</th>
            <th style="width: 56px">DB</th>
            <th style="width: 160px">客户端</th>
            <th>命令内容</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(evt, i) in filtered" :key="i">
            <td>{{ evt.timestamp }}</td>
            <td>db{{ evt.db }}</td>
            <td class="mono">{{ evt.client }}</td>
            <td class="mono">{{ evt.command }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.monitor-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
}
.panel-bar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 14px;
  border-bottom: 1px solid var(--border-light);
}
.filter-box {
  flex: 1;
  max-width: 280px;
  height: 28px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 8px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
}
.filter-box input {
  border: none;
  background: transparent;
  outline: none;
  width: 100%;
}
.count-tip {
  color: var(--text-muted);
  font-size: 12px;
  margin-right: auto;
}
.table-wrap {
  flex: 1;
  overflow: auto;
}
.mono {
  font-family: Consolas, 'Fira Code', monospace;
}
</style>
