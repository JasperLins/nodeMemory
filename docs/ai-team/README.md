# AI 开发团队模块（AI Dev Team）

> 把开发过程交给一支由 **10 个专职角色子代理**组成的虚拟团队，按 **Harness 编排模式**协作。

> ⚠️ **AI 入口在此项目的根目录**：[`../../AGENTS.md`](../../AGENTS.md)
> AI agent 开工时先读 AGENTS.md，那里有**角色发现 + 激活协议**。本文件是模块内部说明，AGENTS.md 才是"开机引导"。

---

## 为什么需要这个模块

| 单兵全包模式的问题 | AI 团队模块的解法 |
|------|------|
| 上下文臃肿、token 爆炸 | **上下文最小化**：每角色只注入职责相关内容 |
| 专业深度不足 | **专职角色**：每个子代理只做自己最擅长的 |
| 产出无人校验、错误滚雪球 | **交叉校验对**：开发→架构师+QA 双签；设计→UX+前端 双签 |
| 会话间记忆丢失 | **共享记忆层**：`MEMORY.md` + ADR 跨会话延续 |

---

## 目录结构

```
docs/ai-team/
├─ README.md          ← 本文件（模块总览 + 使用指南）
├─ MEMORY.md          ← 共享记忆活文档（所有角色读写）
├─ roles/             ← 10 个角色子代理 profile
│  ├─ R1-pm.md
│  ├─ R2-architect.md
│  ├─ R3-ui-designer.md
│  ├─ R4-ux-master.md
│  ├─ R5-frontend.md
│  ├─ R6-rust-tauri.md
│  ├─ R7-ai-engineer.md
│  ├─ R8-data-engineer.md
│  ├─ R9-qa.md
│  └─ R10-devops.md
└─ workflows/         ← 协作工作流
   ├─ feature-development.md
   └─ architecture-decision.md
```

---

## 角色 Roster（速查）

| # | 角色 | 一句话职责 | profile |
|---|------|-----------|---------|
| R1 | 🎯 PM | 任务分解、里程碑、验收把关 | [`roles/R1-pm.md`](./roles/R1-pm.md) |
| R2 | 🏛️ Architect | 系统设计、技术决策、接口契约 | [`roles/R2-architect.md`](./roles/R2-architect.md) |
| R3 | 🎨 UI Designer | 视觉、设计系统、tapnow 深色风格 | [`roles/R3-ui-designer.md`](./roles/R3-ui-designer.md) |
| R4 | ✨ UX Master | 交互流程、可用性、可访问性 | [`roles/R4-ux-master.md`](./roles/R4-ux-master.md) |
| R5 | ⚛️ Frontend | React/TS、React Flow 画布、组件 | [`roles/R5-frontend.md`](./roles/R5-frontend.md) |
| R6 | 🦀 Rust/Tauri | Tauri 后端、command、加密、跨端桥 | [`roles/R6-rust-tauri.md`](./roles/R6-rust-tauri.md) |
| R7 | 🤖 AI Engineer | Provider 双轨、RAG、提取管线 | [`roles/R7-ai-engineer.md`](./roles/R7-ai-engineer.md) |
| R8 | 💾 Data Engineer | SQLite schema、迁移、向量索引、同步 | [`roles/R8-data-engineer.md`](./roles/R8-data-engineer.md) |
| R9 | 🧪 QA | 测试策略、边界、验收测试 | [`roles/R9-qa.md`](./roles/R9-qa.md) |
| R10 | 🚀 DevOps | CI/CD、打包签名、发布 | [`roles/R10-devops.md`](./roles/R10-devops.md) |

---

## 如何使用本模块

### 协调中枢（Orchestrator）运行规则

协调中枢是 AI 团队的"调度大脑"，本身不写业务代码。每次接收到需求，按以下循环运行：

```
1. 【加载记忆】读取 MEMORY.md，获取项目当前态与相关决策
2. 【任务分解】唤起 R1 PM，拆解为有序子任务，标注角色与依赖关系
3. 【逐任务派发】按依赖拓扑序，对每个子任务：
     a. 选定角色子代理
     b. 按「上下文最小化」原则注入：profile + 相关文档章节 + 验收标准
     c. 子代理产出 Handoff（含 artifact + acceptance + open_questions）
4. 【交叉校验】调用评审对双签（详见各 workflow）
5. 【记忆回写】通过 → 追加 MEMORY.md；冲突 → 仲裁后退回修订
6. 【集成验收】R1 PM 做端到端验收，输出最终交付物
```

### 唤起单个角色（人工/自动皆可）

当你（或协调中枢）只想让某个角色出场时，给它注入：

1. **它的 profile**（`roles/Rn-xxx.md`）—— 角色认知；
2. **最小必要上下文**（按 profile 中「输入上下文」清单）；
3. **任务 + 验收标准**；
4. 要求它按 **Handoff 格式** 产出。

> 严禁把全文档一股脑塞给单个角色——这违背上下文最小化原则，会降低产出质量并浪费 token。

### Handoff 产出格式（所有角色统一）

```yaml
role: R5-frontend
task: 实现 Canvas 节点拖拽创建（F-CV-02）
context_used:
  - demand-prd.md#4.2
  - MEMORY.md#约定-命名
  - roles/R5-frontend.md
artifact:
  type: code
  path: packages/ui/src/Canvas/NodeCreator.tsx
  summary: 双击空白触发节点创建，按 N 快捷键
acceptance:
  - 双击空白创建文本节点
  - 快捷键 N 可用
  - 通过 typecheck + lint
open_questions:
  - 节点默认位置是否需避开现有节点？
next_role: R9-qa（写交互测试）, R2-architect（校验依赖方向）
```

---

## 共享记忆层使用约定

[`MEMORY.md`](./MEMORY.md) 是**所有角色的共享大脑**：

- **读**：任何角色开工前必读相关章节；
- **写**：做出影响他人的决定 → 追加「决策日志」一行 + 必要时新建 ADR；
- **格式**：见 MEMORY.md 顶部说明；
- **冲突**：由 R2 架构师仲裁，协调中枢执行。

---

## 与 PRD 的映射

每个角色对应 PRD 的特定章节，profile 中会写明「你应该熟读 PRD 哪些章节」：

| 角色 | 主要 PRD 章节 |
|------|--------------|
| R3 UI / R4 UX | 第 6 章 UI/UX 设计规范 |
| R5 前端 | 4.1 项目管理、4.2 Canvas、4.3 时间轴、4.6 对话工作台 |
| R6 Rust | 4.7 存储、4.8 跨端 |
| R7 AI | 4.4 多媒体提取、4.5 AI 集成、4.6 对话 |
| R8 数据 | 第 7 章 数据模型、4.7 同步 |
| R1 PM | 全局（里程碑、优先级 P0/P1/P2） |

---

## 下一步

- 协调中枢/用户：阅读 [`workflows/feature-development.md`](./workflows/feature-development.md) 了解标准开发流；
- 涉及技术选型：阅读 [`workflows/architecture-decision.md`](./workflows/architecture-decision.md)；
- 开工前：所有角色先读 [`MEMORY.md`](./MEMORY.md)。
