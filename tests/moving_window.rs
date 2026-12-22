use crate::support::Random;
use rattle_ds::moving_window::{MovingWindow, TimeWindow};

/// Against a plain list that is added up again for every question.
pub fn test() {
    let mut random = Random::new(3301);
    for size in [0usize, 1, 2, 7, 100] {
        let mut window = MovingWindow::new(size);
        let mut plain: Vec<u64> = vec![];
        for step in 0..2_000 {
            let value = if step % 50 == 0 { u64::MAX } else { random.below(1000) as u64 };
            let out = if plain.len() == size.max(1) { Some(plain.remove(0)) } else { None };
            assert_eq!(window.push(value), out);
            plain.push(value);
            agree(&plain, window.len(), window.is_empty(), window.sum(), window.mean(), window.min());
        }
    }
    for span in [0u64, 1, 5, 80] {
        let mut window = TimeWindow::new(span);
        let mut plain: Vec<(u64, u64)> = vec![];
        let mut now = 0u64;
        for _ in 0..5_000 {
            // Now and then the clock goes back, which counts as standing still.
            let given = if random.below(20) == 0 { now / 2 } else { now + random.below(4) as u64 };
            now = now.max(given);
            plain.retain(|r| now - r.1 < span.max(1));
            if random.below(3) == 0 {
                window.advance(given);
            } else {
                let value = random.below(1000) as u64;
                window.push(given, value);
                plain.push((value, now));
            }
            let values: Vec<u64> = plain.iter().map(|r| r.0).collect();
            agree(&values, window.len(), window.is_empty(), window.sum(), window.mean(), window.min());
        }
    }
    let mut late = TimeWindow::new(u64::MAX);
    late.push(u64::MAX - 1, 4);
    late.advance(u64::MAX);
    assert_eq!(late.len(), 1);
}

fn agree(plain: &[u64], len: usize, empty: bool, sum: u128, mean: Option<u64>, min: Option<u64>) {
    let all: u128 = plain.iter().map(|&v| v as u128).sum();
    assert_eq!((len, empty, sum), (plain.len(), plain.is_empty(), all));
    assert_eq!(mean, all.checked_div(plain.len() as u128).map(|m| m as u64));
    assert_eq!(min, plain.iter().min().copied());
}
