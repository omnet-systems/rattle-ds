use crate::support::Random;
use rattle_ds::permutation::{inversions, next_permutation};

pub fn test() {
    let mut random = Random::new(23);
    for _ in 0..300 {
        let size = random.below(80);
        let limit = 1 + random.below(40);
        let items: Vec<usize> = (0..size).map(|_| random.below(limit)).collect();
        let mut count = 0;
        for i in 0..size {
            for j in i + 1..size {
                if items[i] > items[j] {
                    count += 1;
                }
            }
        }
        assert_eq!(inversions(&items), count);
    }
    // All the orders of up to 7 elements, some of them equal: each is greater than the one before, and there
    // are as many as there should be.
    for _ in 0..60 {
        let size = random.below(8);
        let mut items: Vec<usize> = (0..size).map(|_| random.below(5)).collect();
        items.sort();
        let sorted = items.clone();
        let mut expected = 1;
        let mut same = 0;
        for i in 0..size {
            same = if i > 0 && items[i] == items[i - 1] { same + 1 } else { 1 };
            expected = expected * (i + 1) / same;
        }
        let mut seen = 1;
        let mut before = items.clone();
        while next_permutation(&mut items) {
            assert!(before < items);
            let mut again = items.clone();
            again.sort();
            assert_eq!(again, sorted);
            before = items.clone();
            seen += 1;
        }
        assert_eq!(before, items);
        assert_eq!(seen, expected);
    }
}
