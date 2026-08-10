# NodeMemory 开发文档

> 版本 v0.1 · 2026-08-10
> 本文档是项目的**开发总纲**：定义 AI 开发团队系统（Harness 模式）、技术栈、协作规范与工作流。
> 配合 [`demand-prd.md`](../demand-prd.md)（产品需求）使用——PRD 定义「做什么」，本文档定义「怎么做、谁来做」。

---

## 目录

1. [AI 开发团队系统（Harness 模式）](#1-ai-开发团队系统harness-模式) ← 核心
2. [技术栈总览](#2-技术栈总览)
3. [项目结构与多端分离](#3-项目结构与多端分离)
4. [开发环境搭建](#4-开发环境搭建)
5. [运行、调试与打包](#5-运行调试与打包)
6. [AI 开发协作工作流](#6-ai-开发协作工作流)
7. [代码规范摘要](#7-代码规范摘要)
8. [常见问题](#8-常见问题)

---

## 1. AI 开发团队系统（Harness 模式）

### 1.1 设计动机

「一个 AI 全包」模式存在三个顽疾：上下文臃肿（什么都塞导致 token 爆炸）、专业深度不足（样样通样样松）、产出无人校验（错误滚雪球）。

借鉴 **harness 编排模式**（协调器 + 专职子代理 + 上下文最小化 + 结构化交接 + 持久记忆），我们把开发过程拆给**一支由 10 个专职角色子代理组成的虚拟团队**，让每个角色只做自己最擅长的事，并通过**共享记忆层**协同，实现「更高效的协作 → 更高质量的产出」。

### 1.2 三层架构

```
                  ┌────────────────────────────────┐
   用户/需求  ───▶│      协调中枢 Orchestrator       │───▶ 交付物
                  │ 任务分解 · 调度 · 上下文注入     │
                  │     交叉校验 · 冲突仲裁          │
                  └───────────────┬────────────────┘
                                  │ 派发子任务
            ┌─────────────────────┼─────────────────────┐
            ▼                     ▼                     ▼
   ┌─────────────────┐   ┌─────────────────┐   ┌─────────────────┐
   │  角色子代理群    │   │   共享记忆层     │   │   协作工作流     │
   │  (10 个角色)    │◄─►│  MEMORY.md      │◄─►│  交接 / 评审     │
   │  各自最小上下文  │   │  决策日志/ADR    │   │                 │
   └─────────────────┘   └─────────────────┘   └─────────────────┘
```

| 层 | 职责 | 对应 harness 概念 |
|----|------|-------------------|
| **协调中枢 Orchestrator** | 接收需求 → 拆解任务 → 选择角色 → 注入精准上下文 → 收集产出 → 交叉校验 → 仲裁冲突 → 持久化记忆 | 主 agent 调度 subagents |
| **角色子代理群** | 10 个专职角色，每个只接收与其职责相关的最小上下文，产出结构化交付物 | subagent_type 选择 |
| **共享记忆层** | 项目级持久记忆（`MEMORY.md` + ADR），所有角色读写，跨会话延续 | `ReadSessionContext` 持久化 |

### 1.3 三大协作机制（harness 原则落地）

#### 机制 A：上下文最小化（Token 效率）
每个角色只注入与其职责相关的内容，**不灌全文档**：

| 角色 | 注入的上下文 | 不注入 |
|------|-------------|--------|
| UI 设计师 | 设计规范(PRD 第6章) + 目标组件 + tapnow 参考 | Rust 代码、SQL schema |
| 架构师 | PRD 第7/8章 + MEMORY.md + 当前结构 | 具体 CSS、单测 |
| Rust 工程师 | `src-tauri` 代码 + 相关 command 签名 | UI 组件树 |
| QA | 待测功能的交付物 + 验收标准 + 边界清单 | 设计理念讨论 |

> 这是 demand-prd「源数据降 token」理念在开发协作层的复用——**精准喂料，而非全量灌入**。

#### 机制 B：结构化交接（Handoff）
角色间的交付物统一格式，避免"信息黑洞"：

```yaml
# Handoff 格式（每个角色产出必含）
role: <角色名>
task: <接收到的任务>
context_used: [引用的记忆/文档章节]
artifact: <产出物：代码/设计/决策/测试>
acceptance: <验收标准，供下一角色核对>
open_questions: [<待澄清问题>]
next_role: <建议的下游角色>
```

#### 机制 C：交叉校验 + 记忆回写（质量闸门）
- **评审对**：开发产出必经**架构师**（结构合规）+ **QA**（行为正确）双签；
- **设计产出**必经**UX 大师**（流程合理）+ **前端工程师**（可落地）双签；
- 所有决策回写 [`docs/ai-team/MEMORY.md`](./ai-team/MEMORY.md) 的「决策日志」，形成可追溯链。

### 1.4 角色子代理群（10 个）

> 完整 profile 见 [`docs/ai-team/roles/`](./ai-team/roles/)。下表为速查。

| # | 角色 | 核心职责 | 对应 PRD 模块 | 主要协作方 |
|---|------|---------|--------------|-----------|
| R1 | 🎯 **项目经理 PM** | 任务分解、里程碑、风险跟踪、验收把关 | 全局 | 全员 |
| R2 | 🏛️ **项目架构师 Architect** | 系统设计、技术决策、ADR、依赖方向、接口契约 | PRD 第8章 | 全员 |
| R3 | 🎨 **UI 设计师** | 视觉设计、设计系统、组件外观（深色 tapnow 风格） | PRD 第6章 | UX、前端 |
| R4 | ✨ **用户体验大师 UX Master** | 交互流程、用户旅程、可用性、可访问性、快捷键体系 | PRD 第6章 | UI、PM、前端 |
| R5 | ⚛️ **前端开发工程师** | React/TS、React Flow 画布、状态管理(Zustand)、组件 | PRD 4.1-4.3, 4.6 | UI、UX、架构 |
| R6 | 🦀 **Rust/Tauri 工程师** | Tauri 后端、command、插件、文件系统、加密、跨端桥 | PRD 4.7, 4.8 | 前端、数据、DevOps |
| R7 | 🤖 **AI 工程师** | Provider 抽象(双轨)、RAG、提取管线、prompt 工程 | PRD 4.4, 4.5, 4.6 | 架构、前端、数据 |
| R8 | 💾 **数据工程师** | SQLite schema、迁移、向量索引、同步、加密 | PRD 第7章, 4.7 | Rust、AI |
| R9 | 🧪 **QA 测试工程师** | 测试策略、Vitest、边界、回归、验收测试 | 全局质量 | 全员 |
| R10 | 🚀 **DevOps 工程师** | CI/CD、构建矩阵、打包签名、发布、环境 | 全局交付 | Rust、架构 |

### 1.5 共享记忆层

中央活文档：[`docs/ai-team/MEMORY.md`](./ai-team/MEMORY.md)，包含：

- **项目当前态**：技术栈、结构、版本、进度
- **决策日志（ADR 摘要）**：每条决策含 背景/选项/结论/影响
- **约定清单**：命名、目录、接口契约
- **已知风险与 TODO**：跨角色可见
- **角色协作记录**：谁交付了什么、谁评审了什么

> **写入规则**：任何角色做出会影响他人的决定，必须在 MEMORY.md 追加一行 ADR 摘要 + 回写主 ADR 文件。协调中枢负责去重与冲突仲裁。

### 1.6 协调中枢工作流（Orchestrator Loop）

```
1. 接收需求（来自 PRD 任务 / 用户指令）
2. 检索 MEMORY.md，加载相关上下文
3. R1 PM 子代理：拆解为有序子任务，标注角色与依赖
4. For 每个子任务（按依赖拓扑序）：
     a. 选定角色子代理，注入【最小上下文 + 验收标准】
     b. 子代理产出 Handoff 结构
     c. 协调中枢调用【评审对】交叉校验
     d. 通过 → 回写 MEMORY.md；不通过 → 退回子代理修订
5. 全部子任务完成 → R1 PM 做集成验收
6. 持久化记忆，输出最终交付物
```

---

## 2. 技术栈总览

> 详细选型理由见 [`demand-prd.md` 第 8 章](../demand-prd.md)。此表为开发速查。

| 层 | 技术 | 版本 | 负责角色 |
|----|------|------|---------|
| 跨端框架 | **Tauri 2.0**（桌面+移动） | 2.x | R6 Rust / R10 DevOps |
| 前端框架 | **React 18 + TypeScript** | 18 / 5.x | R5 前端 |
| 构建工具 | **Vite 5** | 5.x | R5 / R10 |
| Canvas 库 | **React Flow**（`@xyflow/react`） | 12.x | R5 前端 |
| 状态管理 | **Zustand** | 4.x | R5 前端 |
| 样式 | Tailwind CSS（建议） | 3.x | R3 UI / R5 前端 |
| 本地数据库 | **SQLite + SQLCipher**（via tauri-plugin-sql） | — | R8 数据 / R6 Rust |
| 包管理 | **pnpm 9**（workspace monorepo） | ≥9 | R10 DevOps |
| 语言 | Rust（stable）+ TypeScript（strict） | — | R6 / R5 |
| 文档提取 | pdf-parse / mammoth / SheetJS | — | R7 AI |
| OCR | Tesseract.js / PaddleOCR-Lite（桌面）；系统 Vision（移动） | — | R7 AI |
| ASR | whisper.cpp（桌面 ggml 量化）；系统 Speech（移动） | — | R7 AI |
| 向量检索 | SQLite-vss / hnswlib | — | R7 AI / R8 数据 |
| 测试 | Vitest + Testing Library；cargo test | — | R9 QA |
| 代码质量 | ESLint + Prettier + Husky + lint-staged + commitlint | — | R10 DevOps |

---

## 3. 项目结构与多端分离

### 3.1 Monorepo 目录

```
nodeMemory/
├─ docs/                     # 文档（PRD / 开发文档 / AI 团队模块）
│  ├─ demand-prd.md
│  ├─ DEVELOPMENT.md         # ← 本文件
│  └─ ai-team/               # AI 开发团队系统（Harness 模式）
│     ├─ README.md           # 模块总览
│     ├─ MEMORY.md           # 共享记忆活文档
│     ├─ roles/              # 10 个角色 profile
│     └─ workflows/          # 协作工作流
├─ packages/                 # 可复用包（无平台依赖优先）
│  ├─ core/                  # 领域模型/类型/业务逻辑（纯 TS）
│  ├─ ui/                    # 共享 React 组件（画布/节点/面板）
│  └─ extractor/             # 提取引擎抽象（OCR/ASR/Doc 接口）
├─ apps/                     # 应用壳
│  ├─ desktop/               # Tauri 桌面（Win/macOS）
│  │  ├─ src/                # React 前端
│  │  └─ src-tauri/          # Rust 后端
│  └─ mobile/                # Tauri 移动（iOS/Android，v0.5 起占位）
├─ package.json              # 根 workspace
├─ pnpm-workspace.yaml
├─ tsconfig.base.json
└─ .editorconfig / .prettierrc / .eslintrc / .gitignore
```

### 3.2 依赖方向（严格单向）

```
apps/desktop ──▶ packages/ui ──▶ packages/core
                      │              │
                      └──▶ packages/extractor ◀──┘
```

**铁律**（R2 架构师强制执行）：
- `core` 不依赖任何上层（无 UI、无平台 API）；
- `ui` 不依赖 `apps`；
- `extractor` 定义接口，实现在平台层注入；
- 禁止 app 之间互相依赖。

### 3.3 多端打包矩阵

| 端 | 工具 | 产物 | 触发命令 |
|----|------|------|---------|
| Windows | Tauri bundler | `.msi` / `.exe`（NSIS） | `pnpm tauri build` |
| macOS | Tauri bundler | `.dmg` / `.app` | `pnpm tauri build` |
| Android | Tauri mobile | `.apk` / `.aab` | `pnpm tauri android build` |
| iOS | Tauri mobile | `.ipa` | `pnpm tauri ios build` |

---

## 4. 开发环境搭建

### 4.1 通用前置（所有平台）

| 工具 | 版本 | 安装 |
|------|------|------|
| Node.js | ≥ 20 LTS | https://nodejs.org |
| pnpm | ≥ 9 | `npm i -g pnpm` |
| Git | ≥ 2.40 | https://git-scm.com |
| Rust | stable | https://rustup.rs （`rustup default stable`） |

### 4.2 Windows 额外依赖

- **Microsoft C++ Build Tools**（勾选「Desktop development with C++」）
- **WebView2 Runtime**（Win10 1803+ 通常已内置，否则装 Evergreen Bootstrapper）
- Rust 默认 host triple 设为 `x86_64-pc-windows-msvc`：`rustup default stable-msvc`

### 4.3 macOS 额外依赖

- **Xcode**（App Store 安装后首次启动完成组件下载）；桌面端可仅 `xcode-select --install`
- **CocoaPods**（移动端）：`brew install cocoapods`

### 4.4 移动端依赖（v0.5+，按需）

**Android**：
- Android Studio + SDK Platform / Platform-Tools / NDK / Build-Tools / Command-line Tools
- 环境变量：`JAVA_HOME`、`ANDROID_HOME`、`NDK_HOME`
- Rust targets：`rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`

**iOS（仅 macOS）**：
- 完整 Xcode + CocoaPods
- Rust targets：`rustup target add aarch64-apple-ios x86_64-apple-ios aarch64-apple-ios-sim`

### 4.5 首次拉起

```bash
git clone <repo> nodeMemory
cd nodeMemory
pnpm install          # 安装全部 workspace 依赖
pnpm dev              # 启动桌面前端（Vite）
# 或
pnpm tauri dev        # 启动 Tauri 桌面壳（需 Rust 环境）
```

---

## 5. 运行、调试与打包

### 5.1 常用脚本（根 package.json）

| 命令 | 作用 |
|------|------|
| `pnpm dev` | 启动桌面前端 dev server（Vite，端口 1420） |
| `pnpm tauri dev` | 启动 Tauri 桌面应用（带热重载，自动拉起前端） |
| `pnpm build` | 构建全部 packages + desktop 前端 |
| `pnpm tauri build` | 打包桌面安装包（msi/dmg） |
| `pnpm typecheck` | 全仓 TS 类型检查（递归 4 包） |
| `pnpm format` / `format:check` | Prettier 格式化 / 检查 |
| `pnpm test` | 运行全部测试（当前占位） |
| `pnpm clean` | 清理 dist / 缓存 |

### 5.2 调试

- **前端**：浏览器 DevTools（Tauri dev 时右键 Inspect）
- **Rust**：在 `src-tauri` 下 `cargo build` 后用 IDE 断点；或 `RUST_LOG=debug pnpm tauri dev`
- **移动端**：Android Studio / Xcode 模拟器

### 5.3 打包发布

桌面：`pnpm tauri build` → 产物在 `apps/desktop/src-tauri/target/release/bundle/`
移动：`pnpm tauri android build` / `pnpm tauri ios build`
CI：由 R10 DevOps 工程师配置 GitHub Actions 矩阵（见 §6 工作流）。

---

## 6. AI 开发协作工作流

> 详见 [`docs/ai-team/workflows/`](./ai-team/workflows/)。此处给两种最常用流程的摘要。

### 6.1 功能开发流（Feature Flow）

```
用户提需求
  → R1 PM 拆任务 + 定验收
  → R2 架构师 评审依赖/接口契约
  → R3/R4 UI/UX 出设计稿（小功能可跳过）
  → R5 前端 + R6 Rust + R8 数据 实现
  → R9 QA 写测试 + 验收
  → R10 DevOps 跑 CI + 打包
  → R1 PM 集成验收 → 回写 MEMORY.md
```

### 6.2 架构决策流（ADR Flow）

当涉及跨包/跨端/技术选型变更时：
```
发起者（任意角色）写 ADR 草稿
  → R2 架构师 评审 + 仲裁
  → 影响方角色会签（前端/Rust/数据等）
  → 通过 → 落地 docs/ai-team/adr/NNNN-title.md
         → MEMORY.md 追加摘要
```

---

## 7. 代码规范摘要

> 完整规范见 [`docs/CODING_STANDARDS.md`](./CODING_STANDARDS.md)（待补）。要点：

- **TS strict** 全开，禁 `any`（用 `unknown`/泛型），禁 `@ts-ignore`；
- 命名：packages kebab-case；React 组件 PascalCase；hook `use*`；
- 每包 barrel 导出 `src/index.ts`；路径别名 `@nodememory/core`；
- Conventional Commits（`feat:` `fix:` `chore:`）；Husky pre-commit 跑 lint-staged；
- 测试：core 逻辑 100% 覆盖；UI 用 Testing Library；Rust 关键模块 cargo test。

---

## 8. 常见问题

| 问题 | 解决 |
|------|------|
| `pnpm tauri dev` 报找不到 Rust | 装 rustup，`rustup default stable-msvc`（Win） |
| bash/终端找不到 `cargo`/`rustc`（已装却 not found） | Rust 装在 `%USERPROFILE%\.cargo\bin`，部分终端（如 Git Bash 子 shell）未继承 PATH。Win PowerShell/CMD 通常正常；Git Bash 需 `export PATH="/c/Users/$USERNAME/.cargo/bin:$PATH"` |
| `tauri icon` 报 `failed to read and decode source image` | 源 PNG 必须是**有效 PNG**（CRC 正确）。可用 `pnpm tauri icon <path>` 生成全套图标；占位图标已生成在 `apps/desktop/src-tauri/icons/` |
| esbuild postinstall 被跳过（pnpm 默认禁用 build 脚本） | 运行 `pnpm approve-builds` 选择 esbuild（Vite 依赖其 postinstall） |
| WebView2 缺失（Win） | 装 Evergreen Bootstrapper |
| Rust target 缺失（移动端） | 按本文档第 4.4 节添加对应 target |
| pnpm hoist 导致重复依赖 | 检查 `.npmrc` 的 `hoist-pattern` / `shamefully-hoist`（本项目设 `shamefully-hoist=false`） |
| Tauri 插件版本不匹配 | 锁定 `@tauri-apps/*` 与 Rust crate 同次版本 |

---

## 附录：AI 团队模块导航

| 文档 | 作用 |
|------|------|
| [`ai-team/README.md`](./ai-team/README.md) | AI 团队模块总览与使用指南 |
| [`ai-team/MEMORY.md`](./ai-team/MEMORY.md) | 共享记忆活文档（所有角色读写） |
| [`ai-team/roles/`](./ai-team/roles/) | 10 个角色子代理 profile |
| [`ai-team/workflows/`](./ai-team/workflows/) | 协作工作流（功能流 / ADR 流 / 评审流） |
