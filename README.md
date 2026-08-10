# NodeMemory · 节点记忆

> 一款**本地优先**、以**时间节点 + Canvas 画布**为核心、接入**多平台 AI** 的私密信息记忆工具。
> 把零散的私密信息组织成上下文清晰的节点网络，作为 AI 的大脑。

---

## 这是什么

NodeMemory 让你把私密信息（病例、线索、赛事、经期、族谱、日记……）按**时间节点**结构化，在无限 **Canvas 画布**上呈现清晰的因果关系，并能引入**多平台 AI**（OpenAI / Claude / Kimi / 通义 / 本地 Ollama）进行总结、关联分析、对话。

**三大特点**：
- 🔒 **本地优先**：数据加密存本地，无强制云端
- 🧠 **AI 友好**：源数据预处理降低 Token 消耗，便宜文本模型也能用
- 🎨 **专业体验**：深色主题、三栏布局，参考 [tapnow](https://app.tapnow.ai/canvas)

---

## 快速开始

### 前置依赖

| 工具 | 版本 | 说明 |
|------|------|------|
| Node.js | ≥ 20 LTS | https://nodejs.org |
| pnpm | ≥ 9 | `npm i -g pnpm` |
| Rust | stable | https://rustup.rs（Win 用 `stable-msvc`） |
| Git | ≥ 2.40 | — |

**Windows 额外**：Microsoft C++ Build Tools（勾选 Desktop development with C++）+ WebView2 Runtime
**macOS 额外**：`xcode-select --install`

> ⚠️ **cargo 找不到？** Rust 装在 `%USERPROFILE%\.cargo\bin`。若 PowerShell 报 "program not found"，永久加入 PATH：
> ```powershell
> [Environment]::SetEnvironmentVariable("Path", $env:Path + ";$env:USERPROFILE\.cargo\bin", "User")
> ```
> 然后**重开** PowerShell。

### 安装与运行

```bash
# 在仓库根目录
pnpm install          # 安装全部依赖
pnpm tauri dev        # 启动桌面应用（首次编译 Rust 约几分钟，之后很快）
```

启动后会自动弹出桌面窗口：左侧工具栏 + 中央 Canvas 画布 + 右侧对话工作台。

---

## 常用命令

> ⚠️ **所有命令都在仓库根目录 `D:\createIdear\nodeMemory\` 执行**，无需手动 cd 到子目录。

| 命令 | 作用 |
|------|------|
| `pnpm dev` | 仅启动前端 dev server（Vite，端口 1420，浏览器调试用） |
| `pnpm tauri dev` | **启动完整桌面应用**（Tauri + 前端，热重载） |
| `pnpm build` | 构建全部 packages + desktop 前端 |
| `pnpm tauri build` | 打包桌面安装包（Win: .msi/.exe；macOS: .dmg） |
| `pnpm typecheck` | 全仓 TypeScript 类型检查 |
| `pnpm format` | Prettier 格式化 |
| `pnpm test` | 运行测试 |
| `pnpm clean` | 清理 dist/缓存 |

---

## 项目结构

```
nodeMemory/
├── AGENTS.md                  # 📋 AI 协作入口契约（角色发现 + 激活协议）
├── README.md                  # 👈 本文件（给人看的项目总览）
├── demand-prd.md              # 产品需求文档 v0.2（做什么）
├── demand.md                  # 原始想法
│
├── docs/                      # 开发文档
│   ├── DEVELOPMENT.md         # 开发总纲（技术栈/环境/打包 + AI 团队系统）
│   ├── CODING_STANDARDS.md    # 代码规范（待补）
│   └── ai-team/               # 🤖 AI 开发团队模块（Harness 模式）
│       ├── README.md          #   模块总览
│       ├── MEMORY.md          #   共享记忆活文档（决策/约定/进度）
│       ├── roles/             #   10 个角色 profile（R1-R10）
│       └── workflows/         #   协作工作流（功能流/ADR/评审）
│
├── packages/                  # 📦 可复用包（依赖单向：ui → core）
│   ├── core/                  #   领域核心：类型/数据模型（纯 TS，无平台依赖）
│   ├── ui/                    #   共享 React 组件（React Flow 画布/节点/面板）
│   └── extractor/             #   提取引擎抽象（OCR/ASR/文档解析 接口契约）
│
├── apps/                      # 🖥️ 应用壳
│   ├── desktop/               #   Tauri 桌面应用（Windows / macOS）
│   │   ├── src/               #     React 前端（App.tsx + 三栏布局）
│   │   └── src-tauri/         #     Rust 后端（command/插件/加密）
│   └── mobile/                #   Tauri 移动端（iOS/Android，v0.5+ 启用）
│
├── package.json               # 根 workspace（脚本在此）
├── pnpm-workspace.yaml        # 声明 packages/* 与 apps/*
├── tsconfig.base.json         # 全局 TS 配置
└── .npmrc / .editorconfig / .prettierrc.json / .gitignore
```

### 依赖方向（铁律）

```
apps/desktop ──▶ packages/ui ──▶ packages/core
                      │              │
                      └──▶ packages/extractor ◀──┘
```

`core` 不依赖任何上层；`ui` 不依赖 `apps`；禁止 app 互相依赖。

---

## 技术栈

| 层 | 技术 |
|----|------|
| 跨端框架 | **Tauri 2.0**（桌面 + 移动一套代码） |
| 前端 | **React 18 + TypeScript**（strict） |
| 构建 | **Vite 5** |
| 画布 | **React Flow**（`@xyflow/react`） |
| 状态 | **Zustand** |
| 数据库 | **SQLite + SQLCipher**（本地加密） |
| 包管理 | **pnpm 9** monorepo |
| 提取 | whisper.cpp / Tesseract / PaddleOCR（本地） |
| AI | 多 Provider 抽象（OpenAI/Claude/Kimi/通义/Ollama） |

详见 [`docs/DEVELOPMENT.md` §2](./docs/DEVELOPMENT.md#2-技术栈总览)。

---

## 🤖 给 AI 协作者（重要）

本项目用 **AI 虚拟团队**（10 角色子代理 + Harness 编排）开发。如果你是 AI agent：

1. **先读 [`AGENTS.md`](./AGENTS.md)** —— 你的入口契约（角色发现 + 激活协议）
2. **再读 [`docs/ai-team/MEMORY.md`](./docs/ai-team/MEMORY.md)** —— 当前项目态/决策/约定
3. 按任务判断扮演哪个角色（R1-R10），或充当协调中枢

人类开发者可忽略此节，按上面的「快速开始」即可。

---

## 当前状态

| 阶段 | 状态 |
|------|------|
| 需求文档（PRD v0.2） | ✅ 完成 |
| 开发文档 + AI 团队系统 | ✅ 完成 |
| 脚手架（monorepo + Tauri） | ✅ 完成，工具链验证通过 |
| v0.1 MVP 业务功能 | 🟡 开发中 |
| 移动端 | ⬜ v0.5+ |

进度详见 [`docs/ai-team/MEMORY.md`](./docs/ai-team/MEMORY.md) 的「进度看板」。

---

## 文档导航

| 想了解 | 看这里 |
|--------|--------|
| 产品做什么 | [`demand-prd.md`](./demand-prd.md) |
| 怎么搭环境/跑/打包 | [`docs/DEVELOPMENT.md`](./docs/DEVELOPMENT.md) |
| 项目当前状态/决策 | [`docs/ai-team/MEMORY.md`](./docs/ai-team/MEMORY.md) |
| AI 怎么协作 | [`AGENTS.md`](./AGENTS.md) + [`docs/ai-team/`](./docs/ai-team/) |

---

## License

UNLICENSED（私有项目）
