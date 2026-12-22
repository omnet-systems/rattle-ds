use crate::support::Random;
use rattle_ds::search::lower_bound;

pub fn test() {
    let mut random = Random::new(1);
    for round in 0..500 {
        let mut items: Vec<u64> = Vec::new();
        for _ in 0..round % 40 {
            items.push(random.next() % 30);
        }
        items.sort();
        for key in 0..32u64 {
            let expected = items.iter().filter(|x| **x < key).count();
            assert_eq!(lower_bound(&items, &key), expected);
        }
    }
}
