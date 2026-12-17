<script setup lang="ts">
import { Trash2 } from 'lucide-vue-next'
import { useThemeStore } from '@renderer/stores/theme'

const themeStore = useThemeStore()
</script>

<template>
  <div class="log-panel">
    <div class="log-header">
      <span>操作历史日志</span>
      <button class="btn btn-sm" @click="themeStore.operationLogs = []">
        <Trash2 :size="13" /> 清空
      </button>
    </div>

    <div class="log-list">
      <div v-if="themeStore.operationLogs.length === 0" class="empty">暂无操作记录</div>
      <div v-for="log in themeStore.operationLogs" :key="log.id" class="log-item">
        <div class="log-top">
          <span class="log-action" :class="{ err: !log.ok }">{{ log.action }}</span>
          <span class="log-time">{{ new Date(log.timestamp).toLocaleTimeString('zh-CN') }}</span>
        </div>
        <div class="log-conn">{{ log.connectionName }}</div>
        <div class="log-detail selectable">{{ log.detail }}</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.log-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
}
.log-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  border-bottom: 1px solid var(--border-light);
  font-weight: 600;
}
.log-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}
.empty {
  text-align: center;
  color: var(--text-muted);
  padding: 36px 0;
}
.log-item {
  padding: 8px;
  border-radius: 6px;
  border: 1px solid var(--border-light);
  margin-bottom: 6px;
}
.log-top {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
}
.log-action {
  font-weight: 600;
  color: var(--success);
}
.log-action.err {
  color: var(--danger);
}
.log-time {
  color: var(--text-muted);
}
.log-conn {
  font-size: 11px;
  color: var(--text-secondary);
  margin-top: 2px;
}
.log-detail {
  font-size: 12px;
  color: var(--text-primary);
  margin-top: 3px;
  word-break: break-all;
}
</style>
