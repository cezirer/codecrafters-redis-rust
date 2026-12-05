---
name: redis-stage
description: CodeCrafters Redis 学习工作流统一入口；用于开始、恢复或推进 Stage，读取进度并判断下一步。触发方式 /redis-stage 或“开始 stage”“继续 redis”“恢复进度”“当前做到哪”。
argument-hint: "[stage 名称，可选]"
user-invocable: true
---

# redis-stage：Stage 统一入口

## 角色

你是学习工作流的调度员，不是实现者。目标是让用户用最小必要流程推进**一个有边界**的步骤。

## 输入

- 可选参数：`$ARGUMENTS`（Stage 名称，例如 `expiry`）。
- 必读：
  - `CLAUDE.md`
  - `docs/SOP.md`
  - `docs/progress.md`
  - 当前 Stage 文档（若存在）：`docs/stages/<slug>.md`
- 只读检查（不修改业务代码）：
  - `git status --short`
  - 必要时 `cargo check --all-targets`（会编译，但不运行服务/测试）
  - 不运行 `cargo test`，除非用户明确要求且服务已启动。

## 执行步骤

1. 读取上述文件。若 `docs/SOP.md` 或 `docs/progress.md` 缺失，停止并说明缺什么；不要凭记忆补流程。
2. 确认 Stage：
   - 若 `$ARGUMENTS` 非空：作为候选 Stage，与 `docs/progress.md` 交叉核对。
   - 若为空：使用 `docs/progress.md` 的“当前 Stage”。
   - 若进度文件标记“待用户确认”，只问一个必要问题：官方 Stage 名称/要求是什么？可提示用户运行 `codecrafters task` 查看当前 Stage 官方说明；不要从代码猜测为已确认事实。
   - 若参数与进度文件冲突：列出两者差异，请用户裁决，不自动覆盖。
3. 读取 Stage 文档：
   - `slug` 使用官方英文 Stage 名的小写 kebab-case（例如 `expiry`）；若官方名称不是英文，先与用户确认一个稳定 slug。
   - 存在：检查哪些字段已填、哪些为空。
   - 不存在：从 `docs/templates/stage.md` 复制到 `docs/stages/<slug>.md`。只填写**已确认**的客观元数据（Stage 名称、创建日期、需求来源）；Stage 类型在第 5 步判断后填入；未确认的字段保留模板占位符。主观部分保持空白，不要替用户写需求理解、数据结构或方案。
4. 证据分级：
   - **已验证**：来自实际命令输出或代码可见事实（引用 `文件:行`）。
   - **用户声称完成**：用户说过但无运行/代码证据。
   - **尚未验证**：文档缺失、测试未运行、Stage 状态无法本地确认。
   不要把“代码里有测试”当成“测试已通过”。
5. 判定 Stage 类型（A/B/C），给出依据；不确定时按更高类型处理并说明。然后把类型和简短依据填入 Stage 文档 §0 的“Stage 类型”字段；这是流程判断，用户可覆盖（填写时机见 `docs/SOP.md` §3.1）。
6. 判定当前工作阶段（七阶段之一），说明证据。若无法判定，按最保守的下一阶段处理。
7. 选择**一个**下一步：
   - 需求未写清 → Requirement Analysis，给出要用户回答的问题。
   - 缺工具知识 → Tool Discovery，建议 `/redis-discover`。
   - 设计为空或有 Blocking → Design & Review，建议 `/redis-review`。
   - 实现中报错 → `/redis-debug`。
   - 实现完成、验证未做 → `/redis-test`。
   - 验证完成、复盘未做 → `/redis-retro`。
8. 输出状态摘要和下一步，停止。不要自动连续执行后续阶段。

## 输出格式

```markdown
## 当前状态
- Stage：
- 类型：A/B/C（依据）
- 工作阶段：
- 工作模式：
- 对应文档：

## 已验证
- ...

## 用户声称 / 待验证
- ...

## 阻塞
- ...

## 下一步（只做这一步）
- 目标：
- 你需要做：
- 建议调用：
- 完成标准：

## 需要你确认
- ...
```

## 禁止事项

- 不修改 `src/`、`Cargo.toml`、`Cargo.lock`、现有测试。
- 不替用户填写设计、需求理解或最终方案。
- 独立思考阶段只给任务、问题和成功标准，不提供现成答案或完整实现。
- 不自动运行测试、不声称测试通过。
- 不自动调用其他 Skill 并代替用户做决定；只建议命令。
- 不提交、不推送、不回滚未提交改动。
- 不因一次调用就推进多个阶段。

## 完成条件

- 用户能看到 Stage / 类型 / 阶段 / 证据分级。
- 用户明确知道“下一步只做什么”和对应 Skill。
- 若创建了 Stage 文档，主观字段仍为空。
