use crate::support::Random;
use rattle_ds::insertion_sort::insertion_sort;

pub fn test() {
    let mut random = Random::new(13);
    for round in 0..400 {
        let size = random.below(if round % 10 == 0 { 700 } else { 50 });
        let limit = 1 + random.below(60);
        let mut keys: Vec<usize> = (0..size).map(|_| random.below(limit)).collect();
        if round % 7 == 0 {
            keys.sort();
        }
        if round % 7 == 1 {
            keys.sort();
            keys.reverse();
        }
        let mut pairs: Vec<(usize, usize)> = keys.iter().map(|k| (*k, random.below(3))).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        insertion_sort(&mut keys);
        assert_eq!(keys, sorted);
        let mut sorted = pairs.clone();
        sorted.sort();
        insertion_sort(&mut pairs);
        assert_eq!(pairs, sorted);
    }
}
