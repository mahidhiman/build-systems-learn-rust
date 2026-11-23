// Chapter 5: a tiny key-value store you can talk to.
// Traits describe WHAT a store can do. Structs decide HOW.
use std::collections::{BTreeMap, HashMap};
use std::io::{self, BufRead, Write};

// ANCHOR: trait
/// Anything that can remember text under a name.
trait Store {
    fn set(&mut self, key: String, value: String);
    fn get(&self, key: &str) -> Option<&String>;
    fn remove(&mut self, key: &str) -> bool;
    fn keys(&self) -> Vec<&String>;

    /// A default method: every store gets this for free.
    fn count(&self) -> usize {
        self.keys().len()
    }
}
// ANCHOR_END: trait

// ANCHOR: impls
/// Fast lookups. Keys come back in no special order.
#[derive(Default)]
struct HashStore {
    map: HashMap<String, String>,
}

impl Store for HashStore {
    fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }
    fn get(&self, key: &str) -> Option<&String> {
        self.map.get(key)
    }
    fn remove(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }
    fn keys(&self) -> Vec<&String> {
        self.map.keys().collect()
    }
}

/// A little slower, but keys always come back sorted.
#[derive(Default)]
struct SortedStore {
    map: BTreeMap<String, String>,
}

impl Store for SortedStore {
    fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }
    fn get(&self, key: &str) -> Option<&String> {
        self.map.get(key)
    }
    fn remove(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }
    fn keys(&self) -> Vec<&String> {
        self.map.keys().collect()
    }
}
// ANCHOR_END: impls

// ANCHOR: command
/// One line typed by the user, turned into data.
#[derive(Debug, PartialEq)]
enum Command<'a> {
    Set(&'a str, &'a str),
    Get(&'a str),
    Del(&'a str),
    Find(&'a str),
    Count,
    Quit,
}

fn parse_command(line: &str) -> Result<Command<'_>, String> {
    let mut words = line.trim().splitn(3, ' ');
    let name = words.next().unwrap_or("").to_uppercase();
    let a = words.next();
    let b = words.next();
    match (name.as_str(), a, b) {
        ("SET", Some(k), Some(v)) => Ok(Command::Set(k, v)),
        ("GET", Some(k), None) => Ok(Command::Get(k)),
        ("DEL", Some(k), None) => Ok(Command::Del(k)),
        ("FIND", Some(p), None) => Ok(Command::Find(p)),
        ("COUNT", None, None) => Ok(Command::Count),
        ("QUIT", None, None) => Ok(Command::Quit),
        ("", _, _) => Err("type a command".to_string()),
        _ => Err(format!("I do not understand: {}", line.trim())),
    }
}
// ANCHOR_END: command

// ANCHOR: run
/// Runs one command against ANY store. `S: Store` is a generic bound:
/// the compiler builds a separate, fast copy of this function per store.
fn run<S: Store>(store: &mut S, cmd: Command<'_>) -> String {
    match cmd {
        Command::Set(k, v) => {
            store.set(k.to_string(), v.to_string());
            "OK".to_string()
        }
        Command::Get(k) => match store.get(k) {
            Some(v) => v.clone(),
            None => "(nothing)".to_string(),
        },
        Command::Del(k) => {
            if store.remove(k) { "1" } else { "0" }.to_string()
        }
        Command::Find(prefix) => {
            // An iterator chain: filter, turn into text, join.
            let mut hits: Vec<&str> = store
                .keys()
                .into_iter()
                .filter(|k| k.starts_with(prefix))
                .map(|k| k.as_str())
                .collect();
            hits.sort();
            hits.join(" ")
        }
        Command::Count => store.count().to_string(),
        Command::Quit => "bye".to_string(),
    }
}
// ANCHOR_END: run

// ANCHOR: main
fn main() -> io::Result<()> {
    // Pick the store with a command-line flag.
    let sorted = std::env::args().any(|a| a == "--sorted");
    let mut hash = HashStore::default();
    let mut tree = SortedStore::default();

    let stdin = io::stdin();
    let mut out = io::stdout();
    write!(out, "> ")?;
    out.flush()?;
    for line in stdin.lock().lines() {
        let line = line?;
        match parse_command(&line) {
            Ok(Command::Quit) => break,
            Ok(cmd) if sorted => {
                writeln!(out, "{}", run(&mut tree, cmd))?
            }
            Ok(cmd) => writeln!(out, "{}", run(&mut hash, cmd))?,
            Err(msg) => writeln!(out, "error: {msg}")?,
        }
        write!(out, "> ")?;
        out.flush()?;
    }
    Ok(())
}
// ANCHOR_END: main

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    // One test body, checked against every kind of store.
    fn exercise<S: Store>(mut s: S) {
        assert_eq!(run(&mut s, Command::Set("cat", "meow")), "OK");
        assert_eq!(run(&mut s, Command::Set("cow", "moo")), "OK");
        assert_eq!(run(&mut s, Command::Set("dog", "woof")), "OK");
        assert_eq!(run(&mut s, Command::Get("cow")), "moo");
        assert_eq!(run(&mut s, Command::Get("fox")), "(nothing)");
        assert_eq!(run(&mut s, Command::Find("c")), "cat cow");
        assert_eq!(run(&mut s, Command::Del("cat")), "1");
        assert_eq!(run(&mut s, Command::Del("cat")), "0");
        assert_eq!(run(&mut s, Command::Count), "2");
    }

    #[test]
    fn hash_store_works() {
        exercise(HashStore::default());
    }

    #[test]
    fn sorted_store_works() {
        exercise(SortedStore::default());
    }
    // ANCHOR_END: tests

    #[test]
    fn parses_commands() {
        assert_eq!(
            parse_command("set a b c"),
            Ok(Command::Set("a", "b c"))
        );
        assert_eq!(parse_command("GET a"), Ok(Command::Get("a")));
        assert_eq!(parse_command("count"), Ok(Command::Count));
        assert!(parse_command("GET").is_err());
        assert!(parse_command("").is_err());
    }
}
