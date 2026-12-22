use crate::support::Random;
use rattle_ds::persistent_vector::PersistentVector;

pub fn test() {
    let mut random = Random::new(41);
    for round in 0..30 {
        let mut lists = PersistentVector::new();
        let mut naive: Vec<Vec<String>> = vec![Vec::new()];
        for step in 0..500 {
            // Mostly a late version, so that some get long, and now and then any, or one that isn't there.
            let version = if random.below(4) == 0 { random.below(naive.len() + 2) } else { naive.len() - 1 - random.below(naive.len().min(3)) };
            let index = random.below(naive.get(version).map_or(0, |list| list.len()) + 2);
            let value = step.to_string();
            let mut list = naive.get(version).cloned();
            let (made, changed) = match random.below(6) {
                0 => {
                    let changed = list.as_mut().filter(|list| index < list.len()).map(|list| list[index] = value.clone());
                    (lists.set(version, index, value), changed)
                }
                1..=2 => {
                    let changed = list.as_mut().map(|list| list.push(value.clone()));
                    (lists.push(version, value), changed)
                }
                3..=4 => {
                    let changed = list.as_mut().filter(|list| index <= list.len()).map(|list| list.insert(index, value.clone()));
                    (lists.insert(version, index, value), changed)
                }
                _ => {
                    let changed = list.as_mut().filter(|list| index < list.len()).map(|list| drop(list.remove(index)));
                    (lists.remove(version, index), changed)
                }
            };
            assert_eq!(made, changed.map(|_| naive.len()));
            if made.is_some() {
                naive.extend(list);
            }
            assert_eq!(lists.newest(), naive.len() - 1);
            if step % 100 == 99 || round == 0 && step % 10 == 0 {
                for version in 0..naive.len() + 2 {
                    let list = naive.get(version);
                    assert_eq!(lists.len(version), list.map(|list| list.len()));
                    for index in 0..list.map_or(0, |list| list.len()) + 2 {
                        assert_eq!(lists.get(version, index), list.and_then(|list| list.get(index)));
                    }
                }
            }
        }
        lists.clear();
        assert_eq!((lists.newest(), lists.len(0)), (0, Some(0)));
    }
    // One long list, made and read back in order.
    let mut lists = PersistentVector::new();
    for i in 0..100_000 {
        assert_eq!(lists.push(i, i), Some(i + 1));
    }
    for i in 0..100_000 {
        assert_eq!(lists.get(100_000, i), Some(&i));
    }
    assert_eq!(lists.get(50_000, 50_000), None);
}
