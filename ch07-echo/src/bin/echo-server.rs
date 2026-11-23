// An echo server: whatever a client sends, we send straight back.
// Run:  cargo run -p ch07-echo --bin echo-server
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};

// ANCHOR: handle
/// Talks to one client until it hangs up.
fn handle(mut stream: TcpStream) -> io::Result<u64> {
    let mut buf = [0u8; 1024]; // our scoop: up to 1024 bytes per read
    let mut total = 0;
    loop {
        let n = stream.read(&mut buf)?;
        if n == 0 {
            return Ok(total); // 0 bytes means the client closed
        }
        stream.write_all(&buf[..n])?; // send back exactly what arrived
        total += n as u64;
    }
}
// ANCHOR_END: handle

// ANCHOR: main
fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7000")?;
    println!("echo server listening on {}", listener.local_addr()?);

    for stream in listener.incoming() {
        let stream = stream?;
        let peer = stream.peer_addr()?;
        println!("{peer} connected");
        match handle(stream) {
            Ok(n) => println!("{peer} left after {n} bytes"),
            Err(e) => println!("{peer} broke: {e}"),
        }
    }
    Ok(())
}
// ANCHOR_END: main
