#![allow(unused_imports)]
use resp::{Decoder, Value, encode};
use std::collections::HashMap;
use std::io::{BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
mod context;
mod db;
mod rediz_cmd;
use context::Context;
use db::Db;

use rediz_cmd::Cmd;
pub struct CmdRegistry {
    handlers: HashMap<String, Box<dyn Cmd + Send + Sync>>,
}
impl CmdRegistry {
    pub fn new() -> Self {
        let mut handlers = HashMap::new();
        handlers.insert(
            "echo".to_string(),
            Box::new(rediz_cmd::echo::EchoCmd) as Box<dyn Cmd + Send + Sync>,
        );
        handlers.insert(
            "ping".to_string(),
            Box::new(rediz_cmd::ping::PingCmd) as Box<dyn Cmd + Send + Sync>,
        );
        handlers.insert(
            "set".to_string(),
            Box::new(rediz_cmd::set::SetCmd) as Box<dyn Cmd + Send + Sync>,
        );
        handlers.insert(
            "get".to_string(),
            Box::new(rediz_cmd::get::GetCmd) as Box<dyn Cmd + Send + Sync>,
        );
        Self { handlers: handlers }
    }
    pub fn get(&self, cmd_name: &str) -> Option<&Box<dyn Cmd + Send + Sync>> {
        self.handlers.get(cmd_name)
    }
}
fn main() {
    println!("Logs from your program will appear here!");
    let cmd_registry = CmdRegistry::new();
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();
    let shared_registry = Arc::new(cmd_registry);
    let db = Arc::new(Db::new());
    for stream in listener.incoming() {
        let registry_clone = Arc::clone(&shared_registry);
        let db_clone = Arc::clone(&db);
        thread::spawn(move || match stream {
            Ok(mut stream) => {
                let mut write_stream = stream.try_clone().unwrap();
                let mut reader = BufReader::new(stream);
                let mut decoder = Decoder::new(reader);
                loop {
                    match decoder.decode() {
                        Ok(value) => match value {
                            Value::Array(a) => {
                                if a.len() == 0 {
                                    eprintln!("the len is 0");
                                    break;
                                }

                                let cmd_name = if let Value::Bulk(b) = &a[0] {
                                    b.clone().to_lowercase()
                                } else {
                                    eprintln!("");
                                    break;
                                };
                                // println!("{:?}", cmd_name);
                                if let Some(cmd) = registry_clone.get(&cmd_name) {
                                    let argv: Vec<Value> = if a.len() == 1 {
                                        vec![]
                                    } else {
                                        a[1..].to_vec()
                                    };
                                    let ctx = Context { db: &db_clone };
                                    let _ = cmd.execute(argv, &mut write_stream, &ctx);
                                } else {
                                    eprintln!("")
                                }
                            }
                            _ => {
                                eprintln!("error");
                                break;
                            }
                        },
                        Err(e) => {
                            eprintln!("{}", e);
                            break;
                        }
                    };
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        });
        // handle.join().unwrap();
    }
}
