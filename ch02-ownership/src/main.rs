// Chapter 2: ownership experiments. Each function is one small lab.

// ANCHOR: move_demo
fn move_demo() {
    let a = String::from("hello");
    let b = a; // the String MOVES from a to b
    // println!("{a}"); // error[E0382]: borrow of moved value: `a`
    println!("b owns it now: {b}");
}
// ANCHOR_END: move_demo

// ANCHOR: copy_demo
fn copy_demo() {
    let x = 7; // an i32 lives fully on the stack
    let y = x; // so it is COPIED, not moved
    println!("x = {x}, y = {y}"); // both still work
}
// ANCHOR_END: copy_demo

// ANCHOR: clone_demo
fn clone_demo() {
    let a = String::from("hello");
    let b = a.clone(); // a real second copy on the heap
    println!("a = {a}, b = {b}");
}
// ANCHOR_END: clone_demo

// ANCHOR: give_take
fn shout(mut s: String) -> String {
    s.push('!'); // we own s, so we may change it
    s // and we hand it back to the caller
}

fn give_take_demo() {
    let quiet = String::from("fire");
    let loud = shout(quiet); // quiet moves in, a String moves out
    println!("{loud}");
}
// ANCHOR_END: give_take

// ANCHOR: drop_demo
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  dropping {}", self.0);
    }
}

fn drop_demo() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("  inner scope ends");
    } // _b is dropped here
    println!("  outer scope ends");
} // _a is dropped here
// ANCHOR_END: drop_demo

// ANCHOR: grow_demo
fn grow_demo() {
    let mut s = String::new();
    let mut last_cap = s.capacity();
    println!("  len  cap  heap address");
    for i in 0..40 {
        s.push('x');
        if s.capacity() != last_cap {
            last_cap = s.capacity();
            println!("  {:>3}  {:>3}  {:p}", i + 1, last_cap, s.as_ptr());
        }
    }
}
// ANCHOR_END: grow_demo

fn main() {
    println!("-- move");
    move_demo();
    println!("-- copy");
    copy_demo();
    println!("-- clone");
    clone_demo();
    println!("-- give and take");
    give_take_demo();
    println!("-- drop");
    drop_demo();
    println!("-- grow");
    grow_demo();
}
