use crate::support::Random;
use rattle_ds::merge::{dedup, difference, intersection, merge, union};

fn sorted(random: &mut Random, size: usize, limit: usize) -> Vec<usize> {
    let mut list: Vec<usize> = (0..size).map(|_| random.below(limit)).collect();
    list.sort();
    list
}

pub fn test() {
    let mut random = Random::new(14);
    for _ in 0..3000 {
        let limit = 1 + random.below(40);
        let (n, m) = (random.below(30), random.below(30));
        let a = sorted(&mut random, n, limit);
        let b = sorted(&mut random, m, limit);
        let mut all = a.clone();
        all.extend_from_slice(&b);
        all.sort();
        assert_eq!(merge(&a, &b), all);
        let once = |keep: &dyn Fn(usize) -> bool| -> Vec<usize> { (0..limit).filter(|x| keep(*x)).collect() };
        assert_eq!(dedup(&a), once(&|x| a.contains(&x)));
        assert_eq!(union(&a, &b), once(&|x| a.contains(&x) || b.contains(&x)));
        assert_eq!(intersection(&a, &b), once(&|x| a.contains(&x) && b.contains(&x)));
        assert_eq!(difference(&a, &b), once(&|x| a.contains(&x) && !b.contains(&x)));
    }
}
