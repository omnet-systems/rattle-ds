//! The numbers that both programs sort, and how both of them time it.

use std::time::Instant;

pub const COUNT: usize = 1 << 20;
const RUNS: usize = 7;

pub fn numbers(kind: &str, size: usize) -> Vec<u64> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut all: Vec<u64> = Vec::with_capacity(COUNT);
    let mut i = 0;
    while i < COUNT {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let random = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let place = (i % size) as u64;
        all.push(match kind {
            "random" => random,
            "sorted" => place * 1000,
            "reversed" => (size as u64 - place) * 1000,
            "nearly" => if random % 100 == 0 { random % (size as u64 * 1000) } else { place * 1000 },
            "few" => random >> 60,
            _ => random >> 40,
        });
        i += 1;
    }
    all
}

/// Sorts each run of `size` numbers, and prints the median time for each number.
pub fn time(name: &str, sort: fn(&mut [u64])) {
    for size in [16usize, 100, 2000, 50_000, COUNT] {
        let mut line = String::new();
        for kind in ["random", "sorted", "reversed", "nearly", "few", "24 bits"] {
            let numbers = numbers(kind, size);
            let mut times: Vec<u64> = Vec::new();
            for _ in 0..RUNS {
                let mut copy = numbers.clone();
                let start = Instant::now();
                let mut rest = &mut copy[..];
                while rest.len() >= size {
                    let (one, more) = rest.split_at_mut(size);
                    sort(one);
                    rest = more;
                }
                times.push(start.elapsed().as_nanos() as u64);
            }
            times.sort();
            let tenths = times[RUNS / 2] * 10 / COUNT as u64;
            line.push_str(&format!(" {kind} {}.{}", tenths / 10, tenths % 10));
        }
        println!("{name} {size}:{line}");
    }
}
