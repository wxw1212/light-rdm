<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { Plus, Send, Trash2, X } from 'lucide-vue-next'
import type { PubSubMessage } from '@shared/types'
import type { ConnectionTabState } from '@renderer/stores/tabs'

const props = defineProps<{
  tab: ConnectionTabState
}>()

const newChannel = ref('cloudcall:events')
const channels = ref<string[]>([])
const messages = ref<PubSubMessage[]>([])
const pubChannel = ref('cloudcall:events')
const pubPayload = ref('{"event":"ping"}')
let unsub: (() => void) | null = null

async function addSub() {
  const ch = newChannel.value.trim()
  if (!ch) return
  channels.value = await window.redisApi.subscribe(props.tab.connectionId, ch)
  pubChannel.value = ch
  newChannel.value = ''
}

async function removeSub(ch: string) {
  channels.value = await window.redisApi.unsubscribe(props.tab.connectionId, ch)
}

async function sendPub() {
  const ch = pubChannel.value.trim()
  if (!ch) return
  await window.redisApi.publish(props.tab.connectionId, ch, pubPayload.value)
}

onMounted(() => {
  unsub = window.redisApi.onPubSubMessage((msg) => {
    if (msg.connectionId !== props.tab.connectionId) return
    messages.value.unshift(msg)
    if (messages.value.length > 300) messages.value.pop()
  })
})

onBeforeUnmount(() => {
  if (unsub) unsub()
})
</script>

<template>
  <div class="pubsub-panel">
    <div class="sub-bar">
      <input
        v-model="newChannel"
        class="input sub-input"
        placeholder="输入要订阅的频道名称..."
        @keyup.enter="addSub"
      />
      <button class="btn btn-primary btn-sm" @click="addSub">
        <Plus :size="13" /> 订阅频道
      </button>
      <button class="btn btn-sm" style="margin-left: auto" @click="messages = []">
        <Trash2 :size="13" /> 清空消息
      </button>
    </div>

    <div v-if="channels.length > 0" class="channel-tags">
      <span v-for="ch in channels" :key="ch" class="ch-tag">
        {{ ch }}
        <button class="ch-close" @click="removeSub(ch)"><X :size="11" /></button>
      </span>
    </div>

    <div class="msg-list selectable">
      <div v-if="messages.length === 0" class="empty-msg">
        暂无订阅消息，可先订阅频道并在下方发送测试消息
      </div>
      <div v-for="(m, i) in messages" :key="i" class="msg-item">
        <div class="msg-meta">
          <span class="msg-ch">{{ m.channel }}</span>
          <span class="msg-time">{{ new Date(m.timestamp).toLocaleTimeString('zh-CN') }}</span>
        </div>
        <div class="msg-body mono">{{ m.message }}</div>
      </div>
    </div>

    <div class="pub-bar">
      <input v-model="pubChannel" class="input pub-ch" placeholder="目标频道" />
      <input v-model="pubPayload" class="input pub-msg" placeholder="消息内容..." @keyup.enter="sendPub" />
      <button class="btn btn-primary btn-sm" @click="sendPub">
        <Send :size="13" /> 发布 (PUBLISH)
      </button>
    </div>
  </div>
</template>

<style scoped>
.pubsub-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-surface);
}
.sub-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 14px;
  border-bottom: 1px solid var(--border-light);
}
.sub-input {
  max-width: 260px;
}
.channel-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 8px 14px;
  background: var(--bg-subtle);
  border-bottom: 1px solid var(--border-light);
}
.ch-tag {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 8px;
  border-radius: 12px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 12px;
}
.ch-close {
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  padding: 0;
  display: inline-flex;
}
.msg-list {
  flex: 1;
  overflow-y: auto;
  padding: 12px 14px;
}
.empty-msg {
  text-align: center;
  color: var(--text-muted);
  padding: 40px 0;
}
.msg-item {
  padding: 8px 10px;
  border: 1px solid var(--border-light);
  border-radius: 6px;
  margin-bottom: 8px;
}
.msg-meta {
  display: flex;
  justify-content: space-between;
  font-size: 11.5px;
  margin-bottom: 4px;
}
.msg-ch {
  font-weight: 600;
  color: var(--accent);
}
.msg-time {
  color: var(--text-muted);
}
.mono {
  font-family: Consolas, 'Fira Code', monospace;
}
.pub-bar {
  display: flex;
  gap: 8px;
  padding: 8px 14px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-subtle);
}
.pub-ch {
  width: 180px;
}
.pub-msg {
  flex: 1;
}
</style>
