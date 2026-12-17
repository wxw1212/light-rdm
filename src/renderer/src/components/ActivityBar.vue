<script setup lang="ts">
import { Database, FolderTree, History, Moon, Settings, Sun } from 'lucide-vue-next'
import { useThemeStore } from '@renderer/stores/theme'

export type NavSection = 'connections' | 'browser' | 'logs'

defineProps<{
  activeNav: NavSection
}>()

const emit = defineEmits<{
  (e: 'update:activeNav', val: NavSection): void
  (e: 'openSettings'): void
}>()

const themeStore = useThemeStore()
</script>

<template>
  <aside class="activity-bar">
    <div class="nav-group">
      <button
        class="nav-item"
        :class="{ active: activeNav === 'browser' }"
        title="键浏览器"
        @click="emit('update:activeNav', 'browser')"
      >
        <Database :size="19" />
      </button>
      <button
        class="nav-item"
        :class="{ active: activeNav === 'connections' }"
        title="连接管理"
        @click="emit('update:activeNav', 'connections')"
      >
        <FolderTree :size="19" />
      </button>
      <button
        class="nav-item"
        :class="{ active: activeNav === 'logs' }"
        title="操作日志"
        @click="emit('update:activeNav', 'logs')"
      >
        <History :size="19" />
      </button>
    </div>

    <div class="nav-group">
      <button
        class="nav-item"
        :title="themeStore.mode === 'light' ? '切换深色模式' : '切换浅色模式'"
        @click="themeStore.toggleTheme()"
      >
        <Moon v-if="themeStore.mode === 'light'" :size="18" />
        <Sun v-else :size="18" />
      </button>
      <button class="nav-item" title="系统设置" @click="emit('openSettings')">
        <Settings :size="18" />
      </button>
    </div>
  </aside>
</template>

<style scoped>
.activity-bar {
  width: 44px;
  flex-shrink: 0;
  background: var(--bg-subtle);
  border-right: 1px solid var(--border-color);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  padding: 8px 0;
}

.nav-group {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
}

.nav-item {
  width: 32px;
  height: 32px;
  border-radius: 7px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.15s ease;
}

.nav-item:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.nav-item.active {
  background: var(--accent-soft);
  color: var(--accent);
}
</style>
