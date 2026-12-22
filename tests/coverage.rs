use crate::support::Random;
use rattle_ds::coverage::Coverage;

fn count(ranges: &[(u64, u64)], on: &[bool]) -> u64 {
    (0..30).filter(|&y| (0..ranges.len()).any(|i| on[i] && ranges[i].0 <= y && y < ranges[i].1)).count() as u64
}

pub fn test() {
    let mut busy = Coverage::new(&[(9, 12), (11, 14), (20, 21)]);
    assert_eq!(busy.len(), 3);
    assert_eq!(busy.covered(), 0);
    assert!(busy.switch(0, true) && busy.switch(1, true));
    assert_eq!(busy.covered(), 5);
    assert!(busy.switch(0, false) && busy.switch(0, false));
    assert_eq!(busy.covered(), 3);
    assert!(!busy.switch(3, true));
    assert_eq!(busy.get(1), Some((11, 14, true)));
    assert_eq!(busy.get(3), None);
    let mut none = Coverage::new(&[]);
    assert!(!none.switch(0, true));
    assert_eq!(none.covered(), 0);
    let mut all = Coverage::new(&[(0, u64::MAX), (5, 5), (7, 2)]);
    all.switch(1, true);
    all.switch(2, true);
    assert_eq!(all.covered(), 0);
    all.switch(0, true);
    assert_eq!(all.covered(), u64::MAX);
    let mut random = Random::new(61);
    for _ in 0..400 {
        let ranges = (0..1 + random.below(12)).map(|_| (random.below(30) as u64, random.below(30) as u64)).collect::<Vec<_>>();
        let mut cover = Coverage::new(&ranges);
        let mut on = vec![false; ranges.len()];
        for _ in 0..60 {
            let i = random.below(ranges.len());
            on[i] = random.below(2) == 0;
            assert!(cover.switch(i, on[i]));
            assert_eq!(cover.covered(), count(&ranges, &on), "{ranges:?} {on:?}");
        }
    }
}
