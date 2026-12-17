<script setup lang="ts">
import {
  Activity,
  Clock,
  FileCode2,
  KeyRound,
  Radio,
  Terminal
} from 'lucide-vue-next'
import type { ConnectionTabState, WorkspaceSubTab } from '@renderer/stores/tabs'
import StatusPanel from './StatusPanel.vue'
import KeyDetailPanel from './KeyDetailPanel.vue'
import CliPanel from './CliPanel.vue'
import SlowLogPanel from './SlowLogPanel.vue'
import MonitorPanel from './MonitorPanel.vue'
import PubSubPanel from './PubSubPanel.vue'

defineProps<{
  tab: ConnectionTabState
}>()

const subTabs: Array<{ key: WorkspaceSubTab; label: string; icon: unknown }> = [
  { key: 'status', label: '状态', icon: Activity },
  { key: 'detail', label: '键详情', icon: KeyRound },
  { key: 'cli', label: '命令行', icon: Terminal },
  { key: 'slowlog', label: '慢日志', icon: Clock },
  { key: 'monitor', label: '监控命令', icon: FileCode2 },
  { key: 'pubsub', label: '发布/订阅', icon: Radio }
]
</script>

<template>
  <div class="workspace">
    <nav class="subtab-nav">
      <button
        v-for="item in subTabs"
        :key="item.key"
        class="subtab-btn"
        :class="{ active: tab.activeSubTab === item.key }"
        @click="tab.activeSubTab = item.key"
      >
        <component :is="item.icon" :size="14" />
        <span>{{ item.label }}</span>
      </button>
    </nav>

    <div class="workspace-body">
      <StatusPanel v-if="tab.activeSubTab === 'status'" :tab="tab" />
      <KeyDetailPanel v-else-if="tab.activeSubTab === 'detail'" :tab="tab" />
      <CliPanel v-else-if="tab.activeSubTab === 'cli'" :tab="tab" />
      <SlowLogPanel v-else-if="tab.activeSubTab === 'slowlog'" :tab="tab" />
      <MonitorPanel v-else-if="tab.activeSubTab === 'monitor'" :tab="tab" />
      <PubSubPanel v-else-if="tab.activeSubTab === 'pubsub'" :tab="tab" />
    </div>
  </div>
</template>

<style scoped>
.workspace {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-width: 0;
  background: var(--bg-surface);
}

.subtab-nav {
  height: 38px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 14px;
  border-bottom: 1px solid var(--border-color);
  background: var(--bg-surface);
  flex-shrink: 0;
}

.subtab-btn {
  height: 37px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0 10px;
  border: none;
  border-bottom: 2px solid transparent;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
}

.subtab-btn:hover {
  color: var(--text-primary);
}

.subtab-btn.active {
  color: var(--accent);
  border-bottom-color: var(--accent);
  font-weight: 600;
}

.workspace-body {
  flex: 1;
  min-height: 0;
  overflow: hidden;
}
</style>
