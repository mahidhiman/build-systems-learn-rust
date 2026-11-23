// Web server, version 1: one visitor at a time.
// Run:  cargo run -p ch08-webserver      then open http://127.0.0.1:8080/
use ch08_webserver::handle_connection;
use std::io;
use std::net::TcpListener;
use std::path::Path;

// ANCHOR: main
fn main() -> io::Result<()> {
    // Serve the `public` folder next to this crate's Cargo.toml.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("public");
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("serving {} on http://127.0.0.1:8080/", root.display());

    for stream in listener.incoming() {
        // A broken visitor must never take the whole server down.
        if let Err(e) = stream.and_then(|s| handle_connection(s, &root)) {
            eprintln!("connection error: {e}");
        }
    }
    Ok(())
}
// ANCHOR_END: main
