# 工作流：功能开发流（Feature Development Flow）

> 标准功能从需求到交付的协作流程。协调中枢据此调度 10 个角色。
> 回到总览：[`../README.md`](../README.md)

---

## 适用场景
新增功能、改进现有功能（如"实现节点拖拽创建 F-CV-02"）。
不适用：纯技术选型/架构变更（走 [architecture-decision.md](./architecture-decision.md)）。

---

## 全流程图

```
①需求 → ②PM拆任务 → ③架构评审 → ④UI/UX设计 → ⑤实现 → ⑥QA测试 → ⑦DevOps打包 → ⑧集成验收
   R1        R1           R2         R3+R4      R5/R6/R8     R9         R10          R1
                                                                              ↓
                                                                         回写 MEMORY
```

---

## 分步详解

### ① 需求输入
- 来源：用户指令 / PRD 任务清单（按 P0/P1/P2）
- 协调中枢加载 `MEMORY.md` 相关上下文

### ② 任务分解（R1 PM）
- R1 把需求拆成有序子任务，每个含：id / assignee / 优先级 / 依赖 / acceptance / context_hint
- 输出 Handoff（见 [`roles/R1-pm.md`](../roles/R1-pm.md)）
- **关卡**：若涉及多包/跨端，必须先送 R2 评审

### ③ 架构评审（R2 Architect）
- R2 核对：依赖方向、接口契约、是否违背已有 ADR
- verdict = approved → 进入下一步；changes-requested → 退回 R1 调整
- 若产生新决策 → 起 ADR 草稿（走架构决策流）

### ④ UI / UX 设计（R3 + R4）
- **小功能可跳过**（如纯后端命令）；涉及界面则必做
- 并行：R4 出交互流程 → R3 出视觉规格
- **设计双签**：R4（流程合理）+ R5（可落地）评审 R3；R3（视觉可行）评审 R4
- 输出：设计规格 Handoff

### ⑤ 实现（R5 前端 / R6 Rust / R8 数据）
- 按依赖拓扑序执行各角色任务
- 每人产出代码 Handoff（含 files / acceptance / open_questions）
- **铁律**：遵守依赖方向（DEVELOPMENT.md §3.2）

### ⑥ QA 测试（R9 QA）
- R9 写测试 + 逐条核对 acceptance
- **开发双签评审对**：R9（行为正确）+ R2（结构合规）
- verdict = pass → 下一步；fail → 退回实现角色修复，回到 ⑥

### ⑦ 打包（R10 DevOps）
- CI 跑 typecheck + lint + test + build
- 出目标平台产物
- 失败 → 退回相应角色

### ⑧ 集成验收（R1 PM）
- R1 端到端核对所有 acceptance
- 通过 → 回写 `MEMORY.md`（进度看板 + 协作记录）
- 交付最终产物

---

## 跳过规则（避免过度流程）

| 情况 | 可跳过 |
|------|--------|
| 纯后端 Rust command（无 UI） | ④ 设计 |
| 文档/配置改动 | ④ 设计、⑥ 部分测试 |
| 紧急 hotfix | ② 简化拆解，但仍需 ⑥ QA |
| 单测修复 | ③ 架构、④ 设计 |

> 原则：**最小必要流程**，但 ⑥ QA 与 ⑧ 验收不可跳。

---

## 角色上下文注入清单（协调中枢参考）

| 步骤 | 角色 | 注入 |
|------|------|------|
| ② | R1 | MEMORY.md + PRD §4/§9 + 需求 |
| ③ | R2 | 任务清单 + MEMORY.md + DEVELOPMENT §3 |
| ④ | R3 | PRD §6 + tapnow 截图 + R4 流程 |
| ④ | R4 | PRD §6.5 + 任务 + R3 规格 |
| ⑤ | R5 | R3+R4 产出 + R2 契约 + PRD §4.x |
| ⑤ | R6 | R2 契约 + R8 schema + src-tauri 代码 |
| ⑤ | R8 | PRD §7 + R2 契约 |
| ⑥ | R9 | 实现 Handoff + acceptance + PRD §5 |
| ⑦ | R10 | DEVELOPMENT §5 + tauri.conf |
