# Mini Experiment：Arc + move + RwLock

> 用途：验证一个具体 Rust 行为，不接入 Redis 业务代码。
> 位置：`experiments/arc-rwlock/`。
> 对应流程：`docs/SOP.md` 的 Mini Experiment 阶段。

## 1. 想学习的 Rust 工具

- `std::sync::Arc`
- `move` 闭包
- `std::sync::RwLock`
- 对比：`Rc`、`Mutex`

## 2. 当前不理解的地方

- 为什么 `thread::spawn` 的闭包通常要 `move`？不加 `move` 会怎样？
- `Arc::clone` 和普通 `clone` 有什么区别？
- `Arc` 和 `Rc` 有什么区别？为什么 `Rc` 不能跨线程？
- `RwLock` 的读锁/写锁 guard 什么时候释放？
- 写线程写入后，读线程为什么能看到？

## 3. 我的预测（实验前必须填写）

1. 最终输出： Some(v)
2. 去掉 `move` 后的编译结果：编译不通过
3. 把 `Arc` 换成 `Rc` 后的编译结果：编译不通过，不能Rc不能跨线程
4. 去掉 `RwLock`、只留 `Arc<HashMap<...>>` 后，写线程能否 `insert`：不能，Arc只是饮用
5. 如果不按 `join` 的顺序启动，读线程有没有可能先看到 `None`：有可能

## 4. 最小实验内容

- 代码：本目录的 `main.rs`。
- 编译：`rustc experiments/arc-rwlock/main.rs -o /tmp/arc-rwlock`
- 运行：`/tmp/arc-rwlock`
- 说明：只验证共享 map 的写入与读取可见性；不接入 `src/`。

## 5. 实际结果

- 运行命令：`rustc experiments/arc-rwlock/main.rs -o /tmp/arc-rwlock && /tmp/arc-rwlock`
- 实际输出：`Some("v")`
- 编译变体（只在 `/tmp` 下生成临时文件，未写入仓库）：
  - 去掉 `move`：`E0373`，closure may outlive the current function，因为它借用了 `writer_db`；`thread::spawn` 要求 `'static`。
  - 把 `Arc` 换成 `Rc`：`E0277`，`Rc<...>` cannot be sent between threads safely；`Rc` 没有实现 `Send`。
  - 去掉 `RwLock`、只留 `Arc<HashMap<...>>`：`E0596`，cannot borrow data in an `Arc` as mutable；`Arc` 没有实现 `DerefMut`。
  - 不按 `join` 顺序（读线程先启动，写线程延迟 100ms）：实际输出 `None`。

## 6. 为什么出现这个结果

- move把所有权移到线程内，确保不会发生借用失效的问题；Arc是跨线程计引用且不提供可变访问；join会等那一个线程完成后再进行主线程，多个线程要分别join

## 7. 在 Redis 中如何使用

- （实验后填写；不写完整实现）

## 8. 仍然不理解的问题

- （实验后填写）

## 9. 结论

- 待深入
- 依据：
  - 还需要实际编写代码来理解
