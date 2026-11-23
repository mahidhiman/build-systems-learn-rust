// A pretend application server for crabgate to proxy to.
// Run:  cargo run -p crabgate --bin backend -- 9001
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

// ANCHOR: main
fn main() -> std::io::Result<()> {
    let port = std::env::args().nth(1).unwrap_or("9001".to_string());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))?;
    println!("backend listening on port {port}");

    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut first = String::new();
        reader.read_line(&mut first)?;
        // Read the rest of the head, watching for a body length.
        let mut length = 0;
        let mut line = String::new();
        while reader.read_line(&mut line)? > 2 {
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("Content-Length")
            {
                length = value.trim().parse().unwrap_or(0);
            }
            line.clear();
        }
        let mut posted = vec![0u8; length];
        reader.read_exact(&mut posted)?;
        let body = format!("backend {port} got: {}\n", first.trim_end());
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )?;
    }
    Ok(())
}
// ANCHOR_END: main
