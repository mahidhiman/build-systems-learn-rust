// A client for the echo server. Type a line, get it back.
// Run:  cargo run -p ch07-echo --bin echo-client
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

// ANCHOR: main
fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7000")?;
    // A second handle to the same socket, wrapped for reading lines.
    let mut replies = BufReader::new(stream.try_clone()?);
    println!("connected. Type something (Ctrl+C to quit).");

    for line in io::stdin().lock().lines() {
        let line = line?;
        stream.write_all(line.as_bytes())?;
        stream.write_all(b"\n")?;

        let mut reply = String::new();
        replies.read_line(&mut reply)?;
        print!("echo: {reply}");
    }
    Ok(())
}
// ANCHOR_END: main
