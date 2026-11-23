// Chapter 9: first steps with threads.
// Run:  cargo run --release -p ch09-threads --bin basics
use std::thread;
use std::time::{Duration, Instant};

// ANCHOR: spawn
fn spawn_demo() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  helper: step {i}");
            thread::sleep(Duration::from_millis(10));
        }
        42 // a thread can hand back a value
    });

    for i in 1..=3 {
        println!("  main:   step {i}");
        thread::sleep(Duration::from_millis(10));
    }

    let answer = handle.join().unwrap(); // wait for the helper
    println!("  helper returned {answer}");
}
// ANCHOR_END: spawn

// ANCHOR: move_demo
fn move_demo() {
    let names = vec!["Ada", "Grace", "Linus"];
    // `move` gives the closure ownership of `names`.
    // Without it: error[E0373]: closure may outlive the current function.
    let handle = thread::spawn(move || {
        println!("  the thread owns {names:?}");
    });
    handle.join().unwrap();
}
// ANCHOR_END: move_demo

// ANCHOR: is_prime
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}
// ANCHOR_END: is_prime

// ANCHOR: scoped
/// Counts primes below `limit` using `workers` threads.
fn count_primes(limit: u64, workers: u64) -> usize {
    let chunk = limit / workers;
    // Scoped threads may BORROW from this function, because the scope
    // promises they all finish before it returns.
    thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                let start = w * chunk;
                let end = if w == workers - 1 {
                    limit
                } else {
                    start + chunk
                };
                s.spawn(move || {
                    (start..end).filter(|&n| is_prime(n)).count()
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}
// ANCHOR_END: scoped

// ANCHOR: main
fn main() {
    println!("-- spawn and join");
    spawn_demo();
    println!("-- move");
    move_demo();

    println!("-- counting primes below 5,000,000");
    let cores =
        thread::available_parallelism().map_or(4, |n| n.get() as u64);
    for workers in [1, 2, 4, cores] {
        let start = Instant::now();
        let primes = count_primes(5_000_000, workers);
        println!(
            "  {workers:>2} thread(s): {primes} primes in {:?}",
            start.elapsed()
        );
    }
}
// ANCHOR_END: main

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_answer_with_any_number_of_threads() {
        assert_eq!(count_primes(10_000, 1), 1229);
        assert_eq!(count_primes(10_000, 3), 1229);
        assert_eq!(count_primes(10_000, 8), 1229);
    }
}
