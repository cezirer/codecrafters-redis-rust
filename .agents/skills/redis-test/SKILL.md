---
name: redis-test
description: >-
  测试与反例验证；根据 Stage 需求和不变量设计边界、集成与并发测试，先预测再运行并只记录真实输出。
  当用户请求“补测试”、“验证功能”、“分析测试失败”或调用 /redis-test 时使用。
---

# redis-test（Antigravity 适配入口）

## 定位与共享协议

本 Skill 是 [`.claude/skills/redis-test/SKILL.md`](../../../.claude/skills/redis-test/SKILL.md) 的 Antigravity 适配层。
执行前请读取上述原始 Skill、[`docs/SOP.md`](../../../docs/SOP.md) §4.6 与当前 Stage 文档，严格遵循“先预测后运行”、高价值测试矩阵、真实输出记录与禁止事项。

## Antigravity 平台适配说明

1. **参数传递**：原 Skill 中的 `$ARGUMENTS` 对应用户指定的测试范围或目标命令（可选）。
2. **授权与只读边界**：先提出测试清单并等待用户授权后再新增测试代码；严禁修改 `src/` 中的业务实现以凑测试通过，也不以 `src/main.rs` 的历史测试作为需求或验收依据（忽略废弃文件 `.claude/skills/codecrafters-test.md`）。
3. **运行与真实性**：运行本地测试前必须确认服务启动状态（`127.0.0.1:6379`）；只记录本次实际执行命令与观测输出，未运行测试明确标注“未运行”。写入任何测试文件前需检查 `git status --short` 并重读目标文件。
