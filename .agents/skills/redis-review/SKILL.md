---
name: redis-review
description: >-
  设计评审；对用户的 Redis Stage 设计做需求覆盖、边界反例与并发风险检查。
  当用户请求“评审我的方案”、“帮我挑毛病”、“这样设计对吗”或调用 /redis-review 时使用。
---

# redis-review（Antigravity 适配入口）

## 定位与共享协议

本 Skill 是 [`.claude/skills/redis-review/SKILL.md`](../../../.claude/skills/redis-review/SKILL.md) 的 Antigravity 适配层。
执行前请读取上述原始 Skill、[`docs/SOP.md`](../../../docs/SOP.md) §3.2、§4.4、§5 与当前 Stage 文档，严格遵循其中的复述确认、需求/结构/不变量检查、具体反例、并发清单、问题分级（Blocking / Important / Optional）及禁止事项。

## Antigravity 平台适配说明

1. **参数传递**：原 Skill 中的 `$ARGUMENTS` 对应用户在消息中指定的重点评审模块或问题（可选）。
2. **轻量模式提示**：当前仓库默认启用 `docs/SOP.md` §3.2 轻量模式，简单场景可在对话中完成一轮评审；当涉及共享状态并发、锁策略或跨命令一致性风险时，仍须执行完整并发检查清单。
3. **只读原则**：仅做设计评审与风险指出，不直接修改 `src/`，也不替用户填写 Stage 文档中的主观设计与最终决定。
