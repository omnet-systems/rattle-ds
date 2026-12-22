use crate::support::Random;
use rattle_ds::scheduling::most_intervals;

pub fn test() {
    let mut random = Random::new(37);
    for _ in 0..500 {
        let intervals = (0..random.below(10)).map(|_| (random.next() % 16, random.next() % 20)).collect::<Vec<_>>();
        let fits = |set: u32| {
            let taken = (0..intervals.len()).filter(|k| set >> k & 1 == 1).map(|k| intervals[k]).collect::<Vec<_>>();
            taken.iter().enumerate().all(|(k, a)| a.0 < a.1 && taken[..k].iter().all(|b| a.1 <= b.0 || b.1 <= a.0))
        };
        let most = (0u32..1 << intervals.len()).filter(|&set| fits(set)).map(|set| set.count_ones()).max().unwrap();
        let chosen = most_intervals(&intervals);
        assert_eq!(chosen.len(), most as usize);
        assert!(fits(chosen.iter().map(|k| 1 << k).sum()));
    }
    assert_eq!(most_intervals(&[(0, 6), (1, 4), (3, 5), (5, 7), (7, 9)]), [1, 3, 4]);
}
