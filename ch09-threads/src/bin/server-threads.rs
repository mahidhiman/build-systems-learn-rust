// Web server, version 2: a brand-new thread for every visitor.
// Run:  cargo run -p ch09-threads --bin server-threads
use ch08_webserver::handle_connection;
use std::io;
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;

// ANCHOR: main
fn main() -> io::Result<()> {
    let root: PathBuf =
        [env!("CARGO_MANIFEST_DIR"), "..", "ch08-webserver"]
            .iter()
            .collect::<PathBuf>()
            .join("public");
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("thread-per-visitor server on http://127.0.0.1:8080/");

    for stream in listener.incoming() {
        let stream = stream?;
        let root = root.clone(); // each thread gets its own copy
        thread::spawn(move || {
            if let Err(e) = handle_connection(stream, &root) {
                eprintln!("connection error: {e}");
            }
        });
    }
    Ok(())
}
// ANCHOR_END: main
