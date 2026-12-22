//! The numbers that both programs use, and how both of them time their work.

use std::time::Instant;

pub const COUNT: usize = 1 << 19;
const RUNS: usize = 9;

/// Random numbers below `most`.
pub fn numbers(most: usize) -> Vec<usize> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut all: Vec<usize> = Vec::with_capacity(COUNT);
    let mut i = 0;
    while i < COUNT {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        all.push((state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 24) as usize % most);
        i += 1;
    }
    all
}

/// Runs `work` several times, and prints the median time for each of its `steps`, and what it returned.
pub fn time(name: &str, steps: usize, mut work: impl FnMut() -> usize) {
    let mut times: Vec<u64> = Vec::new();
    let mut result = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        result = work();
        times.push(start.elapsed().as_nanos() as u64);
    }
    times.sort();
    let hundredths = times[RUNS / 2] * 100 / steps as u64;
    println!("{name}: {}.{}{} ns ({result})", hundredths / 100, hundredths / 10 % 10, hundredths % 10);
}
