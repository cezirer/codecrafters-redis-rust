# Mini Experiment：Instant + Duration + Option<Instant>

> 用途：验证一个具体 Rust 行为，不接入 Redis 业务代码。
> 位置：`experiments/instant-expiry/`。
> 对应流程：`docs/SOP.md` 的 Mini Experiment 阶段。

## 1. 想学习的 Rust 工具

- `std::time::Instant`
- `std::time::Duration`
- `Option<Instant>`
- 对比：`SystemTime`

## 2. 当前不理解的地方

- `Instant` 和 `SystemTime` 在过期判断上有什么区别？
- `Option<Instant>` 的 `None` 分支怎么处理？
- `Duration::from_millis(0)` 的 deadline 会怎样？
- `is_some_and` 在 `None` 上返回什么？

## 3. 我的预测（实验前必须填写）

1. `before` 打印 `false`、`none` 打印 `None`、`after` 打印 `true`。
2. 不受影响；`Instant` 是单调时钟，不会被调整。
3. `true`。
4. 需要确认 `SystemTime` 是否被调整过；如果被调整过，则时间不可信。
5. 因为 `is_some_and` 会先判断 `Some` 还是 `None`，`None` 则不会进入闭包。

## 4. 最小实验内容

- 代码：本目录的 `main.rs`。
- 编译：`rustc experiments/instant-expiry/main.rs -o /tmp/instant-expiry`
- 运行：`/tmp/instant-expiry`
- 说明：只验证 deadline 比较和 `Option` 的 `None` 分支；不接入 `src/`。

## 5. 实际结果

- 运行命令：`rustc experiments/instant-expiry/main.rs -o /tmp/instant-expiry && /tmp/instant-expiry`
- 实际输出：
  - `before: false`
  - `none: false`
  - `after: true`

## 6. 为什么出现这个结果

- （运行后填写）

## 7. 在 Redis 中如何使用

- （实验后填写；不写完整实现）

## 8. 仍然不理解的问题

- （实验后填写）

## 9. 结论

- [ ] 已理解
- [ ] 练习中
- [ ] 待深入
- 依据：
  - （实验后填写）
