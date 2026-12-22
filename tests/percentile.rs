use crate::support::Random;
use rattle_ds::percentile::{Percentiles, percentile};

/// The least value for which enough of the others aren't greater, by trying each.
fn naive(items: &[u64], p: u64) -> Option<u64> {
    let p = p.min(100);
    let enough = |x: u64| 100 * items.iter().filter(|y| **y <= x).count() as u64 >= p * items.len() as u64;
    items.iter().copied().filter(|x| enough(*x)).min()
}

pub fn test() {
    let mut random = Random::new(315);
    for size in [0usize, 1, 2, 7, 100, 130] {
        for range in [3usize, 1000] {
            let mut last = Percentiles::new(size);
            let mut plain: Vec<u64> = vec![];
            for _ in 0..500 {
                let value = random.below(range) as u64;
                let out = last.push(value);
                plain.push(value);
                assert_eq!(out, (plain.len() > size.max(1)).then(|| plain.remove(0)));
                assert_eq!((last.len(), last.is_empty()), (plain.len(), false));
                for p in [0, 1, 50, 95, 99, 100, 1000, random.below(101) as u64] {
                    assert_eq!(last.percentile(p), naive(&plain, p));
                    assert_eq!(percentile(&plain, p), naive(&plain, p));
                }
                assert_eq!(last.median(), naive(&plain, 50));
            }
        }
    }
    assert_eq!(percentile::<u64>(&[], 50), None);
    assert_eq!(Percentiles::new(3).percentile(50), None);
    assert_eq!(percentile(&["b", "c", "a"], 50), Some("b"));
}
