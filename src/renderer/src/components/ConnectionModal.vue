<script setup lang="ts">
import { reactive, ref, watch } from 'vue'
import { CheckCircle2, FileKey, Loader2, Shield, X, XCircle } from 'lucide-vue-next'
import type { ConnectionConfig, ConnectionTestResult } from '@shared/types'
import { useConnectionsStore } from '@renderer/stores/connections'

const props = defineProps<{
  visible: boolean
  editing?: ConnectionConfig | null
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'saved', conn: ConnectionConfig): void
}>()

const connStore = useConnectionsStore()
const activeTab = ref<'general' | 'ssh' | 'advanced'>('general')
const testing = ref(false)
const testResult = ref<ConnectionTestResult | null>(null)
const clusterNodesText = ref('')

const form = reactive<ConnectionConfig>({
  id: '',
  name: '',
  mode: 'standalone',
  host: '127.0.0.1',
  port: 6379,
  clusterNodes: [],
  username: '',
  password: '',
  db: 0,
  tls: false,
  connectTimeout: 10000,
  separator: ':',
  ssh: {
    enabled: false,
    host: '',
    port: 22,
    username: 'root',
    authType: 'password',
    password: '',
    privateKey: '',
    passphrase: ''
  },
  createdAt: 0,
  updatedAt: 0
})

watch(
  () => props.visible,
  (val) => {
    if (!val) return
    activeTab.value = 'general'
    testResult.value = null
    if (props.editing) {
      Object.assign(form, {
        ...props.editing,
        ssh: props.editing.ssh
          ? { ...props.editing.ssh }
          : {
              enabled: false,
              host: '',
              port: 22,
              username: 'root',
              authType: 'password',
              password: '',
              privateKey: '',
              passphrase: ''
            }
      })
      clusterNodesText.value = (props.editing.clusterNodes || []).join('\n')
    } else {
      Object.assign(form, {
        id: `conn_${Date.now()}`,
        name: '',
        mode: 'standalone',
        host: '127.0.0.1',
        port: 6379,
        clusterNodes: [],
        username: '',
        password: '',
        db: 0,
        tls: false,
        connectTimeout: 10000,
        separator: ':',
        ssh: {
          enabled: false,
          host: '',
          port: 22,
          username: 'root',
          authType: 'password',
          password: '',
          privateKey: '',
          passphrase: ''
        },
        createdAt: Date.now(),
        updatedAt: Date.now()
      })
      clusterNodesText.value = ''
    }
  }
)

function buildPayload(): ConnectionConfig {
  const nodes = clusterNodesText.value
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter(Boolean)
  const displayName = form.name.trim() || `${form.host}:${form.port}`
  return {
    ...JSON.parse(JSON.stringify(form)),
    name: displayName,
    clusterNodes: form.mode === 'cluster' ? nodes : []
  }
}

async function handlePickKeyFile() {
  const content = await window.redisApi.pickTextFile()
  if (content && form.ssh) {
    form.ssh.privateKey = content
  }
}

async function handleTest() {
  testing.value = true
  testResult.value = null
  try {
    testResult.value = await connStore.testConnection(buildPayload())
  } finally {
    testing.value = false
  }
}

async function handleSave() {
  const payload = buildPayload()
  await connStore.saveConnection(payload)
  emit('saved', payload)
  emit('close')
}
</script>

<template>
  <div v-if="visible" class="modal-backdrop" @click.self="emit('close')">
    <div class="modal-card conn-modal">
      <div class="modal-header">
        <span>{{ editing ? '编辑 Redis 连接' : '新建 Redis 连接' }}</span>
        <button class="btn btn-icon btn-sm" @click="emit('close')"><X :size="15" /></button>
      </div>

      <div class="modal-tabs">
        <button
          class="modal-tab"
          :class="{ active: activeTab === 'general' }"
          @click="activeTab = 'general'"
        >
          常规连接
        </button>
        <button
          class="modal-tab"
          :class="{ active: activeTab === 'ssh' }"
          @click="activeTab = 'ssh'"
        >
          <Shield :size="13" /> SSH 隧道
          <span v-if="form.ssh?.enabled" class="dot-on" />
        </button>
        <button
          class="modal-tab"
          :class="{ active: activeTab === 'advanced' }"
          @click="activeTab = 'advanced'"
        >
          高级选项
        </button>
      </div>

      <div class="modal-body">
        <div v-show="activeTab === 'general'" class="form-grid">
          <div class="form-row">
            <label>连接名称</label>
            <input v-model="form.name" class="input" placeholder="例如：生产环境主库 / 10.1.8.175" />
          </div>

          <div class="form-row">
            <label>部署模式</label>
            <div class="mode-switch">
              <button
                type="button"
                class="mode-btn"
                :class="{ active: form.mode === 'standalone' }"
                @click="form.mode = 'standalone'"
              >
                单机 / 主从 (Standalone)
              </button>
              <button
                type="button"
                class="mode-btn"
                :class="{ active: form.mode === 'cluster' }"
                @click="form.mode = 'cluster'"
              >
                集群模式 (Redis Cluster)
              </button>
            </div>
          </div>

          <div class="form-row two-cols">
            <div>
              <label>主机地址 (Host)</label>
              <input v-model="form.host" class="input" placeholder="127.0.0.1" />
            </div>
            <div>
              <label>端口 (Port)</label>
              <input v-model.number="form.port" type="number" class="input" placeholder="6379" />
            </div>
          </div>

          <div v-if="form.mode === 'cluster'" class="form-row">
            <label>Cluster 种子节点（可选，每行一个 host:port，留空则使用上方主地址）</label>
            <textarea
              v-model="clusterNodesText"
              class="textarea"
              rows="3"
              placeholder="10.1.8.175:7001&#10;10.1.8.175:7002&#10;10.1.8.175:7003"
            />
          </div>

          <div class="form-row two-cols">
            <div>
              <label>用户名 (ACL 可选)</label>
              <input v-model="form.username" class="input" placeholder="default / 留空" />
            </div>
            <div>
              <label>密码 (Password)</label>
              <input v-model="form.password" type="password" class="input" placeholder="无密码请留空" />
            </div>
          </div>

          <div v-if="form.mode === 'standalone'" class="form-row two-cols">
            <div>
              <label>默认数据库 (DB)</label>
              <input v-model.number="form.db" type="number" min="0" max="15" class="input" />
            </div>
            <div>
              <label>键分隔符</label>
              <input v-model="form.separator" class="input" placeholder=":" />
            </div>
          </div>
        </div>

        <div v-show="activeTab === 'ssh' && form.ssh" class="form-grid">
          <div class="form-row inline-check">
            <input id="ssh-enable" v-model="form.ssh!.enabled" type="checkbox" />
            <label for="ssh-enable">启用 SSH 隧道连接内网 Redis</label>
          </div>

          <template v-if="form.ssh!.enabled">
            <div class="form-row two-cols">
              <div>
                <label>SSH 主机</label>
                <input v-model="form.ssh!.host" class="input" placeholder="jump.example.com" />
              </div>
              <div>
                <label>SSH 端口</label>
                <input v-model.number="form.ssh!.port" type="number" class="input" placeholder="22" />
              </div>
            </div>

            <div class="form-row two-cols">
              <div>
                <label>SSH 用户名</label>
                <input v-model="form.ssh!.username" class="input" placeholder="root" />
              </div>
              <div>
                <label>认证方式</label>
                <select v-model="form.ssh!.authType" class="select">
                  <option value="password">密码认证</option>
                  <option value="privateKey">私钥认证 (PEM/OpenSSH)</option>
                </select>
              </div>
            </div>

            <div v-if="form.ssh!.authType === 'password'" class="form-row">
              <label>SSH 密码</label>
              <input v-model="form.ssh!.password" type="password" class="input" />
            </div>

            <template v-else>
              <div class="form-row">
                <div class="label-with-action">
                  <label>私钥内容</label>
                  <button type="button" class="btn btn-sm" @click="handlePickKeyFile">
                    <FileKey :size="13" /> 从文件导入
                  </button>
                </div>
                <textarea
                  v-model="form.ssh!.privateKey"
                  class="textarea"
                  rows="4"
                  placeholder="-----BEGIN OPENSSH PRIVATE KEY-----"
                />
              </div>
              <div class="form-row">
                <label>私钥口令 (Passphrase，可选)</label>
                <input v-model="form.ssh!.passphrase" type="password" class="input" />
              </div>
            </template>
          </template>
        </div>

        <div v-show="activeTab === 'advanced'" class="form-grid">
          <div class="form-row inline-check">
            <input id="tls-enable" v-model="form.tls" type="checkbox" />
            <label for="tls-enable">启用 TLS / SSL 加密传输</label>
          </div>
          <div class="form-row">
            <label>连接超时时间 (ms)</label>
            <input v-model.number="form.connectTimeout" type="number" class="input" />
          </div>
        </div>

        <div v-if="testResult" class="test-banner" :class="testResult.ok ? 'ok' : 'err'">
          <CheckCircle2 v-if="testResult.ok" :size="15" />
          <XCircle v-else :size="15" />
          <span v-if="testResult.ok">
            连接成功！延迟 {{ testResult.latencyMs }}ms · Redis {{ testResult.version }} ({{ testResult.mode }})
          </span>
          <span v-else class="selectable">连接失败：{{ testResult.error }}</span>
        </div>
      </div>

      <div class="modal-footer">
        <button class="btn" :disabled="testing" @click="handleTest">
          <Loader2 v-if="testing" :size="14" class="spin" />
          测试连接
        </button>
        <div style="flex: 1" />
        <button class="btn" @click="emit('close')">取消</button>
        <button class="btn btn-primary" @click="handleSave">保存连接</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.conn-modal {
  width: 560px;
}

.modal-tabs {
  display: flex;
  gap: 6px;
  padding: 8px 16px 0;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-subtle);
}

.modal-tab {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 12px;
  border: none;
  background: transparent;
  border-bottom: 2px solid transparent;
  color: var(--text-secondary);
  cursor: pointer;
  font-weight: 500;
}

.modal-tab.active {
  color: var(--accent);
  border-bottom-color: var(--accent);
}

.dot-on {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--success);
}

.form-grid {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.form-row {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.form-row label {
  font-size: 12px;
  color: var(--text-secondary);
  font-weight: 500;
}

.two-cols {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.mode-switch {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.mode-btn {
  height: 32px;
  border-radius: 6px;
  border: 1px solid var(--border-color);
  background: var(--bg-subtle);
  cursor: pointer;
  font-weight: 500;
}

.mode-btn.active {
  background: var(--accent-soft);
  border-color: var(--accent);
  color: var(--accent);
}

.inline-check {
  flex-direction: row;
  align-items: center;
  gap: 8px;
}

.inline-check label {
  color: var(--text-primary);
  font-size: 13px;
}

.label-with-action {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.test-banner {
  margin-top: 12px;
  padding: 9px 12px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
}

.test-banner.ok {
  background: var(--type-l-bg);
  color: var(--type-l-fg);
}

.test-banner.err {
  background: var(--accent-soft);
  color: var(--danger);
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
