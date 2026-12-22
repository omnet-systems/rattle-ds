//! The numbers that both programs search, and how both of them time it.

use std::time::Instant;

const QUERIES: usize = 1 << 20;
const RUNS: usize = 7;

fn numbers(count: usize, seed: u64) -> Vec<u64> {
    let mut state = seed;
    let mut all: Vec<u64> = Vec::with_capacity(count);
    let mut i = 0;
    while i < count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        all.push(state.wrapping_mul(0x2545_F491_4F6C_DD1D));
        i += 1;
    }
    all
}

/// Searches sorted numbers for random keys, and prints the median time for each search.
pub fn time(name: &str, search: fn(&[u64], &u64) -> usize) {
    let mut line = String::new();
    for size in [16usize, 100, 2000, 50_000, 1 << 20] {
        let mut items = numbers(size, 0x9E37_79B9_7F4A_7C15);
        items.sort_unstable();
        let keys = numbers(QUERIES, 0xD1B5_4A32_D192_ED03);
        let mut times: Vec<u64> = Vec::new();
        let mut sum = 0;
        for _ in 0..RUNS {
            let start = Instant::now();
            for key in keys.iter() {
                sum += search(items.as_slice(), key);
            }
            times.push(start.elapsed().as_nanos() as u64);
        }
        times.sort_unstable();
        assert!(sum > 0);
        line.push_str(&format!("  {size}: {:.1}", times[RUNS / 2] as f64 / QUERIES as f64));
    }
    println!("{name}{line}");
}
