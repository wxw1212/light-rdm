<script setup lang="ts">
import { reactive, ref, watch } from 'vue'
import { Braces, Plus, Trash2, X } from 'lucide-vue-next'
import type { CreateKeyPayload, RedisDataType } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'
import { useTabsStore } from '@renderer/stores/tabs'
import { useThemeStore } from '@renderer/stores/theme'

const props = defineProps<{
  visible: boolean
  tab: ConnectionTabState
  initialPrefix?: string
}>()

const emit = defineEmits<{
  (e: 'close'): void
}>()

const tabsStore = useTabsStore()
const themeStore = useThemeStore()

const saving = ref(false)
const errorMsg = ref('')

const form = reactive({
  key: '',
  type: 'string' as Exclude<RedisDataType, 'other'>,
  ttl: -1,
  stringValue: '',
  hashEntries: [{ field: '', value: '' }],
  listDirection: 'rpush' as 'lpush' | 'rpush',
  listValues: [''],
  setMembers: [''],
  zsetEntries: [{ member: '', score: 1 }]
})

const ttlPresets = [
  { label: '永不过期', value: -1 },
  { label: '5 分钟', value: 300 },
  { label: '1 小时', value: 3600 },
  { label: '1 天', value: 86400 },
  { label: '7 天', value: 604800 }
]

watch(
  () => props.visible,
  (val) => {
    if (!val) return
    errorMsg.value = ''
    form.key = props.initialPrefix || ''
    form.type = 'string'
    form.ttl = -1
    form.stringValue = ''
    form.hashEntries = [{ field: '', value: '' }]
    form.listDirection = 'rpush'
    form.listValues = ['']
    form.setMembers = ['']
    form.zsetEntries = [{ member: '', score: 1 }]
  }
)

function insertJsonTemplate() {
  form.stringValue = JSON.stringify(
    {
      id: 1,
      name: 'example',
      enabled: true,
      updatedAt: new Date().toISOString()
    },
    null,
    2
  )
}

function formatJsonValue() {
  try {
    const parsed = JSON.parse(form.stringValue)
    form.stringValue = JSON.stringify(parsed, null, 2)
    errorMsg.value = ''
  } catch (err) {
    errorMsg.value = `JSON 格式有误：${err instanceof Error ? err.message : String(err)}`
  }
}

async function handleSubmit() {
  const keyName = form.key.trim()
  if (!keyName) {
    errorMsg.value = '请输入键名 (Key)'
    return
  }

  saving.value = true
  errorMsg.value = ''
  try {
    const payload: CreateKeyPayload = {
      connectionId: props.tab.connectionId,
      db: props.tab.db,
      key: keyName,
      type: form.type,
      ttl: Number.isFinite(form.ttl) ? Math.floor(form.ttl) : -1,
      stringValue: form.stringValue,
      hashEntries: form.hashEntries.map((e) => ({ field: e.field, value: e.value })),
      listDirection: form.listDirection,
      listValues: [...form.listValues],
      setMembers: [...form.setMembers],
      zsetEntries: form.zsetEntries.map((e) => ({ member: e.member, score: Number(e.score) || 0 }))
    }

    await window.redisApi.createKey(payload)
    themeStore.addLog(props.tab.config.name, '新增键值对', `${keyName} (${form.type})`, true)
    await tabsStore.refreshDatabases(props.tab)
    await tabsStore.scanKeys(props.tab, true)
    await tabsStore.selectKey(props.tab, keyName)
    emit('close')
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err)
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <div v-if="visible" class="modal-backdrop" @click.self="emit('close')">
    <div class="modal-card add-key-modal">
      <div class="modal-header">
        <span>新增键值对 (db{{ tab.db }})</span>
        <button class="btn btn-icon btn-sm" @click="emit('close')"><X :size="15" /></button>
      </div>

      <div class="modal-body">
        <div class="form-row">
          <label>键名 (Key)</label>
          <input
            v-model="form.key"
            class="input selectable"
            placeholder="例如：cloudcall:tenantconfig:0007"
            autofocus
          />
        </div>

        <div class="form-row">
          <label>数据类型</label>
          <div class="type-pills">
            <button
              v-for="t in (['string', 'hash', 'list', 'set', 'zset'] as const)"
              :key="t"
              type="button"
              class="type-pill"
              :class="{ active: form.type === t }"
              @click="form.type = t"
            >
              <span class="type-badge" :class="t">{{
                t === 'string' ? 'S' : t === 'hash' ? 'H' : t === 'list' ? 'L' : t === 'set' ? 'SE' : 'Z'
              }}</span>
              <span>{{ t.toUpperCase() }}</span>
            </button>
          </div>
        </div>

        <div class="form-row">
          <label>过期时间 (TTL 秒，-1 为永不过期)</label>
          <div class="ttl-row">
            <input v-model.number="form.ttl" type="number" class="input ttl-input" />
            <div class="ttl-presets">
              <button
                v-for="p in ttlPresets"
                :key="p.value"
                type="button"
                class="preset-btn"
                :class="{ active: form.ttl === p.value }"
                @click="form.ttl = p.value"
              >
                {{ p.label }}
              </button>
            </div>
          </div>
        </div>

        <!-- String -->
        <div v-if="form.type === 'string'" class="form-row">
          <div class="label-bar">
            <label>键值内容 (Value)</label>
            <div class="inline-tools">
              <button type="button" class="btn btn-sm" @click="insertJsonTemplate">插入 JSON 模板</button>
              <button type="button" class="btn btn-sm" @click="formatJsonValue">
                <Braces :size="13" /> 格式化 JSON
              </button>
            </div>
          </div>
          <textarea
            v-model="form.stringValue"
            class="textarea code-area selectable"
            rows="7"
            placeholder="输入字符串或 JSON 内容..."
          />
        </div>

        <!-- Hash -->
        <div v-else-if="form.type === 'hash'" class="form-row">
          <div class="label-bar">
            <label>Hash 字段列表 (Field - Value)</label>
            <button type="button" class="btn btn-sm" @click="form.hashEntries.push({ field: '', value: '' })">
              <Plus :size="13" /> 添加字段
            </button>
          </div>
          <div class="kv-list">
            <div v-for="(row, idx) in form.hashEntries" :key="idx" class="kv-row">
              <input v-model="row.field" class="input" placeholder="Field" />
              <input v-model="row.value" class="input" placeholder="Value" />
              <button
                type="button"
                class="btn btn-icon btn-sm btn-danger"
                :disabled="form.hashEntries.length <= 1"
                @click="form.hashEntries.splice(idx, 1)"
              >
                <Trash2 :size="13" />
              </button>
            </div>
          </div>
        </div>

        <!-- List -->
        <div v-else-if="form.type === 'list'" class="form-row">
          <div class="label-bar">
            <label>List 元素列表</label>
            <div class="inline-tools">
              <select v-model="form.listDirection" class="select dir-select">
                <option value="rpush">尾部插入 (RPUSH)</option>
                <option value="lpush">头部插入 (LPUSH)</option>
              </select>
              <button type="button" class="btn btn-sm" @click="form.listValues.push('')">
                <Plus :size="13" /> 添加元素
              </button>
            </div>
          </div>
          <div class="kv-list">
            <div v-for="(_v, idx) in form.listValues" :key="idx" class="kv-row single">
              <input v-model="form.listValues[idx]" class="input" :placeholder="`元素 #${idx}`" />
              <button
                type="button"
                class="btn btn-icon btn-sm btn-danger"
                :disabled="form.listValues.length <= 1"
                @click="form.listValues.splice(idx, 1)"
              >
                <Trash2 :size="13" />
              </button>
            </div>
          </div>
        </div>

        <!-- Set -->
        <div v-else-if="form.type === 'set'" class="form-row">
          <div class="label-bar">
            <label>Set 成员列表</label>
            <button type="button" class="btn btn-sm" @click="form.setMembers.push('')">
              <Plus :size="13" /> 添加成员
            </button>
          </div>
          <div class="kv-list">
            <div v-for="(_m, idx) in form.setMembers" :key="idx" class="kv-row single">
              <input v-model="form.setMembers[idx]" class="input" :placeholder="`成员 #${idx + 1}`" />
              <button
                type="button"
                class="btn btn-icon btn-sm btn-danger"
                :disabled="form.setMembers.length <= 1"
                @click="form.setMembers.splice(idx, 1)"
              >
                <Trash2 :size="13" />
              </button>
            </div>
          </div>
        </div>

        <!-- ZSet -->
        <div v-else-if="form.type === 'zset'" class="form-row">
          <div class="label-bar">
            <label>ZSet 有序成员 (Score - Member)</label>
            <button type="button" class="btn btn-sm" @click="form.zsetEntries.push({ member: '', score: 1 })">
              <Plus :size="13" /> 添加成员
            </button>
          </div>
          <div class="kv-list">
            <div v-for="(row, idx) in form.zsetEntries" :key="idx" class="kv-row zset">
              <input v-model.number="row.score" type="number" step="any" class="input" placeholder="Score" />
              <input v-model="row.member" class="input" placeholder="Member" />
              <button
                type="button"
                class="btn btn-icon btn-sm btn-danger"
                :disabled="form.zsetEntries.length <= 1"
                @click="form.zsetEntries.splice(idx, 1)"
              >
                <Trash2 :size="13" />
              </button>
            </div>
          </div>
        </div>

        <div v-if="errorMsg" class="error-box">{{ errorMsg }}</div>
      </div>

      <div class="modal-footer">
        <button class="btn" @click="emit('close')">取消</button>
        <button class="btn btn-primary" :disabled="saving" @click="handleSubmit">
          {{ saving ? '创建中...' : '确认创建' }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.add-key-modal {
  width: 600px;
}

.form-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-bottom: 14px;
}

.form-row label {
  font-size: 12px;
  color: var(--text-secondary);
  font-weight: 500;
}

.type-pills {
  display: flex;
  gap: 8px;
}

.type-pill {
  flex: 1;
  height: 32px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border-radius: 6px;
  border: 1px solid var(--border-color);
  background: var(--bg-subtle);
  cursor: pointer;
  font-size: 12px;
  font-weight: 600;
}

.type-pill.active {
  background: var(--accent-soft);
  border-color: var(--accent);
  color: var(--accent);
}

.ttl-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ttl-input {
  width: 120px;
  flex-shrink: 0;
}

.ttl-presets {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.preset-btn {
  height: 26px;
  padding: 0 8px;
  border-radius: 5px;
  border: 1px solid var(--border-color);
  background: var(--bg-subtle);
  font-size: 11.5px;
  cursor: pointer;
}

.preset-btn.active {
  background: var(--accent-soft);
  border-color: var(--accent);
  color: var(--accent);
}

.label-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.inline-tools {
  display: flex;
  align-items: center;
  gap: 6px;
}

.dir-select {
  width: 140px;
  height: 26px;
  font-size: 12px;
}

.code-area {
  font-family: Consolas, 'Fira Code', monospace;
  font-size: 12.5px;
  line-height: 1.5;
}

.kv-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 210px;
  overflow-y: auto;
}

.kv-row {
  display: grid;
  grid-template-columns: 1fr 1.4fr 28px;
  gap: 6px;
  align-items: center;
}

.kv-row.single {
  grid-template-columns: 1fr 28px;
}

.kv-row.zset {
  grid-template-columns: 110px 1fr 28px;
}

.error-box {
  padding: 8px 10px;
  border-radius: 6px;
  background: var(--accent-soft);
  color: var(--danger);
  font-size: 12.5px;
}
</style>
