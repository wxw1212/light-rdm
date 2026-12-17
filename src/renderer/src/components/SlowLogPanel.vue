<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RefreshCw } from 'lucide-vue-next'
import type { SlowLogEntry } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'

const props = defineProps<{
  tab: ConnectionTabState
}>()

const count = ref(50)
const loading = ref(false)
const list = ref<SlowLogEntry[]>([])

async function load() {
  loading.value = true
  try {
    list.value = await window.redisApi.getSlowLog(props.tab.connectionId, count.value)
  } finally {
    loading.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="slowlog-panel">
    <div class="panel-bar">
      <span>慢查询日志 (SLOWLOG GET)</span>
      <div class="bar-right">
        <select v-model.number="count" class="select count-select" @change="load">
          <option :value="20">最近 20 条</option>
          <option :value="50">最近 50 条</option>
          <option :value="128">最近 128 条</option>
        </select>
        <button class="btn btn-sm" @click="load">
          <RefreshCw :size="13" :class="{ spin: loading }" /> 刷新
        </button>
      </div>
    </div>

    <div class="table-wrap selectable">
      <table class="data-table">
        <thead>
          <tr>
            <th style="width: 72px">ID</th>
            <th style="width: 170px">执行时间</th>
            <th style="width: 110px">耗时 (ms)</th>
            <th style="width: 160px">客户端</th>
            <th>命令</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="item in list" :key="item.id">
            <td>{{ item.id }}</td>
            <td>{{ new Date(item.timestamp * 1000).toLocaleString('zh-CN') }}</td>
            <td :class="{ slow: item.durationUs >= 10000 }">
              {{ (item.durationUs / 1000).toFixed(2) }} ms
            </td>
            <td class="mono">{{ item.clientAddr }}</td>
            <td class="mono">{{ item.command }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.slowlog-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
}
.panel-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 14px;
  border-bottom: 1px solid var(--border-light);
  font-weight: 600;
}
.bar-right {
  display: flex;
  gap: 8px;
}
.count-select {
  width: 115px;
  height: 26px;
}
.table-wrap {
  flex: 1;
  overflow: auto;
}
.mono {
  font-family: Consolas, 'Fira Code', monospace;
}
.slow {
  color: var(--danger);
  font-weight: 600;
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
