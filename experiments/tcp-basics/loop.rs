use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    println,
};

fn main() -> Result<(), std::io::Error> {
    let listener = TcpListener::bind("127.0.0.1:6381")?;
    let (mut stream, peer) = listener.accept()?;
    println!("peer: {}", peer);
    let mut buf = [0u8; 1024];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => {
                println!("0");
                break;
            }
            Ok(n) => {
                println!("n: {}", n);
                println!("buf: {:?}", &buf[..n]);
                stream.write_all(&buf[..n])?;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
