<script setup lang="ts">
import { computed } from 'vue'
import { ChevronDown, ChevronRight, Folder, FolderOpen, Plus, Trash2 } from 'lucide-vue-next'
import type { RedisDataType } from '@shared/types'

export interface TreeNodeData {
  id: string
  name: string
  fullKey?: string
  prefixPath: string
  isFolder: boolean
  type?: RedisDataType
  leafCount: number
  children: TreeNodeData[]
}

const props = defineProps<{
  node: TreeNodeData
  depth: number
  expandedIds: Set<string>
  selectedKey: string | null
  keyword: string
  multiSelectMode: boolean
  checkedKeys: string[]
}>()

const emit = defineEmits<{
  (e: 'toggleFolder', id: string): void
  (e: 'selectKey', key: string): void
  (e: 'deleteKey', key: string): void
  (e: 'addInFolder', prefix: string): void
  (e: 'toggleCheck', key: string): void
}>()

const isExpanded = computed(() => props.expandedIds.has(props.node.id))
const isSelected = computed(() => !props.node.isFolder && props.node.fullKey === props.selectedKey)
const isChecked = computed(
  () => !props.node.isFolder && !!props.node.fullKey && props.checkedKeys.includes(props.node.fullKey)
)

const badgeLabel = computed(() => {
  switch (props.node.type) {
    case 'string':
      return 'S'
    case 'hash':
      return 'H'
    case 'list':
      return 'L'
    case 'set':
      return 'SE'
    case 'zset':
      return 'Z'
    default:
      return 'O'
  }
})

const highlightedParts = computed(() => {
  const kw = props.keyword.trim().replace(/[*?[\]]/g, '')
  const text = props.node.name
  if (!kw) return [{ text, match: false }]

  const tokens = Array.from(
    new Set(
      [kw, ...kw.split(/[:\s]+/)]
        .map((t) => t.trim())
        .filter((t) => t.length > 0)
    )
  ).sort((a, b) => b.length - a.length)

  const lowerText = text.toLowerCase()
  const ranges: Array<[number, number]> = []
  for (const token of tokens) {
    const lowerToken = token.toLowerCase()
    let idx = 0
    let found = lowerText.indexOf(lowerToken, idx)
    while (found >= 0) {
      ranges.push([found, found + token.length])
      idx = found + token.length
      found = lowerText.indexOf(lowerToken, idx)
    }
  }
  if (ranges.length === 0) return [{ text, match: false }]

  ranges.sort((a, b) => a[0] - b[0] || b[1] - a[1])
  const merged: Array<[number, number]> = []
  for (const [start, end] of ranges) {
    const last = merged[merged.length - 1]
    if (!last || start > last[1]) {
      merged.push([start, end])
    } else if (end > last[1]) {
      last[1] = end
    }
  }

  const parts: Array<{ text: string; match: boolean }> = []
  let cursor = 0
  for (const [start, end] of merged) {
    if (start > cursor) parts.push({ text: text.slice(cursor, start), match: false })
    parts.push({ text: text.slice(start, end), match: true })
    cursor = end
  }
  if (cursor < text.length) parts.push({ text: text.slice(cursor), match: false })
  return parts
})

function handleClick() {
  if (props.node.isFolder) {
    emit('toggleFolder', props.node.id)
  } else if (props.node.fullKey) {
    if (props.multiSelectMode) {
      emit('toggleCheck', props.node.fullKey)
    } else {
      emit('selectKey', props.node.fullKey)
    }
  }
}
</script>

<template>
  <div>
    <div
      class="tree-row"
      :class="{ active: isSelected, folder: node.isFolder }"
      :style="{ paddingLeft: `${8 + depth * 15}px` }"
      @click="handleClick"
    >
      <template v-if="node.isFolder">
        <span class="arrow-icon">
          <ChevronDown v-if="isExpanded" :size="13" />
          <ChevronRight v-else :size="13" />
        </span>
        <FolderOpen v-if="isExpanded" :size="14" class="folder-icon" />
        <Folder v-else :size="14" class="folder-icon" />
        <span class="node-label">
          <template v-for="(p, idx) in highlightedParts" :key="idx">
            <mark v-if="p.match" class="kw-mark">{{ p.text }}</mark>
            <span v-else>{{ p.text }}</span>
          </template>
          <span class="folder-count">({{ node.leafCount }})</span>
        </span>
        <div class="row-actions" @click.stop>
          <button
            class="row-op"
            title="在此目录下新增 Key"
            @click="emit('addInFolder', node.prefixPath)"
          >
            <Plus :size="13" />
          </button>
        </div>
      </template>

      <template v-else>
        <input
          v-if="multiSelectMode"
          type="checkbox"
          :checked="isChecked"
          class="row-check"
          @click.stop="node.fullKey && emit('toggleCheck', node.fullKey)"
        />
        <span class="type-badge" :class="node.type || 'other'">{{ badgeLabel }}</span>
        <span class="node-label" :title="node.fullKey">
          <template v-for="(p, idx) in highlightedParts" :key="idx">
            <mark v-if="p.match" class="kw-mark">{{ p.text }}</mark>
            <span v-else>{{ p.text }}</span>
          </template>
        </span>
        <div class="row-actions" @click.stop>
          <button
            class="row-op danger"
            title="删除此键"
            @click="node.fullKey && emit('deleteKey', node.fullKey)"
          >
            <Trash2 :size="13" />
          </button>
        </div>
      </template>
    </div>

    <template v-if="node.isFolder && isExpanded">
      <KeyTreeNode
        v-for="child in node.children"
        :key="child.id"
        :node="child"
        :depth="depth + 1"
        :expanded-ids="expandedIds"
        :selected-key="selectedKey"
        :keyword="keyword"
        :multi-select-mode="multiSelectMode"
        :checked-keys="checkedKeys"
        @toggle-folder="emit('toggleFolder', $event)"
        @select-key="emit('selectKey', $event)"
        @delete-key="emit('deleteKey', $event)"
        @add-in-folder="emit('addInFolder', $event)"
        @toggle-check="emit('toggleCheck', $event)"
      />
    </template>
  </div>
</template>

<style scoped>
.tree-row {
  height: 27px;
  display: flex;
  align-items: center;
  gap: 5px;
  padding-right: 6px;
  cursor: pointer;
  border-radius: 5px;
  margin: 1px 4px;
  color: var(--text-primary);
  font-size: 12.5px;
}

.tree-row:hover {
  background: var(--bg-hover);
}

.tree-row.active {
  background: var(--bg-active);
  color: var(--accent);
  font-weight: 500;
}

.arrow-icon {
  color: var(--text-muted);
  display: inline-flex;
  align-items: center;
  width: 14px;
  flex-shrink: 0;
}

.folder-icon {
  color: #e5a93b;
  flex-shrink: 0;
}

.node-label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.folder-count {
  color: var(--text-muted);
  font-size: 11.5px;
  margin-left: 4px;
}

.kw-mark {
  background: var(--highlight-bg);
  color: var(--highlight-fg);
  border-radius: 2px;
  padding: 0 1px;
}

.row-check {
  margin: 0 2px 0 0;
  cursor: pointer;
}

.row-actions {
  display: flex;
  align-items: center;
  opacity: 0;
  transition: opacity 0.12s ease;
}

.tree-row:hover .row-actions,
.tree-row.active .row-actions {
  opacity: 1;
}

.row-op {
  width: 22px;
  height: 22px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  border-radius: 4px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}

.row-op:hover {
  background: var(--bg-surface);
  color: var(--text-primary);
}

.row-op.danger:hover {
  color: var(--danger);
}
</style>
