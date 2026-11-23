// Web server, version 4: the pool server with ONE line changed.
// Run:  cargo run --release -p ch14-bench --bin server-fixed
use ch04_http::{Method, parse};
use ch08_webserver::{Response, read_head, respond};
use ch11_pool::ThreadPool;
use std::io::{self, BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;

// ANCHOR: handle
fn handle_connection(stream: TcpStream, root: &Path) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    // THE FIX: collect the whole response in memory, send it once.
    let mut writer = BufWriter::new(stream);

    let Some(head) = read_head(&mut reader)? else {
        return Ok(());
    };
    match parse(&head) {
        Ok(req) => {
            let res = respond(&req, root);
            res.write_to(&mut writer, false, req.method != Method::Head)
        }
        Err(e) => {
            let res = Response::text(400, &e.to_string());
            res.write_to(&mut writer, false, true)
        }
    }
}
// ANCHOR_END: handle

fn main() -> io::Result<()> {
    let root: PathBuf =
        [env!("CARGO_MANIFEST_DIR"), "..", "ch08-webserver"]
            .iter()
            .collect::<PathBuf>()
            .join("public");
    let root = Arc::new(root);
    let pool = ThreadPool::new(8);
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("fixed pool server on http://127.0.0.1:8080/");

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
