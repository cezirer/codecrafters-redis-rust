# Stage：Expiry

> 使用方式：复制为 `docs/stages/<stage-slug>.md`。主观内容由你填写；Agent 只能补充有明确来源的客观记录（例如实际命令输出、代码位置）。
> 简单 Stage 可以跳过不适用的小节，保持文档轻量。
> 本文件由 `/redis-stage expiry` 从模板创建；主观内容由你逐步填写，Agent 只补有来源的客观记录。

## 0. 基本信息

- [ ] Stage 名称：Expiry
  - 填写说明：写 CodeCrafters 页面上显示的 Stage 名称。
- [x] Stage 类型：B（由 `/redis-stage` 判断；依据：存储结构与 SET/GET 状态语义变化，涉及共享 `RwLock`。你可以覆盖）
  - 填写说明：A=简单功能；B=状态与架构变化；C=并发与系统级变化。可由 `/redis-stage` 判断后填入；不确定时按更高类型处理，你可以覆盖。
- [ ] 需求来源：https://app.codecrafters.io/courses/redis/stages/yz1
  - 填写说明：粘贴官方 Stage 页面链接或题目原文位置，不凭记忆填写。
- [ ] 创建日期 / 最后更新：2026-11-12 / 2026-11-12
  - 填写说明：使用 `YYYY-MM-DD`。
- [ ] 对应进度文件：`docs/progress.md`
  - 填写说明：保持路径不变，便于跨会话恢复。

## 1. 需求理解（由我填写）

- [ ] 我的需求理解（用自己的话）：
新增一个控制参数，取值范围PX或EX，参数后再跟一个数值参数，整数，用于控制key的生命周期；
参数用于SET命令；
在生命周期内GET该value返回该value，生命周期外返回nil；
参数大小写不敏感；
  - 填写说明：先不看代码，用 3–5 句话说明输入、输出和核心行为。
- [ ] 输入：SET foo bar PX 1000或SET foo bar EX 1000，PX是毫秒，EX是秒
  - 填写说明：命令、参数、协议格式、前置状态。
- [ ] 输出：GET成功返回value，错误返回ERR，获取不到返回nil，SET成功返回OK，不成功返回-ERR
  - 填写说明：成功响应、错误响应、无响应或副作用。
- [ ] 边界条件：参数不为PX或EX、时间参数不为正整数
  - 填写说明：空值、缺参、重复参数、越界、时间边界、并发访问。
- [ ] 与已有功能的关系：SET新增参数，GET有可能获取在生命周期内或外的key，新增返回结果
  - 填写说明：会改变哪些已有命令、数据结构或测试的行为。
- [ ] 我暂时不确定的问题：
- SET 不带 PX/EX 时：清除；

## 2. 技术能力盘点（由我填写）

- [ ] 用语言无关的方式描述所需能力：
  - 填写说明：例如“按时间判断是否过期”，不要先写 Rust API。
- [ ] 我已知的 Rust 工具/API：
  1. Instant、Duration
  2. thread、RwLock、Arc大概了解用法
- [ ] 我还不知道的 Rust 工具/API：
  - 填写说明：这些是 `/redis-discover` 的输入。
- [ ] 需要最小实验验证的假设：
  - 填写说明：写成一个可预测、可运行的小问题。

## 3. 初步设计（由我填写，AI 不得代填）

- [ ] 数据结构：
  1. 沿用原Db，Db的kv_store里面的HashMap改为HashMap<String, DbValue>，DbValue是新加的数据结构，data存数据，expires_at是 Option<Instant>，None代表永不过期
- [ ] 控制流程：
  1. 收到命令set，判断参数数量，参数数量为2或4时合法，为3或大于4判断为参数缺失返回错误响应
  2. 参数为4个时，判断第三个参数是PX还是EX
    - 第四个参数解析成 u64；
    - PX / EX 大小写不敏感；
    - PX 用 from_millis，EX 用 from_secs；
    - 数值非法时返回b"-ERR invalid expire time\r\n"；
    - 2 个参数时 expires_at 是 None；
    - 4 个参数且第三个不是 PX/EX 时返回b"-ERR invalid param type\r\n"。
  3. insert新的DbValue，包含expires_at和data
  4. get命令内，若搜索到该key，检查现在的时间和expires_at，判断是否超期
    1. 拿读锁；
    2. key 不存在 → 返回 nil；
    3. expires_at 为 None 或未到期 → 返回 value；
    4. 已过期 → 放读锁；
    5. 拿写锁，重新检查 key 是否还存在、是否仍然过期；
    6. 仍然过期 → 删除，返回 nil；
    7. 如果换锁期间被另一个 SET 覆盖 → 重新检查仍过期才删；否则按正常 GET 返回当前值。
- [ ] 模块关系：
  1. set.rs内处理参数
  2. get.rs负责过期判断/删除
  3. db.rs 定义 DbValue，
  4. 以及过期判断函数放在get.rs
- [ ] 关键不变量：
  1. SET解析失败不能破坏已有key
  2. 过期key不能返回原值
  3. get未命中或已过期都返回nil
- [ ] 待解决问题：
  2. 超大值返回invalid expire time，不panic
  3. 换锁后重新检查返回什么

## 4. 设计评审记录

- [x] 评审日期：2026-12-05（对话评审，轻量模式）
- [x] Blocking（必须解决）：无
- [x] Important（已落到实现）：
  - GET 过期路径：放读锁 → 拿写锁 → 重检；重检时 key 已被并发删除 → nil；锁内不写 socket。
  - SET：先解析/校验，再拿写锁 insert；非法参数不修改已有 key。
  - `PX 0` / `EX 0` 视为非法，返回错误（与“正整数”需求一致）。
- [x] Optional（以后再说）：`is_expired` 方法归属、锁 poison 健壮性、非 UTF-8 无损往返。
- [x] 我最终保留/修改/拒绝的建议及理由：接受上述实现规则；GET 保留读锁快路径 + 写锁重检，未改为全程写锁。

## 5. 最终方案（由我填写）

> 说明：本版由 Agent 根据你已确认的决定整理，待你复核；你修改后以你的版本为准。

- [x] 我选择的方案：
  1. 存储：`RwLock<HashMap<String, DbValue>>`，`DbValue { data: Vec<u8>, expires_at: Option<Instant> }`；`None` 表示永不过期。
  2. SET：
     - 只接受 2 或 4 个参数（不含命令名）。
     - 2 个参数：`expires_at = None`，覆盖写入。
     - 4 个参数：第三个参数大小写不敏感地匹配 `PX` / `EX`；第四个解析为 `u64`；`PX` 用 `Duration::from_millis`，`EX` 用 `Duration::from_secs`；用 `Instant::now().checked_add(duration)` 得到 deadline。
     - 参数数量错误、选项非法、数值非法、溢出：返回错误响应，不修改已有 key；错误字符串沿用 §3。
     - 成功：`insert(DbValue { data, expires_at })`，返回 `+OK`。
  3. GET（读时删除，对齐 Redis 惰性过期）：
     - 拿读锁，读取 `Option<&DbValue>`。
     - 不存在 → `$-1\r\n`。
     - `expires_at = None` 或 `Instant::now() < deadline` → 返回 `data` 的 bulk string。
     - 已过期 → 放读锁 → 拿写锁 → 重新检查：
       - 仍过期 → 删除，返回 `$-1\r\n`；
       - 换锁期间被 SET 覆盖且未过期 → 返回当前值（同 §3 第 7 步）。
- [x] 选择理由：
  - 对齐 Redis：过期在访问时惰性删除（`expireIfNeeded` + 删除），过期 key 永远不返回原值。
  - 读锁快路径保持 GET 读并发；换写锁后重新检查，模拟 Redis 单线程下“检查与删除原子”的语义。
  - 普通 SET 清除旧 TTL（`expires_at = None`），与 Redis `removeExpire` 一致。
  - `Option<Instant>` 能区分“有 TTL”和“永不过期”；`Instant` 单调，适合 TTL。
- [x] 放弃的方案及原因：
  - 全程写锁 GET：最简单、最接近 Redis 单线程，但所有 GET 串行；不采用。
  - 只返回 nil 不删除：实现最少，但违反“读时删除”的决定；不采用。
  - `Entry` API：SET 是覆盖写，GET 只读，不需要。
  - `SystemTime`：受系统时钟调整影响，不适合 TTL。
- [x] 实现步骤（每步可独立检查）：
  1. `db.rs`：确认 `DbValue` 为 `data: Vec<u8>` + `expires_at: Option<Instant>`，`Db.kv_store` 为 `RwLock<HashMap<String, DbValue>>`；`cargo check` 通过。
  2. `set.rs`：先解析参数，再拿写锁 insert；2 参数写 `None`，4 参数解析 PX/EX 与 `u64`；非法参数返回错误且不 insert；成功返回 `+OK`。
  3. `get.rs`：读锁判断；过期时换写锁重新检查，仍过期才删除并返回 `$-1\r\n`；被覆盖则返回当前值。
  4. 运行 `cargo check --all-targets`；再由你运行 `codecrafters test`，记录真实输出。
- [x] 明确不在本 Stage 范围内：
  - 后台主动过期清理（Redis 的 `activeExpireCycle`）与定时扫描。
  - `KEEPTTL`、`NX`、`XX`、`GET` 等 SET 选项。
  - 错误字符串与官方逐字一致（官方未规定）。
  - 非 UTF-8 值的无损往返（现有 `from_utf8_lossy` 问题延后）。
  - 并发压力测试、可注入时钟。

## 6. 验证

- [ ] 我在运行前预测的测试结果：未单独记录（轻量模式；实际以测试结果为证据）
- [x] 实际运行的命令：
  - `cargo check --all-targets`
  - `cargo test --test expiry`（15 个用例；用户运行）
  - `codecrafters test`（用户运行）
- [x] 实际结果（关键输出/通过失败数）：
  - 2026-12-05 `cargo check --all-targets`：0 error。
  - 2026-12-05 `cargo test --test expiry`：15/15 通过（用户报告，未留存完整输出）。
  - 2026-12-05 `codecrafters test`：通过（用户报告，未留存完整输出）。
- [x] 未覆盖或未验证的场景：
  - 非 UTF-8 value 的往返（当前 `from_utf8_lossy` 有损）。
  - 无后台主动过期清理；过期 key 仅在访问时删除。
  - 并发测试为概率性验证（8 线程 GET 过期 key），通过不等于证明并发绝对正确。
  - `EX` 秒级过期只测了 `EX 1`；超大 TTL 只验证了溢出错误。
- [x] 我对本 Stage 知识点的自评：已理解 `Option<Instant>`、RESP bulk 编码；练习中：锁内写响应；待深入：`unwrap` panic、`RwLock` 写锁重入死锁。

## 7. 复盘

- [x] 新学到的 Rust 工具与原理：`Option<Instant>` 表示 TTL；RESP bulk string 编码（`$<len>\r\n<data>\r\n`）。
- [x] 最有价值的错误及解决过程：锁内写响应（已理解并修正）；`unwrap` panic 与 `RwLock` 写锁重入死锁仍不熟，需后续练习。
- [x] 下次要改进的工作方式：先确认官方需求再动手；时间/并发测试先预测再运行。
- [x] 后续问题 / 下一 Stage 的准备：下一 Stage 为 `Create a list (#mh6)`（RPUSH）；计划评估 Tokio 重构（C 类架构变化）。
