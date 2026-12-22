use crate::support::Random;
use rattle_ds::flat_map::FlatMap;
use std::collections::BTreeMap;

pub fn test() {
    let mut random = Random::new(8);
    let mut map: FlatMap<u64, u64> = FlatMap::new();
    let mut plain: BTreeMap<u64, u64> = BTreeMap::new();
    for _ in 0..5000 {
        let key = random.below(80) as u64;
        let value = random.next();
        let way = random.below(1000);
        if way == 0 {
            map.clear();
            plain = BTreeMap::new();
        } else if way < 500 {
            assert_eq!(map.insert(key, value), plain.insert(key, value));
        } else if way < 600 {
            let one = map.get_or_insert(key, value);
            let other = plain.entry(key).or_insert(value);
            assert_eq!(one, other);
            *one /= 2;
            *other /= 2;
        } else if way < 700 {
            if let Some(it) = map.get_mut(&key) {
                *it = value;
            }
            if let Some(it) = plain.get_mut(&key) {
                *it = value;
            }
        } else {
            assert_eq!(map.remove(&key), plain.remove(&key));
        }
        assert_eq!(map.len(), plain.len());
        assert_eq!(map.is_empty(), plain.is_empty());
        let mut rank = 0;
        for (index, (key, value)) in plain.iter().enumerate() {
            assert_eq!(map.as_slice()[index], (*key, *value));
        }
        for i in 0..85u64 {
            assert_eq!(map.rank(&i), rank);
            assert_eq!(map.get(&i), plain.get(&i));
            assert_eq!(map.contains_key(&i), plain.contains_key(&i));
            if plain.contains_key(&i) {
                rank += 1;
            }
        }
        let (low, high) = (random.below(90) as u64, random.below(90) as u64);
        assert_eq!(map.range(&low, &high), plain.iter().filter(|e| *e.0 >= low && *e.0 < high).map(|e| (*e.0, *e.1)).collect::<Vec<_>>());
        assert_eq!(map.first(), map.as_slice().first());
        assert_eq!(map.last(), map.as_slice().last());
    }
}
