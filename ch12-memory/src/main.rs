// Chapter 12: where bytes live, and why it matters for speed.
// Run:  cargo run --release -p ch12-memory
use std::mem::{align_of, size_of};
use std::rc::Rc;
use std::time::Instant;

// ANCHOR: layouts
#[allow(dead_code)]
struct Wasteful {
    a: u8,  // 1 byte
    b: u64, // 8 bytes
    c: u8,  // 1 byte
}

/// `repr(C)` tells Rust: keep the fields in exactly this order.
#[allow(dead_code)]
#[repr(C)]
struct WastefulC {
    a: u8,
    b: u64,
    c: u8,
}

fn sizes() {
    println!("  u8            {:>2} bytes", size_of::<u8>());
    println!("  u64           {:>2} bytes", size_of::<u64>());
    println!("  &u8           {:>2} bytes", size_of::<&u8>());
    println!("  &str          {:>2} bytes", size_of::<&str>());
    println!("  String        {:>2} bytes", size_of::<String>());
    println!("  Vec<u64>      {:>2} bytes", size_of::<Vec<u64>>());
    println!("  Box<u64>      {:>2} bytes", size_of::<Box<u64>>());
    println!("  Option<u64>   {:>2} bytes", size_of::<Option<u64>>());
    println!("  Option<&u8>   {:>2} bytes", size_of::<Option<&u8>>());
    println!(
        "  Wasteful      {:>2} bytes (align {})",
        size_of::<Wasteful>(),
        align_of::<Wasteful>()
    );
    println!("  WastefulC     {:>2} bytes", size_of::<WastefulC>());
}
// ANCHOR_END: layouts

// ANCHOR: stack_heap
fn stack_and_heap() {
    let on_stack = 7u64;
    let boxed = Box::new(7u64);
    let text = String::from("hello");
    println!("  stack value at   {:p}", &on_stack);
    println!("  the Box itself   {:p}", &boxed);
    println!("  what it points to {:p}", &*boxed);
    println!("  String struct    {:p}", &text);
    println!("  its heap bytes   {:p}", text.as_ptr());
}
// ANCHOR_END: stack_heap

// ANCHOR: rc
fn shared_ownership() {
    let a = Rc::new(String::from("shared"));
    println!("  owners: {}", Rc::strong_count(&a));
    let b = Rc::clone(&a); // no deep copy: just count + 1
    println!("  owners: {}", Rc::strong_count(&a));
    println!("  same heap spot? {}", Rc::ptr_eq(&a, &b));
    drop(b);
    println!("  owners: {}", Rc::strong_count(&a));
}
// ANCHOR_END: rc

// ANCHOR: locality
const N: usize = 16_000_000; // 16 million numbers = 128 MB

/// Adds up `data`, visiting it in the order that `route` lists.
fn sum_by_route(data: &[u64], route: &[u32]) -> u64 {
    route.iter().map(|&i| data[i as usize]).sum()
}

/// The numbers 0..n in a scrambled order (a simple shuffle).
fn scrambled(n: usize) -> Vec<u32> {
    let mut route: Vec<u32> = (0..n as u32).collect();
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    for i in (1..n).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        route.swap(i, (seed % (i as u64 + 1)) as usize);
    }
    route
}
// ANCHOR_END: locality

// ANCHOR: main
fn main() {
    println!("-- sizes");
    sizes();
    println!("-- stack and heap");
    stack_and_heap();
    println!("-- Rc");
    shared_ownership();

    println!("-- cache locality ({N} numbers)");
    let data = vec![1u64; N];
    let in_order: Vec<u32> = (0..N as u32).collect();
    let jumping = scrambled(N);

    let start = Instant::now();
    let a = sum_by_route(&data, &in_order);
    let neat = start.elapsed();
    let start = Instant::now();
    let b = sum_by_route(&data, &jumping);
    let messy = start.elapsed();
    assert_eq!(a, b);
    println!("  in order:       {neat:?}");
    println!("  jumping around: {messy:?}");
    println!(
        "  same work, {:.1}x slower",
        messy.as_secs_f64() / neat.as_secs_f64()
    );
}
// ANCHOR_END: main
