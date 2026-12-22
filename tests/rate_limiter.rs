use crate::support::Random;
use rattle_ds::rate_limiter::{CallerLimits, SlidingWindow, TokenBucket};
use std::collections::BTreeMap;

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
    callers();
    let mut most = TokenBucket::new(u64::MAX, u64::MAX);
    assert!(most.allow(u64::MAX, u64::MAX) && !most.allow(u64::MAX, 1) && most.allow(0, 0));
    assert_eq!(most.when(0, 1), None);
    let mut free = TokenBucket::new(0, 0);
    assert!(free.allow(0, u64::MAX) && free.available(0).is_none());
    let mut late = SlidingWindow::new(1, u64::MAX);
    assert!(late.allow(5) && !late.allow(u64::MAX) && late.when(9).is_none());
}

/// Against a `TokenBucket` for each caller that is never forgotten.
fn callers() {
    let mut random = Random::new(312);
    for round in 0..300 {
        let burst = random.below(6) as u64;
        let interval = random.below(9) as u64;
        let capacity = random.below(8);
        let mut limits = CallerLimits::new(burst, interval, capacity);
        let mut each: BTreeMap<u32, TokenBucket> = BTreeMap::new();
        let (mut time, mut latest) = (0u64, 0u64);
        for _ in 0..200 {
            time += random.below(6) as u64;
            let now = if round % 3 == 0 { time.saturating_sub(random.below(40) as u64) } else { time };
            let key = random.below(10) as u32;
            let count = random.below(4) as u64;
            let own = each.entry(key).or_insert_with(|| TokenBucket::new(burst, interval));
            // The one bucket hasn't seen the times of the others.
            assert_eq!(limits.when(&key, latest, count), own.when(latest, count));
            latest = latest.max(now);
            own.allow(latest, 0);
            let full = own.when(latest, burst) == Some(latest);
            // Those that have less than a full allowance now.
            let busy = each.values().filter(|it| it.when(latest, burst) != Some(latest)).count();
            let own = each.get_mut(&key).unwrap();
            let fits = own.available(latest).is_none_or(|most| count <= most);
            let expected = fits && (count * interval == 0 || !full || busy < capacity);
            assert_eq!(limits.allow(key, now, count), expected);
            if expected {
                own.allow(latest, count);
            }
            let busy = each.values().filter(|it| it.when(latest, burst) != Some(latest)).count();
            assert_eq!(limits.len(), busy);
            assert_eq!(limits.is_empty(), busy == 0);
            assert!(busy <= capacity);
        }
    }
    let mut late = CallerLimits::new(1, u64::MAX, 5);
    assert!(late.allow("a", 0, 1) && !late.allow("a", 7, 1) && !late.allow("b", 7, 1) && late.allow("b", 7, 0));
    assert_eq!(late.when(&"a", 7, 1), Some(u64::MAX));
}
