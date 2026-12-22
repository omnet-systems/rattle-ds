//! What bench/suite.rs and bench/suite_rust.rs share: the questions that they ask, and how they time the answers.
//! bench/suite_cpp.cpp has the same again in C++. `scripts/bench` runs all three and compares them.

use std::time::Instant;

/// Numbers that look random, and are the same in all three programs.
pub struct Random {
    state: u64,
}

impl Random {
    pub fn new(seed: u64) -> Random {
        Random { state: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 }
    }

    pub fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number less than `bound`, which is at most 2^32.
    pub fn below(&mut self, bound: u64) -> u64 {
        ((self.next() >> 32) * bound) >> 32
    }

    pub fn numbers(&mut self, count: usize, bound: u64) -> Vec<u64> {
        let mut all = Vec::with_capacity(count);
        for _ in 0..count {
            all.push(self.below(bound));
        }
        all
    }

    pub fn places(&mut self, count: usize, bound: usize) -> Vec<usize> {
        let mut all = Vec::with_capacity(count);
        for _ in 0..count {
            all.push(self.below(bound as u64) as usize);
        }
        all
    }

    pub fn pairs(&mut self, count: usize, bound: usize) -> Vec<(usize, usize)> {
        let mut all = Vec::with_capacity(count);
        for _ in 0..count {
            let one = self.below(bound as u64) as usize;
            all.push((one, self.below(bound as u64) as usize));
        }
        all
    }
}

/// One number for many, that depends on their order.
pub fn mix(sum: u64, value: u64) -> u64 {
    (sum ^ value).wrapping_mul(0x100_0000_01B3).rotate_left(23)
}

pub fn mix_all(items: &[u64]) -> u64 {
    let mut sum = 0;
    for &item in items.iter() {
        sum = mix(sum, item);
    }
    sum
}

/// Answers one question twice, and prints how long the second time took, without the time to set it up.
pub fn measure<I>(set_up: fn() -> I, answer: fn(&mut I) -> u64) {
    let mut input = set_up();
    let first = answer(&mut input);
    let mut input = set_up();
    let start = Instant::now();
    let second = answer(&mut input);
    let time = start.elapsed().as_nanos() as u64;
    assert!(first == second);
    println!("{time} {second:016x}");
}

/// Runs the task that the command names, or lists the tasks.
pub fn run(tasks: &[(&str, fn())]) {
    let name = std::env::args().nth(1).unwrap_or(String::new());
    for (task, start) in tasks.iter() {
        if name.is_empty() {
            println!("{task}");
        } else if name.as_str() == *task {
            start();
        }
    }
}

pub fn wide_numbers() -> Vec<u64> {
    let mut random = Random::new(1);
    let mut all = Vec::with_capacity(500_000);
    for _ in 0..500_000 {
        all.push(random.next());
    }
    all
}

pub fn small_numbers() -> Vec<u64> {
    Random::new(2).numbers(500_000, 1 << 32)
}

/// Sorted numbers, and what to look for.
pub fn searches() -> (Vec<u64>, Vec<u64>) {
    let mut random = Random::new(3);
    let mut items = random.numbers(100_000, 1 << 32);
    items.sort_unstable();
    (items, random.numbers(300_000, 1 << 32))
}

pub fn heap_numbers() -> Vec<u64> {
    Random::new(4).numbers(200_000, 1 << 32)
}

pub const SETS: usize = 300_000;

pub fn unions() -> Vec<(usize, usize)> {
    Random::new(5).pairs(400_000, SETS)
}

/// Numbers, and ranges of them.
pub fn ranges() -> (Vec<u64>, Vec<(usize, usize)>) {
    let mut random = Random::new(6);
    let items = random.numbers(200_000, 1 << 32);
    let mut ranges = random.pairs(200_000, 200_001);
    for range in ranges.iter_mut() {
        if range.0 > range.1 {
            *range = (range.1, range.0);
        }
    }
    (items, ranges)
}

pub const BITS: usize = 4_000_000;

pub fn bits() -> Vec<usize> {
    Random::new(7).places(500_000, BITS)
}

pub fn map_keys() -> Vec<u64> {
    Random::new(8).numbers(100_000, 1 << 32)
}

/// Few keys, and many that are asked for.
pub fn flat_keys() -> (Vec<u64>, Vec<u64>) {
    let mut random = Random::new(9);
    (random.numbers(4_000, 10_000), random.numbers(400_000, 10_000))
}

/// Keys of which some are common and most are rare.
pub fn cache_keys() -> Vec<u64> {
    let mut random = Random::new(10);
    let mut all = Vec::with_capacity(400_000);
    for _ in 0..400_000 {
        let bound = 1 + random.below(40_000);
        all.push(random.below(bound));
    }
    all
}

pub const CACHE: usize = 5_000;
pub const NODES: usize = 50_000;

pub fn edges() -> Vec<(usize, usize, u64)> {
    let mut random = Random::new(11);
    let mut all = Vec::with_capacity(400_000);
    for _ in 0..400_000 {
        let from = random.below(NODES as u64) as usize;
        let to = random.below(NODES as u64) as usize;
        all.push((from, to, 1 + random.below(1_000_000)));
    }
    all
}

/// A text of two letters, and a word of 24.
pub fn text() -> (Vec<u8>, Vec<u8>) {
    let mut random = Random::new(12);
    let mut text = Vec::with_capacity(4_000_000);
    for _ in 0..4_000_000 {
        text.push(b'a' + random.below(2) as u8);
    }
    let mut word = Vec::new();
    for k in 0..24 {
        word.push(text[2_000_000 + k]);
    }
    (text, word)
}

/// A text of one letter, where a plain search takes the longest.
pub fn even_text() -> (Vec<u8>, Vec<u8>) {
    let mut word = vec![b'a'; 200];
    word[199] = b'b';
    (vec![b'a'; 200_000], word)
}

pub fn words() -> (Vec<u8>, Vec<u8>) {
    let mut random = Random::new(13);
    let mut one = Vec::new();
    let mut other = Vec::new();
    for _ in 0..3_000 {
        one.push(b'a' + random.below(4) as u8);
        other.push(b'a' + random.below(4) as u8);
    }
    (one, other)
}

pub const CAPACITY: usize = 20_000;

/// Weights and values.
pub fn goods() -> Vec<(usize, u64)> {
    let mut random = Random::new(14);
    let mut all = Vec::new();
    for _ in 0..500 {
        let weight = 1 + random.below(400) as usize;
        all.push((weight, random.below(1_000_000)));
    }
    all
}

pub const LIMIT: usize = 5_000_000;

pub fn limit() -> usize {
    LIMIT
}

/// Bases, exponents and moduli.
pub fn powers() -> Vec<(u64, u64, u64)> {
    let mut random = Random::new(15);
    let mut all = Vec::new();
    for _ in 0..5_000 {
        let base = random.next();
        let exponent = random.next();
        all.push((base, exponent, random.next() | 1));
    }
    all
}
