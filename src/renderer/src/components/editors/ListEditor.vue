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
const newValue = ref('')
const direction = ref<'lpush' | 'rpush'>('rpush')
const editingIdx = ref<number | null>(null)
const editValue = ref('')

const filtered = computed(() => {
  const list = props.detail.listEntries ?? []
  const kw = filterText.value.trim().toLowerCase()
  if (!kw) return list
  return list.filter((e) => e.value.toLowerCase().includes(kw))
})

async function handleAdd() {
  if (!newValue.value) return
  await window.redisApi.addListItem(
    props.tab.connectionId,
    props.tab.db,
    props.detail.key,
    newValue.value,
    direction.value
  )
  newValue.value = ''
  adding.value = false
  emit('refresh')
}

async function saveEdit(index: number) {
  await window.redisApi.setListItem(
    props.tab.connectionId,
    props.tab.db,
    props.detail.key,
    index,
    editValue.value
  )
  editingIdx.value = null
  emit('refresh')
}

async function removeItem(index: number) {
  if (!confirm(`确定删除索引 #${index} 的元素吗？`)) return
  await window.redisApi.delListItem(props.tab.connectionId, props.tab.db, props.detail.key, index)
  emit('refresh')
}
</script>

<template>
  <div class="collection-editor">
    <div class="coll-toolbar">
      <div class="filter-box">
        <Search :size="13" />
        <input v-model="filterText" placeholder="过滤列表元素..." />
      </div>
      <span class="count-label">共 {{ detail.length }} 项</span>
      <button class="btn btn-primary btn-sm" @click="adding = !adding">
        <Plus :size="13" /> 新增元素
      </button>
    </div>

    <div v-if="adding" class="add-row">
      <select v-model="direction" class="select" style="width: 130px">
        <option value="rpush">尾部 (RPUSH)</option>
        <option value="lpush">头部 (LPUSH)</option>
      </select>
      <input v-model="newValue" class="input" placeholder="输入元素值" />
      <button class="btn btn-primary btn-sm" @click="handleAdd">确定</button>
      <button class="btn btn-sm" @click="adding = false">取消</button>
    </div>

    <div class="table-wrap selectable">
      <table class="data-table">
        <thead>
          <tr>
            <th style="width: 64px">Index</th>
            <th>Value</th>
            <th style="width: 84px">操作</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="item in filtered" :key="item.index">
            <td>{{ item.index }}</td>
            <td class="mono">
              <input v-if="editingIdx === item.index" v-model="editValue" class="input" />
              <span v-else>{{ item.value }}</span>
            </td>
            <td>
              <div class="ops">
                <template v-if="editingIdx === item.index">
                  <button class="btn btn-icon btn-sm" @click="saveEdit(item.index)"><Check :size="13" /></button>
                  <button class="btn btn-icon btn-sm" @click="editingIdx = null"><X :size="13" /></button>
                </template>
                <template v-else>
                  <button
                    class="btn btn-icon btn-sm"
                    @click="editingIdx = item.index; editValue = item.value"
                  >
                    <Edit3 :size="13" />
                  </button>
                  <button class="btn btn-icon btn-sm btn-danger" @click="removeItem(item.index)">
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
}
.count-label {
  color: var(--text-muted);
  font-size: 12px;
  margin-right: auto;
}
.add-row {
  display: grid;
  grid-template-columns: auto 1fr auto auto;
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
