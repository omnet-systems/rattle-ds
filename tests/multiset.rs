use crate::support::Random;
use rattle_ds::multiset::Multiset;
use std::collections::BTreeMap;

/// Against a `BTreeMap` of counts.
pub fn test() {
    let mut random = Random::new(41);
    for _ in 0..20 {
        let mut bag = Multiset::new();
        let mut plain: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..600 {
            let item = format!("{}", random.below(30));
            match random.below(12) {
                0..=6 => {
                    assert!(bag.insert(item.clone()));
                    *plain.entry(item).or_insert(0) += 1;
                }
                7..=10 => {
                    let there = plain.contains_key(&item);
                    if there {
                        *plain.get_mut(&item).unwrap() -= 1;
                        plain.retain(|_, count| *count > 0);
                    }
                    assert_eq!(bag.remove(&item), there);
                }
                _ => assert_eq!(bag.remove_all(&item), plain.remove(&item).unwrap_or(0)),
            }
            assert_eq!(bag.len(), plain.values().sum::<usize>());
            assert_eq!(bag.distinct(), plain.len());
            assert_eq!(bag.is_empty(), plain.is_empty());
            let probe = format!("{}", random.below(30));
            assert_eq!(bag.count(&probe), plain.get(&probe).copied().unwrap_or(0));
            assert_eq!(bag.contains(&probe), plain.contains_key(&probe));
            let all: Vec<(String, usize)> = plain.clone().into_iter().collect();
            assert_eq!(bag.as_slice(), &all[..]);
            let mut spread = vec![];
            for (item, count) in &all {
                for _ in 0..*count {
                    spread.push(item);
                }
            }
            for rank in 0..spread.len() + 2 {
                assert_eq!(bag.at(rank), spread.get(rank).copied());
            }
            assert_eq!(bag.rank(&probe), spread.iter().filter(|item| ***item < probe).count());
        }
        bag.clear();
        assert!(bag.is_empty() && bag.len() == 0);
    }
}
