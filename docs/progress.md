# 项目进度

> 最后更新：2026-12-05
> 维护规则：只写能从仓库或实际运行确认的事实；“用户声称完成”和“尚未验证”必须分开。
> 恢复入口：`/redis-stage`

## 当前状态

- **当前 Stage**：Expiry（用户已在 Stage 文档确认名称与来源：https://app.codecrafters.io/courses/redis/stages/yz1；CodeCrafters 后台完成状态仍待确认）
- **Stage 类型**：B（由 `/redis-stage` 判断；用户可覆盖）
- **当前工作阶段**：Implementation（set.rs 参数解析收尾中；get.rs 过期分支待重写）
- **当前工作模式**：学习模式（默认）；流程默认轻量模式（`docs/SOP.md` §3.2）
- **对应 Stage 文档**：`docs/stages/expiry.md`（§1、§3、§5 已有；§4/§6/§7 按轻量模式不前置）

## 已确认完成（仓库可见）

- 命令分发框架：`CmdRegistry` + `Cmd` trait，注册 `ping` / `echo` / `set` / `get`（`src/main.rs`、`src/rediz_cmd/mod.rs`）。
- 基础命令处理器文件存在：PING、ECHO、SET（基础 key/value）、GET（基础读取）（`src/rediz_cmd/*.rs`）；当前工作区的 SET/GET 因 `DbValue` 迁移未完成，不保证可运行。
- 网络层：`std::net::TcpListener` + 每连接 `std::thread`；共享状态用 `Arc` + `RwLock`（`src/main.rs`、`src/db.rs`）。
- 内存存储：`HashMap<String, ...>` 放在 `RwLock` 后（`src/db.rs`）。
- `src/main.rs` 中有一组历史测试代码；它不是本工作流的需求来源或验收标准，本 Stage 不依赖它，也不会修改它。
- 依赖：`anyhow`、`bytes`、`thiserror`、`tokio`（full）、`resp`；其中 `tokio` / `anyhow` / `thiserror` / `bytes` 当前未被业务代码实际使用（以源码为准）。

## 尚未验证

- CodeCrafters 各 Stage 是否通过：无法从本地 git 历史或仓库文件确认；提交信息均为 `codecrafters submit [skip ci]`。
- 官方 tester 是否通过：尚未运行；现有历史测试不作为验收依据。
- Expiry 行为是否存在：服务端 `set.rs` 尚无 PX 解析；`main.rs` 中涉及 PX 的历史测试只说明代码里出现过相关字段，不作为需求或已实现证据；官方要求以 `codecrafters task` 为准。
- EX/PX 数值边界（负数、0、超大值）官方未说明；当前暂按 `u64` 解析，最终行为待用户确认。
- 本地 `rustc 1.90.0`，而 `codecrafters.yml` 使用 `rust-1.95`；本地验证结果不保证与远端完全一致（差异未验证）。

## 当前阻塞

- `cargo check --all-targets` 失败（1 个 `E0308`）：`src/rediz_cmd/set.rs:30`，`guard.insert(...)` 期望 `DbValue`，收到 `Vec<u8>`；set.rs 的 PX/EX 分支尚未完成（`duration` 未定义）。
- `src/rediz_cmd/get.rs` 过期分支逻辑写反且不完整（过期时返回值、未过期时不响应；读代码所见，未运行验证）。
- 工作区有未提交改动：`src/db.rs`、`src/rediz_cmd/get.rs`、`src/rediz_cmd/set.rs`。**不得回滚或覆盖。**

## 下一步建议（只选一个）

1. 完成 `src/rediz_cmd/set.rs`：2/4 参数分支 + PX/EX 解析 + 写入 `DbValue`；跑 `cargo check`。
2. 通过后重写 `get.rs` 过期分支（读锁判断 → 放锁 → 写锁重检 → 删除/返回），再验证。
3. 测试通过后一次性补 Stage 文档 §6 与 §7；不前置。

## 证据与检查记录

| 日期 | 检查 | 结果 |
|------|------|------|
| 2026-11-12 | `cargo check --all-targets` | 失败：2 个 `E0308`；bin 4 个警告、test 5 个警告 |
| 2026-11-12 | `git status --short` | `M .DS_Store`、`M src/db.rs`、`M src/rediz_cmd/set.rs` |
| 2026-11-12 | 目录检查 | 无 `tests/`；`src/main.rs` 内有历史测试代码（不作为验收依据）；初始化前无 `CLAUDE.md` / `docs`；存在旧扁平 `.claude/skills/codecrafters-test.md` |
| 2026-11-12 | `rustc experiments/arc-rwlock/main.rs -o /tmp/arc-rwlock && /tmp/arc-rwlock` | `Some("v")`；`move` / `Rc` / 无 `RwLock` 变体均按预期编译失败 |
| 2026-11-14 | `rustc experiments/instant-expiry/main.rs -o /tmp/instant-expiry && /tmp/instant-expiry` | `before: false`、`none: false`、`after: true`；`is_some_and` 在 `None` 上返回 `false`，不是 `None` |
| 2026-12-05 | `cargo check --all-targets` | 失败：1 个 `E0308`（`set.rs:30`）；`get.rs` 过期分支逻辑写反（读代码所见） |
| 2026-12-05 | 流程变更 | 用户确认：以后 Stage 默认轻量模式（`docs/SOP.md` §3.2），时间优先放在编码 |
