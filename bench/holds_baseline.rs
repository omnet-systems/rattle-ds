//! Times containers from Rust's library, or written by hand, on the same work:
//! `rustc -O bench/holds_baseline.rs -o build/holds && build/holds`.

mod holds_data;

use holds_data::{numbers, time, COUNT};
use std::collections::{BTreeMap, HashMap, VecDeque};

fn main() {
    let only = std::env::args().nth(1).unwrap_or(String::new());
    let wanted = |name: &str| only.is_empty() || only.as_str() == name;
    if wanted("ring_buffer") {
        let items = numbers(1 << 20);
        for size in [16usize, 1000] {
            time(&format!("ring_buffer push {size}"), COUNT, || {
                let mut ring = VecDeque::with_capacity(size);
                let mut sum = 0usize;
                for &x in &items {
                    if ring.len() == size {
                        sum = sum.wrapping_add(ring.pop_front().unwrap());
                    }
                    ring.push_back(x);
                }
                sum
            });
            let mut ring = VecDeque::with_capacity(size);
            for &x in &items {
                if ring.len() == size {
                    ring.pop_front();
                }
                ring.push_back(x);
            }
            time(&format!("ring_buffer get {size}"), COUNT, || {
                let mut sum = 0usize;
                for &x in &items {
                    if let Some(y) = ring.get(x % size) {
                        sum = sum.wrapping_add(*y);
                    }
                }
                sum
            });
        }
    }
    if wanted("bit_set") {
        let items = numbers(1 << 20);
        time("bit_set insert", COUNT, || {
            let mut set = Bits::new(1 << 20);
            let mut new = 0;
            for &x in &items {
                new += set.insert(x) as usize;
            }
            new
        });
        let mut set = Bits::new(1 << 20);
        for &x in &items {
            set.insert(x);
        }
        let others = numbers((1 << 20) - 3);
        time("bit_set contains", COUNT, || {
            let mut there = 0;
            for &x in &others {
                there += set.contains(x) as usize;
            }
            there
        });
        time("bit_set each", set.count(), || {
            let mut sum = 0usize;
            let mut from = 0;
            while let Some(x) = set.next(from) {
                sum = sum.wrapping_add(x);
                from = x + 1;
            }
            sum
        });
        time("bit_set count, a word", 1 << 14, || set.count());
    }
    if wanted("flat_map") {
        for size in [16usize, 256, 4096] {
            let items = numbers(size * 2);
            time(&format!("flat_map (BTreeMap) change {size}"), COUNT, || {
                let mut map = BTreeMap::new();
                let mut sum = 0usize;
                for &x in &items {
                    if x % 2 == 0 {
                        map.insert(x, x);
                    } else if let Some(y) = map.remove(&(x - 1)) {
                        sum = sum.wrapping_add(y);
                    }
                }
                sum
            });
            let mut map = BTreeMap::new();
            for &x in &items {
                map.insert(x, x);
            }
            time(&format!("flat_map (BTreeMap) get {size}"), COUNT, || {
                let mut sum = 0usize;
                for &x in &items {
                    if let Some(y) = map.get(&x) {
                        sum = sum.wrapping_add(*y);
                    }
                }
                sum
            });
        }
    }
    if wanted("flat_map") {
        for size in [16usize, 256, 4096] {
            let items = numbers(size * 2);
            time(&format!("flat_map (sorted Vec) change {size}"), COUNT, || {
                let mut map = Sorted::new();
                let mut sum = 0usize;
                for &x in &items {
                    if x % 2 == 0 {
                        map.insert(x, x);
                    } else if let Some(y) = map.remove(&(x - 1)) {
                        sum = sum.wrapping_add(y);
                    }
                }
                sum
            });
            let mut map = Sorted::new();
            for &x in &items {
                map.insert(x, x);
            }
            time(&format!("flat_map (sorted Vec) get {size}"), COUNT, || {
                let mut sum = 0usize;
                for &x in &items {
                    if let Some(y) = map.get(&x) {
                        sum = sum.wrapping_add(*y);
                    }
                }
                sum
            });
        }
    }
    if wanted("slab") {
        for size in [100usize, 10_000] {
            let items = numbers(size);
            time(&format!("slab change {size}"), COUNT, || {
                let mut slab = Slots::new();
                let mut sum = 0usize;
                for &x in &items {
                    match slab.remove(x) {
                        Some(y) => sum = sum.wrapping_add(y),
                        None => sum += slab.insert(x),
                    }
                }
                sum
            });
            let mut slab = Slots::new();
            for &x in &items {
                slab.insert(x);
            }
            time(&format!("slab get {size}"), COUNT, || {
                let mut sum = 0usize;
                for &x in &items {
                    if let Some(y) = slab.get(x) {
                        sum = sum.wrapping_add(*y);
                    }
                }
                sum
            });
        }
    }
    if wanted("lru_cache") {
        for size in [100usize, 10_000, 100_000] {
            let items = numbers(size + size / 4);
            time(&format!("lru_cache get or insert {size}"), COUNT, || {
                let mut cache = Lru::new(size);
                let mut hits = 0usize;
                for &x in &items {
                    if cache.get(&x).is_some() {
                        hits += 1;
                    } else {
                        cache.insert(x, x);
                    }
                }
                hits
            });
        }
    }
    if wanted("grid") {
        for size in [32usize, 256] {
            let cells: Vec<f64> = numbers(100).into_iter().take(size * size).map(|x| x as f64).collect();
            let a = cells;
            time(&format!("grid product {size}"), size * size * size, || product(&a, &a, size));
            time(&format!("grid by columns {size}"), size * size, || corner_sum(&a, size));
        }
    }
    if wanted("min_queue") {
        let items = numbers(1 << 20);
        for size in [16usize, 1000] {
            time(&format!("min_queue window {size}"), COUNT, || {
                let mut queue = Least::new();
                let mut sum = 0usize;
                for &x in &items {
                    queue.push(x);
                    if queue.len() > size {
                        queue.pop();
                    }
                    sum = sum.wrapping_add(*queue.min().unwrap());
                }
                sum
            });
        }
    }
}

fn product(a: &[f64], b: &[f64], size: usize) -> usize {
    let mut c = vec![0.0; size * size];
    for i in 0..size {
        for k in 0..size {
            let x = a[i * size + k];
            for j in 0..size {
                c[i * size + j] += x * b[k * size + j];
            }
        }
    }
    c[size / 2 * size + size / 3] as usize
}

fn corner_sum(a: &[f64], size: usize) -> usize {
    let mut sum = 0.0;
    for col in 0..size {
        for row in 0..size {
            sum += a[row * size + col];
        }
    }
    sum as usize
}

/// Bits in words, written by hand. A number that is too large is no member, as in the other program.
struct Bits {
    words: Vec<u64>,
    size: usize,
}

impl Bits {
    fn new(size: usize) -> Bits {
        Bits { words: vec![0; size / 64 + 1], size }
    }

    fn insert(&mut self, i: usize) -> bool {
        if i >= self.size {
            return false;
        }
        let word = &mut self.words[i / 64];
        let was = *word;
        *word |= 1 << (i % 64);
        *word != was
    }

    fn contains(&self, i: usize) -> bool {
        i < self.size && self.words[i / 64] >> (i % 64) & 1 == 1
    }

    fn count(&self) -> usize {
        self.words.iter().map(|word| word.count_ones() as usize).sum()
    }

    fn next(&self, from: usize) -> Option<usize> {
        let mut at = from / 64;
        let mut word = *self.words.get(at)? & (!0 << (from % 64));
        while word == 0 {
            at += 1;
            word = *self.words.get(at)?;
        }
        Some(at * 64 + word.trailing_zeros() as usize)
    }
}

/// A map in a sorted `Vec`.
struct Sorted {
    entries: Vec<(usize, usize)>,
}

impl Sorted {
    fn new() -> Sorted {
        Sorted { entries: Vec::new() }
    }

    fn get(&self, key: &usize) -> Option<&usize> {
        self.entries.binary_search_by(|entry| entry.0.cmp(key)).ok().map(|at| &self.entries[at].1)
    }

    fn insert(&mut self, key: usize, value: usize) -> Option<usize> {
        match self.entries.binary_search_by(|entry| entry.0.cmp(&key)) {
            Ok(at) => Some(std::mem::replace(&mut self.entries[at].1, value)),
            Err(at) => {
                self.entries.insert(at, (key, value));
                None
            }
        }
    }

    fn remove(&mut self, key: &usize) -> Option<usize> {
        self.entries.binary_search_by(|entry| entry.0.cmp(key)).ok().map(|at| self.entries.remove(at).1)
    }
}

/// Slots and a list of the free ones.
struct Slots {
    slots: Vec<Option<usize>>,
    free: Vec<usize>,
}

impl Slots {
    fn new() -> Slots {
        Slots { slots: Vec::new(), free: Vec::new() }
    }

    fn get(&self, key: usize) -> Option<&usize> {
        self.slots.get(key)?.as_ref()
    }

    fn insert(&mut self, value: usize) -> usize {
        match self.free.pop() {
            Some(key) => {
                self.slots[key] = Some(value);
                key
            }
            None => {
                self.slots.push(Some(value));
                self.slots.len() - 1
            }
        }
    }

    fn remove(&mut self, key: usize) -> Option<usize> {
        let value = self.slots.get_mut(key)?.take()?;
        self.free.push(key);
        Some(value)
    }
}

/// A `HashMap` to nodes that are linked by their numbers.
struct Lru {
    places: HashMap<usize, usize>,
    nodes: Vec<Node>,
    capacity: usize,
    first: usize,
    last: usize,
}

struct Node {
    key: usize,
    value: usize,
    next: usize,
    prev: usize,
}

const NONE: usize = usize::MAX;

impl Lru {
    fn new(capacity: usize) -> Lru {
        Lru { places: HashMap::with_capacity(capacity), nodes: Vec::with_capacity(capacity), capacity, first: NONE, last: NONE }
    }

    fn unlink(&mut self, at: usize) {
        let (next, prev) = (self.nodes[at].next, self.nodes[at].prev);
        if prev == NONE {
            self.first = next;
        } else {
            self.nodes[prev].next = next;
        }
        if next == NONE {
            self.last = prev;
        } else {
            self.nodes[next].prev = prev;
        }
    }

    fn link(&mut self, at: usize) {
        self.nodes[at].prev = NONE;
        self.nodes[at].next = self.first;
        if self.first == NONE {
            self.last = at;
        } else {
            let first = self.first;
            self.nodes[first].prev = at;
        }
        self.first = at;
    }

    fn get(&mut self, key: &usize) -> Option<&usize> {
        let at = *self.places.get(key)?;
        if self.first != at {
            self.unlink(at);
            self.link(at);
        }
        Some(&self.nodes[at].value)
    }

    fn insert(&mut self, key: usize, value: usize) {
        if let Some(&at) = self.places.get(&key) {
            self.nodes[at].value = value;
            self.unlink(at);
            self.link(at);
            return;
        }
        let at = if self.nodes.len() == self.capacity {
            let at = self.last;
            self.unlink(at);
            self.places.remove(&self.nodes[at].key);
            self.nodes[at].key = key;
            self.nodes[at].value = value;
            at
        } else {
            self.nodes.push(Node { key, value, next: NONE, prev: NONE });
            self.nodes.len() - 1
        };
        self.places.insert(key, at);
        self.link(at);
    }
}

/// A queue, and those of its items that are less than every later one.
struct Least {
    items: VecDeque<usize>,
    least: VecDeque<usize>,
}

impl Least {
    fn new() -> Least {
        Least { items: VecDeque::new(), least: VecDeque::new() }
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn push(&mut self, item: usize) {
        while self.least.back().is_some_and(|last| *last > item) {
            self.least.pop_back();
        }
        self.least.push_back(item);
        self.items.push_back(item);
    }

    fn pop(&mut self) -> Option<usize> {
        let item = self.items.pop_front()?;
        if self.least.front() == Some(&item) {
            self.least.pop_front();
        }
        Some(item)
    }

    fn min(&self) -> Option<&usize> {
        self.least.front()
    }
}
