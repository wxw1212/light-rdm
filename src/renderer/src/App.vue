<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { Database, Plus } from 'lucide-vue-next'
import type { ConnectionConfig } from '@shared/types'
import { useConnectionsStore } from '@renderer/stores/connections'
import { useTabsStore } from '@renderer/stores/tabs'
import TitleBar from './components/TitleBar.vue'
import ActivityBar, { type NavSection } from './components/ActivityBar.vue'
import ConnectionSidebar from './components/ConnectionSidebar.vue'
import ConnectionModal from './components/ConnectionModal.vue'
import KeyBrowser from './components/KeyBrowser.vue'
import AddKeyModal from './components/AddKeyModal.vue'
import WorkspaceTabs from './components/WorkspaceTabs.vue'
import OperationLogPanel from './components/OperationLogPanel.vue'
import SettingsModal from './components/SettingsModal.vue'

const connStore = useConnectionsStore()
const tabsStore = useTabsStore()

const activeNav = ref<NavSection>('browser')
const sidebarWidth = ref(310)
const dragging = ref(false)

const connModalVisible = ref(false)
const editingConn = ref<ConnectionConfig | null>(null)
const addKeyVisible = ref(false)
const addKeyPrefix = ref('')
const settingsVisible = ref(false)

function openCreateConn() {
  editingConn.value = null
  connModalVisible.value = true
}

function openEditConn(conn: ConnectionConfig) {
  editingConn.value = conn
  connModalVisible.value = true
}

function openAddKey(prefix = '') {
  if (!tabsStore.activeTab?.connected) return
  addKeyPrefix.value = prefix
  addKeyVisible.value = true
}

function startResize() {
  dragging.value = true
}

function onMouseMove(e: MouseEvent) {
  if (!dragging.value) return
  const next = Math.max(240, Math.min(520, e.clientX - 44))
  sidebarWidth.value = next
}

function onMouseUp() {
  dragging.value = false
}

function onKeyDown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'n') {
    if (tabsStore.activeTab?.connected) {
      e.preventDefault()
      openAddKey('')
    }
  }
}

onMounted(async () => {
  window.addEventListener('mousemove', onMouseMove)
  window.addEventListener('mouseup', onMouseUp)
  window.addEventListener('keydown', onKeyDown)

  await connStore.loadConnections()
  // Auto open demo or first connection for instant usability
  if (connStore.list.length > 0 && tabsStore.tabs.length === 0) {
    await tabsStore.openConnection(connStore.list[0])
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('mousemove', onMouseMove)
  window.removeEventListener('mouseup', onMouseUp)
  window.removeEventListener('keydown', onKeyDown)
})
</script>

<template>
  <div class="app-shell">
    <TitleBar />

    <div class="app-main">
      <ActivityBar v-model:activeNav="activeNav" @open-settings="settingsVisible = true" />

      <aside class="left-pane" :style="{ width: `${sidebarWidth}px` }">
        <ConnectionSidebar
          v-if="activeNav === 'connections'"
          @create="openCreateConn"
          @edit="openEditConn"
        />
        <OperationLogPanel v-else-if="activeNav === 'logs'" />
        <template v-else>
          <KeyBrowser
            v-if="tabsStore.activeTab"
            :tab="tabsStore.activeTab"
            @open-add-key="openAddKey"
          />
          <ConnectionSidebar v-else @create="openCreateConn" @edit="openEditConn" />
        </template>
      </aside>

      <div class="splitter" @mousedown="startResize" />

      <main class="right-pane">
        <WorkspaceTabs v-if="tabsStore.activeTab" :tab="tabsStore.activeTab" />
        <div v-else class="welcome-screen">
          <div class="welcome-icon"><Database :size="44" /></div>
          <h2>欢迎使用 LightRDM</h2>
          <p>轻量化本地 Redis 桌面客户端 · 支持 SSH 隧道、Redis Cluster 集群、模糊搜索与便捷新增</p>
          <div class="welcome-actions">
            <button class="btn btn-primary" @click="openCreateConn">
              <Plus :size="15" /> 新建 Redis 连接
            </button>
          </div>
        </div>
      </main>
    </div>

    <ConnectionModal
      :visible="connModalVisible"
      :editing="editingConn"
      @close="connModalVisible = false"
      @saved="(c) => tabsStore.openConnection(c)"
    />

    <AddKeyModal
      v-if="tabsStore.activeTab"
      :visible="addKeyVisible"
      :tab="tabsStore.activeTab"
      :initial-prefix="addKeyPrefix"
      @close="addKeyVisible = false"
    />

    <SettingsModal :visible="settingsVisible" @close="settingsVisible = false" />
  </div>
</template>

<style scoped>
.app-shell {
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
  background: var(--bg-app);
}

.app-main {
  flex: 1;
  min-height: 0;
  display: flex;
}

.left-pane {
  flex-shrink: 0;
  min-width: 240px;
  max-width: 520px;
  border-right: 1px solid var(--border-color);
  overflow: hidden;
}

.splitter {
  width: 3px;
  cursor: col-resize;
  background: transparent;
  margin-left: -2px;
  z-index: 5;
}

.splitter:hover {
  background: var(--accent);
}

.right-pane {
  flex: 1;
  min-width: 0;
  overflow: hidden;
}

.welcome-screen {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  background: var(--bg-surface);
  color: var(--text-secondary);
}

.welcome-icon {
  width: 72px;
  height: 72px;
  border-radius: 16px;
  background: var(--accent-soft);
  color: var(--accent);
  display: flex;
  align-items: center;
  justify-content: center;
}

.welcome-screen h2 {
  margin: 4px 0 0;
  color: var(--text-primary);
}

.welcome-screen p {
  margin: 0 0 10px;
  font-size: 13px;
}
</style>
