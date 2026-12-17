<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as echarts from 'echarts'
import { Pause, Play, RefreshCw, Search } from 'lucide-vue-next'
import type { ServerStatusSnapshot } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'
import { useThemeStore } from '@renderer/stores/theme'

const props = defineProps<{
  tab: ConnectionTabState
}>()

const themeStore = useThemeStore()
const subTab = ref<'activity' | 'info' | 'cluster'>('activity')
const snapshot = ref<ServerStatusSnapshot | null>(null)
const polling = ref(true)
const infoFilter = ref('')

interface HistoryPoint {
  time: string
  ops: number
  clients: number
  memMb: number
  netIn: number
  netOut: number
}

const history = ref<HistoryPoint[]>([])

const opsChartEl = ref<HTMLDivElement | null>(null)
const clientsChartEl = ref<HTMLDivElement | null>(null)
const memChartEl = ref<HTMLDivElement | null>(null)
const netChartEl = ref<HTMLDivElement | null>(null)

let charts: echarts.ECharts[] = []
let timer: number | null = null

function initCharts() {
  disposeCharts()
  const els = [opsChartEl.value, clientsChartEl.value, memChartEl.value, netChartEl.value]
  if (els.some((e) => !e)) return
  charts = els.map((el) => echarts.init(el!))
  renderCharts()
}

function disposeCharts() {
  for (const c of charts) c.dispose()
  charts = []
}

function buildAreaOption(
  title: string,
  color: string,
  times: string[],
  data: number[],
  unit = '',
  secondSeries?: { name: string; color: string; data: number[] }
): echarts.EChartsOption {
  const isDark = themeStore.mode === 'dark'
  const textColor = isDark ? '#a6adb8' : '#5c626b'
  const gridColor = isDark ? '#2c313c' : '#eef0f3'

  const series: echarts.SeriesOption[] = [
    {
      name: title,
      type: 'line',
      smooth: false,
      symbol: 'circle',
      symbolSize: 5,
      data,
      itemStyle: { color },
      lineStyle: { color, width: 2 },
      areaStyle: { color, opacity: 0.16 }
    }
  ]

  if (secondSeries) {
    series.push({
      name: secondSeries.name,
      type: 'line',
      smooth: false,
      symbol: 'circle',
      symbolSize: 5,
      data: secondSeries.data,
      itemStyle: { color: secondSeries.color },
      lineStyle: { color: secondSeries.color, width: 2 },
      areaStyle: { color: secondSeries.color, opacity: 0.14 }
    })
  }

  return {
    animation: false,
    tooltip: { trigger: 'axis' },
    legend: {
      top: 4,
      textStyle: { color: textColor, fontSize: 12 }
    },
    grid: { left: 48, right: 18, top: 34, bottom: 24 },
    xAxis: {
      type: 'category',
      boundaryGap: false,
      data: times,
      axisLabel: { color: textColor, fontSize: 10 },
      axisLine: { lineStyle: { color: gridColor } }
    },
    yAxis: {
      type: 'value',
      axisLabel: {
        color: textColor,
        fontSize: 10,
        formatter: unit ? `{value}${unit}` : '{value}'
      },
      splitLine: { lineStyle: { color: gridColor } }
    },
    series
  }
}

function renderCharts() {
  if (charts.length < 4) return
  const times = history.value.map((h) => h.time)
  charts[0].setOption(
    buildAreaOption('命令执行数/秒', '#f43f5e', times, history.value.map((h) => h.ops))
  )
  charts[1].setOption(
    buildAreaOption('已连客户端', '#f59e0b', times, history.value.map((h) => h.clients))
  )
  charts[2].setOption(
    buildAreaOption('内存使用', '#8b5cf6', times, history.value.map((h) => h.memMb), 'MB')
  )
  charts[3].setOption(
    buildAreaOption('网络输入', '#14b8a6', times, history.value.map((h) => h.netIn), 'KB', {
      name: '网络输出',
      color: '#3b82f6',
      data: history.value.map((h) => h.netOut)
    })
  )
}

async function fetchStatus() {
  if (!props.tab.connected) return
  try {
    const res = await window.redisApi.getStatus(props.tab.connectionId)
    snapshot.value = res
    const timeLabel = new Date(res.timestamp).toLocaleTimeString('zh-CN', { hour12: false })
    history.value.push({
      time: timeLabel,
      ops: res.opsPerSec,
      clients: res.connectedClients,
      memMb: Number((res.usedMemoryBytes / 1024 / 1024).toFixed(2)),
      netIn: res.netInputKbps,
      netOut: res.netOutputKbps
    })
    if (history.value.length > 20) history.value.shift()
    renderCharts()
  } catch {
    // Ignore transient poll error
  }
}

function startPolling() {
  stopPolling()
  timer = window.setInterval(() => {
    if (polling.value) fetchStatus()
  }, themeStore.statusPollSeconds * 1000)
}

function stopPolling() {
  if (timer !== null) {
    clearInterval(timer)
    timer = null
  }
}

function handleResize() {
  for (const c of charts) c.resize()
}

onMounted(async () => {
  await fetchStatus()
  await nextTick()
  initCharts()
  startPolling()
  window.addEventListener('resize', handleResize)
})

onBeforeUnmount(() => {
  stopPolling()
  window.removeEventListener('resize', handleResize)
  disposeCharts()
})

watch(
  () => [props.tab.connectionId, props.tab.connected] as const,
  async ([_id, connected]) => {
    if (connected) {
      await fetchStatus()
      await nextTick()
      initCharts()
    }
  }
)

watch(
  () => themeStore.mode,
  () => renderCharts()
)

watch(subTab, async (val) => {
  if (val === 'activity') {
    await nextTick()
    initCharts()
  }
})

const filteredSections = computed(() => {
  if (!snapshot.value) return []
  const kw = infoFilter.value.trim().toLowerCase()
  const result: Array<{ section: string; rows: Array<{ key: string; value: string }> }> = []
  for (const [section, dict] of Object.entries(snapshot.value.infoSections)) {
    const rows = Object.entries(dict)
      .filter(([k, v]) => !kw || k.toLowerCase().includes(kw) || v.toLowerCase().includes(kw))
      .map(([key, value]) => ({ key, value }))
    if (rows.length > 0) result.push({ section, rows })
  }
  return result
})
</script>

<template>
  <div class="status-panel">
    <div v-if="snapshot" class="status-hero">
      <div class="hero-top">
        <div class="hero-host">
          <span class="host-title">{{ snapshot.host }}</span>
          <span class="meta-tag">{{ snapshot.version }}</span>
          <span class="meta-tag">{{ snapshot.mode }}</span>
          <span class="meta-tag">{{ snapshot.role }}</span>
        </div>
        <div class="hero-ops">
          <button
            class="btn btn-icon btn-sm"
            :title="polling ? '暂停自动刷新' : '开启自动刷新'"
            @click="polling = !polling"
          >
            <Pause v-if="polling" :size="13" />
            <Play v-else :size="13" />
          </button>
          <button class="btn btn-icon btn-sm" title="立即刷新" @click="fetchStatus">
            <RefreshCw :size="13" />
          </button>
        </div>
      </div>

      <div class="kpi-grid">
        <div class="kpi-card">
          <div class="kpi-label">运行时间</div>
          <div class="kpi-value">{{ snapshot.uptimeDays }} 天</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">已连客户端</div>
          <div class="kpi-value">{{ snapshot.connectedClients }}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">键总数</div>
          <div class="kpi-value">{{ snapshot.totalKeys }}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">内存使用</div>
          <div class="kpi-value">{{ snapshot.usedMemoryHuman }}</div>
        </div>
      </div>
    </div>

    <div class="status-subtabs">
      <button class="subtab" :class="{ active: subTab === 'activity' }" @click="subTab = 'activity'">
        活动状态
      </button>
      <button class="subtab" :class="{ active: subTab === 'info' }" @click="subTab = 'info'">
        状态信息
      </button>
      <button
        v-if="snapshot?.clusterNodes?.length"
        class="subtab"
        :class="{ active: subTab === 'cluster' }"
        @click="subTab = 'cluster'"
      >
        Cluster 节点 ({{ snapshot.clusterNodes.length }})
      </button>
    </div>

    <div v-if="subTab === 'activity'" class="charts-grid">
      <div class="chart-card"><div ref="opsChartEl" class="chart-box" /></div>
      <div class="chart-card"><div ref="clientsChartEl" class="chart-box" /></div>
      <div class="chart-card"><div ref="memChartEl" class="chart-box" /></div>
      <div class="chart-card"><div ref="netChartEl" class="chart-box" /></div>
    </div>

    <div v-else-if="subTab === 'info'" class="info-wrap">
      <div class="info-search">
        <Search :size="13" />
        <input v-model="infoFilter" placeholder="搜索 INFO 指标名或值..." />
      </div>
      <div class="info-tables selectable">
        <div v-for="sec in filteredSections" :key="sec.section" class="info-sec">
          <div class="sec-title">{{ sec.section }}</div>
          <table class="data-table">
            <tbody>
              <tr v-for="r in sec.rows" :key="r.key">
                <td style="width: 38%" class="mono">{{ r.key }}</td>
                <td class="mono">{{ r.value }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>

    <div v-else-if="subTab === 'cluster' && snapshot?.clusterNodes" class="info-tables selectable">
      <table class="data-table">
        <thead>
          <tr>
            <th>Node ID</th>
            <th>地址</th>
            <th>角色标记</th>
            <th>Master ID</th>
            <th>状态</th>
            <th>槽位 (Slots)</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="node in snapshot.clusterNodes" :key="node.id">
            <td class="mono">{{ node.id }}</td>
            <td class="mono">{{ node.address }}</td>
            <td>{{ node.flags }}</td>
            <td class="mono">{{ node.masterId }}</td>
            <td>{{ node.linkState }}</td>
            <td class="mono">{{ node.slots }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.status-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
  overflow: hidden;
}

.status-hero {
  padding: 14px 18px 12px;
  border-bottom: 1px solid var(--border-light);
}

.hero-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 14px;
}

.hero-host {
  display: flex;
  align-items: center;
  gap: 8px;
}

.host-title {
  font-size: 16px;
  font-weight: 600;
}

.meta-tag {
  font-size: 11px;
  padding: 2px 7px;
  border-radius: 4px;
  background: var(--accent-soft);
  color: var(--accent);
  border: 1px solid var(--accent-border);
  font-weight: 500;
}

.hero-ops {
  display: flex;
  gap: 6px;
}

.kpi-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 16px;
}

.kpi-card {
  padding: 6px 4px;
}

.kpi-label {
  font-size: 12px;
  color: var(--text-muted);
  margin-bottom: 6px;
}

.kpi-value {
  font-size: 21px;
  font-weight: 600;
  color: var(--text-primary);
}

.status-subtabs {
  display: flex;
  gap: 18px;
  padding: 0 18px;
  border-bottom: 1px solid var(--border-light);
}

.subtab {
  height: 36px;
  border: none;
  background: transparent;
  border-bottom: 2px solid transparent;
  color: var(--text-secondary);
  cursor: pointer;
  font-weight: 500;
}

.subtab.active {
  color: var(--accent);
  border-bottom-color: var(--accent);
}

.charts-grid {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: 1fr 1fr;
  grid-template-rows: 1fr 1fr;
  gap: 12px;
  padding: 14px 18px;
}

.chart-card {
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-surface);
  padding: 6px;
  min-height: 180px;
}

.chart-box {
  width: 100%;
  height: 100%;
}

.info-wrap {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  padding: 12px 18px;
}

.info-search {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 30px;
  max-width: 340px;
  padding: 0 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  margin-bottom: 10px;
}

.info-search input {
  border: none;
  background: transparent;
  outline: none;
  width: 100%;
}

.info-tables {
  flex: 1;
  overflow: auto;
}

.info-sec {
  margin-bottom: 16px;
}

.sec-title {
  font-weight: 600;
  font-size: 13px;
  padding: 6px 10px;
  background: var(--bg-subtle);
  border-left: 3px solid var(--accent);
  margin-bottom: 4px;
}

.mono {
  font-family: Consolas, 'Fira Code', monospace;
}
</style>
