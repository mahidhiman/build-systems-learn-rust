// Debug mission: two threads, two locks, one frozen program.
// Run:  cargo run -p ch10-sharing --bin deadlock          (the fix)
//       cargo run -p ch10-sharing --bin deadlock -- bug   (the freeze)
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct Account {
    name: &'static str,
    cents: Mutex<i64>,
}

// ANCHOR: buggy
/// BUG: locks `from` first, then `to`. Two transfers going opposite
/// ways each grab one lock and wait forever for the other.
fn transfer_buggy(from: &Account, to: &Account, amount: i64) {
    let mut a = from.cents.lock().unwrap();
    thread::sleep(Duration::from_millis(50)); // make the bug easy to hit
    let mut b = to.cents.lock().unwrap();
    *a -= amount;
    *b += amount;
}
// ANCHOR_END: buggy

// ANCHOR: fixed
/// FIX: everyone locks in the same order (here: by name).
/// Now nobody can hold the "second" lock while waiting for the "first".
fn transfer(from: &Account, to: &Account, amount: i64) {
    let (first, second) = if from.name < to.name {
        (from, to)
    } else {
        (to, from)
    };
    let mut one = first.cents.lock().unwrap();
    thread::sleep(Duration::from_millis(50));
    let mut two = second.cents.lock().unwrap();
    if from.name < to.name {
        *one -= amount;
        *two += amount;
    } else {
        *two -= amount;
        *one += amount;
    }
}
// ANCHOR_END: fixed

// ANCHOR: main
fn main() {
    let buggy = std::env::args().any(|a| a == "bug");
    let step = if buggy { transfer_buggy } else { transfer };

    let alice = Arc::new(Account {
        name: "alice",
        cents: Mutex::new(1000),
    });
    let bob = Arc::new(Account {
        name: "bob",
        cents: Mutex::new(1000),
    });

    let (a1, b1) = (Arc::clone(&alice), Arc::clone(&bob));
    let t1 = thread::spawn(move || step(&a1, &b1, 300)); // alice -> bob
    let (a2, b2) = (Arc::clone(&alice), Arc::clone(&bob));
    let t2 = thread::spawn(move || step(&b2, &a2, 100)); // bob -> alice

    t1.join().unwrap();
    t2.join().unwrap();
    println!("alice: {}", alice.cents.lock().unwrap());
    println!("bob:   {}", bob.cents.lock().unwrap());
}
// ANCHOR_END: main
