use crate::support::Random;
use rattle_ds::merge_sort::merge_sort;
use rattle_ds::scored::Scored;
use rattle_ds::top_k::TopK;

/// The greatest by score, and sorting by score, of values that have no order.
pub fn test() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Plain(f64);
    let mut random = Random::new(312);
    for _ in 0..200 {
        let mut top = TopK::new(5);
        let mut all: Vec<Scored<u64, Plain>> = vec![];
        for _ in 0..random.below(40) {
            let score = random.below(20) as u64;
            let one = Scored::new(score, Plain(score as f64 / 2.0));
            top.add(one);
            all.push(one);
        }
        let mut expected: Vec<u64> = all.iter().map(|s| s.score).collect();
        expected.sort_unstable();
        merge_sort(&mut all);
        assert_eq!(all.iter().map(|s| s.score).collect::<Vec<_>>(), expected);
        expected.reverse();
        expected.truncate(5);
        let kept = top.into_sorted_vec();
        assert_eq!(kept.iter().map(|s| s.score).collect::<Vec<_>>(), expected);
        assert!(kept.iter().all(|s| s.value == Plain(s.score as f64 / 2.0)));
    }
    assert!(Scored::new(1, 'z') < Scored::new(2, 'a'));
    assert!(Scored::new(1, 'z') == Scored::new(1, 'a'));
}
