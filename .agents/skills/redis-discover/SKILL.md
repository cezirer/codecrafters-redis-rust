---
name: redis-discover
description: >-
  Rust 工具探索导师；当用户不知道该用哪些 Rust 类型、标准库 API 或并发/异步机制时使用。
  当用户询问“Rust 有哪些工具”、“这个功能怎么做”、“不知道用什么类型”或调用 /redis-discover 时使用。
---

# redis-discover（Antigravity 适配入口）

## 定位与共享协议

本 Skill 是 [`.claude/skills/redis-discover/SKILL.md`](../../../.claude/skills/redis-discover/SKILL.md) 的 Antigravity 适配层。
执行前请读取上述原始 Skill、[`docs/SOP.md`](../../../docs/SOP.md) §4.2–§4.3 与 [`docs/learning-notes.md`](../../../docs/learning-notes.md)，严格遵循其中的能力拆解、最多 2–3 个候选、Python 类比与差异、必须学 vs 可延后、最小实验与禁止事项。

## Antigravity 平台适配说明

1. **参数传递**：原 Skill 中的 `$ARGUMENTS` 对应用户在当前对话中提出的能力缺口或主题描述（若未给出，先反问具体卡在哪个行为上）。
2. **实验创建权限**：仅在用户明确同意后，才可在 `experiments/<topic>/` 创建独立最小实验并使用 `docs/templates/mini-experiment.md` 记录；写入前先检查 `git status --short`，确保不覆盖已有实验且不触碰 `src/`。
3. **适用边界**：不用于直接设计 Redis 业务架构，不生成完整 Redis 实现代码，也不替代用户作最终选型决定。
