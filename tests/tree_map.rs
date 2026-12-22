use crate::support::Random;
use rattle_ds::tree_map::TreeMap;
use std::collections::BTreeMap;

pub fn test() {
    let mut random = Random::new(31);
    for keys in [1usize, 4, 30, 300, 5000] {
        for _ in 0..12 {
            let mut map = TreeMap::new();
            let mut naive = BTreeMap::new();
            for step in 0..600 {
                let key = random.below(keys).to_string();
                match random.below(8) {
                    0..=3 => assert_eq!(map.insert(key.clone(), step), naive.insert(key, step)),
                    4..=5 => assert_eq!(map.remove(&key), naive.remove(&key)),
                    6 => match (map.get_mut(&key), naive.get_mut(&key)) {
                        (Some(one), Some(other)) => {
                            *one += 1000;
                            *other += 1000;
                        }
                        (None, None) => {}
                        _ => panic!("only one of them has {key}"),
                    },
                    _ => {
                        assert_eq!(map.get(&key), naive.get(&key));
                        assert_eq!(map.contains_key(&key), naive.contains_key(&key));
                        assert_eq!(map.rank(&key), naive.range(..key).count());
                    }
                }
                assert_eq!(map.len(), naive.len());
                assert_eq!(map.is_empty(), naive.is_empty());
                if step % 50 == 0 {
                    for (rank, (key, value)) in naive.iter().enumerate() {
                        assert_eq!(map.at(rank), Some(&(key.clone(), *value)));
                        assert_eq!(map.rank(key), rank);
                        assert_eq!(map.get(key), Some(value));
                    }
                    assert_eq!(map.at(naive.len()), None);
                }
            }
            map.clear();
            assert!(map.is_empty());
        }
    }
    // Keys that come in order are the worst case for a tree that isn't balanced.
    let mut map = TreeMap::new();
    for key in 0..200_000u32 {
        assert_eq!(map.insert(key, key), None);
    }
    for key in 0..200_000u32 {
        assert_eq!(map.at(key as usize), Some(&(key, key)));
    }
}
