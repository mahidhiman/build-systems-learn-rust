// logscan: print the lines of a file that contain a word.
// Run:  cargo run -p ch06-files --bin logscan -- ERROR server.log
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};

// ANCHOR: scan
/// Reads `input` one line at a time and writes matching lines to `out`.
/// It never holds more than one line in memory, so it can scan a file
/// far bigger than your RAM.
fn scan<R: BufRead, W: Write>(
    input: R,
    out: &mut W,
    word: &str,
) -> io::Result<usize> {
    let mut hits = 0;
    for (number, line) in input.lines().enumerate() {
        let line = line?;
        if line.contains(word) {
            hits += 1;
            writeln!(out, "{:>6}: {line}", number + 1)?;
        }
    }
    Ok(hits)
}
// ANCHOR_END: scan

// ANCHOR: main
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: logscan <word> <file>");
        std::process::exit(2);
    }
    let file = File::open(&args[2])?;
    let reader = BufReader::new(file);
    let mut out = BufWriter::new(io::stdout().lock());

    let hits = scan(reader, &mut out, &args[1])?;
    out.flush()?;
    eprintln!("{hits} matching lines");
    Ok(())
}
// ANCHOR_END: main

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_lines_and_numbers_them() {
        // A byte slice can stand in for a file: both implement BufRead.
        let log = b"ok start\nERROR disk full\nok done\nERROR again\n";
        let mut out = Vec::new();
        let hits = scan(&log[..], &mut out, "ERROR").unwrap();
        assert_eq!(hits, 2);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            text,
            "     2: ERROR disk full\n     4: ERROR again\n"
        );
    }
}
// ANCHOR_END: tests
