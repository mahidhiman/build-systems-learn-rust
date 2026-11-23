// tally: count the lines, words, and bytes in a file.
// Run it like this:  cargo run -p ch01-tally -- notes.txt
use std::env;
use std::fs;
use std::process;

// ANCHOR: count
/// Counts lines, words, and bytes in a piece of text.
fn count(text: &str) -> (usize, usize, usize) {
    let mut lines = 0;
    let mut words = 0;
    for line in text.lines() {
        lines += 1;
        words += line.split_whitespace().count();
    }
    (lines, words, text.len())
}
// ANCHOR_END: count

// ANCHOR: main
fn main() {
    // The first argument is the program's own name, so skip it.
    let path = match env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: tally <file>");
            process::exit(2);
        }
    };

    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("tally: cannot read {path}: {e}");
            process::exit(1);
        }
    };

    let (lines, words, bytes) = count(&text);
    println!("{lines} lines, {words} words, {bytes} bytes  {path}");
}
// ANCHOR_END: main

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_a_small_text() {
        assert_eq!(count("one two\nthree\n"), (2, 3, 14));
    }

    #[test]
    fn empty_text_is_all_zeros() {
        assert_eq!(count(""), (0, 0, 0));
    }
}
// ANCHOR_END: tests
