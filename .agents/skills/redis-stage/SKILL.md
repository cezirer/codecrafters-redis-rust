---
name: redis-stage
description: >-
  CodeCrafters Redis 学习工作流统一入口；用于开始、恢复或推进 Stage，读取进度并判断下一步。
  当用户说“开始 stage”、“继续 redis”、“恢复进度”、“当前做到哪”或调用 /redis-stage 时使用。
---

# redis-stage（Antigravity 适配入口）

## 定位与共享协议

本 Skill 是 [`.claude/skills/redis-stage/SKILL.md`](../../../.claude/skills/redis-stage/SKILL.md) 的 Antigravity 适配层。
执行前请读取上述原始 Skill 与 [`docs/SOP.md`](../../../docs/SOP.md)（含 §3.2 默认轻量模式），完整遵循其中的角色定位、证据分级、Stage 类型判定、输出格式、禁止事项与完成条件。

## Antigravity 平台适配说明

1. **规则上下文**：Antigravity 自动加载根目录 `AGENTS.md` 而非 `CLAUDE.md`。读取必读输入时，以 `AGENTS.md` 与 `docs/SOP.md` 为基础，并在涉及工作模式与历史文件约束时对照 `CLAUDE.md`。
2. **参数传递**：原 Skill 中的 `$ARGUMENTS` 在 Antigravity 中对应用户在当前消息中提供的可选 Stage 名称或意图参数（未提供则按空处理）。
3. **只读与并发保护**：执行只读检查（`git status --short`，必要时 `cargo check --all-targets`）时不得修改 `src/`、`Cargo.toml`、`Cargo.lock` 或现有测试；若需创建新 Stage 文档，写前先重新检查 `git status --short` 并确认目标路径不存在。
4. **下一步建议**：在推荐后续动作时，引导用户继续使用对应 Skill（`redis-discover`、`redis-review`、`redis-debug`、`redis-test`、`redis-retro`）或明确授权下一步；不自动连续推进多个阶段。
