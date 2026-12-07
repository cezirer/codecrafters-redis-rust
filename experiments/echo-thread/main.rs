//! 最小 echo 服务器：std::thread 版本。
//!
//! 用途：和 Tokio 版本对比连接模型。
//! 运行：
//!   rustc experiments/echo-thread/main.rs -o /tmp/echo-thread
//!   /tmp/echo-thread
//! 验证（另开终端）：
//!   nc 127.0.0.1 6380     # 输入什么就回显什么
//!
//! 注意：这是独立实验，不接入 Redis 业务代码。

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6380").unwrap();
    println!("thread echo server on 127.0.0.1:6380");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("accepted: {:?}", stream.peer_addr());
                // 每个连接一个 OS 线程；stream 的所有权 move 进线程
                thread::spawn(move || handle(stream));
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }
}

fn handle(mut stream: TcpStream) {
    let mut buf = [0u8; 1024];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break, // 客户端关闭连接（EOF）
            Ok(n) => {
                // 原样回写收到的字节
                if let Err(e) = stream.write_all(&buf[..n]) {
                    eprintln!("write error: {e}");
                    break;
                }
            }
            Err(e) => {
                eprintln!("read error: {e}");
                break;
            }
        }
    }
    println!("connection closed");
}
