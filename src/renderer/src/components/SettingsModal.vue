<script setup lang="ts">
import { X } from 'lucide-vue-next'
import { useThemeStore } from '@renderer/stores/theme'

defineProps<{
  visible: boolean
}>()

const emit = defineEmits<{
  (e: 'close'): void
}>()

const themeStore = useThemeStore()
</script>

<template>
  <div v-if="visible" class="modal-backdrop" @click.self="emit('close')">
    <div class="modal-card settings-modal">
      <div class="modal-header">
        <span>系统设置</span>
        <button class="btn btn-icon btn-sm" @click="emit('close')"><X :size="15" /></button>
      </div>
      <div class="modal-body">
        <div class="setting-row">
          <label>界面主题</label>
          <select v-model="themeStore.mode" class="select">
            <option value="light">浅色清爽风格（默认）</option>
            <option value="dark">深色护眼模式</option>
          </select>
        </div>
        <div class="setting-row">
          <label>默认 Key 目录分隔符</label>
          <input v-model="themeStore.separator" class="input" placeholder=":" />
        </div>
        <div class="setting-row">
          <label>单次 SCAN 扫描数量目标</label>
          <input v-model.number="themeStore.scanCount" type="number" min="100" max="2000" class="input" />
        </div>
        <div class="setting-row">
          <label>状态监控轮询间隔（秒）</label>
          <input v-model.number="themeStore.statusPollSeconds" type="number" min="2" max="60" class="input" />
        </div>
      </div>
      <div class="modal-footer">
        <button class="btn btn-primary" @click="emit('close')">完成</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-modal {
  width: 420px;
}
.setting-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-bottom: 14px;
}
.setting-row label {
  font-size: 12px;
  color: var(--text-secondary);
  font-weight: 500;
}
</style>
