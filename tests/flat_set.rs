use crate::support::Random;
use rattle_ds::flat_set::FlatSet;
use std::collections::BTreeSet;

pub fn test() {
    let mut random = Random::new(9);
    let mut set: FlatSet<u64> = FlatSet::new();
    let mut plain: BTreeSet<u64> = BTreeSet::new();
    for _ in 0..5000 {
        let item = random.below(80) as u64;
        let way = random.below(1000);
        if way == 0 {
            set.clear();
            plain = BTreeSet::new();
        } else if way < 550 {
            assert_eq!(set.insert(item), plain.insert(item));
        } else {
            assert_eq!(set.remove(&item), plain.remove(&item));
        }
        assert_eq!(set.len(), plain.len());
        assert_eq!(set.is_empty(), plain.is_empty());
        assert_eq!(set.first(), plain.first());
        assert_eq!(set.last(), plain.last());
        for (index, item) in plain.iter().enumerate() {
            assert_eq!(set.get(index), Some(item));
            assert_eq!(set.rank(item), index);
        }
        assert_eq!(set.get(plain.len()), None);
        for i in 0..85u64 {
            assert_eq!(set.contains(&i), plain.contains(&i));
        }
    }
}
