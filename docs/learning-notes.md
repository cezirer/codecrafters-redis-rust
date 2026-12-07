# 学习笔记

> 状态含义：**已理解** = 能脱离资料解释并独立使用；**练习中** = 用过但需查资料或仍需提示；**待深入** = 只见过或只知道名字。
> 初始状态为“待用户确认”，因为代码中出现 API 不等于你已掌握。更新由 `/redis-retro` 在你确认后进行。
> 最后更新：2026-12-06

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
  - `TcpStream` 有唯一所有者：move 进 `thread::spawn` 后主线程不能再用；`read` / `write_all` 需要 `&mut self`；`try_clone()` 复制的是同一连接的 fd 句柄（类似 `dup`），不是第二条连接。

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

- **当前接触点**：`Cargo.toml` 声明 `tokio`（full），但业务代码使用 `std::thread` + `std::net`，没有 `async` / `await`；已讨论 `tokio::net::TcpListener` / `TcpStream`、`tokio::spawn`、`tokio::sync::RwLock` 的概念。
- **仓库证据**：`src/main.rs` 的 `TcpListener` / `thread`；源码中无 `tokio::` 使用。
- **状态**：待深入（依赖存在，尚未实际使用）。
- **我的理解 / 疑问**：
  - `tokio::net::TcpListener` / `TcpStream` 是异步版本：`accept().await`，读写用 `AsyncReadExt` / `AsyncWriteExt` 的 `.read().await` / `.write_all().await`；没有同步版的 `incoming()`。
  - `tokio::spawn` 的 future 必须 `Send + 'static`；`std::sync::RwLock` 的 guard 不是 `Send`，不能跨 `.await` 持有。
  - `resp::Decoder` 只接受同步 `std::io::Read`；tokio 的 `TcpStream` 只实现 `AsyncRead` / `AsyncWrite`，所以异步解码需要重写（自写缓冲解码器，或引入异步 codec 依赖）。
  - `async fn` in trait 不能直接用于 `Box<dyn Cmd>`（非 dyn 兼容）；需要 `async-trait`、手写 boxed future 或改为 enum 分发。

## 6. 共享状态与并发

- **当前接触点**：`Arc`、`RwLock`、读/写 guard、`thread::spawn`、每连接一线程。
- **仓库证据**：`src/main.rs` 的 `Arc::clone`；`src/db.rs` 的 `RwLock<HashMap<...>>`；`set.rs` 的写 guard。
- **状态**：待用户确认。
- **我的理解 / 疑问**：
  - 锁的持有范围、读写锁竞争、panic 中毒、跨命令原子性——待你补充。

## 7. 网络协议与 I/O

- **当前接触点**：`TcpListener`、`TcpStream`、`accept`、`connect`、`fd`、backlog、`BufReader`、`resp::Decoder`、`Value`、`encode`、RESP 数组/批量字符串。
- **仓库证据**：`src/main.rs` 的解码循环；各命令的 `write_all`；测试 helper 的 `encode`；`experiments/echo-thread/main.rs` 与 `experiments/tcp-basics/`。
- **状态**：待用户确认（概念已梳理，实验进行中）。
- **我的理解 / 疑问**：
  - `TcpListener`：`bind` 后得到的**监听 socket**，占住地址/端口，本身不传数据；`accept()` 从内核 accept 队列取出一条已建立的连接。
  - `TcpStream`：一条已建立 TCP 连接**本端**的句柄。两端各有一个自己的 stream：服务端来自 `accept()`，客户端来自 `connect()`；不是共享同一个对象。
  - 连接与 accept 的顺序：客户端 `connect()` 完成三次握手时，内核已建立连接并放入 listener 的 accept 队列；服务端稍后 `accept()` 才把连接取走。accept 之前到达的数据缓存在内核缓冲；backlog 队列有上限，满了之后新连接可能被拒绝或超时。
  - fd（file descriptor）：进程内的小整数句柄，指向内核中的 socket。`accept()` 返回时，内核为本进程创建一个新 fd；Rust 把它包装成 `TcpStream`。fd 是进程本地的，两端 fd 可能相同也互不相关；OS 配对的是两端 **socket**（TCP 连接），不是 fd。
  - 生命周期：drop `TcpStream` 关闭该连接；drop `TcpListener` 只停止接受新连接，已建立的 stream 不受影响；`try_clone()` 复制 fd（类似 `dup`），两个句柄指向同一条连接。
  - 跨语言互通：TCP 只传字节；C 的 `nc`、Python 的 `socket`、Rust 的 `TcpStream` 可以互连。需要一致的是地址、线协议（如 RESP）、文本编码和消息边界，而不是编程语言。
  - Rust 细节：`read` / `write_all` 需要 `&mut self`；`read` 返回 `0` 表示对端关闭（EOF）；TCP 没有消息边界，一次 `read` 可能只读到半条命令，需要缓冲/分帧。
  - Python 类比：`accept()` 返回的 `conn` ≈ 服务端 `TcpStream`；客户端 `socket.connect()` ≈ `TcpStream::connect`；`sock.fileno()` ≈ fd；`sock.dup()` ≈ `try_clone()`。
  - 应用场景：服务器每接受一个客户端就得到一条 stream（Redis、HTTP、聊天、游戏、代理等）；客户端不需要 listener，直接 `connect()`。
  - macOS 的 `nc` 语法是 `nc host port`（如 `nc 127.0.0.1 6381`），不是 `host:port`。
  - 待验证：先 connect、延迟 accept，观察数据在内核缓冲；用 Python 客户端连 Rust echo 服务。

### 7.1 `accept` 与循环结构（2026-12-06）

- `accept` 本身没有 Rust 生命周期参数，它返回拥有所有权的 `(TcpStream, SocketAddr)`，并阻塞到 accept 队列里有已建立的连接。
- 服务端 `TcpStream` 的生命周期 = 绑定它的块；离开作用域 drop 就关闭这条连接。`TcpListener` 可以反复 `accept`，每次得到一条独立的新连接。
- `accept` 可以放在 loop 里，但那个 loop 是“接受连接的外层 loop”；如果要在**同一条连接**上循环读写，`accept` 必须放在读循环**外面**，两个循环的职责不能混在同一个 `loop` 里。
- 结构 A（单连接多消息）：`accept` 一次 → 内层 `loop` 读写 → `Ok(0)` break 退出读循环。
- 结构 B（多连接顺序处理）：外层 `loop` accept → 内层 `loop` 读写；`Ok(0)` 只 break 内层，`stream` drop 后回到外层 accept 下一条。
- 结构 C（多客户端并发）：外层 `loop` accept → `thread::spawn` / `tokio::spawn` 把 stream move 进任务。
- 常见错误：`accept` 和 `read` 写在同一个 loop → 每轮 accept 一条新连接、只读一次、stream drop 关闭连接；`Ok(0) => break` 还会退出整个服务器。
- `Ok(0)` / EOF 的触发：对端关闭连接或半关闭写方向（`shutdown(SHUT_WR)`）。`nc` 里按 Ctrl-D，Python 里 `sock.close()` / `sock.shutdown(socket.SHUT_WR)`，客户端进程被杀时 OS 也会发 FIN。客户端只是空闲不发数据不会返回 0，`read` 会一直阻塞。

## 8. 测试与调试

- **当前接触点**：`#[cfg(test)]`、TCP 集成式测试、`cargo test` 需外部服务、时间测试、共享 key 风险（均为历史测试代码中的现象，仅作阅读记录，不作为验收依据）。
- **仓库证据**：`src/main.rs` 的 tests 模块（历史文件，不作为需求/验收依据）；测试连接 `127.0.0.1:6379`；PX 测试使用 `unique_key`。
- **状态**：待用户确认。
- **我的理解 / 疑问**：
  - 例如：为什么 `cargo test` 需要先 `cargo run`？固定 key 在并行测试中有什么风险？——待你补充。

## 下一步最值得补的 1–2 个知识点

- （由 `/redis-retro` 在 Stage 完成后填写；当前不预设答案。）
