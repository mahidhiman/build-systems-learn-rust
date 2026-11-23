// crabkv: a networked key-value cache. The capstone reference build.
// Protocol: one command per line, one reply per line.
//   SET key value...   -> OK
//   GET key            -> VALUE value...   or   NONE
//   DEL key            -> DELETED          or   NONE
//   STATS              -> STATS entries=.. bytes=.. hits=.. misses=..
//   QUIT               -> BYE (and the server closes the connection)
//
// Run:  cargo run --release -p crabkv            (port 7878)
use ch11_pool::ThreadPool;
use ch13_cache::SharedCache;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

type Cache = SharedCache<Arc<str>>;

// ANCHOR: execute
/// Runs one command line. Pure logic: no sockets, easy to test.
fn execute(cache: &Cache, line: &str) -> String {
    let mut words = line.trim().splitn(3, ' ');
    let command = words.next().unwrap_or("").to_ascii_uppercase();
    match (command.as_str(), words.next(), words.next()) {
        ("SET", Some(key), Some(value)) => {
            let weight = key.len() + value.len();
            if cache.put(key, Arc::from(value), weight) {
                "OK".to_string()
            } else {
                "ERR value too large".to_string()
            }
        }
        ("GET", Some(key), None) => match cache.get(key) {
            Some(value) => format!("VALUE {value}"),
            None => "NONE".to_string(),
        },
        ("DEL", Some(key), None) => {
            if cache.remove(key) { "DELETED" } else { "NONE" }.to_string()
        }
        ("STATS", None, None) => {
            let (entries, bytes, hits, misses) = cache.stats();
            format!(
                "STATS entries={entries} bytes={bytes} \
                 hits={hits} misses={misses}"
            )
        }
        ("QUIT", None, None) => "BYE".to_string(),
        _ => "ERR unknown command".to_string(),
    }
}
// ANCHOR_END: execute

// ANCHOR: serve
fn serve(cache: &Cache, stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let reader = BufReader::new(stream.try_clone()?);
    let mut writer = BufWriter::new(stream);
    for line in reader.lines() {
        let reply = execute(cache, &line?);
        writeln!(writer, "{reply}")?;
        writer.flush()?;
        if reply == "BYE" {
            break;
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    // 64 MB of keys and values, split over 16 locks.
    let cache: Arc<Cache> = Arc::new(SharedCache::new(64 << 20, 16));
    let pool = ThreadPool::new(8);
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("crabkv listening on {}", listener.local_addr()?);

    for stream in listener.incoming() {
        let stream = stream?;
        let cache = Arc::clone(&cache);
        pool.execute(move || {
            if let Err(e) = serve(&cache, stream) {
                eprintln!("client error: {e}");
            }
        });
    }
    Ok(())
}
// ANCHOR_END: serve

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_the_protocol() {
        let cache = Cache::new(1024, 2);
        assert_eq!(execute(&cache, "SET pet a small crab"), "OK");
        assert_eq!(execute(&cache, "get pet"), "VALUE a small crab");
        assert_eq!(execute(&cache, "GET nobody"), "NONE");
        assert_eq!(execute(&cache, "DEL pet"), "DELETED");
        assert_eq!(execute(&cache, "DEL pet"), "NONE");
        assert_eq!(execute(&cache, "DANCE"), "ERR unknown command");
        assert_eq!(execute(&cache, "SET lonely"), "ERR unknown command");
        assert_eq!(execute(&cache, "QUIT"), "BYE");
    }

    #[test]
    fn refuses_values_that_cannot_fit() {
        let cache = Cache::new(64, 1);
        let big = "x".repeat(100);
        assert_eq!(
            execute(&cache, &format!("SET k {big}")),
            "ERR value too large"
        );
    }

    #[test]
    fn stats_count_hits_and_misses() {
        let cache = Cache::new(1024, 1);
        execute(&cache, "SET a 1");
        execute(&cache, "GET a");
        execute(&cache, "GET b");
        assert_eq!(
            execute(&cache, "STATS"),
            "STATS entries=1 bytes=2 hits=1 misses=1"
        );
    }
}
// ANCHOR_END: tests
