use std::{io::Write, time::Instant};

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
        match k {
            Value::Bulk(k) => {
                let guard = ctx.db.kv_store.read().unwrap();
                let mut is_expired = false;
                match guard.get(&k) {
                    None => stream.write_all(b"$-1\r\n")?,
                    Some(v) => match v.expires_at {
                        Some(ddl) if ddl <= Instant::now() => {
                            is_expired = true;
                        }
                        _ => {
                            let s = String::from_utf8_lossy(&v.data).to_string();
                            let bulk_s = encode(&Value::Bulk(s));
                            stream.write_all(&bulk_s)?;
                        }
                    },
                }
                if is_expired {
                    drop(guard);
                    {
                        let mut w_guard = ctx.db.kv_store.write().unwrap();
                        match w_guard.get(&k) {
                            None => stream.write_all(b"$-1\r\n")?,
                            Some(v) => match v.expires_at {
                                Some(ddl) if ddl <= Instant::now() => {
                                    w_guard.remove(&k);
                                    stream.write_all(b"$-1\r\n")?;
                                }
                                _ => {
                                    stream.write_all(&v.data.clone())?;
                                }
                            },
                        }
                    }
                }
                // if let Some(v) = guard.get(&k) {
                //     let s = String::from_utf8_lossy(v).to_string();
                //     let bulk_s = encode(&Value::Bulk(s));
                //     stream.write_all(&bulk_s)?;
                // } else {
                //     stream.write_all(b"$-1\r\n")?;
                //     return Ok(());
                // }
            }
            _ => {
                stream.write_all(b"-ERR invalid key type\r\n")?;
            }
        }
        Ok(())
    }
}
