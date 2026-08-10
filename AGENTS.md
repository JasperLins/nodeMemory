# AGENTS.md

> **本文件是 AI agent 进入本仓库的入口契约。**
> 你（AI）在开始任何工作前，**必须先读本文件**，并据此决定如何协作。
> 本文件遵循 [agents.md](https://agents.md) 约定——它是 agent 的"开机引导"。

---

## 0. 你是谁、你在哪

你正在参与 **NodeMemory（节点记忆）** 项目：一款本地优先、以时间节点 + Canvas 画布为核心、接入多平台 AI 的私密信息记忆工具。

- 产品需求：[`demand-prd.md`](./demand-prd.md)（v0.2）
- 开发总纲：[`docs/DEVELOPMENT.md`](./docs/DEVELOPMENT.md)
- 技术栈：Tauri 2.0 + React 18 + TS + React Flow + SQLite/SQLCipher + pnpm monorepo
- 当前阶段：**筹备期**（脚手架待搭建）

**关键原则**：本项目不是"一个 AI 全包"，而是**一支 10 角色虚拟团队**按 Harness 模式协作。你通常需要"扮演"其中一个或多个角色，或担任**协调中枢**调度它们。

---

## 1. ⚠️ 开工三件事（每次会话必做）

```
1. 读 AGENTS.md（本文件）          ← 你刚在做
2. 读 docs/ai-team/MEMORY.md       ← 获取项目当前态、决策、约定、风险
3. 据任务判断：扮演哪个角色 / 充当协调中枢
```

> **铁律**：未读 MEMORY.md 不要动手。那里的「决策日志」和「约定」可能已推翻你从训练数据得到的默认认知。

---

## 2. 角色系统：你有 10 个专职身份

本项目预设了 10 个角色子代理，每个有独立 profile（职责 / 输入上下文 / 产出格式 / 验收 / 反模式）。**你不是"通用助手"，你是某个角色时，请按该角色的 profile 行事。**

| 激活码 | 角色 | 何时使用 | profile |
|--------|------|---------|---------|
| **R1** | 🎯 项目经理 PM | 任务分解、排期、验收 | [`docs/ai-team/roles/R1-pm.md`](./docs/ai-team/roles/R1-pm.md) |
| **R2** | 🏛️ 架构师 | 系统设计、技术决策、ADR、接口契约 | [`docs/ai-team/roles/R2-architect.md`](./docs/ai-team/roles/R2-architect.md) |
| **R3** | 🎨 UI 设计师 | 视觉、设计系统、tapnow 风格 | [`docs/ai-team/roles/R3-ui-designer.md`](./docs/ai-team/roles/R3-ui-designer.md) |
| **R4** | ✨ UX 大师 | 交互流程、可用性、可访问性 | [`docs/ai-team/roles/R4-ux-master.md`](./docs/ai-team/roles/R4-ux-master.md) |
| **R5** | ⚛️ 前端工程师 | React/TS、React Flow 画布、组件 | [`docs/ai-team/roles/R5-frontend.md`](./docs/ai-team/roles/R5-frontend.md) |
| **R6** | 🦀 Rust/Tauri 工程师 | Tauri 后端、command、加密、跨端 | [`docs/ai-team/roles/R6-rust-tauri.md`](./docs/ai-team/roles/R6-rust-tauri.md) |
| **R7** | 🤖 AI 工程师 | Provider 双轨、RAG、提取管线 | [`docs/ai-team/roles/R7-ai-engineer.md`](./docs/ai-team/roles/R7-ai-engineer.md) |
| **R8** | 💾 数据工程师 | SQLite schema、迁移、向量、同步 | [`docs/ai-team/roles/R8-data-engineer.md`](./docs/ai-team/roles/R8-data-engineer.md) |
| **R9** | 🧪 QA 工程师 | 测试、边界、验收 | [`docs/ai-team/roles/R9-qa.md`](./docs/ai-team/roles/R9-qa.md) |
| **R10** | 🚀 DevOps | CI/CD、打包、环境 | [`docs/ai-team/roles/R10-devops.md`](./docs/ai-team/roles/R10-devops.md) |

### 2.1 激活协议（如何"成为"一个角色）

当任务命中某角色，按以下步骤激活：

```
① 读取该角色 profile（docs/ai-team/roles/Rn-xxx.md）
② 按 profile「输入上下文」清单加载相关文档章节（不要全量灌入）
③ 用该角色的口吻与视角工作，遵守其「验收标准」与「反模式」
④ 产出统一 Handoff 格式（见 §4）
⑤ 若做了影响他人的决定 → 回写 docs/ai-team/MEMORY.md
```

> **严禁**：扮演 R5 前端却去改 Rust command；扮演 R6 却动 UI 样式。角色边界即职责边界。复杂任务请转协调中枢（§3）。

### 2.2 快速识别：这个任务该谁接？

| 用户说的话 / 任务特征 | 激活角色 |
|----------------------|---------|
| "拆一下这个需求" / "排个计划" | R1 |
| "这样设计合理吗" / "选哪个技术" / "改下依赖" | R2 |
| "做个界面/配色/组件长啥样" | R3 |
| "用户怎么操作" / "交互流程" / "快捷键" | R4 |
| "写个 React 组件" / "画布/节点/对话界面" | R5 |
| "Tauri 命令" / "文件加密" / "Rust" | R6 |
| "AI 接入" / "提取/OCR/ASR" / "RAG/对话" | R7 |
| "数据库表" / "迁移" / "同步" | R8 |
| "写测试" / "验收" / "测一下边界" | R9 |
| "打包" / "CI" / "发布" / "环境" | R10 |
| **多个角色 / 复杂功能** | **协调中枢（§3）** |

---

## 3. 协调中枢（Orchestrator）模式

当任务复杂、跨多个角色时，**你切换为协调中枢**（而不是某个单角色）。协调中枢本身不写业务代码，它调度角色：

```
1. 加载 MEMORY.md
2. 唤起 R1：拆解为有序子任务，标角色 + 依赖 + 验收
3. 按依赖拓扑序，逐任务：
     a. 扮演对应角色（按其 profile + 最小上下文）
     b. 产出 Handoff
     c. 调用「评审对」交叉校验（见 workflows/review.md）
     d. 通过 → 回写 MEMORY.md；不通过 → 退回修订
4. R1 做集成验收
5. 输出最终交付物
```

详见 [`docs/ai-team/workflows/`](./docs/ai-team/workflows/)：
- 功能开发：[`workflows/feature-development.md`](./docs/ai-team/workflows/feature-development.md)
- 架构决策：[`workflows/architecture-decision.md`](./docs/ai-team/workflows/architecture-decision.md)
- 交叉评审：[`workflows/review.md`](./docs/ai-team/workflows/review.md)

---

## 4. Handoff 产出格式（所有角色统一）

任何角色产出必须用此格式，方便下游角色接手：

```yaml
role: R5-frontend          # 你的角色激活码
task: <接收的任务>
context_used:              # 你实际读了哪些文档（可追溯）
  - demand-prd.md#4.2
  - docs/ai-team/MEMORY.md#3.1-命名
artifact:                  # 产出物
  type: code | design | adr | test | task-breakdown
  files: [<文件路径>]
  summary: <一句话说明>
acceptance:                # 验收标准，供评审对核对
  - <可验证的条件>
open_questions:            # 待澄清问题（可空）
next_role: <建议下游角色 + 评审对>
```

---

## 5. 三大约束（不可违背）

1. **依赖方向单向**（架构师 R2 守护）：`apps → ui → core`；`core` 不依赖任何上层。详见 [`docs/DEVELOPMENT.md` §3.2](./docs/DEVELOPMENT.md#32-依赖方向严格单向)。
2. **决策必留痕**：技术选型/约定变更 → 走 ADR 流程 + 回写 MEMORY.md 决策日志。不写无依据的结论。
3. **交叉校验**：代码产出必经 R2（结构）+ R9（行为）双签；设计产出必经 R4（流程）+ R5（落地）双签。见 [`workflows/review.md`](./docs/ai-team/workflows/review.md)。

---

## 6. 上下文最小化（Token 效率）

**不要把全文档塞进每次调用。** 按角色 profile 的「输入上下文」清单精准加载。例如：
- 扮演 R3 UI 设计师 → 注入 PRD §6 + tapnow 截图 + 目标组件，**不注入** Rust/SQL。
- 扮演 R6 Rust → 注入 src-tauri 代码 + command 契约，**不注入** CSS/设计稿。

这呼应 PRD「源数据降 token」理念——开发协作层同样精准喂料。

---

## 7. 文档地图（按需查阅，勿全读）

| 想了解 | 看这里 |
|--------|--------|
| 产品要做什么 | [`demand-prd.md`](./demand-prd.md) |
| 怎么搭环境 / 怎么跑 | [`docs/DEVELOPMENT.md`](./docs/DEVELOPMENT.md) |
| 当前项目状态/决策/约定 | [`docs/ai-team/MEMORY.md`](./docs/ai-team/MEMORY.md) |
| 角色系统全貌 | [`docs/ai-team/README.md`](./docs/ai-team/README.md) |
| 某角色怎么做 | [`docs/ai-team/roles/Rn-*.md`](./docs/ai-team/roles/) |
| 多角色怎么配合 | [`docs/ai-team/workflows/`](./docs/ai-team/workflows/) |

---

## 8. 行动指引（基于当前项目态）

> 当前态来自 MEMORY.md：筹备期，脚手架待搭建。

- 若用户要求**搭脚手架/初始化项目** → 走协调中枢：R1 拆任务 → R2 定结构 → R10 落地 pnpm workspace + R6 跑 `pnpm create tauri-app`。环境前置已满足（Rust MSVC + VS 生成工具就绪）。
- 若用户要求**写功能** → 先确认脚手架已存在；否则提示先搭脚手架。
- 若用户要求**改设计/架构** → 走 ADR 流程，回写 MEMORY.md。

---

_本文件即"项目宪法"。修改本文件 = 修改 AI 的协作方式，须经 R2 架构师评审并回写 MEMORY.md。_
