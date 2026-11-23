// Chapter 10: sharing data between threads without tears.
// Run:  cargo run --release -p ch10-sharing --bin sharing
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Instant;

const THREADS: u64 = 8;
const PER_THREAD: u64 = 250_000;

// ANCHOR: mutex_counter
/// Eight threads add to one number guarded by a Mutex.
fn mutex_counter() -> u64 {
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..THREADS {
        let counter = Arc::clone(&counter); // one more owner
        handles.push(thread::spawn(move || {
            for _ in 0..PER_THREAD {
                let mut guard = counter.lock().unwrap();
                *guard += 1;
            } // the guard drops here, which unlocks the Mutex
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *counter.lock().unwrap()
}
// ANCHOR_END: mutex_counter

// ANCHOR: atomic_counter
/// The same job with an atomic: no lock, one CPU instruction per add.
fn atomic_counter() -> u64 {
    let counter = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();
    for _ in 0..THREADS {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..PER_THREAD {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::Relaxed)
}
// ANCHOR_END: atomic_counter

// ANCHOR: rwlock
/// Many readers may look at once. A writer waits for a quiet moment.
fn rwlock_demo() {
    let settings = Arc::new(RwLock::new(String::from("v1")));
    let readers: Vec<_> = (0..3)
        .map(|i| {
            let settings = Arc::clone(&settings);
            thread::spawn(move || {
                let guard = settings.read().unwrap();
                println!("  reader {i} sees {}", *guard);
            })
        })
        .collect();
    for r in readers {
        r.join().unwrap();
    }
    *settings.write().unwrap() = String::from("v2");
    println!("  after the write: {}", settings.read().unwrap());
}
// ANCHOR_END: rwlock

// ANCHOR: channel
/// Three workers send results down one channel. Nothing is shared.
fn channel_demo() -> u64 {
    let (tx, rx) = mpsc::channel();
    for id in 0..3u64 {
        let tx = tx.clone(); // each worker gets its own sender
        thread::spawn(move || {
            for n in 1..=3 {
                tx.send((id, n * 10)).unwrap();
            }
        }); // this worker's sender drops when the thread ends
    }
    drop(tx); // drop the original, or the loop below never ends

    let mut sum = 0;
    for (id, value) in rx {
        println!("  worker {id} sent {value}");
        sum += value;
    }
    sum // the loop ended because every sender is gone
}
// ANCHOR_END: channel

// ANCHOR: main
fn main() {
    let expected = THREADS * PER_THREAD;

    let start = Instant::now();
    let total = mutex_counter();
    println!(
        "mutex:  {total} (want {expected}) in {:?}",
        start.elapsed()
    );

    let start = Instant::now();
    let total = atomic_counter();
    println!(
        "atomic: {total} (want {expected}) in {:?}",
        start.elapsed()
    );

    println!("-- RwLock");
    rwlock_demo();
    println!("-- channel");
    println!("  sum = {}", channel_demo());
}
// ANCHOR_END: main

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_update_is_ever_lost() {
        assert_eq!(mutex_counter(), THREADS * PER_THREAD);
        assert_eq!(atomic_counter(), THREADS * PER_THREAD);
        assert_eq!(channel_demo(), 180);
    }
}
