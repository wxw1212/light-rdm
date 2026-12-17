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
const newScore = ref(1)
const newMember = ref('')
const editingMember = ref<string | null>(null)
const editScore = ref(0)

const filtered = computed(() => {
  const list = props.detail.zsetEntries ?? []
  const kw = filterText.value.trim().toLowerCase()
  if (!kw) return list
  return list.filter((e) => e.member.toLowerCase().includes(kw) || String(e.score).includes(kw))
})

async function handleAdd() {
  if (!newMember.value) return
  await window.redisApi.setZSetMember(
    props.tab.connectionId,
    props.tab.db,
    props.detail.key,
    newMember.value,
    Number(newScore.value) || 0
  )
  newMember.value = ''
  newScore.value = 1
  adding.value = false
  emit('refresh')
}

async function saveEdit(member: string) {
  await window.redisApi.setZSetMember(
    props.tab.connectionId,
    props.tab.db,
    props.detail.key,
    member,
    Number(editScore.value) || 0
  )
  editingMember.value = null
  emit('refresh')
}

async function removeMember(member: string) {
  if (!confirm(`确定删除成员 "${member}" 吗？`)) return
  await window.redisApi.delZSetMember(props.tab.connectionId, props.tab.db, props.detail.key, member)
  emit('refresh')
}
</script>

<template>
  <div class="collection-editor">
    <div class="coll-toolbar">
      <div class="filter-box">
        <Search :size="13" />
        <input v-model="filterText" placeholder="过滤 Member 或 Score..." />
      </div>
      <span class="count-label">共 {{ detail.length }} 项</span>
      <button class="btn btn-primary btn-sm" @click="adding = !adding">
        <Plus :size="13" /> 新增成员
      </button>
    </div>

    <div v-if="adding" class="add-row">
      <input v-model.number="newScore" type="number" step="any" class="input" placeholder="Score" />
      <input v-model="newMember" class="input" placeholder="Member" />
      <button class="btn btn-primary btn-sm" @click="handleAdd">确定</button>
      <button class="btn btn-sm" @click="adding = false">取消</button>
    </div>

    <div class="table-wrap selectable">
      <table class="data-table">
        <thead>
          <tr>
            <th style="width: 56px">#</th>
            <th style="width: 140px">Score</th>
            <th>Member</th>
            <th style="width: 84px">操作</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(item, idx) in filtered" :key="item.member">
            <td>{{ idx + 1 }}</td>
            <td class="mono">
              <input v-if="editingMember === item.member" v-model.number="editScore" type="number" step="any" class="input" />
              <span v-else>{{ item.score }}</span>
            </td>
            <td class="mono">{{ item.member }}</td>
            <td>
              <div class="ops">
                <template v-if="editingMember === item.member">
                  <button class="btn btn-icon btn-sm" @click="saveEdit(item.member)"><Check :size="13" /></button>
                  <button class="btn btn-icon btn-sm" @click="editingMember = null"><X :size="13" /></button>
                </template>
                <template v-else>
                  <button
                    class="btn btn-icon btn-sm"
                    @click="editingMember = item.member; editScore = item.score"
                  >
                    <Edit3 :size="13" />
                  </button>
                  <button class="btn btn-icon btn-sm btn-danger" @click="removeMember(item.member)">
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
  grid-template-columns: 120px 1fr auto auto;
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
