# 工作流：交叉校验评审（Cross-Review）

> Harness 模式的质量闸门。产出不经双签不放行，防止错误滚雪球。
> 回到总览：[`../README.md`](../README.md)

---

## 核心理念

"report faithfully"——单角色产出可能有盲区。交叉校验让**互补角色**互相核对，是 harness 编排里防止错误传播的关键机制。

---

## 评审对（Review Pairs）

| 产出类型 | 评审角色 1 | 评审角色 2 | 各自关注点 |
|---------|-----------|-----------|-----------|
| **代码（前端/Rust/数据）** | R2 架构师 | R9 QA | R2 看结构/依赖/契约；R9 看行为/边界/测试 |
| **设计（视觉/交互）** | R4 UX | R5 前端 | R4 看流程合理性；R5 看可落地性 |
| **AI 产出（提取/RAG）** | R2 架构师 | R9 QA | R2 看接口/契约；R9 看准确性/可溯源 |
| **架构决策（ADR）** | R2 架构师（仲裁） | 影响方角色 | R2 裁决；影响方评估波及面 |
| **打包/CI（R10）** | R6 Rust | R2 架构 | R6 看 Tauri 配置正确；R2 看一致性 |

---

## 评审流程

```
实现角色提交 Handoff（artifact + acceptance）
  → 协调中枢并行唤起评审对（两个角色）
  → 收集两份 verdict
       ├─ 双 pass → 放行，回写 MEMORY
       ├─ 任一 changes-requested → 退回实现角色修订，重审
       └─ 两角色冲突 → R2 架构师仲裁
```

---

## 评审 Checklist（角色通用）

评审者按此核对，给明确 verdict：

- [ ] 产出符合 R1 的 acceptance 清单？
- [ ] 符合相关 PRD 章节？
- [ ] 不违背 `MEMORY.md` 约定与已有 ADR？
- [ ] 不违背依赖方向铁律（DEVELOPMENT §3.2）？
- [ ] 边界/异常情况已处理？
- [ ] （代码）typecheck + lint + test 通过？

评审产出格式：
```yaml
role: R9-qa   # 或 R2-architect
reviewing: <被评审任务的 id/角色>
verdict: pass | changes-requested
findings:
  - severity: blocker | minor
    detail: <问题>
    suggestion: <建议>
```

---

## 冲突仲裁

两评审者意见冲突时（如 R9 说 pass、R2 说 fail），由 **R2 架构师**做最终裁决，裁决依据写进 ADR 或 MEMORY 决策日志。

---

## 跳过规则

- **文档/配置小改**（typo、注释）：可单评审（R2 或任一相关角色）
- **紧急 hotfix**：可先合，但 24h 内补评审
- **纯格式化（Prettier）**：免评审
