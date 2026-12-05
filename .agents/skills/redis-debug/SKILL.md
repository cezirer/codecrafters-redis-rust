---
name: redis-debug
description: >-
  Rust 教学式排错；按 L1-L4 逐级解释编译错误、Borrow Checker、Ownership、Lifetime 与运行时问题。
  当用户粘贴报错、要求解释错误位置/原因或调用 /redis-debug 时使用。
---

# redis-debug（Antigravity 适配入口）

## 定位与共享协议

本 Skill 是 [`.claude/skills/redis-debug/SKILL.md`](../../../.claude/skills/redis-debug/SKILL.md) 的 Antigravity 适配层。
执行前请读取上述原始 Skill 与 [`docs/SOP.md`](../../../docs/SOP.md) §8，严格遵循 L1–L4 分级辅助原则、输出格式、WIP 保护与禁止事项。

## Antigravity 平台适配说明

1. **参数传递**：原 Skill 中的 `$ARGUMENTS` 对应用户在消息中提供的错误摘要、报错原文或 `文件:行`。
2. **默认级别与修改权限**：默认只提供 L1（位置与编译器原因）或 L2（原理、Python 类比与修改方向），严禁未经授权直接跳到 L4 修改 `src/`。
3. **L4 局部 Patch 前置检查**：即使用户明确授权 L4 局部修改，写入前也必须先检查 `git status --short` 并重新读取目标文件，确认工作区无并发编辑冲突，且不得回滚未提交的 WIP 改动。
