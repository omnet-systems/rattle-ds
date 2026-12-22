use crate::support::Random;
use rattle_ds::select::{least, select};

pub fn test() {
    let mut random = Random::new(15);
    for round in 0..2000 {
        let size = random.below(if round % 10 == 0 { 500 } else { 60 });
        let limit = 1 + random.below(100);
        let items: Vec<usize> = (0..size).map(|_| random.below(limit)).collect();
        let mut sorted = items.clone();
        sorted.sort();
        let k = random.below(size + 3);
        let mut moved = items.clone();
        assert_eq!(select(&mut moved, k), k < size);
        if k < size {
            assert_eq!(moved[k], sorted[k]);
            assert!(moved[..k].iter().all(|x| *x <= sorted[k]));
            assert!(moved[k..].iter().all(|x| *x >= sorted[k]));
        } else {
            assert_eq!(moved, items);
        }
        moved.sort();
        assert_eq!(moved, sorted);
        assert_eq!(least(&items, k), sorted[..k.min(size)].to_vec());
    }
}
