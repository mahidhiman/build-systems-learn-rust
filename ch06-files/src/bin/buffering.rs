// Experiment: how much does buffering matter?
// Run:  cargo run --release -p ch06-files --bin buffering
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::time::Instant;

const LINES: usize = 200_000;

// ANCHOR: unbuffered
/// One write call per line. Each call is a trip into the kernel.
fn write_unbuffered(path: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
    for i in 0..LINES {
        writeln!(file, "line number {i}")?;
    }
    Ok(())
}
// ANCHOR_END: unbuffered

// ANCHOR: buffered
/// Lines pile up in an 8 KB buffer. The kernel is called only when
/// the buffer is full.
fn write_buffered(path: &str) -> io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    for i in 0..LINES {
        writeln!(file, "line number {i}")?;
    }
    file.flush() // push out whatever is left
}
// ANCHOR_END: buffered

// ANCHOR: main
fn main() -> io::Result<()> {
    let path = "buffering-test.txt";

    let start = Instant::now();
    write_unbuffered(path)?;
    let slow = start.elapsed();

    let start = Instant::now();
    write_buffered(path)?;
    let fast = start.elapsed();

    fs::remove_file(path)?;
    println!("unbuffered: {slow:?}");
    println!("buffered:   {fast:?}");
    println!(
        "buffering was {:.0}x faster",
        slow.as_secs_f64() / fast.as_secs_f64()
    );
    Ok(())
}
// ANCHOR_END: main
