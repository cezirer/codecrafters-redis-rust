# 项目进度

> 最后更新：2026-12-05
> 维护规则：只写能从仓库或实际运行确认的事实；“用户声称完成”和“尚未验证”必须分开。
> 恢复入口：`/redis-stage`

## 当前状态

- **当前 Stage**：Create a list（`#mh6`，RPUSH；由 2026-12-05 `codecrafters task -raw` 确认）
- **Stage 类型**：待判定（新增 list 数据结构，倾向 B；进入 Stage 后用 `/redis-stage` 判定）
- **当前工作阶段**：Tokio 全面 async 重构设计（用户选定）；RPUSH Stage 延后
- **当前工作模式**：学习模式（默认）；流程默认轻量模式（`docs/SOP.md` §3.2）
- **对应 Stage 文档**：`docs/stages/expiry.md`（已收尾）；新 Stage 文档待创建

## 已确认完成（仓库可见）

- 命令分发框架：`CmdRegistry` + `Cmd` trait，注册 `ping` / `echo` / `set` / `get`（`src/main.rs`、`src/rediz_cmd/mod.rs`）。
- 基础命令处理器：PING、ECHO、SET、GET；SET 支持 `PX`/`EX`（大小写不敏感，非法/0/负数/溢出返回错误），GET 支持惰性过期删除（`src/rediz_cmd/*.rs`）。
- 网络层：`std::net::TcpListener` + 每连接 `std::thread`；共享状态用 `Arc` + `RwLock`（`src/main.rs`、`src/db.rs`）。
- 内存存储：`HashMap<String, ...>` 放在 `RwLock` 后（`src/db.rs`）。
- 历史测试已从 `src/main.rs` 移入 `tests/legacy.rs`，原样保留、不作为验收标准；新增 `tests/expiry.rs`（15 个集成测试，需先启动服务）。
- 依赖：`anyhow`、`bytes`、`thiserror`、`tokio`（full）、`resp`；其中 `tokio` / `anyhow` / `thiserror` / `bytes` 当前未被业务代码实际使用（以源码为准）。

## 尚未验证

- CodeCrafters 其它 Stage 的完成状态：无法从本地仓库确认；Expiry 的 `codecrafters test` 为用户报告通过（未留存输出）。
- 非 UTF-8 value 的无损往返：未实现（`from_utf8_lossy` 有损）。
- 后台主动过期清理：未实现，过期 key 只在 GET 访问时删除。
- 并发正确性：`tests/expiry.rs` 的 8 线程用例为概率性验证，通过一次不等于并发绝对正确。
- 本地 `rustc 1.90.0`，`codecrafters.yml` 使用 `rust-1.95`；官方 tester 已通过，但本地与远端差异未逐项验证。

## 当前阻塞

- 无已知编译或运行阻塞；`cargo check --all-targets` 通过。
- 工作区有未提交改动：`src/main.rs`、`src/rediz_cmd/get.rs`、`src/rediz_cmd/set.rs`，以及未跟踪的 `tests/`。**不得回滚或覆盖。**

## 下一步建议（只选一个）

1. 确定 Tokio 全面 async 的三个方案：RESP 解码、`Cmd` trait async 化、共享状态锁。
2. 先在 `experiments/` 验证 async RESP 解码（最大未知），再改 `src/`。
3. 用 `tests/expiry.rs` + `tests/legacy.rs` 做回归；RPUSH Stage 延后。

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
| 2026-12-05 | 测试迁移 | `src/main.rs` 测试移入 `tests/legacy.rs`；新增 `tests/expiry.rs`（15 个用例）；`cargo check --all-targets` 通过 |
| 2026-12-05 | `cargo test --test expiry` | 用户报告 15/15 通过；此前 Agent 运行暴露 PX 0、unwrap panic、缺 CRLF 三个问题，均已修复 |
| 2026-12-05 | `codecrafters test` | 用户报告通过（未留存输出） |
| 2026-12-05 | `codecrafters task -raw` | 当前 Stage：`Create a list (#mh6)`，RPUSH；返回元素数量，本 Stage 只需单元素 |
| 2026-12-05 | Expiry 复盘 | 用户自评：已理解 `Option<Instant>`、RESP bulk；待深入 `unwrap` panic、`RwLock` 写锁重入死锁 |
| 2026-12-05 | 架构决策 | 用户选择全面 async 改造（Tokio）；RPUSH Stage 延后 |
