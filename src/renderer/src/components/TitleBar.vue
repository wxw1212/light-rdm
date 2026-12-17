<script setup lang="ts">
import { Minus, Square, X, Server } from 'lucide-vue-next'
import { useTabsStore } from '@renderer/stores/tabs'

const tabsStore = useTabsStore()

function minimize() {
  window.windowApi.minimize()
}
function toggleMaximize() {
  window.windowApi.toggleMaximize()
}
function closeWin() {
  window.windowApi.close()
}
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <div class="titlebar-brand" data-tauri-drag-region>
      <div class="brand-logo" data-tauri-drag-region>R</div>
      <span class="brand-title" data-tauri-drag-region>
        LightRDM
        <template v-if="tabsStore.activeTab"> - {{ tabsStore.activeTab.config.name }}</template>
      </span>
    </div>

    <div class="titlebar-tabs">
      <div
        v-for="tab in tabsStore.tabs"
        :key="tab.connectionId"
        class="titlebar-tab"
        :class="{ active: tab.connectionId === tabsStore.activeConnectionId }"
        @click="tabsStore.activeConnectionId = tab.connectionId"
      >
        <Server :size="13" class="tab-icon" />
        <span class="tab-label">{{ tab.config.name }}</span>
        <span v-if="tab.config.mode === 'cluster'" class="tab-mode-tag">Cluster</span>
        <button
          class="tab-close"
          title="关闭连接标签"
          @click.stop="tabsStore.closeTab(tab.connectionId)"
        >
          <X :size="12" />
        </button>
      </div>
    </div>

    <div class="titlebar-actions">
      <button class="win-btn" title="最小化" @click="minimize"><Minus :size="14" /></button>
      <button class="win-btn" title="最大化" @click="toggleMaximize"><Square :size="12" /></button>
      <button class="win-btn close" title="关闭" @click="closeWin"><X :size="14" /></button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  height: 36px;
  display: flex;
  align-items: center;
  background: var(--bg-subtle);
  border-bottom: 1px solid var(--border-color);
  -webkit-app-region: drag;
  padding-left: 10px;
}

.titlebar-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 240px;
  padding-right: 12px;
}

.brand-logo {
  width: 20px;
  height: 20px;
  border-radius: 5px;
  background: var(--accent);
  color: #fff;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 800;
  font-size: 12px;
}

.brand-title {
  font-size: 12.5px;
  font-weight: 600;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.titlebar-tabs {
  flex: 1;
  display: flex;
  align-items: flex-end;
  height: 100%;
  gap: 4px;
  overflow-x: auto;
  -webkit-app-region: no-drag;
}

.titlebar-tab {
  height: 30px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0 10px;
  border-radius: 6px 6px 0 0;
  border: 1px solid transparent;
  border-bottom: none;
  font-size: 12.5px;
  color: var(--text-secondary);
  cursor: pointer;
  max-width: 210px;
}

.titlebar-tab:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.titlebar-tab.active {
  background: var(--bg-surface);
  border-color: var(--border-color);
  color: var(--accent);
  font-weight: 600;
}

.tab-icon {
  flex-shrink: 0;
}

.tab-label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.tab-mode-tag {
  font-size: 10px;
  padding: 1px 4px;
  border-radius: 3px;
  background: var(--accent-soft);
  color: var(--accent);
}

.tab-close {
  border: none;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  width: 16px;
  height: 16px;
  border-radius: 4px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0;
}

.tab-close:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.titlebar-actions {
  display: flex;
  align-items: center;
  height: 100%;
  -webkit-app-region: no-drag;
}

.win-btn {
  width: 42px;
  height: 100%;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}

.win-btn:hover {
  background: var(--bg-hover);
}

.win-btn.close:hover {
  background: #e5484d;
  color: #fff;
}
</style>
