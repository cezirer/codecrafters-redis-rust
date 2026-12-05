# 学习笔记

> 状态含义：**已理解** = 能脱离资料解释并独立使用；**练习中** = 用过但需查资料或仍需提示；**待深入** = 只见过或只知道名字。
> 初始状态为“待用户确认”，因为代码中出现 API 不等于你已掌握。更新由 `/redis-retro` 在你确认后进行。
> 最后更新：2026-11-12

## 1. Rust 基础类型和集合

- **当前接触点**：`String`、`Vec<u8>`、`Vec<Value>`、`HashMap`、`Box<dyn Trait>`、`Option`、`Result`。
- **仓库证据**：`src/db.rs` 的 `HashMap`；`src/main.rs` 的 `CmdRegistry`；命令模块的 `Vec<Value>`。
- **状态**：待用户确认（代码已使用，不代表已掌握）。
- **我的理解 / 疑问**：
  - （待填写）

## 2. Ownership / Borrowing / Lifetime

- **当前接触点**：`clone()`、`into_bytes()`、`&Db`、`&mut TcpStream`、`Arc::clone`、`Context<'a>`、闭包 `move`、`Box<dyn Cmd + Send + Sync>`。
- **仓库证据**：`src/context.rs` 的 `Context<'a>`；`src/main.rs` 的线程闭包与 `Arc`；`src/rediz_cmd/*.rs` 的参数借用。
- **状态**：待用户确认。
- **我的理解 / 疑问**：
  - 例如：为什么 `argv[0].clone()`？`&Db` 与 `Arc<Db>` 的区别？——待你补充。

## 3. 错误处理

- **当前接触点**：`Result<(), std::io::Error>`、`?`、`unwrap()` / `expect()`、测试中的断言；`Cargo.toml` 有 `anyhow` / `thiserror`，但业务代码未使用。
- **仓库证据**：`Cmd::execute` 返回 `Result`；`main.rs` 中 `unwrap` / `expect`；`set/get` 的 `write_all`。
- **状态**：待用户确认。
- **我的理解 / 疑问**：
  - （待填写）

## 4. 时间与状态管理

- **当前接触点**：`std::time::Instant`、`expires_at`（工作区 WIP）、测试中的 `SystemTime` / `Duration` / `sleep`。
- **仓库证据**：`src/db.rs`（未提交）新增 `DbValue.expires_at`；`src/main.rs` 历史测试中的 PX 用例（仅记录代码暴露，不作为需求依据）。
- **状态**：待用户确认（WIP，尚未可编译）。
- **我的理解 / 疑问**：
  - 绝对时刻 vs 剩余时长；时钟单调性；过期检查时机——待你设计。

## 5. 异步编程与 Tokio

- **当前接触点**：`Cargo.toml` 声明 `tokio`（full），但业务代码使用 `std::thread` + `std::net`，没有 `async` / `await`。
- **仓库证据**：`src/main.rs` 的 `TcpListener` / `thread`；源码中无 `tokio::` 使用。
- **状态**：待深入（依赖存在，尚未实际使用）。
- **我的理解 / 疑问**：
  - （待填写）

## 6. 共享状态与并发

- **当前接触点**：`Arc`、`RwLock`、读/写 guard、`thread::spawn`、每连接一线程。
- **仓库证据**：`src/main.rs` 的 `Arc::clone`；`src/db.rs` 的 `RwLock<HashMap<...>>`；`set.rs` 的写 guard。
- **状态**：待用户确认。
- **我的理解 / 疑问**：
  - 锁的持有范围、读写锁竞争、panic 中毒、跨命令原子性——待你补充。

## 7. 网络协议与 I/O

- **当前接触点**：`TcpListener`、`TcpStream`、`BufReader`、`resp::Decoder`、`Value`、`encode`、RESP 数组/批量字符串。
- **仓库证据**：`src/main.rs` 的解码循环；各命令的 `write_all`；测试 helper 的 `encode`。
- **状态**：待用户确认。
- **我的理解 / 疑问**：
  - （待填写）

## 8. 测试与调试

- **当前接触点**：`#[cfg(test)]`、TCP 集成式测试、`cargo test` 需外部服务、时间测试、共享 key 风险（均为历史测试代码中的现象，仅作阅读记录，不作为验收依据）。
- **仓库证据**：`src/main.rs` 的 tests 模块（历史文件，不作为需求/验收依据）；测试连接 `127.0.0.1:6379`；PX 测试使用 `unique_key`。
- **状态**：待用户确认。
- **我的理解 / 疑问**：
  - 例如：为什么 `cargo test` 需要先 `cargo run`？固定 key 在并行测试中有什么风险？——待你补充。

## 下一步最值得补的 1–2 个知识点

- （由 `/redis-retro` 在 Stage 完成后填写；当前不预设答案。）
