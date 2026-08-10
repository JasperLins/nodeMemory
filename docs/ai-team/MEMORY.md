# 共享记忆（MEMORY）—— AI 团队的大脑

> **这是所有角色子代理的共享记忆层**。开工前必读，做完决定必写。
> 协调中枢（Orchestrator）在每次任务开始时加载本文件的相关章节。

---

## 使用约定

- **读**：任何角色开工前，读取与自己职责相关的章节；
- **写**：做出会影响他人的决定（技术选型、约定变更、接口契约、风险识别）→ 在「决策日志」追加一行；重大决策另起 ADR 文件（`docs/ai-team/adr/NNNN-title.md`）；
- **格式**：
  - 决策日志每行：`YYYY-MM-DD | [角色] 决策摘要 | (ADR链接，可选)`
  - 约定变更需标注「影响：哪些角色/包」；
- **冲突**：当两条记忆冲突，由 **R2 架构师**仲裁，旧条目标记 `[SUPERSEDED]`，不直接删除（保留历史）；
- **更新频率**：活文档，随项目推进持续追加，不重写。

---

## 1. 项目当前态（Snapshot）

> 协调中枢据此判断项目阶段。每次里程碑更新本节。

| 项 | 当前值 |
|----|--------|
| 项目名 | NodeMemory（节点记忆） |
| PRD 版本 | v0.2（见 `demand-prd.md`） |
| 开发文档版本 | v0.1（见 `docs/DEVELOPMENT.md`） |
| 当前里程碑 | **v0.1 MVP 开发期**（脚手架已搭建，待开发业务功能） |
| 技术栈 | Tauri 2.0 + React 18 + TS + React Flow + SQLite/SQLCipher + pnpm monorepo |
| 目标平台 | Windows / macOS（v0.1）；iOS/Android（v1.0） |
| 仓库结构 | monorepo（packages: core/ui/extractor；apps: desktop/mobile） |
| 工具链实测 | Node 22.13.1 · pnpm 11.21.0 · rustc 1.97.1 (MSVC) · VS 生成工具 |
| 脚手架验证 | ✅ pnpm install · ✅ typecheck (4 包) · ✅ cargo check · ✅ `pnpm tauri dev` 跑通（窗口+示例节点可见） |

### 进度看板

| 模块 | 状态 | 负责角色 | 备注 |
|------|------|---------|------|
| 脚手架搭建 | ✅ 完成 | R10 + R2 | 全工具链验证通过 |
| core 包骨架 | ✅ 完成 | R2 + R8 | 领域类型（PRD 第7章） |
| ui 包骨架 | ✅ 完成 | R3 + R5 | React Flow CanvasView + NodeCard |
| 提取引擎抽象 | ✅ 完成 | R7 | extractor 接口契约 |
| 桌面 app 壳 | ✅ 完成 | R6 + R10 | Tauri 2.0 + Vite + React，ping command 通 |
| 移动 app 壳 | 🟡 占位 | R6 | 待 v0.5 `tauri android/ios init` |
| 业务功能开发 | ⬜ 未开始 | R5+R6+R7 | v0.1 MVP 功能待排期 |

> 状态标记：⬜ 未开始 / 🟡 进行中 / ✅ 完成 / ⚠️ 阻塞

### 🚀 下次会话起点（NEW SESSION START HERE）

> **新会话的 AI / 开发者直接读本节即可接手，无需翻阅历史对话。**
> 最近更新：2026-08-10

**当前断点**：脚手架已跑通（`pnpm tauri dev` 成功，桌面窗口可见三栏布局+示例节点）。业务功能尚未开始。

**下一步任务（按优先级）**：
1. **R1 PM 排期 v0.1 MVP 首个功能** —— 建议从 PRD §4.1 项目管理（F-PM-01 创建项目）+ §4.2 画布（F-CV-01/02 节点创建）切入，这是所有后续功能的基座。走 [`workflows/feature-development.md`](./workflows/feature-development.md) 流程。
2. （并行可做）R2 补 `docs/CODING_STANDARDS.md`（DEVELOPMENT.md §7 已引用，TODO-03）。

**启动新会话的标准指令**（可直接复制给新窗口的 AI）：
```
读取 AGENTS.md 和 docs/ai-team/MEMORY.md 的「下次会话起点」，
按功能开发流启动 v0.1 MVP 首个功能（项目管理 + 画布节点创建）。
```

**已完成的基座（可直接复用，勿重写）**：
- `packages/core/src/types.ts` —— 全部领域类型（Node/Edge/SourceData/Conversation/AIConfig 等，对齐 PRD 第7章）
- `packages/extractor/src/types.ts` —— 提取引擎接口契约（OCR/ASR/ExtractProvider/ExtractionPipeline）
- `packages/ui/src/Canvas/` —— React Flow 封装（CanvasView + NodeCard）
- `apps/desktop/src/App.tsx` —— 三栏布局壳（左工具栏/中画布/右对话工作台）
- `apps/desktop/src-tauri/` —— Rust 后端（ping command 验证桥通）

### ⚠️ 环境陷阱（踩过的坑，避免重复）

| 现象 | 原因 | 解决 |
|------|------|------|
| PowerShell 报 `cargo: program not found` | Rust 装在 `%USERPROFILE%\.cargo\bin`，未加入会话 PATH | `[Environment]::SetEnvironmentVariable("Path",$env:Path+";$env:USERPROFILE\.cargo\bin","User")` 后**重开**终端 |
| Git Bash 找不到 cargo | 同上，bash 子 shell 未继承 | `export PATH="/c/Users/$USERNAME/.cargo/bin:$PATH"`（每次会话） |
| `tauri icon` 报 `CRC error decoding Png` | 手写 base64 PNG 的 CRC 无效 | 用 Node zlib 生成有效 PNG，或用真实图片 |
| esbuild postinstall 被跳过 | pnpm 默认禁用 build 脚本 | `pnpm approve-builds` 选 esbuild |
| tsc 报 `rootDir` 错误（desktop） | vite.config.ts 被纳入 src 的 rootDir | tsconfig.json 的 include 只留 `src/**/*` |
| React Flow 节点 data 报 `Record<string,unknown>` 约束 | 节点 data 接口缺索引签名 | 加 `[key:string]: unknown`（见决策日志 2026-08-10 R5） |
| tauri-build 报 `icons/icon.ico not found` | Windows 打包需 .ico 生成 Resource | 用 `pnpm tauri icon <png>` 生成全套图标（已在 src-tauri/icons/） |

---

## 2. 决策日志（Decision Log / ADR 摘要）

> 按时间倒序。每条一行摘要，详细见对应 ADR 文件。

| 日期 | 角色 | 决策 | 影响 | 链接 |
|------|------|------|------|------|
| 2026-08-10 | R2 | 采用 Tauri 2.0 作跨端框架（桌面+移动一套） | 全局工具链 | PRD §8.1 |
| 2026-08-10 | R2 | 采用 pnpm monorepo，packages 分层 | 仓库结构 | DEV §3 |
| 2026-08-10 | R7 | 源数据提取用「分层混合管线」（识别与理解解耦） | extractor / AI 集成 | PRD §4.4, §10.5 |
| 2026-08-10 | R7 | Provider 双轨：提取 Provider / 对话 Provider 分离 | AI 配置 | PRD §4.5.1 |
| 2026-08-10 | R3 | UI 深色优先，参考 tapnow 三栏布局 | 全部 UI | PRD §6 |
| 2026-08-10 | R4 | 右侧主面板常驻 AI 对话工作台，属性编辑降级浮层 | 布局 | PRD §6.3 |
| 2026-08-10 | R2 | **新增根级 AGENTS.md 作为 AI 入口契约**（角色发现 + 激活协议） | 全部 AI 协作方式 | AGENTS.md |
| 2026-08-10 | R10+R2 | **脚手架搭建完成**：pnpm monorepo（core/ui/extractor + desktop/mobile），Tauri 2.0 + React + Vite，install/typecheck/cargo check 全过 | 项目可开发 | 见仓库结构 |
| 2026-08-10 | R6 | 桌面 Tauri 后端用 lib.rs + main.rs 拆分（移动端复用 lib） | 跨端 | src-tauri/README.md |
| 2026-08-10 | R5 | React Flow 节点 data 泛型须带索引签名 `[key:string]:unknown` 才满足 `Record<string,unknown>` 约束 | ui 包类型 | packages/ui/src/Canvas |

<!-- 新决策追加在此行上方 -->

---

## 3. 约定清单（Conventions）

> 所有角色共同遵守。变更需走 ADR 流程。

### 3.1 命名

| 对象 | 约定 | 示例 |
|------|------|------|
| packages / apps 目录 | kebab-case | `packages/core`, `apps/desktop` |
| React 组件 | PascalCase | `NodeCard`, `CanvasView` |
| 函数 / 变量 | camelCase | `createNode`, `getNodeById` |
| 自定义 Hook | `use` 前缀 + camelCase | `useCanvas`, `useConversation` |
| TypeScript 类型 / 接口 | PascalCase | `Node`, `SourceData` |
| Rust 模块 / 函数 | snake_case | `create_project`, `src_tauri` |
| 常量 | UPPER_SNAKE | `MAX_NODES_PER_CANVAS` |
| 文件（React 组件） | PascalCase.tsx | `NodeCard.tsx` |
| 文件（其他） | kebab-case | `node-types.ts` |

### 3.2 目录与导出

- 每个 package 用 barrel `src/index.ts` 统一导出；
- 路径别名：`@nodememory/core`、`@nodememory/ui`、`@nodememory/extractor`；
- 依赖方向严格单向（见 DEVELOPMENT.md §3.2）。

### 3.3 Git / 提交

- 分支：`feat/*` `fix/*` `chore/*` `refactor/*` `docs/*`；
- Conventional Commits：`feat(canvas): add node drag`；
- pre-commit（Husky + lint-staged）：跑 lint + format + typecheck。

### 3.4 接口契约

- 前后端通过 Tauri `invoke()` 调用 Rust command，命令名 snake_case；
- 数据校验：外部输入（文件/网络/用户）用 Zod schema，定义在 `packages/core`；
- AI Provider 统一接口：`chat() / embed() / stream()`（见 PRD §4.5.1）。

---

## 4. 已知风险与 TODO

> 跨角色可见。R1 PM 跟踪，R2 架构师评估影响。

| ID | 风险/TODO | 等级 | 负责角色 | 状态 | 备注 |
|----|----------|------|---------|------|------|
| RISK-01 | Rust 学习曲线（前端同学） | 中 | R6 | 部分缓解 | 本机 Rust MSVC + VS 生成工具已就绪，环境无阻 |
| RISK-02 | 本地 AI 模型体积（whisper 百 MB 级） | 中 | R7+R10 | 待决策 | 按需下载策略 |
| RISK-03 | React Flow >1000 节点性能 | 中 | R5 | v1.0 优化 | 虚拟化 |
| RISK-04 | 移动端 OCR/ASR 能力边界 | 中 | R7 | 待验证 | 系统 API 兜底 + 待桌面增强 |
| RISK-05 | OCR/ASR 准确率承诺 | 中 | R7+R9 | 已定策略 | 置信度+校对，不承诺绝对正确 |
| TODO-01 | 搭建 monorepo 脚手架 | 高 | R10+R2 | ✅ 完成 | 全工具链验证通过 |
| TODO-02 | 初始化 Tauri 桌面 app | 高 | R6+R10 | ✅ 完成 | 含 ping command 验证桥通 |
| TODO-03 | 编写 CODING_STANDARDS.md | 中 | R2 | 待执行 | DEVELOPMENT.md §7 引用 |
| TODO-04 | 搭建后的首个 MVP 功能 | 高 | R1 排期 | 待启动 | 待 R1 拆任务 |
| TODO-05 | 移动端 init（android/ios） | 中 | R6+R10 | v0.5 | 需 Android Studio/Xcode |
| KNOWN-01 | app-icon.png 为 32×32 占位（蓝方块） | 低 | R3 | 待替换 | 正式出包前换品牌图标 |

---

## 5. 角色协作记录（最近）

> 仅保留最近 10 条，更早归档到 `docs/ai-team/history/`。

| 日期 | 角色 | 动作 | 产出/链接 |
|------|------|------|----------|
| 2026-08-10 | 用户+R10 | ✅ `pnpm tauri dev` 实跑成功，桌面窗口+示例节点可见 | 脚手架端到端验证完成 |
| 2026-08-10 | R2 架构师 | 确立 monorepo 分层与依赖方向 | DEVELOPMENT.md §3.2 |
| 2026-08-10 | R7 AI 工程师 | 确立分层混合提取管线 | PRD §4.4 |
| 2026-08-10 | R3 UI / R4 UX | 确立右侧主面板=对话工作台 | PRD §6.3 |

<!-- 新协作记录追加在此行上方 -->

---

## 6. 模板

### 6.1 决策日志新条目模板

```markdown
| YYYY-MM-DD | R? 角色 | 一句话决策摘要 | 影响范围 | [ADR链接](../adr/NNNN-xxx.md) |
```

### 6.2 ADR 文件模板（`adr/NNNN-title.md`）

```markdown
# ADR-NNNN: 标题

- 状态：proposed / accepted / superseded by ADR-XXXX
- 日期：YYYY-MM-DD
- 决策者：R? 角色
- 影响范围：xxx

## 背景
（为什么需要这个决策）

## 选项
- A: ...
- B: ...

## 结论
（选了什么）

## 影响
（带来什么后果、需哪些角色跟进）
```
