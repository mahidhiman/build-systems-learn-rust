//! An LRU cache: when it is full, it forgets whatever was used
//! least recently. Every operation takes the same short time, no
//! matter how many entries it holds.
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;

// ANCHOR: types
/// "No slot": the end of the list.
const NONE: usize = usize::MAX;

/// One entry, living in a slot of the `slots` vector. `prev` and
/// `next` are slot numbers, not pointers.
struct Slot<K, V> {
    key: K,
    value: V,
    weight: usize,
    prev: usize,
    next: usize,
}

pub struct LruCache<K, V> {
    map: HashMap<K, usize>, // key -> slot number
    slots: Vec<Slot<K, V>>, // all entries, packed side by side
    free: Vec<usize>,       // slot numbers ready for reuse
    head: usize,            // most recently used
    tail: usize,            // least recently used
    weight: usize,          // total weight stored right now
    max_weight: usize,      // the budget
    pub hits: u64,
    pub misses: u64,
}
// ANCHOR_END: types

// ANCHOR: basics
impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// A cache that holds at most `max_weight` units. Give every
    /// entry weight 1 to limit the count, or use byte sizes to
    /// limit memory.
    pub fn new(max_weight: usize) -> Self {
        LruCache {
            map: HashMap::new(),
            slots: Vec::new(),
            free: Vec::new(),
            head: NONE,
            tail: NONE,
            weight: 0,
            max_weight,
            hits: 0,
            misses: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn weight(&self) -> usize {
        self.weight
    }
    // ANCHOR_END: basics

    // ANCHOR: links
    /// Unhooks slot `i` from the list. Its neighbors join hands.
    fn detach(&mut self, i: usize) {
        let (prev, next) = (self.slots[i].prev, self.slots[i].next);
        match prev {
            NONE => self.head = next,
            p => self.slots[p].next = next,
        }
        match next {
            NONE => self.tail = prev,
            n => self.slots[n].prev = prev,
        }
    }

    /// Hooks slot `i` in at the front: it is now the freshest entry.
    fn push_front(&mut self, i: usize) {
        self.slots[i].prev = NONE;
        self.slots[i].next = self.head;
        match self.head {
            NONE => self.tail = i,
            h => self.slots[h].prev = i,
        }
        self.head = i;
    }
    // ANCHOR_END: links

    // ANCHOR: get
    /// Looks a key up. A hit also marks the entry as freshly used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        match self.map.get(key).copied() {
            Some(i) => {
                self.hits += 1;
                self.detach(i);
                self.push_front(i);
                Some(&self.slots[i].value)
            }
            None => {
                self.misses += 1;
                None
            }
        }
    }
    // ANCHOR_END: get

    // ANCHOR: put
    /// Stores a value. Returns false if it can never fit.
    pub fn put(&mut self, key: K, value: V, weight: usize) -> bool {
        if weight > self.max_weight {
            return false;
        }
        self.remove(&key); // replacing? drop the old entry first
        while self.weight + weight > self.max_weight {
            self.evict_oldest();
        }
        let slot = Slot {
            key: key.clone(),
            value,
            weight,
            prev: NONE,
            next: NONE,
        };
        let i = match self.free.pop() {
            Some(i) => {
                self.slots[i] = slot; // reuse an empty slot
                i
            }
            None => {
                self.slots.push(slot);
                self.slots.len() - 1
            }
        };
        self.map.insert(key, i);
        self.weight += weight;
        self.push_front(i);
        true
    }
    // ANCHOR_END: put

    // ANCHOR: remove
    pub fn remove(&mut self, key: &K) -> bool {
        match self.map.remove(key) {
            Some(i) => {
                self.detach(i);
                self.weight -= self.slots[i].weight;
                self.free.push(i);
                true
            }
            None => false,
        }
    }

    fn evict_oldest(&mut self) {
        let key = self.slots[self.tail].key.clone();
        self.remove(&key);
    }
    // ANCHOR_END: remove

    /// Keys from freshest to oldest. Handy in tests.
    pub fn keys_by_age(&self) -> Vec<K> {
        let mut keys = Vec::new();
        let mut i = self.head;
        while i != NONE {
            keys.push(self.slots[i].key.clone());
            i = self.slots[i].next;
        }
        keys
    }
}

// ANCHOR: shared
/// A cache many threads can use at once. The keys are split over
/// several small caches ("shards"), each with its own lock, so two
/// threads rarely wait for each other.
pub struct SharedCache<V> {
    shards: Vec<Mutex<LruCache<String, V>>>,
}

impl<V: Clone> SharedCache<V> {
    pub fn new(max_weight: usize, shards: usize) -> Self {
        let shards = shards.max(1);
        let each = max_weight / shards;
        SharedCache {
            shards: (0..shards)
                .map(|_| Mutex::new(LruCache::new(each)))
                .collect(),
        }
    }

    fn shard(&self, key: &str) -> &Mutex<LruCache<String, V>> {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        &self.shards[hasher.finish() as usize % self.shards.len()]
    }

    /// Returns a clone, so the lock is released before we return.
    pub fn get(&self, key: &str) -> Option<V> {
        let mut cache = self.shard(key).lock().unwrap();
        cache.get(&key.to_string()).cloned()
    }

    pub fn put(&self, key: &str, value: V, weight: usize) -> bool {
        let mut cache = self.shard(key).lock().unwrap();
        cache.put(key.to_string(), value, weight)
    }

    pub fn remove(&self, key: &str) -> bool {
        self.shard(key).lock().unwrap().remove(&key.to_string())
    }

    /// (entries, weight, hits, misses) added up over all shards.
    pub fn stats(&self) -> (usize, usize, u64, u64) {
        let mut total = (0, 0, 0, 0);
        for shard in &self.shards {
            let c = shard.lock().unwrap();
            total.0 += c.len();
            total.1 += c.weight();
            total.2 += c.hits;
            total.3 += c.misses;
        }
        total
    }
}
// ANCHOR_END: shared

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn forgets_the_least_recently_used() {
        let mut c = LruCache::new(3);
        c.put("a", 1, 1);
        c.put("b", 2, 1);
        c.put("c", 3, 1);
        assert_eq!(c.get(&"a"), Some(&1)); // "a" is fresh again
        c.put("d", 4, 1); // full: "b" is the oldest, so it goes
        assert_eq!(c.get(&"b"), None);
        assert_eq!(c.keys_by_age(), vec!["d", "a", "c"]);
        assert_eq!((c.hits, c.misses), (1, 1));
    }

    #[test]
    fn respects_a_byte_budget() {
        let mut c = LruCache::new(100);
        assert!(c.put("big", vec![0u8; 60], 60));
        assert!(c.put("mid", vec![0u8; 30], 30));
        assert!(c.put("new", vec![0u8; 50], 50)); // evicts "big"
        assert_eq!(c.keys_by_age(), vec!["new", "mid"]);
        assert_eq!(c.weight(), 80);
        assert!(!c.put("huge", vec![0u8; 101], 101)); // can never fit
    }

    #[test]
    fn replacing_a_key_does_not_leak_weight() {
        let mut c = LruCache::new(10);
        c.put("k", "old", 4);
        c.put("k", "new", 6);
        assert_eq!((c.len(), c.weight()), (1, 6));
        assert_eq!(c.get(&"k"), Some(&"new"));
    }

    #[test]
    fn slots_are_reused_not_leaked() {
        let mut c = LruCache::new(2);
        for i in 0..1000 {
            c.put(i, i, 1);
        }
        assert_eq!(c.len(), 2);
        assert!(c.slots.len() <= 3); // the arena did not grow
    }

    #[test]
    fn shared_cache_survives_many_threads() {
        let cache = Arc::new(SharedCache::new(8_000, 8));
        let handles: Vec<_> = (0..8)
            .map(|t| {
                let cache = Arc::clone(&cache);
                thread::spawn(move || {
                    for i in 0..1000 {
                        let key = format!("{t}-{i}");
                        cache.put(&key, i, 1);
                        assert_eq!(cache.get(&key), Some(i));
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        let (entries, weight, hits, _) = cache.stats();
        assert_eq!(entries, weight);
        assert!(entries <= 8_000);
        assert_eq!(hits, 8_000);
    }
}
// ANCHOR_END: tests
