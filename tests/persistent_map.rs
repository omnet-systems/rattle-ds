use crate::support::Random;
use rattle_ds::persistent_map::PersistentMap;
use std::collections::BTreeMap;

pub fn test() {
    let mut random = Random::new(43);
    for round in 0..30 {
        let keys = 1 + random.below(120);
        let mut maps = PersistentMap::new();
        let mut naive: Vec<BTreeMap<usize, String>> = vec![BTreeMap::new()];
        for step in 0..500 {
            let version = if random.below(4) == 0 { random.below(naive.len() + 2) } else { naive.len() - 1 - random.below(naive.len().min(3)) };
            let key = random.below(keys);
            let mut map = naive.get(version).cloned();
            let (made, changed) = if random.below(3) > 0 {
                let changed = map.as_mut().map(|map| {
                    map.insert(key, step.to_string());
                });
                (maps.insert(version, key, step.to_string()), changed)
            } else {
                let changed = map.as_mut().and_then(|map| map.remove(&key)).map(drop);
                (maps.remove(version, &key), changed)
            };
            assert_eq!(made, changed.map(|_| naive.len()));
            if made.is_some() {
                naive.extend(map);
            }
            assert_eq!(maps.newest(), naive.len() - 1);
            if step % 100 == 99 || round == 0 && step % 10 == 0 {
                for version in 0..naive.len() + 2 {
                    let map = naive.get(version);
                    assert_eq!(maps.len(version), map.map(|map| map.len()));
                    for key in 0..keys + 1 {
                        let value = map.and_then(|map| map.get(&key));
                        assert_eq!(maps.get(version, &key), value);
                        assert_eq!(maps.contains_key(version, &key), value.is_some());
                        assert_eq!(maps.rank(version, &key), map.map(|map| map.range(..key).count()));
                    }
                    let entries: Vec<_> = (0..).map_while(|i| maps.at(version, i)).cloned().collect();
                    let expected: Vec<_> = map.into_iter().flatten().map(|(key, value)| (*key, value.clone())).collect();
                    assert_eq!(entries, expected);
                }
            }
        }
        maps.clear();
        assert_eq!((maps.newest(), maps.len(0), maps.len(1)), (0, Some(0), None));
    }
}
