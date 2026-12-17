<script setup lang="ts">
import { nextTick, ref } from 'vue'
import { Eraser, Terminal } from 'lucide-vue-next'
import type { ConnectionTabState } from '@renderer/stores/tabs'

const props = defineProps<{
  tab: ConnectionTabState
}>()

interface CliLine {
  id: number
  command: string
  output: string
  ok: boolean
  durationMs: number
}

const inputCmd = ref('')
const lines = ref<CliLine[]>([
  {
    id: 0,
    command: 'PING',
    output: 'PONG',
    ok: true,
    durationMs: 1
  }
])
const cmdHistory = ref<string[]>([])
const histIdx = ref(-1)
const outputEl = ref<HTMLDivElement | null>(null)

async function execute() {
  const cmd = inputCmd.value.trim()
  if (!cmd) return
  if (cmd.toLowerCase() === 'clear') {
    lines.value = []
    inputCmd.value = ''
    return
  }

  cmdHistory.value.unshift(cmd)
  histIdx.value = -1
  inputCmd.value = ''

  const res = await window.redisApi.runCli(props.tab.connectionId, props.tab.db, cmd)
  lines.value.push({
    id: Date.now() + Math.random(),
    command: cmd,
    output: res.output,
    ok: res.ok,
    durationMs: res.durationMs
  })

  await nextTick()
  if (outputEl.value) {
    outputEl.value.scrollTop = outputEl.value.scrollHeight
  }
}

function historyUp() {
  if (cmdHistory.value.length === 0) return
  histIdx.value = Math.min(histIdx.value + 1, cmdHistory.value.length - 1)
  inputCmd.value = cmdHistory.value[histIdx.value]
}

function historyDown() {
  if (histIdx.value <= 0) {
    histIdx.value = -1
    inputCmd.value = ''
    return
  }
  histIdx.value--
  inputCmd.value = cmdHistory.value[histIdx.value]
}
</script>

<template>
  <div class="cli-panel">
    <div class="cli-toolbar">
      <div class="cli-title">
        <Terminal :size="14" />
        <span>{{ tab.config.host }}:{{ tab.config.port }} [db{{ tab.db }}]</span>
      </div>
      <button class="btn btn-sm" @click="lines = []">
        <Eraser :size="13" /> 清屏
      </button>
    </div>

    <div ref="outputEl" class="cli-output selectable">
      <div v-for="item in lines" :key="item.id" class="cli-block">
        <div class="cli-cmd-line">
          <span class="prompt">db{{ tab.db }}&gt;</span>
          <span class="cmd-text">{{ item.command }}</span>
          <span class="duration">{{ item.durationMs }}ms</span>
        </div>
        <pre class="cli-res" :class="{ err: !item.ok }">{{ item.output }}</pre>
      </div>
    </div>

    <div class="cli-input-bar">
      <span class="prompt">db{{ tab.db }}&gt;</span>
      <input
        v-model="inputCmd"
        class="cli-input"
        placeholder="输入 Redis 命令（例如：GET cloudcall:tenantconfig:0006、DBSIZE、INFO），↑↓ 切换历史"
        @keyup.enter="execute"
        @keydown.up.prevent="historyUp"
        @keydown.down.prevent="historyDown"
      />
      <button class="btn btn-primary btn-sm" @click="execute">执行</button>
    </div>
  </div>
</template>

<style scoped>
.cli-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-code);
}

.cli-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 14px;
  background: var(--bg-surface);
  border-bottom: 1px solid var(--border-light);
}

.cli-title {
  display: flex;
  align-items: center;
  gap: 6px;
  font-weight: 600;
  color: var(--text-secondary);
}

.cli-output {
  flex: 1;
  overflow-y: auto;
  padding: 12px 16px;
  font-family: Consolas, 'Fira Code', monospace;
  font-size: 13px;
}

.cli-block {
  margin-bottom: 12px;
}

.cli-cmd-line {
  display: flex;
  align-items: center;
  gap: 8px;
}

.prompt {
  color: var(--accent);
  font-weight: 700;
  font-family: Consolas, 'Fira Code', monospace;
}

.cmd-text {
  font-weight: 600;
  color: var(--text-primary);
}

.duration {
  margin-left: auto;
  font-size: 11px;
  color: var(--text-muted);
}

.cli-res {
  margin: 4px 0 0 0;
  white-space: pre-wrap;
  word-break: break-all;
  color: var(--text-secondary);
  line-height: 1.5;
}

.cli-res.err {
  color: var(--danger);
}

.cli-input-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 14px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-surface);
}

.cli-input {
  flex: 1;
  border: none;
  background: transparent;
  outline: none;
  font-family: Consolas, 'Fira Code', monospace;
  font-size: 13px;
}
</style>
