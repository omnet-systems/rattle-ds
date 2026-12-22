//! Times the containers: `scripts/run bench/holds.rs [NAME]`. bench/holds_baseline.rs times what one would write
//! with Rust's own library.

mod holds_data;

use holds_data::{numbers, time, COUNT};
use rattle_ds::bit_set::BitSet;
use rattle_ds::flat_map::FlatMap;
use rattle_ds::grid::Grid;
use rattle_ds::lru_cache::LruCache;
use rattle_ds::min_queue::MinQueue;
use rattle_ds::ring_buffer::RingBuffer;
use rattle_ds::slab::Slab;

fn main() {
    let only = std::env::args().nth(1).unwrap_or(String::new());
    let wanted = |name: &str| only.is_empty() || only.as_str() == name;
    if wanted("ring_buffer") {
        let items = numbers(1 << 20);
        for size in [16usize, 1000] {
            time(&format!("ring_buffer push {size}"), COUNT, || {
                let mut ring = RingBuffer::new(size);
                let mut sum = 0usize;
                for &x in &items {
                    if let Some(old) = ring.push(x) {
                        sum = sum.wrapping_add(old);
                    }
                }
                sum
            });
            let mut ring = RingBuffer::new(size);
            for &x in &items {
                ring.push(x);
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
            let mut set = BitSet::new(1 << 20);
            let mut new = 0;
            for &x in &items {
                new += set.insert(x) as usize;
            }
            new
        });
        let mut set = BitSet::new(1 << 20);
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
            time(&format!("flat_map change {size}"), COUNT, || {
                let mut map = FlatMap::new();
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
            let mut map = FlatMap::new();
            for &x in &items {
                map.insert(x, x);
            }
            time(&format!("flat_map get {size}"), COUNT, || {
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
                let mut slab = Slab::new();
                let mut sum = 0usize;
                for &x in &items {
                    match slab.remove(x) {
                        Some(y) => sum = sum.wrapping_add(y),
                        None => sum += slab.insert(x),
                    }
                }
                sum
            });
            let mut slab = Slab::new();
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
                let mut cache = LruCache::new(size);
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
            let a = Grid::from_vec(size, size, cells).ok().unwrap();
            time(&format!("grid product {size}"), size * size * size, || product(&a, &a, size));
            time(&format!("grid by columns {size}"), size * size, || corner_sum(&a, size));
        }
    }
    if wanted("min_queue") {
        let items = numbers(1 << 20);
        for size in [16usize, 1000] {
            time(&format!("min_queue window {size}"), COUNT, || {
                let mut queue = MinQueue::new();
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

fn product(a: &Grid<f64>, b: &Grid<f64>, size: usize) -> usize {
    let mut c = Grid::new(size, size, 0.0).unwrap();
    for i in 0..size {
        for k in 0..size {
            let x = *a.get(i, k).unwrap();
            for j in 0..size {
                if let Some(cell) = c.get_mut(i, j) {
                    *cell += x * b.get(k, j).unwrap();
                }
            }
        }
    }
    *c.get(size / 2, size / 3).unwrap() as usize
}

fn corner_sum(a: &Grid<f64>, size: usize) -> usize {
    let mut sum = 0.0;
    for col in 0..size {
        for row in 0..size {
            sum += a.get(row, col).unwrap();
        }
    }
    sum as usize
}
