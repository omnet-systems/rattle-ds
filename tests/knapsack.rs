use crate::support::Random;
use rattle_ds::knapsack::{best_items, best_value};

pub fn test() {
    let mut random = Random::new(29);
    for _ in 0..400 {
        let items = (0..random.below(10)).map(|_| (random.below(8), random.next() % 20)).collect::<Vec<_>>();
        let capacity = random.below(30);
        let total = |set: u32| {
            let taken = (0..items.len()).filter(|k| set >> k & 1 == 1).map(|k| items[k]);
            taken.fold((0, 0u128), |(w, v), item| (w + item.0, v + item.1 as u128))
        };
        let best = (0u32..1 << items.len()).map(total).filter(|t| t.0 <= capacity).map(|t| t.1).max().unwrap();
        assert_eq!(best_value(&items, capacity), best);
        let taken = best_items(&items, capacity);
        assert_eq!(taken.len(), items.len());
        let (weight, value) = total(taken.iter().enumerate().map(|(k, &t)| (t as u32) << k).sum());
        assert!(weight <= capacity && value == best);
    }
    // Values that together just fit in 64 bits, and that just don't.
    let half = 1 << 63;
    assert_eq!(best_value(&[(1, half), (2, half - 1), (0, 0)], 3), u64::MAX as u128);
    assert_eq!(best_value(&[(1, half), (2, half), (0, 0)], 3), 1 << 64);
    assert_eq!(best_value(&[(1, half), (2, half - 1)], 0), 0);
    assert_eq!(best_value(&[(1, u64::MAX), (1, u64::MAX)], 2), 2 * u64::MAX as u128);
}
