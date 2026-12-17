<script setup lang="ts">
import { computed, ref } from 'vue'
import { Check, Edit3, Plus, Search, Trash2, X } from 'lucide-vue-next'
import type { KeyDetail } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'

const props = defineProps<{
  tab: ConnectionTabState
  detail: KeyDetail
}>()

const emit = defineEmits<{
  (e: 'refresh'): void
}>()

const filterText = ref('')
const adding = ref(false)
const newField = ref('')
const newValue = ref('')
const editingField = ref<string | null>(null)
const editValue = ref('')

const filtered = computed(() => {
  const list = props.detail.hashEntries ?? []
  const kw = filterText.value.trim().toLowerCase()
  if (!kw) return list
  return list.filter(
    (e) => e.field.toLowerCase().includes(kw) || e.value.toLowerCase().includes(kw)
  )
})

async function handleAdd() {
  if (!newField.value.trim()) return
  await window.redisApi.setHashField(
    props.tab.connectionId,
    props.tab.db,
    props.detail.key,
    newField.value.trim(),
    newValue.value
  )
  newField.value = ''
  newValue.value = ''
  adding.value = false
  emit('refresh')
}

function startEdit(field: string, value: string) {
  editingField.value = field
  editValue.value = value
}

async function saveEdit(field: string) {
  await window.redisApi.setHashField(
    props.tab.connectionId,
    props.tab.db,
    props.detail.key,
    field,
    editValue.value
  )
  editingField.value = null
  emit('refresh')
}

async function removeField(field: string) {
  if (!confirm(`确定删除字段 "${field}" 吗？`)) return
  await window.redisApi.delHashField(props.tab.connectionId, props.tab.db, props.detail.key, field)
  emit('refresh')
}
</script>

<template>
  <div class="collection-editor">
    <div class="coll-toolbar">
      <div class="filter-box">
        <Search :size="13" />
        <input v-model="filterText" placeholder="过滤 Field 或 Value..." />
      </div>
      <span class="count-label">共 {{ detail.hashEntries?.length ?? 0 }} 项</span>
      <button class="btn btn-primary btn-sm" @click="adding = !adding">
        <Plus :size="13" /> 新增字段
      </button>
    </div>

    <div v-if="adding" class="add-row">
      <input v-model="newField" class="input" placeholder="Field" />
      <input v-model="newValue" class="input" placeholder="Value" />
      <button class="btn btn-primary btn-sm" @click="handleAdd">确定</button>
      <button class="btn btn-sm" @click="adding = false">取消</button>
    </div>

    <div class="table-wrap selectable">
      <table class="data-table">
        <thead>
          <tr>
            <th style="width: 48px">#</th>
            <th style="width: 30%">Field</th>
            <th>Value</th>
            <th style="width: 84px">操作</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(item, idx) in filtered" :key="item.field">
            <td>{{ idx + 1 }}</td>
            <td class="mono">{{ item.field }}</td>
            <td class="mono">
              <input v-if="editingField === item.field" v-model="editValue" class="input" />
              <span v-else>{{ item.value }}</span>
            </td>
            <td>
              <div class="ops">
                <template v-if="editingField === item.field">
                  <button class="btn btn-icon btn-sm" title="保存" @click="saveEdit(item.field)">
                    <Check :size="13" />
                  </button>
                  <button class="btn btn-icon btn-sm" title="取消" @click="editingField = null">
                    <X :size="13" />
                  </button>
                </template>
                <template v-else>
                  <button class="btn btn-icon btn-sm" title="编辑" @click="startEdit(item.field, item.value)">
                    <Edit3 :size="13" />
                  </button>
                  <button class="btn btn-icon btn-sm btn-danger" title="删除" @click="removeField(item.field)">
                    <Trash2 :size="13" />
                  </button>
                </template>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.collection-editor {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.coll-toolbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-bottom: 1px solid var(--border-light);
}

.filter-box {
  flex: 1;
  max-width: 300px;
  height: 28px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 8px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-input);
}

.filter-box input {
  border: none;
  background: transparent;
  outline: none;
  width: 100%;
  font-size: 12.5px;
}

.count-label {
  color: var(--text-muted);
  font-size: 12px;
  margin-right: auto;
}

.add-row {
  display: grid;
  grid-template-columns: 1fr 1.5fr auto auto;
  gap: 8px;
  padding: 8px 12px;
  background: var(--bg-subtle);
  border-bottom: 1px solid var(--border-light);
}

.table-wrap {
  flex: 1;
  overflow: auto;
}

.mono {
  font-family: Consolas, 'Fira Code', monospace;
  word-break: break-all;
}

.ops {
  display: flex;
  gap: 4px;
}
</style>
