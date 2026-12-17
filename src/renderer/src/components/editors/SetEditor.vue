<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus, Search, Trash2 } from 'lucide-vue-next'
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
const newMember = ref('')

const filtered = computed(() => {
  const list = props.detail.setMembers ?? []
  const kw = filterText.value.trim().toLowerCase()
  if (!kw) return list
  return list.filter((m) => m.toLowerCase().includes(kw))
})

async function handleAdd() {
  if (!newMember.value) return
  await window.redisApi.addSetMember(
    props.tab.connectionId,
    props.tab.db,
    props.detail.key,
    newMember.value
  )
  newMember.value = ''
  adding.value = false
  emit('refresh')
}

async function removeMember(member: string) {
  if (!confirm(`确定移除成员 "${member}" 吗？`)) return
  await window.redisApi.delSetMember(props.tab.connectionId, props.tab.db, props.detail.key, member)
  emit('refresh')
}
</script>

<template>
  <div class="collection-editor">
    <div class="coll-toolbar">
      <div class="filter-box">
        <Search :size="13" />
        <input v-model="filterText" placeholder="过滤 Set 成员..." />
      </div>
      <span class="count-label">共 {{ detail.length }} 项</span>
      <button class="btn btn-primary btn-sm" @click="adding = !adding">
        <Plus :size="13" /> 新增成员
      </button>
    </div>

    <div v-if="adding" class="add-row">
      <input v-model="newMember" class="input" placeholder="输入成员值 (Member)" />
      <button class="btn btn-primary btn-sm" @click="handleAdd">确定</button>
      <button class="btn btn-sm" @click="adding = false">取消</button>
    </div>

    <div class="table-wrap selectable">
      <table class="data-table">
        <thead>
          <tr>
            <th style="width: 56px">#</th>
            <th>Member</th>
            <th style="width: 64px">操作</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(member, idx) in filtered" :key="member">
            <td>{{ idx + 1 }}</td>
            <td class="mono">{{ member }}</td>
            <td>
              <button class="btn btn-icon btn-sm btn-danger" @click="removeMember(member)">
                <Trash2 :size="13" />
              </button>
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
  grid-template-columns: 1fr auto auto;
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
</style>
