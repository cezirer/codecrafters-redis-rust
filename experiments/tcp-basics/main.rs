use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::println;
fn main() -> Result<(), std::io::Error> {
    let listener = TcpListener::bind("127.0.0.1:6381")?;
    println!("{}", listener.local_addr().unwrap());
    let (mut stream, peer) = listener.accept()?;
    println!("{}", peer.ip());
    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf)?;
    println!("n: {}", n);
    println!("{:?}", &buf[..n]);
    stream.write_all(&buf[..n])?;
    Ok(())
}
