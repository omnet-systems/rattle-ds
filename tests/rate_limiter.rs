use crate::support::Random;
use rattle_ds::rate_limiter::{SlidingWindow, TokenBucket};

/// Against the whole list of what was allowed: each request is allowed just when every stretch of time that ends
/// now has room for it.
pub fn test() {
    let mut random = Random::new(311);
    for round in 0..300 {
        let burst = random.below(8) as u64;
        let interval = 1 + random.below(9) as u64;
        let mut bucket = TokenBucket::new(burst, interval);
        let limit = random.below(6);
        let span = random.below(30) as u64;
        let mut window = SlidingWindow::new(limit, span);
        let span = span.max(1);
        let (mut time, mut latest) = (0u64, 0u64);
        let mut taken: Vec<(u64, u64)> = vec![];
        let mut let_in: Vec<u64> = vec![];
        for _ in 0..150 {
            time += random.below(12) as u64;
            // Now and then the clock goes back, which counts as standing still.
            let now = if round % 3 == 0 { time.saturating_sub(random.below(40) as u64) } else { time };
            latest = latest.max(now);
            let count = random.below(4) as u64;
            let fits = |at: u64, count: u64| {
                (0..=at).all(|from| {
                    let sum: u64 = taken.iter().filter(|t| t.0 >= from).map(|t| t.1).sum();
                    (sum + count) * interval <= burst * interval + (at - from)
                })
            };
            let there = (0..=burst).rev().find(|&n| fits(latest, n)).unwrap();
            assert_eq!(bucket.available(now), Some(there));
            let first = if count > burst { None } else { (latest..).find(|&at| fits(at, count)) };
            assert_eq!(bucket.when(now, count), first.map(|at| if at == latest { now } else { at }));
            assert_eq!(bucket.allow(now, count), count <= there);
            if count <= there {
                taken.push((latest, count));
            }
            let room = |at: u64| let_in.iter().filter(|&&t| t + span > at).count() < limit;
            let first = if limit == 0 { None } else { (latest..).find(|&at| room(at)) };
            assert_eq!(window.when(now), first.map(|at| if at == latest { now } else { at }));
            let ok = room(latest);
            assert_eq!(window.allow(now), ok);
            if ok {
                let_in.push(latest);
            }
        }
    }
    let mut most = TokenBucket::new(u64::MAX, u64::MAX);
    assert!(most.allow(u64::MAX, u64::MAX) && !most.allow(u64::MAX, 1) && most.allow(0, 0));
    assert_eq!(most.when(0, 1), None);
    let mut free = TokenBucket::new(0, 0);
    assert!(free.allow(0, u64::MAX) && free.available(0).is_none());
    let mut late = SlidingWindow::new(1, u64::MAX);
    assert!(late.allow(5) && !late.allow(u64::MAX) && late.when(9).is_none());
}
