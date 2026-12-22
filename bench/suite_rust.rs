//! Rust's side of `scripts/bench`: its standard library where that has the thing, and else the plain code that
//! a good programmer would write.

mod suite_data;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};
use suite_data::*;

fn sort() {
    measure(wide_numbers, |items| {
        items.sort_unstable();
        mix_all(items)
    });
}

fn sort_short() {
    measure(wide_numbers, |items| {
        for part in items.chunks_exact_mut(100) {
            part.sort_unstable();
        }
        mix_all(items)
    });
}

fn stable_sort() {
    measure(wide_numbers, |items| {
        items.sort();
        mix_all(items)
    });
}

fn radix_sort(items: &mut Vec<u64>) {
    let most = items.iter().copied().max().unwrap_or(0);
    let mut spare = vec![0; items.len()];
    let mut shift = 0;
    while shift < 64 && most >> shift > 0 {
        let mut places = [0usize; 256];
        for item in items.iter() {
            places[(item >> shift) as usize & 255] += 1;
        }
        let mut total = 0;
        for place in places.iter_mut() {
            let count = *place;
            *place = total;
            total += count;
        }
        for &item in items.iter() {
            let place = &mut places[(item >> shift) as usize & 255];
            spare[*place] = item;
            *place += 1;
        }
        std::mem::swap(items, &mut spare);
        shift += 8;
    }
}

fn radix() {
    measure(small_numbers, |items| {
        radix_sort(items);
        mix_all(items)
    });
}

fn binary_search() {
    measure(searches, |(items, keys)| {
        let mut sum = 0;
        for key in keys.iter() {
            sum = mix(sum, items.partition_point(|item| item < key) as u64);
        }
        sum
    });
}

fn heap() {
    measure(heap_numbers, |items| {
        let mut heap = BinaryHeap::new();
        for &item in items.iter() {
            heap.push(Reverse(item));
        }
        let mut sum = 0;
        while let Some(Reverse(item)) = heap.pop() {
            sum = mix(sum, item);
        }
        sum
    });
}

/// By size, and with halved paths.
struct Sets {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Sets {
    fn new(len: usize) -> Sets {
        Sets { parent: (0..len).collect(), size: vec![1; len] }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, one: usize, other: usize) -> bool {
        let (mut one, mut other) = (self.find(one), self.find(other));
        if one == other {
            return false;
        }
        if self.size[one] < self.size[other] {
            std::mem::swap(&mut one, &mut other);
        }
        self.parent[other] = one;
        self.size[one] += self.size[other];
        true
    }
}

fn union_find() {
    measure(unions, |pairs| {
        let mut sets = Sets::new(SETS);
        let mut sum = 0;
        for &(one, other) in pairs.iter() {
            sum = mix(sum, sets.union(one, other) as u64);
        }
        for &(one, other) in pairs.iter() {
            sum = mix(sum, (sets.find(one) == sets.find(SETS - 1 - other)) as u64);
        }
        sum
    });
}

fn prefix_sums() {
    measure(ranges, |(items, ranges)| {
        let mut sums = Vec::with_capacity(items.len() + 1);
        let mut total = 0;
        sums.push(0);
        for &item in items.iter() {
            total += item;
            sums.push(total);
        }
        let mut sum = 0;
        for &(from, to) in ranges.iter() {
            sum = mix(sum, sums[to] - sums[from]);
        }
        sum
    });
}

struct Fenwick {
    tree: Vec<u64>,
}

impl Fenwick {
    fn new(items: &[u64]) -> Fenwick {
        let mut tree = vec![0; items.len() + 1];
        for i in 1..tree.len() {
            tree[i] += items[i - 1];
            let up = i + (i & i.wrapping_neg());
            if up < tree.len() {
                tree[up] += tree[i];
            }
        }
        Fenwick { tree }
    }

    fn add(&mut self, index: usize, by: u64) {
        let mut i = index + 1;
        while i < self.tree.len() {
            self.tree[i] += by;
            i += i & i.wrapping_neg();
        }
    }

    fn before(&self, mut i: usize) -> u64 {
        let mut sum = 0;
        while i > 0 {
            sum += self.tree[i];
            i &= i - 1;
        }
        sum
    }
}

fn fenwick() {
    measure(ranges, |(items, ranges)| {
        let mut tree = Fenwick::new(items);
        let mut sum = 0;
        for &(from, to) in ranges.iter() {
            tree.add(from, to as u64);
            sum = mix(sum, tree.before(to) - tree.before(from));
        }
        sum
    });
}

fn segment_tree() {
    measure(ranges, |(items, ranges)| {
        let count = items.len();
        let mut tree = vec![0; count];
        tree.extend_from_slice(items);
        for i in (1..count).rev() {
            tree[i] = tree[2 * i].min(tree[2 * i + 1]);
        }
        let mut sum = 0;
        for &(from, to) in ranges.iter() {
            if from < count {
                let mut i = from + count;
                tree[i] = 20_000 * to as u64;
                while i > 1 {
                    i /= 2;
                    tree[i] = tree[2 * i].min(tree[2 * i + 1]);
                }
            }
            let mut least = u64::MAX;
            let (mut low, mut high) = (from + count, to + count);
            while low < high {
                if low & 1 == 1 {
                    least = least.min(tree[low]);
                    low += 1;
                }
                if high & 1 == 1 {
                    high -= 1;
                    least = least.min(tree[high]);
                }
                low /= 2;
                high /= 2;
            }
            sum = mix(sum, if from < to { least } else { 0 });
        }
        sum
    });
}

fn bit_set() {
    measure(bits, |places| {
        let mut words = vec![0u64; BITS.div_ceil(64)];
        for &place in places.iter() {
            words[place / 64] |= 1 << (place % 64);
        }
        let mut sum = words.iter().map(|word| word.count_ones() as u64).sum();
        for (k, &word) in words.iter().enumerate() {
            let mut word = word;
            while word != 0 {
                sum = mix(sum, (64 * k + word.trailing_zeros() as usize) as u64);
                word &= word - 1;
            }
        }
        for &place in places.iter() {
            let place = BITS - 1 - place;
            sum = mix(sum, words[place / 64] >> (place % 64) & 1);
        }
        sum
    });
}

fn ordered_map() {
    measure(map_keys, |keys| {
        let mut map = BTreeMap::new();
        for &key in keys.iter() {
            map.insert(key, key >> 3);
        }
        let mut sum = map.len() as u64;
        for key in keys.iter() {
            sum = mix(sum, *map.get(&(key ^ 1)).unwrap_or(&7));
            sum = mix(sum, *map.get(key).unwrap_or(&7));
        }
        for key in keys.iter() {
            sum = mix(sum, map.remove(key).unwrap_or(5));
        }
        sum
    });
}

fn small_map() {
    measure(flat_keys, |(keys, asked)| {
        let mut map = BTreeMap::new();
        for &key in keys.iter() {
            map.insert(key, key >> 3);
        }
        let mut sum = map.len() as u64;
        for key in asked.iter() {
            sum = mix(sum, *map.get(key).unwrap_or(&7));
        }
        sum
    });
}

const NOBODY: usize = usize::MAX;

struct Entry {
    key: u64,
    value: u64,
    newer: usize,
    older: usize,
}

/// What a cache wants of the map from its keys to their places.
trait Places: Default {
    fn place(&self, key: u64) -> Option<usize>;
    fn keep(&mut self, key: u64, place: usize);
    fn forget(&mut self, key: u64);
}

macro_rules! places {
    ($map:ident) => {
        impl Places for $map<u64, usize> {
            fn place(&self, key: u64) -> Option<usize> { self.get(&key).copied() }
            fn keep(&mut self, key: u64, place: usize) { self.insert(key, place); }
            fn forget(&mut self, key: u64) { self.remove(&key); }
        }
    };
}
places!(HashMap);
places!(BTreeMap);

/// A map into a list whose links are places in a vector.
struct Cache<M> {
    places: M,
    entries: Vec<Entry>,
    newest: usize,
    oldest: usize,
}

impl<M: Places> Cache<M> {
    fn unlink(&mut self, place: usize) {
        let (newer, older) = (self.entries[place].newer, self.entries[place].older);
        if newer == NOBODY { self.newest = older } else { self.entries[newer].older = older }
        if older == NOBODY { self.oldest = newer } else { self.entries[older].newer = newer }
    }

    fn link(&mut self, place: usize) {
        self.entries[place].newer = NOBODY;
        self.entries[place].older = self.newest;
        if self.newest == NOBODY { self.oldest = place } else { self.entries[self.newest].newer = place }
        self.newest = place;
    }

    fn get(&mut self, key: u64) -> Option<u64> {
        let place = self.places.place(key)?;
        if place != self.newest {
            self.unlink(place);
            self.link(place);
        }
        Some(self.entries[place].value)
    }

    /// The key must be new.
    fn insert(&mut self, key: u64, value: u64) {
        let place = if self.entries.len() < CACHE {
            self.entries.push(Entry { key, value, newer: NOBODY, older: NOBODY });
            self.entries.len() - 1
        } else {
            let place = self.oldest;
            self.unlink(place);
            self.places.forget(self.entries[place].key);
            self.entries[place].key = key;
            self.entries[place].value = value;
            place
        };
        self.link(place);
        self.places.keep(key, place);
    }
}

fn cache_with<M: Places>() {
    measure(cache_keys, |keys| {
        let mut cache = Cache { places: M::default(), entries: Vec::new(), newest: NOBODY, oldest: NOBODY };
        let mut sum = 0;
        for &key in keys.iter() {
            let found = cache.get(key).unwrap_or(0);
            if found == 0 {
                cache.insert(key, key + 1);
            }
            sum = mix(sum, found);
        }
        sum
    });
}

fn lru_cache() {
    cache_with::<HashMap<u64, usize>>();
}

fn lru_cache_ordered() {
    cache_with::<BTreeMap<u64, usize>>();
}

struct Graph {
    start: Vec<usize>,
    arcs: Vec<(usize, u64)>,
}

fn graph() -> Graph {
    let edges = edges();
    let mut start = vec![0; NODES + 1];
    for edge in edges.iter() {
        start[edge.0 + 1] += 1;
    }
    for u in 0..NODES {
        start[u + 1] += start[u];
    }
    let mut next = start.clone();
    let mut arcs = vec![(0, 0); edges.len()];
    for &(from, to, weight) in edges.iter() {
        arcs[next[from]] = (to, weight);
        next[from] += 1;
    }
    Graph { start, arcs }
}

fn bfs() {
    measure(graph, |graph| {
        let mut steps = vec![None; NODES];
        let mut waiting = VecDeque::new();
        steps[0] = Some(0usize);
        waiting.push_back((0, 0));
        while let Some((u, far)) = waiting.pop_front() {
            for &(to, _) in &graph.arcs[graph.start[u]..graph.start[u + 1]] {
                if steps[to].is_none() {
                    steps[to] = Some(far + 1);
                    waiting.push_back((to, far + 1));
                }
            }
        }
        let mut sum = 0;
        for far in steps.iter() {
            sum = mix(sum, far.unwrap_or(99) as u64);
        }
        sum
    });
}

fn dijkstra() {
    measure(graph, |graph| {
        let mut costs = vec![None; NODES];
        let mut waiting = BinaryHeap::new();
        costs[0] = Some(0);
        waiting.push(Reverse((0u64, 0)));
        while let Some(Reverse((cost, u))) = waiting.pop() {
            if costs[u] != Some(cost) {
                continue;
            }
            for &(to, weight) in &graph.arcs[graph.start[u]..graph.start[u + 1]] {
                let whole = cost + weight;
                if costs[to].is_none_or(|old| whole < old) {
                    costs[to] = Some(whole);
                    waiting.push(Reverse((whole, to)));
                }
            }
        }
        let mut sum = 0;
        for cost in costs.iter() {
            sum = mix(sum, cost.unwrap_or(99));
        }
        sum
    });
}

fn spanning() {
    measure(edges, |edges| {
        let mut sorted = edges.clone();
        sorted.sort_unstable_by_key(|edge| edge.2);
        let mut sets = Sets::new(NODES);
        let mut chosen = Vec::new();
        for edge in sorted.iter() {
            if sets.union(edge.0, edge.1) {
                chosen.push(*edge);
            }
        }
        let mut sum = 0;
        for edge in chosen.iter() {
            sum = mix(sum, edge.2);
        }
        sum
    });
}

fn found(text: &[u8], word: &[u8]) -> u64 {
    let mut places = Vec::new();
    for (place, part) in text.windows(word.len()).enumerate() {
        if part.iter().zip(word.iter()).all(|(one, other)| one == other) {
            places.push(place);
        }
    }
    let mut sum = 1;
    for &place in places.iter() {
        sum = mix(sum, place as u64);
    }
    sum
}

fn text_search() {
    measure(text, |(text, word)| found(text, word));
}

fn text_search_worst() {
    measure(even_text, |(text, word)| found(text, word));
}

fn edits() {
    measure(words, |(one, other)| {
        let mut row: Vec<usize> = (0..=other.len()).collect();
        for (i, letter) in one.iter().enumerate() {
            let mut corner = row[0];
            row[0] = i + 1;
            for (j, another) in other.iter().enumerate() {
                let changed = corner + (letter != another) as usize;
                corner = row[j + 1];
                row[j + 1] = changed.min(corner + 1).min(row[j] + 1);
            }
        }
        row[other.len()] as u64
    });
}

fn knapsack() {
    measure(goods, |items| {
        let mut row = vec![0u64; CAPACITY + 1];
        for &(weight, value) in items.iter() {
            for room in (weight..=CAPACITY).rev() {
                row[room] = row[room].max(row[room - weight] + value);
            }
        }
        row[CAPACITY]
    });
}

fn sieve() {
    measure(limit, |limit| {
        let mut table = vec![true; *limit];
        table[0] = false;
        table[1] = false;
        let mut p = 2;
        while p * p < *limit {
            if table[p] {
                for k in (p * p..*limit).step_by(p) {
                    table[k] = false;
                }
            }
            p += 1;
        }
        let mut primes = Vec::new();
        for (k, &prime) in table.iter().enumerate() {
            if prime {
                primes.push(k);
            }
        }
        let mut sum = 0;
        for &prime in primes.iter() {
            sum = mix(sum, prime as u64);
        }
        sum
    });
}

fn mod_pow(base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let times = |a: u64, b: u64| (a as u128 * b as u128 % modulus as u128) as u64;
    let mut base = base % modulus;
    let mut result = 1 % modulus;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = times(result, base);
        }
        base = times(base, base);
        exponent >>= 1;
    }
    result
}

fn mod_powers() {
    measure(powers, |powers| {
        let mut sum = 0;
        for &(base, exponent, modulus) in powers.iter() {
            sum = mix(sum, mod_pow(base, exponent, modulus));
        }
        sum
    });
}

fn main() {
    run(&[
        ("sort", sort),
        ("sort_short", sort_short),
        ("stable_sort", stable_sort),
        ("radix_sort", radix),
        ("binary_search", binary_search),
        ("heap", heap),
        ("union_find", union_find),
        ("prefix_sums", prefix_sums),
        ("fenwick", fenwick),
        ("segment_tree", segment_tree),
        ("bit_set", bit_set),
        ("ordered_map", ordered_map),
        ("small_map", small_map),
        ("lru_cache", lru_cache),
        ("lru_cache_ordered", lru_cache_ordered),
        ("bfs", bfs),
        ("dijkstra", dijkstra),
        ("spanning_tree", spanning),
        ("text_search", text_search),
        ("text_search_worst", text_search_worst),
        ("edit_distance", edits),
        ("knapsack", knapsack),
        ("sieve", sieve),
        ("mod_pow", mod_powers),
    ]);
}
