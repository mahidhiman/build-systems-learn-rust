// crabgate: a small Nginx-like server.
// It serves files from memory, passes requests to backends, shares
// the work over a thread pool, and shuts down politely.
//
// Run:  cargo run --release -p crabgate -- crabgate/crabgate.conf
//       Type  quit  and press Enter to stop it.
mod app;
mod config;

use app::{App, handle_connection};
use ch11_pool::ThreadPool;
use config::Config;
use std::io::{self, BufRead};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::{env, fs, process, thread};

// ANCHOR: load
fn load_config() -> Config {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "crabgate.conf".to_string());
    let text = fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("crabgate: cannot read {path}: {e}");
        process::exit(1);
    });
    Config::parse(&text).unwrap_or_else(|e| {
        eprintln!("crabgate: {path}: {e}");
        process::exit(1);
    })
}
// ANCHOR_END: load

// ANCHOR: main
fn main() -> io::Result<()> {
    let app = Arc::new(App::new(load_config()));
    let listener = TcpListener::bind(&app.config.listen)?;
    let addr = listener.local_addr()?;
    println!(
        "crabgate: {} workers on http://{addr}/ (type quit to stop)",
        app.config.workers
    );

    // A helper thread waits for "quit" on the keyboard. The main
    // thread is asleep inside accept(), so after raising the flag
    // the helper connects to our own port to wake it up.
    let watcher = Arc::clone(&app);
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            if line.map(|l| l.trim() == "quit").unwrap_or(true) {
                break;
            }
        }
        watcher.shutting_down.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(addr);
    });

    let pool = ThreadPool::new(app.config.workers);
    for stream in listener.incoming() {
        if app.shutting_down.load(Ordering::SeqCst) {
            break;
        }
        let stream = stream?;
        let app = Arc::clone(&app);
        pool.execute(move || {
            if let Err(e) = handle_connection(&app, stream) {
                eprintln!("connection error: {e}");
            }
        });
    }

    println!("crabgate: finishing the requests in progress...");
    drop(pool); // waits for every worker to finish its queue
    let (entries, bytes, hits, misses) = app.cache.stats();
    println!(
        "crabgate: served {} requests. cache: {entries} files, \
         {bytes} bytes, {hits} hits, {misses} misses",
        app.requests.load(Ordering::Relaxed)
    );
    Ok(())
}
// ANCHOR_END: main
