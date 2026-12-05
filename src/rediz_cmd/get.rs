use std::{io::Write, time::Instant, unreachable};

use resp::{Value, encode};

use crate::rediz_cmd::{Cmd, Context};
pub struct GetCmd;

impl Cmd for GetCmd {
    fn execute(
        &self,
        argv: Vec<resp::Value>,
        stream: &mut std::net::TcpStream,
        ctx: &Context,
    ) -> Result<(), std::io::Error> {
        if argv.len() < 1 {
            stream.write_all(b"-ERR wrong number of arguments for 'get' command\r\n")?;
            return Ok(());
        }
        let k = argv[0].clone();

        enum Outcome {
            Nil,
            Value(Vec<u8>),
            Expired,
        }
        match k {
            Value::Bulk(k) => {
                let first = {
                    let guard = ctx.db.kv_store.read().unwrap();
                    match guard.get(&k) {
                        None => Outcome::Nil,
                        Some(v) => match v.expires_at {
                            Some(ddl) if ddl <= Instant::now() => Outcome::Expired,
                            _ => Outcome::Value(v.data.clone()),
                        },
                    }
                };
                let outcome = match first {
                    Outcome::Expired => {
                        let mut w_guard = ctx.db.kv_store.write().unwrap();
                        match w_guard.get(&k) {
                            Some(v) => match v.expires_at {
                                Some(ddl) if ddl <= Instant::now() => {
                                    w_guard.remove(&k);
                                    Outcome::Nil
                                }
                                _ => Outcome::Value(v.data.clone()),
                            },
                            None => Outcome::Nil,
                        }
                    }
                    other => other,
                };
                match outcome {
                    Outcome::Nil => stream.write_all(b"$-1\r\n")?,
                    Outcome::Value(v) => {
                        let s = String::from_utf8_lossy(&v).to_string();
                        stream.write_all(&encode(&Value::Bulk(s)))?
                    }
                    Outcome::Expired => unreachable!(),
                }
            }
            _ => stream.write_all(b"-ERR invalid param type\r\n")?,
        }
        Ok(())
    }
}
