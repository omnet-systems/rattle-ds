use crate::support::Random;
use rattle_ds::interval_set::IntervalSet;

pub fn test() {
    let mut random = Random::new(17);
    for size in [1u64, 5, 20, 100, 400] {
        for _ in 0..30 {
            let mut set = IntervalSet::new();
            let mut model = vec![false; size as usize + 40];
            for _ in 0..80 {
                let from = random.next() % size;
                let to = from + random.next() % 12;
                let (from, to) = if random.next() % 10 == 0 { (to, from) } else { (from, to) };
                let adds = random.next() % 2 == 0;
                if adds { set.insert(from, to) } else { set.remove(from, to) }
                for x in from..to {
                    model[x as usize] = adds;
                }
                // The ranges are just the runs of the model.
                let mut runs = Vec::new();
                for x in 0..model.len() {
                    if model[x] && (x == 0 || !model[x - 1]) {
                        let end = (x..model.len()).find(|y| !model[*y]).unwrap_or(model.len());
                        runs.push((x as u64, end as u64));
                    }
                }
                assert_eq!(set.ranges(), &runs[..]);
                assert_eq!(set.is_empty(), runs.is_empty());
                let x = random.next() % (size + 12);
                assert_eq!(set.contains(x), model[x as usize]);
                assert_eq!(set.find(x), runs.iter().copied().find(|r| r.0 <= x && x < r.1));
                assert_eq!(set.first_free(x), (x..).find(|y| !model[*y as usize]).unwrap());
                let y = random.next() % (size + 12);
                assert_eq!(set.covers(x, y), (x..y).all(|z| model[z as usize]));
                let length = random.next() % 9;
                let free = |start: u64| (start..start + length).all(|z| !model.get(z as usize).copied().unwrap_or(false));
                assert_eq!(set.first_gap(x, length), (x..).find(|&start| free(start)));
                assert_eq!(set.overlaps(x, y), (x..y).any(|z| model[z as usize]));
            }
        }
    }
    // The ends of the numbers.
    let mut set = IntervalSet::new();
    set.insert(u64::MAX - 1, u64::MAX);
    set.insert(0, 1);
    assert_eq!(set.ranges(), &[(0, 1), (u64::MAX - 1, u64::MAX)]);
    assert_eq!(set.first_gap(0, u64::MAX - 2), Some(1));
    assert_eq!(set.first_gap(0, u64::MAX - 1), None);
    assert_eq!(set.first_gap(u64::MAX, 0), Some(u64::MAX));
    assert_eq!(set.first_gap(u64::MAX, 1), None);
    set.insert(0, u64::MAX);
    assert_eq!(set.ranges(), &[(0, u64::MAX)]);
    set.remove(5, u64::MAX);
    assert_eq!(set.ranges(), &[(0, 5)]);
}
