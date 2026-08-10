# 工作流：架构决策流（Architecture Decision / ADR Flow）

> 涉及技术选型、跨包/跨端变更、约定修改时走此流程。
> 回到总览：[`../README.md`](../README.md)

---

## 适用场景
- 新增/替换技术栈（如换状态管理库、换向量检索引擎）
- 修改 monorepo 依赖方向、目录结构
- 修改 `MEMORY.md` 约定（命名、导出、提交规范）
- 任何"会影响多个角色或多个包"的决策

**不适用**：单功能实现细节（走 [feature-development.md](./feature-development.md)）。

---

## 全流程图

```
①发起 → ②架构师评审+仲裁 → ③影响方会签 → ④落地ADR → ⑤回写MEMORY → ⑥通知受影响角色
 任意角色        R2            影响角色       R2          R2           协调中枢
```

---

## 分步详解

### ① 发起 ADR（任意角色）
- 发起者用 `MEMORY.md` §6.2 模板写 ADR 草稿，放 `docs/ai-team/adr/NNNN-title.md`
- 草稿必含：背景 / 选项（≥2）/ 倾向结论 / 影响范围
- 提交给 R2

### ② 架构师评审与仲裁（R2）
- R2 核对：与已有 ADR 是否冲突、是否符合 PRD 技术架构（§8）、依赖方向铁律
- 若与历史决策冲突 → 仲裁：采纳新/保留旧/折中；旧条目标 `[SUPERSEDED by ADR-NNNN]`
- verdict：approved / changes-requested / rejected

### ③ 影响方会签
- R2 列出受影响角色（如换状态库 → R5；换 DB → R6/R8）
- 各角色评估对自己工作的影响，给 sign-off 或异议
- 有异议 → 回 ② 再议

### ④ 落地 ADR（R2）
- 状态改 `accepted`，定稿
- 编号递增（ADR-0001、0002…）

### ⑤ 回写 MEMORY（R2）
- 在 `MEMORY.md` 决策日志追加一行：
  `YYYY-MM-DD | R2 | 决策摘要 | 影响范围 | [ADR链接]`
- 若改了约定 → 同步更新 `MEMORY.md` §3 约定清单

### ⑥ 通知（协调中枢）
- 协调中枢在后续任务注入上下文时，自动带上新 ADR
- 受影响角色下次开工前读 MEMORY.md 获知变更

---

## ADR 编号与存放

- 路径：`docs/ai-team/adr/NNNN-kebab-title.md`（NNNN 从 0001 起，四位）
- 状态流转：`proposed → accepted → (可选 superseded by ADR-XXXX)`
- **不删除**被取代的 ADR，仅标 `[SUPERSEDED]`，保留历史可追溯

---

## 与功能流的关系

- 功能开发中（[feature-development.md](./feature-development.md)）若 R2 评审发现需要新决策 → 暂停功能流，插入 ADR 流
- ADR 完成后，功能流从 ③ 架构评审 继续
- 一条铁律：**任何违背已有 ADR 的代码不得合并**
