// loadgen: hammer a web server and report how it coped.
// Run:  cargo run --release -p ch14-bench --bin loadgen -- \
//           127.0.0.1:8080 / 8 2000
//       (address, path, client threads, requests per thread)
use std::env;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};

// ANCHOR: one_request
/// Opens a connection, sends one GET, reads the whole reply.
/// Returns how long it took, or an error.
fn one_request(addr: &str, path: &str) -> io::Result<Duration> {
    let start = Instant::now();
    let mut stream = TcpStream::connect(addr)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )?;
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply)?; // the server closes when done
    if !reply.starts_with(b"HTTP/1.1 200") {
        return Err(io::Error::other("not a 200 response"));
    }
    Ok(start.elapsed())
}
// ANCHOR_END: one_request

// ANCHOR: percentile
/// The value below which `p` percent of the sorted samples fall.
fn percentile(sorted: &[Duration], p: f64) -> Duration {
    if sorted.is_empty() {
        return Duration::ZERO;
    }
    let rank = (p / 100.0 * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}
// ANCHOR_END: percentile

// ANCHOR: main
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("usage: loadgen <addr> <path> <threads> <requests>");
        std::process::exit(2);
    }
    let (addr, path) = (args[1].clone(), args[2].clone());
    let threads: usize = args[3].parse().expect("threads is a number");
    let per_thread: usize =
        args[4].parse().expect("requests is a number");

    let start = Instant::now();
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (addr, path) = (addr.clone(), path.clone());
            thread::spawn(move || {
                let mut times = Vec::with_capacity(per_thread);
                let mut errors = 0u32;
                for _ in 0..per_thread {
                    match one_request(&addr, &path) {
                        Ok(t) => times.push(t),
                        Err(_) => errors += 1,
                    }
                }
                (times, errors)
            })
        })
        .collect();

    let mut times = Vec::new();
    let mut errors = 0;
    for h in handles {
        let (t, e) = h.join().unwrap();
        times.extend(t);
        errors += e;
    }
    let elapsed = start.elapsed();
    times.sort();

    let rate = times.len() as f64 / elapsed.as_secs_f64();
    println!("requests ok: {}   errors: {errors}", times.len());
    println!("total time:  {elapsed:.2?}   ({rate:.0} requests/second)");
    for p in [50.0, 90.0, 99.0, 100.0] {
        println!("  p{p:<4} {:>10.2?}", percentile(&times, p));
    }
}
// ANCHOR_END: main

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_of_one_to_ten() {
        let ms: Vec<Duration> =
            (1..=10).map(Duration::from_millis).collect();
        assert_eq!(percentile(&ms, 50.0), Duration::from_millis(5));
        assert_eq!(percentile(&ms, 90.0), Duration::from_millis(9));
        assert_eq!(percentile(&ms, 99.0), Duration::from_millis(10));
        assert_eq!(percentile(&ms, 100.0), Duration::from_millis(10));
        assert_eq!(percentile(&[], 50.0), Duration::ZERO);
    }
}
