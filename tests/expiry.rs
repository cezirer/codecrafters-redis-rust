//! Expiry Stage 的集成测试。
//!
//! 前置条件：先启动服务器 `cargo run`（监听 127.0.0.1:6379）。
//! 运行：`cargo test --test expiry`
//!
//! 注意：时间相关断言依赖 sleep 与机器调度，属于概率性验证；
//! 通过一次不代表并发/时序绝对正确。

use resp::{Decoder, Value, encode_slice};
use std::io::{BufReader, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Client {
    stream: TcpStream,
    decoder: Decoder<TcpStream>,
}

impl Client {
    fn connect() -> Self {
        let stream =
            TcpStream::connect("127.0.0.1:6379").expect("无法连接到服务器，请先 cargo run 启动！");
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let reader = BufReader::new(stream.try_clone().unwrap());
        Self {
            stream,
            decoder: Decoder::new(reader),
        }
    }

    fn send(&mut self, cmd: &[&str]) {
        self.stream.write_all(&encode_slice(cmd)).unwrap();
    }

    fn recv(&mut self) -> Value {
        self.decoder.decode().expect("读取响应失败")
    }

    fn cmd(&mut self, cmd: &[&str]) -> Value {
        self.send(cmd);
        self.recv()
    }
}

fn unique_key(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{prefix}:{nanos}")
}

fn ok() -> Value {
    Value::String("OK".to_string())
}

fn bulk(s: &str) -> Value {
    Value::Bulk(s.to_string())
}

// ─── 正常路径 ───

#[test]
fn px_value_available_before_expiry() {
    let mut c = Client::connect();
    let key = unique_key("px-alive");
    assert_eq!(c.cmd(&["SET", &key, "value", "PX", "5000"]), ok());
    assert_eq!(c.cmd(&["GET", &key]), bulk("value"));
}

#[test]
fn px_key_expires_after_duration() {
    let mut c = Client::connect();
    let key = unique_key("px-expired");
    assert_eq!(c.cmd(&["SET", &key, "value", "PX", "100"]), ok());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(c.cmd(&["GET", &key]), Value::Null);
}

#[test]
fn ex_key_expires_after_duration() {
    let mut c = Client::connect();
    let key = unique_key("ex-expired");
    assert_eq!(c.cmd(&["SET", &key, "value", "EX", "1"]), ok());
    std::thread::sleep(Duration::from_millis(1200));
    assert_eq!(c.cmd(&["GET", &key]), Value::Null);
}

#[test]
fn option_is_case_insensitive() {
    let mut c = Client::connect();

    let k1 = unique_key("px-lower");
    assert_eq!(c.cmd(&["SET", &k1, "v1", "px", "5000"]), ok());
    assert_eq!(c.cmd(&["GET", &k1]), bulk("v1"));

    let k2 = unique_key("ex-mixed");
    assert_eq!(c.cmd(&["SET", &k2, "v2", "eX", "5000"]), ok());
    assert_eq!(c.cmd(&["GET", &k2]), bulk("v2"));
}

#[test]
fn plain_set_clears_existing_ttl() {
    let mut c = Client::connect();
    let key = unique_key("ttl-clear");
    assert_eq!(c.cmd(&["SET", &key, "short", "PX", "100"]), ok());
    assert_eq!(c.cmd(&["SET", &key, "persist"]), ok());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(c.cmd(&["GET", &key]), bulk("persist"));
}

#[test]
fn new_ttl_replaces_old_ttl() {
    let mut c = Client::connect();
    let key = unique_key("ttl-replace");
    assert_eq!(c.cmd(&["SET", &key, "v1", "PX", "5000"]), ok());
    assert_eq!(c.cmd(&["SET", &key, "v2", "PX", "100"]), ok());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(c.cmd(&["GET", &key]), Value::Null);
}

#[test]
fn missing_key_returns_null() {
    let mut c = Client::connect();
    assert_eq!(c.cmd(&["GET", &unique_key("missing")]), Value::Null);
}

#[test]
fn expired_key_can_be_set_again() {
    let mut c = Client::connect();
    let key = unique_key("expired-reset");
    assert_eq!(c.cmd(&["SET", &key, "old", "PX", "100"]), ok());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(c.cmd(&["GET", &key]), Value::Null);
    assert_eq!(c.cmd(&["SET", &key, "new"]), ok());
    assert_eq!(c.cmd(&["GET", &key]), bulk("new"));
}

// ─── 错误路径：不能破坏已有 key ───

#[test]
fn invalid_amount_does_not_overwrite() {
    let mut c = Client::connect();
    let key = unique_key("bad-amount");
    assert_eq!(c.cmd(&["SET", &key, "v1"]), ok());
    assert!(c.cmd(&["SET", &key, "v2", "PX", "abc"]).is_error());
    assert_eq!(c.cmd(&["GET", &key]), bulk("v1"));
}

#[test]
fn invalid_option_does_not_overwrite() {
    let mut c = Client::connect();
    let key = unique_key("bad-option");
    assert_eq!(c.cmd(&["SET", &key, "v1"]), ok());
    assert!(c.cmd(&["SET", &key, "v2", "AB", "100"]).is_error());
    // 选项非法且数值不是数字：不能 panic（旧实现会 unwrap panic）
    assert!(c.cmd(&["SET", &key, "v2", "AB", "abc"]).is_error());
    assert_eq!(c.cmd(&["GET", &key]), bulk("v1"));
}

#[test]
fn negative_amount_returns_error() {
    let mut c = Client::connect();
    let key = unique_key("negative");
    assert!(c.cmd(&["SET", &key, "v", "PX", "-1"]).is_error());
}

#[test]
fn overflow_amount_returns_error() {
    let mut c = Client::connect();
    let key = unique_key("overflow");
    // u64::MAX 秒能解析，但 Instant::checked_add 会溢出。
    assert!(
        c.cmd(&["SET", &key, "v", "EX", "18446744073709551615"])
            .is_error()
    );
}

#[test]
fn wrong_arity_returns_error() {
    let mut c = Client::connect();
    assert!(c.cmd(&["SET", "only-key"]).is_error());
    assert!(c.cmd(&["SET", "key", "value", "PX"]).is_error());
    assert!(c.cmd(&["SET", "key", "value", "PX", "100", "extra"]).is_error());
}

#[test]
fn zero_amount_returns_error() {
    let mut c = Client::connect();
    let key = unique_key("zero");
    assert!(c.cmd(&["SET", &key, "v", "PX", "0"]).is_error());
    assert!(c.cmd(&["SET", &key, "v", "EX", "0"]).is_error());
    // 校验失败时不能写入
    assert_eq!(c.cmd(&["GET", &key]), Value::Null);
}

// ─── 并发：多个 GET 同时命中已过期 key，不能挂住或 panic ───

#[test]
fn concurrent_gets_on_expired_key_return_null() {
    let key = unique_key("concurrent-expired");
    let mut setup = Client::connect();
    assert_eq!(setup.cmd(&["SET", &key, "value", "PX", "100"]), ok());
    drop(setup);
    std::thread::sleep(Duration::from_millis(200));

    let handles: Vec<_> = (0..8)
        .map(|_| {
            let key = key.clone();
            std::thread::spawn(move || {
                let mut c = Client::connect();
                c.cmd(&["GET", &key])
            })
        })
        .collect();

    for h in handles {
        assert_eq!(h.join().expect("线程 panic"), Value::Null);
    }
}
