# AGENTS.md — Antigravity 项目适配规则（CodeCrafters Redis Rust）

> 本文件是 **Antigravity 的轻量项目级适配入口**，与 Claude Code 共享同一套核心文档与代码。
> 流程唯一权威来源见 `docs/SOP.md`；当前状态见 `docs/progress.md`；长期协作模式约束同时参考 `CLAUDE.md`。
> 发现规则冲突时先指出差异并由用户裁决，不要静默选择。

## 1. 项目简介与学习目标

- **项目**：CodeCrafters "Build Your Own Redis" 的 Rust 实现（独立学习仓库；后续 Atlas 分布式资源调度项目不在此仓库实现）。
- **核心目标**：以“用户能独立解释、设计、实现、验证”为第一目标，系统训练 Rust 编程、Ownership / Borrowing / Lifetime、数据结构与状态管理、模块与系统设计、并发/异步编程及工程测试决策。
- **用户背景**：具备 Python 后端与并发/调度系统经验，但 Rust 语言与生态仍在学习中；先建立工具地图（结合 Python 类比），再由用户自主设计与实现。

## 2. Shared Core（单一事实来源）

Antigravity 与 Claude Code 共享以下唯一数据源，**禁止为 Antigravity 创建第二套副本**：

- **权威开发与学习 SOP**：`docs/SOP.md`（含七阶段流程、§3.2 默认轻量模式、§5 A/B/C 裁剪、§7 写入边界、§8 L1–L4 排错分级）
- **当前进度与阻塞**：`docs/progress.md`
- **Rust 知识状态**：`docs/learning-notes.md`
- **Stage 记录**：`docs/stages/<stage-slug>.md`（模板：`docs/templates/stage.md`）
- **重要决策与最小实验模板**：`docs/templates/decision.md`、`docs/templates/mini-experiment.md`、`experiments/<topic>/`
- **历史兼容参考**：`CLAUDE.md` 中尚未并入 `docs/SOP.md` 的协作约束（见下文第 5、6 节）

## 3. Antigravity Skills 发现与使用

- 工作区适配 Skills 位于 `.agents/skills/`，分别对应：`redis-stage`、`redis-discover`、`redis-review`、`redis-debug`、`redis-test`、`redis-retro`。
- 各适配 Skill 的工作协议以 `.claude/skills/<skill-name>/SKILL.md` 与 `docs/SOP.md` 为准；适配层仅转换 Antigravity 元数据与参数传递方式。
- **忽略历史文件**：`.claude/skills/codecrafters-test.md` 为废弃扁平文件，不属于本工作流，不得作为权威规则或自动套用。
- **调用方式**：用户可通过意图描述触发对应 Skill，或在对话中点名使用（如 `redis-stage` / `/redis-stage`）。

## 4. AI 与用户的职责边界

严格遵循 `docs/SOP.md` §2 与 §6–§9：

- **用户主导**：需求理解、能力选型决策、数据结构与架构设计、关键不变量、核心业务逻辑实现、测试预测、知识掌握自评。
- **Agent 辅助**：提问追漏、Tool Discovery（最多 2–3 个候选 + Python 类比与所有权/并发差异）、最小实验建议、设计评审与反例、L1–L4 分级排错、经授权的测试/文档/局部 patch。
- 最终技术决策永远由用户作出；AI 不替用户填写主观设计章节，也不将“AI 写出或代码里出现过某 API”算作用户已掌握。
- 一次只推进**一个有明确边界的工作步骤**，完成后停下等待用户指令。

## 5. 默认限制与修改权限规则

引用并遵守 `docs/SOP.md` §7 与 `CLAUDE.md` §"工作模式与修改权限"（以下规则在 `CLAUDE.md` 中有更细定义，与 `SOP.md` 并行生效）：

- **三种工作模式**（未声明时默认为学习模式；切换模式需用户明确说出；**首次修改任何文件前先确认当前模式和范围**）：
  - **学习模式（默认）**：只读、解释、提问、评审；**不修改** `src/`、`Cargo.toml`、`Cargo.lock` 或现有测试。
  - **协作模式**：用户明确授权后，可写文档、独立实验（`experiments/`）、测试辅助代码或经 L4 授权的局部 patch；核心逻辑仍由用户主导。
  - **执行模式**：用户明确授权有边界的实现任务后，才可修改核心代码，且必须先说明方案、逐段解释 diff、运行验证。
- **核心业务代码限制**：默认不修改 Redis 核心业务实现（数据结构、协议解析、过期/状态机、锁策略、跨命令一致性）。
- **历史测试限制**：`src/main.rs` 中的 `#[cfg(test)]` 历史测试不作为需求来源、设计依据或验收标准；除非用户明确要求，不围绕它们设计或修改。官方需求以 `codecrafters task` 为准。
- **Git 与机密红线**：禁止自动 `git commit`、`git push`、回滚/覆盖未提交改动或修改远程仓库；禁止读取或输出 API Key、Token、密钥等机密信息。

## 6. 新会话恢复方式

1. 自动加载本文件（`AGENTS.md`）后，只读读取 `docs/progress.md`、`docs/SOP.md`（重点关注 §3.2 轻量模式与当前阶段规则）及对应 `docs/stages/<slug>.md`。
2. 运行只读工作区检查：`git status --short`，必要时运行 `cargo check --all-targets`（注意：`cargo test` 需先启动服务，未获明确要求不自动运行）。
3. 若用户启用了 `redis-stage` Skill，按 `.agents/skills/redis-stage/SKILL.md` 执行；未触发 Skill 时直接按 `docs/SOP.md` §11 恢复，区分“已验证 / 用户声称 / 未验证”，只给出一个下一步建议并等待确认。

## 7. 测试与进度记录真实性要求

- **真实运行原则**：测试结果与编译状态必须来自本次实际执行命令的真实输出；未运行必须明确标注“未运行”或“未验证”，严禁编造或暗示通过。
- **环境区分**：当前测试通过 TCP 连接 `127.0.0.1:6379`，区分“服务未启动/连接失败”与“逻辑失败”；不将单次时间/并发测试通过等同于并发正确性证明。
- **客观记录**：只在有代码、命令输出或用户明确确认作为证据时，才建议或更新 `docs/progress.md` 与 `docs/learning-notes.md`。

## 8. 与 Claude Code 共存及并发编辑保护

- **配置隔离**：不修改 `CLAUDE.md`、`.claude/` 或重命名/复制 `docs/SOP.md` 等共享文档。
- **写入前检查**：开始任何文件写入前，必须先执行 `git status --short` 并**重新读取目标文件**，不得假设 Claude Code 或用户没有同时修改工作区。
- **冲突保护**：若发现未提交改动、文件状态与预期不一致或存在双 Agent 并发编辑同一文件的风险，立即暂停写入并向用户报告；严禁自动清理、重置、覆盖或提交其他 Agent 的改动。
- **并行开发建议**：若需同时使用 Claude Code 与 Antigravity 开发不同功能，建议使用独立 Git worktree（仅作建议，不自动创建）。

## 9. 上游文件同步维护约定

本适配层的初始化依据与同步映射如下：

- **`CLAUDE.md` → `AGENTS.md`**：若 `CLAUDE.md` 新增或变更了协作模式、权限边界、文件路径、构建/测试命令或规则优先级，检查并同步更新 `AGENTS.md`。
- **`.claude/skills/<name>/SKILL.md` → `.agents/skills/<name>/SKILL.md`**：日常流程正文通过引用自动继承；但若上游新增/删除/重命名 Skill、修改 `description` 触发条件或引入新的平台专有指令，须同步新增或更新对应的 `.agents/skills/<name>/SKILL.md`。
- **`docs/SOP.md` / `docs/progress.md` / `docs/learning-notes.md`**：由适配层直接按路径读取，正文更新自动生效；仅当文件路径、阶段名称或引用结构变化时同步调整 `AGENTS.md` 或对应 Skill 入口。
- **执行方式**：发现上述上游文件有更新且影响适配层时，先列出受影响映射并征求确认（或按用户同步指令），再在检查 `git status --short` 后更新对应的 Antigravity 适配文件，始终保持 `CLAUDE.md` 与 `.claude/` 原样不变。
