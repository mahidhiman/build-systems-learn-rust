//! Worked answers to the challenges. Every answer here has a test.
#![allow(dead_code)]
use std::future::Future;
use std::panic::{self, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::mpsc;
use std::task::{Context, Poll};
use std::thread;

// ANCHOR: c1_3
/// Challenge 1.3: lines, words, bytes, and the longest line.
fn count(text: &str) -> (usize, usize, usize, usize) {
    let mut lines = 0;
    let mut words = 0;
    let mut longest = 0;
    for line in text.lines() {
        lines += 1;
        words += line.split_whitespace().count();
        if line.len() > longest {
            longest = line.len();
        }
    }
    (lines, words, text.len(), longest)
}
// ANCHOR_END: c1_3

// ANCHOR: c3_4
/// Challenge 3.4: split a path at its question mark.
fn split_query(path: &str) -> (&str, Option<&str>) {
    match path.split_once('?') {
        Some((before, after)) => (before, Some(after)),
        None => (path, None),
    }
}
// ANCHOR_END: c3_4

// ANCHOR: c4_3
/// Challenge 4.3: the pairs in a query string.
fn query(path: &str) -> Vec<(&str, &str)> {
    match path.split_once('?') {
        Some((_, q)) => {
            q.split('&').filter_map(|p| p.split_once('=')).collect()
        }
        None => Vec::new(),
    }
}
// ANCHOR_END: c4_3

// ANCHOR: c5_3
/// Challenge 5.3: a store that is just a list of pairs.
#[derive(Default)]
struct VecStore {
    items: Vec<(String, String)>,
}

impl VecStore {
    fn set(&mut self, key: String, value: String) {
        match self.items.iter_mut().find(|(k, _)| *k == key) {
            Some(pair) => pair.1 = value, // the key exists: replace
            None => self.items.push((key, value)),
        }
    }

    fn get(&self, key: &str) -> Option<&String> {
        self.items.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn remove(&mut self, key: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|(k, _)| k != key);
        self.items.len() != before
    }
}
// ANCHOR_END: c5_3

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

// ANCHOR: c9_4
/// Challenge 9.4: a fair split. Worker `w` takes every number
/// whose remainder is `w`, so each gets small and large numbers.
fn count_primes_fair(limit: u64, workers: u64) -> usize {
    thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                s.spawn(move || {
                    (w..limit)
                        .step_by(workers as usize)
                        .filter(|&n| is_prime(n))
                        .count()
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}
// ANCHOR_END: c9_4

// ANCHOR: c10_5
/// Challenge 10.5: numbers -> squares -> sum, over two channels.
fn pipeline() -> u64 {
    let (to_squarer, numbers) = mpsc::channel::<u64>();
    let (to_main, squares) = mpsc::channel::<u64>();

    thread::spawn(move || {
        for n in 1..=100 {
            to_squarer.send(n).unwrap();
        }
    }); // to_squarer drops here, which ends the next loop

    thread::spawn(move || {
        for n in numbers {
            to_main.send(n * n).unwrap();
        }
    }); // to_main drops here, which ends the sum below

    squares.iter().sum()
}
// ANCHOR_END: c10_5

// ANCHOR: c11_4
/// Challenge 11.4: run a job, and survive if it panics.
/// Returns true when the job finished normally.
fn run_job(job: Box<dyn FnOnce() + Send>) -> bool {
    panic::catch_unwind(AssertUnwindSafe(job)).is_ok()
}
// ANCHOR_END: c11_4

// ANCHOR: c15_4
/// Challenge 15.4: a future that is ready when both parts are.
struct Both<A, B> {
    a: Option<A>, // None once that part has finished
    b: Option<B>,
}

impl<A, B> Future for Both<A, B>
where
    A: Future<Output = ()> + Unpin,
    B: Future<Output = ()> + Unpin,
{
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = &mut *self;
        if let Some(a) = &mut this.a
            && Pin::new(a).poll(cx).is_ready()
        {
            this.a = None;
        }
        if let Some(b) = &mut this.b
            && Pin::new(b).poll(cx).is_ready()
        {
            this.b = None;
        }
        if this.a.is_none() && this.b.is_none() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}
// ANCHOR_END: c15_4

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::ready;
    use std::task::Waker;

    #[test]
    fn c1_3_longest_line() {
        assert_eq!(count("hi\nlonger line\n"), (2, 3, 15, 11));
        assert_eq!(count("a\n\n\n").0, 3); // Debug Mission 1.2
    }

    #[test]
    fn c3_4_split_query() {
        assert_eq!(split_query("/s?q=crabs"), ("/s", Some("q=crabs")));
        assert_eq!(split_query("/s"), ("/s", None));
        assert_eq!(split_query("/s?"), ("/s", Some("")));
    }

    #[test]
    fn c4_3_query_pairs() {
        assert_eq!(
            query("/search?q=crabs&page=2"),
            vec![("q", "crabs"), ("page", "2")]
        );
        assert!(query("/search").is_empty());
        assert_eq!(query("/s?broken&a=1"), vec![("a", "1")]);
    }

    #[test]
    fn c5_3_vec_store() {
        let mut s = VecStore::default();
        s.set("cat".into(), "meow".into());
        s.set("cat".into(), "purr".into());
        assert_eq!(s.get("cat"), Some(&"purr".to_string()));
        assert_eq!(s.items.len(), 1);
        assert!(s.remove("cat"));
        assert!(!s.remove("cat"));
    }

    #[test]
    fn c9_4_fair_split_counts_the_same() {
        assert_eq!(count_primes_fair(10_000, 1), 1229);
        assert_eq!(count_primes_fair(10_000, 8), 1229);
    }

    #[test]
    fn c10_5_pipeline_total() {
        assert_eq!(pipeline(), 338_350);
    }

    #[test]
    fn c11_4_a_panic_is_caught() {
        assert!(run_job(Box::new(|| {})));
        assert!(!run_job(Box::new(|| panic!("boom"))));
        assert!(run_job(Box::new(|| {}))); // still working afterwards
    }

    #[test]
    fn c15_4_both_finishes_when_both_do() {
        let mut both = Both {
            a: Some(ready(())),
            b: Some(ready(())),
        };
        let mut cx = Context::from_waker(Waker::noop());
        assert!(Pin::new(&mut both).poll(&mut cx).is_ready());
    }
}
