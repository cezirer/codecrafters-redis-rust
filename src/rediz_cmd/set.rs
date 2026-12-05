use resp::Value;

use crate::db::{Db, DbValue};
use crate::rediz_cmd::Cmd;
use crate::rediz_cmd::Context;
use std::io::{Error, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};
pub struct SetCmd;

impl Cmd for SetCmd {
    fn execute(
        &self,
        argv: Vec<resp::Value>,
        stream: &mut TcpStream,
        ctx: &Context,
    ) -> Result<(), std::io::Error> {
        let n = argv.len();
        // 异常分支
        if n != 2 && n != 4 {
            stream.write_all(b"-ERR wrong number of arguments for 'set' command\r\n")?;
            return Ok(());
        }
        // 处理有保质期的key，无为None
        let expires_at = if n == 4 {
            match parse_expiry(&argv[2], &argv[3]) {
                Ok(ddl) => Some(ddl),
                Err(msg) => {
                    stream.write_all(msg.as_bytes())?;
                    return Ok(());
                }
            }
        } else {
            None
        };
        match (&argv[0], &argv[1]) {
            (Value::Bulk(k), Value::Bulk(v)) => {
                let entry = DbValue {
                    data: v.clone().into_bytes(),
                    expires_at,
                };
                {
                    let mut guard = ctx.db.kv_store.write().unwrap();
                    guard.insert(k.clone(), entry);
                }
                stream.write_all(b"+OK\r\n")?;
            }
            _ => stream.write_all(b"-ERR invalid key type\r\n")?,
        }
        Ok(())
    }
}

// 解析过期专有参数
fn parse_expiry(option: &Value, amount: &Value) -> Result<Instant, &'static str> {
    let (Value::Bulk(opt), Value::Bulk(num)) = (option, amount) else {
        return Err("-ERR invalid param type\r\n");
    };
    let is_px = opt.eq_ignore_ascii_case("PX");
    let is_ex = opt.eq_ignore_ascii_case("EX");
    if !is_ex && !is_px {
        return Err("-ERR invalid param type\r\n");
    }

    let n = num
        .parse::<u64>()
        .map_err(|_| "-ERR invalid expire time\r\n")?;

    if 0 == u64::from_str_radix(num.as_str(), 10).unwrap() {
        return Err("-ERR invalid param, can not be 0");
    }
    let duration = if opt.eq_ignore_ascii_case("PX") {
        let ms = num
            .parse::<u64>()
            .map_err(|_| "-ERR invalid expire time\r\n")?;
        Duration::from_millis(ms)
    } else if opt.eq_ignore_ascii_case("EX") {
        let s = num
            .parse::<u64>()
            .map_err(|_| "-ERR invalid expire time\r\n")?;
        Duration::from_secs(s)
    } else {
        return Err("-ERR invalid param type\r\n");
    };
    Instant::now()
        .checked_add(duration)
        .ok_or("-ERR invalid expire time\r\n")
}
