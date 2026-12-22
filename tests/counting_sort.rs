use crate::support::Random;
use rattle_ds::counting_sort::counting_sort;

pub fn test() {
    let mut random = Random::new(17);
    for round in 0..400 {
        let size = random.below(if round % 10 == 0 { 700 } else { 50 });
        let limit = random.below(60);
        let top = if round % 5 == 0 { limit + 2 } else { limit.max(1) };
        let mut keys: Vec<usize> = (0..size).map(|_| random.below(top)).collect();
        let before = keys.clone();
        let mut sorted = keys.clone();
        sorted.sort();
        let fits = keys.iter().all(|k| *k < limit);
        assert_eq!(counting_sort(&mut keys, limit), fits);
        assert_eq!(keys, if fits { sorted } else { before });
    }
}
