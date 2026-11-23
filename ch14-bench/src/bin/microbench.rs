// microbench: time small pieces of code fairly.
// Run:  cargo run --release -p ch14-bench --bin microbench
use std::collections::{BTreeMap, HashMap};
use std::hint::black_box;
use std::time::{Duration, Instant};

// ANCHOR: bench
/// Runs `work` several times and reports the best and the middle time.
/// The best run is the one least disturbed by other programs.
fn bench<T>(name: &str, runs: usize, mut work: impl FnMut() -> T) {
    let mut times: Vec<Duration> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            // black_box stops the compiler from deleting "unused" work.
            black_box(work());
            start.elapsed()
        })
        .collect();
    times.sort();
    println!(
        "{name:<22} best {:>10.2?}   median {:>10.2?}",
        times[0],
        times[runs / 2]
    );
}
// ANCHOR_END: bench

// ANCHOR: main
fn main() {
    const N: u64 = 100_000;
    let keys: Vec<u64> = (0..N).map(|i| i * 7919 % N).collect();

    let hash: HashMap<u64, u64> = keys.iter().map(|&k| (k, k)).collect();
    let tree: BTreeMap<u64, u64> = keys.iter().map(|&k| (k, k)).collect();
    let list: Vec<(u64, u64)> = keys.iter().map(|&k| (k, k)).collect();

    println!("{N} lookups in a collection of {N} entries");
    bench("HashMap", 11, || {
        keys.iter().filter_map(|k| hash.get(k)).sum::<u64>()
    });
    bench("BTreeMap", 11, || {
        keys.iter().filter_map(|k| tree.get(k)).sum::<u64>()
    });
    // A plain list must be searched from the start every time,
    // so we do 100 times fewer lookups to keep the wait short.
    bench("Vec scan (1,000 only)", 11, || {
        keys.iter()
            .take(1000)
            .filter_map(|k| list.iter().find(|(key, _)| key == k))
            .map(|(_, v)| v)
            .sum::<u64>()
    });
}
// ANCHOR_END: main
