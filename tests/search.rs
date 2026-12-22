use crate::support::Random;
use rattle_ds::search::{equal_range, exponential_search, find, lower_bound, upper_bound};

pub fn test() {
    let mut random = Random::new(1);
    for round in 0..500 {
        let mut items: Vec<u64> = Vec::new();
        for _ in 0..round % 40 {
            items.push(random.next() % 30);
        }
        items.sort();
        for key in 0..32u64 {
            let low = items.iter().filter(|x| **x < key).count();
            let high = items.iter().filter(|x| **x <= key).count();
            assert_eq!(lower_bound(&items, &key), low);
            assert_eq!(exponential_search(&items, &key), low);
            assert_eq!(upper_bound(&items, &key), high);
            assert_eq!(equal_range(&items, &key), (low, high));
            assert_eq!(find(&items, &key), if low < high { Some(low) } else { None });
        }
    }
    // The range is valid even if the items aren't sorted.
    for _ in 0..500 {
        let items: Vec<u64> = (0..12).map(|_| random.next() % 10).collect();
        for key in 0..11u64 {
            let (start, end) = equal_range(&items, &key);
            assert!(start <= end && end <= items.len());
        }
    }
}
