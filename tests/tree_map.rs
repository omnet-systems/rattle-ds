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
                match random.below(9) {
                    8 => {
                        *map.get_or_insert(key.clone(), step) += 7;
                        *naive.entry(key).or_insert(step) += 7;
                    }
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
                    let (from, to) = (random.below(naive.len() + 3), random.below(naive.len() + 3));
                    let some: Vec<(&String, &usize)> = naive.iter().take(to).skip(from).collect();
                    assert_eq!(map.slice(from, to).iter().map(|e| (&e.0, &e.1)).collect::<Vec<_>>(), some);
                    let (low, high) = (random.below(keys).to_string(), random.below(keys).to_string());
                    let some: Vec<(&String, &usize)> = naive.iter().filter(|e| *e.0 >= low && *e.0 < high).collect();
                    assert_eq!(map.range(&low, &high).iter().map(|e| (&e.0, &e.1)).collect::<Vec<_>>(), some);
                }
            }
            map.clear();
            assert!(map.is_empty());
        }
    }
    // Enough entries for a few levels of nodes: the map grows, then shrinks until nothing is left.
    let mut map = TreeMap::new();
    let mut naive = BTreeMap::new();
    for (grow, steps) in [(4, 60_000), (2, 30_000), (0, 400_000)] {
        for step in 0..steps {
            let key = random.below(30_000);
            if random.below(5) < grow {
                assert_eq!(map.insert(key, step), naive.insert(key, step));
            } else if grow > 0 || random.below(2) == 0 {
                assert_eq!(map.remove(&key), naive.remove(&key));
            } else if !naive.is_empty() {
                let rank = random.below(naive.len());
                let at = map.at(rank).unwrap().0;
                assert_eq!(map.rank(&at), rank);
                assert_eq!(map.remove(&at), naive.remove(&at));
            }
            assert_eq!(map.len(), naive.len());
            if step % 10_000 == 0 {
                let all: Vec<(usize, usize)> = naive.iter().map(|e| (*e.0, *e.1)).collect();
                assert_eq!(map.slice(0, all.len()).into_iter().copied().collect::<Vec<_>>(), all);
                for (rank, entry) in all.iter().enumerate() {
                    assert_eq!(map.at(rank), Some(entry));
                    assert_eq!(map.rank(&entry.0), rank);
                }
                let (from, to) = (random.below(all.len() + 1), random.below(all.len() + 1));
                let some = if from < to { &all[from..to] } else { &[] };
                assert_eq!(map.slice(from, to).into_iter().copied().collect::<Vec<_>>(), some);
            }
        }
    }
    assert!(map.is_empty());
    // Keys that come in order are the worst case for a tree that isn't balanced.
    let mut map = TreeMap::new();
    for key in 0..200_000u32 {
        assert_eq!(map.insert(key, key), None);
    }
    for key in 0..200_000u32 {
        assert_eq!(map.at(key as usize), Some(&(key, key)));
    }
}
