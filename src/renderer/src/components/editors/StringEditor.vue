<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { EditorState, Compartment } from '@codemirror/state'
import { EditorView, keymap, lineNumbers } from '@codemirror/view'
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands'
import { json } from '@codemirror/lang-json'
import { defaultHighlightStyle, syntaxHighlighting } from '@codemirror/language'
import { oneDark } from '@codemirror/theme-one-dark'
import { Braces, Check, Copy, Save } from 'lucide-vue-next'
import type { KeyDetail } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'
import { useThemeStore } from '@renderer/stores/theme'

const props = defineProps<{
  tab: ConnectionTabState
  detail: KeyDetail
}>()

const emit = defineEmits<{
  (e: 'saved'): void
}>()

const themeStore = useThemeStore()
const editorHost = ref<HTMLDivElement | null>(null)
const viewMode = ref<'json' | 'text' | 'hex'>('json')
const draft = ref(props.detail.stringValue ?? '')
const copied = ref(false)
const saving = ref(false)
const saveTip = ref('')

let editorView: EditorView | null = null
const themeComp = new Compartment()
const langComp = new Compartment()

function tryFormatJson(raw: string): { formatted: string; isJson: boolean } {
  try {
    const parsed = JSON.parse(raw)
    return { formatted: JSON.stringify(parsed, null, 2), isJson: true }
  } catch {
    return { formatted: raw, isJson: false }
  }
}

function toHex(str: string): string {
  const bytes = new TextEncoder().encode(str)
  return Array.from(bytes)
    .map((b) => b.toString(16).padStart(2, '0').toUpperCase())
    .join(' ')
}

function initEditor() {
  if (!editorHost.value) return
  if (editorView) {
    editorView.destroy()
    editorView = null
  }

  const raw = props.detail.stringValue ?? ''
  const { formatted, isJson } = tryFormatJson(raw)
  if (isJson && viewMode.value === 'json') {
    draft.value = formatted
  } else {
    draft.value = raw
  }

  const content = viewMode.value === 'hex' ? toHex(draft.value) : draft.value

  const state = EditorState.create({
    doc: content,
    extensions: [
      lineNumbers(),
      history(),
      keymap.of([
        ...defaultKeymap,
        ...historyKeymap,
        {
          key: 'Mod-s',
          run: () => {
            handleSave()
            return true
          }
        }
      ]),
      syntaxHighlighting(defaultHighlightStyle, { fallback: true }),
      langComp.of(viewMode.value === 'json' ? json() : []),
      themeComp.of(themeStore.mode === 'dark' ? oneDark : []),
      EditorView.editable.of(viewMode.value !== 'hex'),
      EditorView.updateListener.of((update) => {
        if (update.docChanged && viewMode.value !== 'hex') {
          draft.value = update.state.doc.toString()
        }
      })
    ]
  })

  editorView = new EditorView({
    state,
    parent: editorHost.value
  })
}

onMounted(initEditor)

onBeforeUnmount(() => {
  editorView?.destroy()
})

watch(
  () => [props.detail.key, props.detail.stringValue],
  () => {
    const { isJson } = tryFormatJson(props.detail.stringValue ?? '')
    viewMode.value = isJson ? 'json' : 'text'
    initEditor()
  }
)

watch(viewMode, () => initEditor())

watch(
  () => themeStore.mode,
  (mode) => {
    if (!editorView) return
    editorView.dispatch({
      effects: themeComp.reconfigure(mode === 'dark' ? oneDark : [])
    })
  }
)

function handleFormat() {
  const { formatted, isJson } = tryFormatJson(draft.value)
  if (!isJson) {
    saveTip.value = '当前内容不是合法 JSON'
    setTimeout(() => (saveTip.value = ''), 2000)
    return
  }
  draft.value = formatted
  if (editorView && viewMode.value !== 'hex') {
    editorView.dispatch({
      changes: { from: 0, to: editorView.state.doc.length, insert: formatted }
    })
  }
}

async function handleCopy() {
  await navigator.clipboard.writeText(draft.value)
  copied.value = true
  setTimeout(() => (copied.value = false), 1500)
}

async function handleSave() {
  if (viewMode.value === 'hex') return
  saving.value = true
  try {
    await window.redisApi.updateString(props.tab.connectionId, props.tab.db, props.detail.key, draft.value)
    themeStore.addLog(props.tab.config.name, '保存 String', props.detail.key, true)
    saveTip.value = '已保存'
    setTimeout(() => (saveTip.value = ''), 1800)
    emit('saved')
  } finally {
    saving.value = false
  }
}

const byteLength = computed(() => new TextEncoder().encode(draft.value).length)
</script>

<template>
  <div class="string-editor">
    <div class="editor-toolbar">
      <div class="left-tools">
        <span v-if="saveTip" class="save-tip">{{ saveTip }}</span>
      </div>
      <div class="right-tools">
        <button class="btn btn-sm" @click="handleFormat">
          <Braces :size="13" /> 格式化
        </button>
        <button class="btn btn-sm" @click="handleCopy">
          <Check v-if="copied" :size="13" />
          <Copy v-else :size="13" />
          {{ copied ? '已复制' : '复制值' }}
        </button>
        <button class="btn btn-primary btn-sm" :disabled="saving || viewMode === 'hex'" @click="handleSave">
          <Save :size="13" /> {{ saving ? '保存中' : '保存' }}
        </button>
      </div>
    </div>

    <div ref="editorHost" class="cm-host selectable" />

    <div class="editor-footer">
      <div class="stats">
        <span>长度: {{ byteLength }}</span>
        <span v-if="detail.memoryUsage">内存占用: {{ detail.memoryUsage }}B</span>
      </div>
      <div class="format-switch">
        <select v-model="viewMode" class="select mode-select">
          <option value="json">JSON</option>
          <option value="text">Plain Text</option>
          <option value="hex">Hex</option>
        </select>
      </div>
    </div>
  </div>
</template>

<style scoped>
.string-editor {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.editor-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 12px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-surface);
}

.right-tools {
  display: flex;
  align-items: center;
  gap: 6px;
}

.save-tip {
  font-size: 12px;
  color: var(--success);
  font-weight: 500;
}

.cm-host {
  flex: 1;
  overflow: auto;
  background: var(--bg-code);
}

.cm-host :deep(.cm-editor) {
  height: 100%;
  font-family: Consolas, 'Fira Code', monospace;
  font-size: 13px;
}

.cm-host :deep(.cm-gutters) {
  background: var(--bg-subtle);
  border-right: 1px solid var(--border-light);
  color: var(--text-muted);
}

.editor-footer {
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 12px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-subtle);
  font-size: 12px;
  color: var(--text-secondary);
}

.stats {
  display: flex;
  gap: 14px;
}

.mode-select {
  height: 24px;
  width: 105px;
  font-size: 12px;
  padding: 0 6px;
}
</style>
