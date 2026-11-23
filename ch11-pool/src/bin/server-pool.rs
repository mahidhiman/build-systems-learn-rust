// Web server, version 3: a fixed pool of workers.
// Run:  cargo run --release -p ch11-pool --bin server-pool
use ch08_webserver::handle_connection;
use ch11_pool::ThreadPool;
use std::io;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;

// ANCHOR: main
fn main() -> io::Result<()> {
    let root: PathBuf =
        [env!("CARGO_MANIFEST_DIR"), "..", "ch08-webserver"]
            .iter()
            .collect::<PathBuf>()
            .join("public");
    let root = Arc::new(root); // shared by every job, copied by none

    let pool = ThreadPool::new(8);
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("pool of {} workers on http://127.0.0.1:8080/", pool.size());

    for stream in listener.incoming() {
        let stream = stream?;
        let root = Arc::clone(&root);
        pool.execute(move || {
            if let Err(e) = handle_connection(stream, &root) {
                eprintln!("connection error: {e}");
            }
        });
    }
    Ok(())
}
// ANCHOR_END: main
