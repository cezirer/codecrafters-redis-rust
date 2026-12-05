---
name: redis-retro
description: >-
  复盘与知识沉淀；核对本 Stage 实际代码、设计与测试证据，总结 Rust 知识与决策，并在用户确认后更新共享笔记与进度。
  当用户说“总结这个 stage”、“复盘”、“我学到了什么”或调用 /redis-retro 时使用。
---

# redis-retro（Antigravity 适配入口）

## 定位与共享协议

本 Skill 是 [`.claude/skills/redis-retro/SKILL.md`](../../../.claude/skills/redis-retro/SKILL.md) 的 Antigravity 适配层。
执行前请读取上述原始 Skill、[`docs/SOP.md`](../../../docs/SOP.md) §4.7、[`docs/progress.md`](../../../docs/progress.md)、[`docs/learning-notes.md`](../../../docs/learning-notes.md) 与当前 Stage 文档，严格遵循证据核对、知识状态自评及禁止事项。

## Antigravity 平台适配说明

1. **参数传递**：原 Skill 中的 `$ARGUMENTS` 对应用户指定的要复盘的 Stage 名称（未提供时读取 `docs/progress.md` 的当前 Stage）。
2. **禁止推断已掌握**：仅凭代码或 commit 中出现过某 Rust API，不得判定用户“已理解”；必须先请用户自评确认。
3. **共享状态写入保护**：在用户明确确认后，才可更新 `docs/learning-notes.md`、`docs/progress.md` 与 `docs/stages/<slug>.md` §7；写入前先检查 `git status --short` 并重新读取目标文件，防止覆盖 Claude Code 或用户的最新修改。不创建第二套进度或笔记文件。
