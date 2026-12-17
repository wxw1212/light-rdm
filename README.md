<div align="center">

<img src="src-tauri/icons/128x128.png" width="80" height="80" alt="LightRDM Logo" />

# LightRDM

**一款轻量、现代化、清爽高效的本地 Redis 桌面客户端**

基于 **Tauri 2 + Rust + Vue 3 + TypeScript** 构建 · 单文件仅 **~15 MB** · 原生支持 **SSH 隧道**、**Redis Cluster 集群**、**Key 实时模糊搜索** 与 **便捷新增键值对**

![Tauri2](https://img.shields.io/badge/Tauri-2.0-24C8DB?style=flat-square&logo=tauri)
![Rust](https://img.shields.io/badge/Rust-Tokio%20%2F%20russh-000000?style=flat-square&logo=rust)
![Vue3](https://img.shields.io/badge/Vue-3.5-4FC08D?style=flat-square&logo=vuedotjs)
![TypeScript](https://img.shields.io/badge/TypeScript-5.6-3178C6?style=flat-square&logo=typescript)
![Redis](https://img.shields.io/badge/Redis-Standalone%20%2F%20Cluster-DC382D?style=flat-square&logo=redis)
![License](https://img.shields.io/badge/License-MIT-green?style=flat-square)

[核心特性](#-核心特性) · [图文操作指南](#-图文操作指南) · [架构设计](#️-架构设计) · [快速开始](#-快速开始) · [快捷键](#-快捷键速查) · [常见问题](#-常见问题)

</div>

---

## ✨ 核心特性

| 能力维度 | 特性说明 |
| --- | --- |
| **极轻量原生内核** | 基于 Tauri 2 + Tokio 异步运行时构建，复用系统原生 WebView2，无内置 Chromium 臃肿体积，Release 可执行文件仅 **14.96 MB**，冷启动极快、低内存常驻。 |
| **清爽桌面交互** | 默认浅灰白底 + 红色点缀视觉风格，自定义无边框标题栏与多连接标签页，支持**浅色 / 深色主题**一键切换。 |
| **企业级连接管理** | 原生支持单机/主从（Standalone）、**Redis Cluster 集群**、**SSH 隧道（`russh` 纯 Rust 密码 / 私钥认证）**、TLS/SSL 加密，支持配置 JSON 导入导出与免安装**本地演示模式**。 |
| **实时 Key 模糊搜索** | 底层基于 `SCAN` 游标分批安全扫描（绝不使用阻塞线上服务的 `KEYS *`），输入停止 **250ms** 自动防抖检索 `*kw*`，支持按类型过滤、精确/通配符切换、跨 `:` 分隔符关键词高亮与自动展开目录。 |
| **便捷新增 & 5 类编辑** | 支持从顶部 `+`、目录 `+` 或 `Ctrl+N` 快速新增，自动带入目录前缀；内置快捷 TTL 标签与 JSON 模板/格式化校验；完整支持 `String / Hash / List / Set / ZSet` 查看、行内编辑与删除。 |
| **全套运维监控工具** | 4 宫格 ECharts 实时监控折线面积图、完整 `INFO` 指标检索、交互式命令行（CLI）、慢日志（SlowLog）、实时命令监控（Monitor）以及发布/订阅（Pub/Sub）。 |

---

## 📸 图文操作指南

### 1. 主界面布局与实时状态监控

连接任意 Redis 实例后，默认进入「状态」总览面板：
1. **顶部标题栏**：支持多连接标签页并行切换（如同时连接测试库与生产库），右侧提供无边框窗口控制。
2. **左侧 Key 浏览器**：按分隔符（默认 `:`）自动聚合文件夹并展示键数量（如 `cloudcall (51)`），叶子节点带有彩色类型徽标（`S` String / `H` Hash / `L` List / `SE` Set / `Z` ZSet）；底部可切换 `db0 ~ db15`、全部展开/折叠或开启批量多选删除。
3. **右侧状态监控**：顶部展示版本、运行模式、角色与 4 项核心指标（运行时间、已连客户端、键总数、内存使用）；下方提供 **4 宫格实时面积折线图**（命令执行数/秒、已连客户端、内存使用、网络输入/输出），可随时暂停或立即刷新，也可切换「状态信息」检索完整 `INFO` 字段。

![实时状态监控与树形目录](docs/screenshots/01-status-overview.png)

---

### 2. 实时模糊搜索与键详情 JSON 高亮编辑

**操作流程**：
1. 在左上角搜索框输入任意关键词（如 `tenant` 或 `cloudcall:kbase`），**无需按回车**，停止输入 250ms 后自动发起 `SCAN` 安全检索，匹配目录自动展开并高亮对应关键词片段。
2. 点击搜索框右侧 **`Aa`** 可切换「模糊匹配 `*kw*`」与「精确/自定义通配符」模式；左侧下拉框可按数据类型（String / Hash / List / Set / ZSet）联合筛选；点击 `×` 一键清空搜索。
3. 点击左侧任意键进入「键详情」：String 类型使用 CodeMirror 6 编辑器，支持自动识别 JSON 语法高亮、一键「格式化」、「复制值」、`Ctrl+S` 保存，以及右下角切换 `JSON / Plain Text / Hex` 视图；顶栏支持直接点击重命名、修改 TTL 过期时间与删除。

![模糊搜索与键详情编辑](docs/screenshots/02-key-detail-fuzzy-search.png)

---

### 3. 便捷新增键值对（5 大数据类型 + 快捷 TTL）

**操作流程**：
1. 通过搜索栏右侧红色 **`+`** 按钮、树形目录悬停 `+` 图标，或全局快捷键 **`Ctrl + N`** 打开新增弹窗；若从目录触发，键名输入框会自动预填目录前缀（如 `cloudcall:tenantconfig:`）。
2. 选择目标类型（`STRING`、`HASH`、`LIST`、`SET`、`ZSET`）：
   - `STRING`：点击「插入 JSON 模板」快速生成结构体，并用「格式化 JSON」校验合法性。
   - `HASH / ZSET`：支持动态增删多组 `Field-Value` 或 `Score-Member` 行。
   - `LIST`：支持选择头部插入（`LPUSH`）或尾部插入（`RPUSH`）并批量添加元素。
3. 点击预设标签一键设置 TTL（`永不过期`、`5 分钟`、`1 小时`、`1 天`、`7 天`）或手动输入秒数，点击「确认创建」后自动刷新目录并定位到新建的键。

![便捷新增键值对](docs/screenshots/03-add-key-modal.png)

---

### 4. 连接管理：SSH 隧道与 Redis Cluster 集群

**操作流程**：
1. 点击最左侧导航栏第二个图标进入「连接管理」，点击「新建」打开连接配置弹窗（支持连接配置 JSON 一键导入/导出）。
2. **集群模式**：部署模式选择「集群模式 (Redis Cluster)」，可在下方多行填写种子节点（`host:port`），连接后自动支持全集群 `SCAN` 与 `CLUSTER NODES` 节点拓扑查看。
3. **SSH 隧道**：切换至「SSH 隧道」标签并勾选启用，填写跳板机地址、用户名与密码或从本地文件导入 PEM/OpenSSH 私钥（支持私钥口令）。
4. 点击左下角「测试连接」验证网络连通性与延迟（ms）并查看目标 Redis 版本，确认无误后保存即可。

![连接管理与 SSH / Cluster 配置](docs/screenshots/04-connection-ssh-cluster.png)

---

### 5. 深色模式与运维工具（CLI / 慢日志 / Monitor / PubSub）

**操作流程**：
- **深浅色切换**：点击左下角月亮/太阳图标即可在清爽浅色与深色护眼模式间无缝切换。
- **命令行（CLI）**：在右侧工作区切换至「命令行」，支持输入任意 Redis 命令（如 `PING`、`KEYS *tenant*`、`GET`、`INFO`），使用 `↑` / `↓` 方向键翻阅历史命令，输入 `clear` 或点击右上角「清屏」。
- **慢日志 / 监控命令 / 发布订阅**：分别对应 `SLOWLOG GET` 耗时排查、独立连接的实时 `MONITOR` 命令流过滤，以及多频道 `SUBSCRIBE` / `PUBLISH` 消息收发调试。

![深色模式与命令行](docs/screenshots/05-dark-mode-cli.png)

---

## 🏗️ 架构设计

```mermaid
flowchart LR
    subgraph Frontend["渲染进程 (Vue 3 + Pinia + WebView2)"]
        UI["界面组件 (Key 树 / 5 类编辑器 / ECharts / CLI)"]
        Bridge["tauriBridge.ts (invoke / event / dialog)"]
    end

    subgraph Backend["Rust 异步内核 (Tauri 2 + Tokio)"]
        Cmd["commands.rs (IPC 命令分发)"]
        Mgr["redis_manager.rs (Standalone / Cluster / SCAN / CRUD)"]
        Ssh["ssh_tunnel.rs (russh 本地 TCP 端口转发)"]
        Stream["stream_service.rs (Monitor / PubSub 独立连接)"]
        Store["storage.rs & demo_store.rs (配置持久化 & 演示库)"]
    end

    UI <--> Bridge
    Bridge <--> Cmd
    Cmd <--> Mgr
    Cmd <--> Stream
    Cmd <--> Store
    Mgr <--> Ssh
    Ssh <--> Redis[(Redis / Cluster)]
    Mgr <--> Redis
    Stream <--> Redis
```

### 目录结构

```text
├── docs/screenshots/                 # 真实运行界面截图
├── src/
│   ├── shared/types.ts               # 前后端共享 TypeScript 类型定义
│   └── renderer/src/                 # Vue 3 + Pinia 渲染进程
│       ├── api/tauriBridge.ts        # Tauri invoke / event / dialog 桥接层
│       ├── styles/                   # 浅色/深色 CSS 变量与全局样式
│       ├── stores/                   # connections / tabs / theme 状态管理
│       └── components/               # 标题栏、Key 树、新增弹窗、5 类编辑器、监控面板
└── src-tauri/
    ├── Cargo.toml                    # Rust 依赖 (tauri 2 / redis / russh / tokio)
    ├── tauri.conf.json               # Tauri 窗口与打包配置
    └── src/
        ├── lib.rs / main.rs          # Tauri 应用入口与 Command 注册
        ├── commands.rs               # Tauri IPC 命令处理器
        ├── models.rs                 # 共享数据结构 (serde camelCase)
        ├── storage.rs                # 连接配置持久化与导入导出
        ├── ssh_tunnel.rs             # russh 异步本地 TCP 端口转发隧道
        ├── demo_store.rs             # 内置内存演示数据仓库
        ├── redis_manager.rs          # Standalone / Cluster 连接池、SCAN、CRUD、CLI
        └── stream_service.rs         # Monitor 与 Pub/Sub 独立连接流式推送
```

---

## 🚀 快速开始

### 环境要求
- Node.js `>= 20` & npm `>= 10`
- Rust 工具链（`rustc` / `cargo`）与系统 WebView2（Windows 10/11 已内置）

### 本地开发与打包

```bash
# 1. 克隆仓库
git clone https://github.com/wxw1212/light-rdm.git
cd light-rdm

# 2. 安装前端依赖
npm install

# 3. 启动 Tauri 桌面开发环境
npm run tauri:dev
```

```bash
# TypeScript 类型检查
npm run typecheck

# 前端生产构建
npm run build

# 打包原生桌面安装包 (.exe / .msi)
npm run tauri:build
```

---

## ⌨️ 快捷键速查

| 快捷键 | 功能 |
| --- | --- |
| `Ctrl + N` / `Cmd + N` | 在当前连接下快速新增键值对 |
| `Ctrl + S` / `Cmd + S` | 在 String 编辑器中保存当前键值修改 |
| `Enter`（搜索框内） | 立即触发 Key 搜索（平时停止输入 250ms 自动搜索） |
| `↑` / `↓`（命令行内） | 翻阅历史执行的 Redis 命令 |

---

## ❓ 常见问题

- **没有本地 Redis 可以体验吗？**
  可以。软件内置了「演示连接（`__demo__`）」，首次打开即自动连接内存演示库，支持实时模糊搜索、新增/编辑 5 大数据类型、状态监控图表与命令行操作。
- **模糊搜索会阻塞线上 Redis 吗？**
  不会。客户端全程使用 `SCAN` 游标分批扫描，单次默认扫描步长可在左下角「系统设置」中自定义调整，绝不执行阻塞单线程的 `KEYS *`。

---

## 📄 开源协议

本项目基于 [MIT License](LICENSE) 开源。
