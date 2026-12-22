use crate::support::Random;
use rattle_ds::lru_cache::LruCache;

/// Against a `Vec` with the entry that was used last first.
pub fn test() {
    example();
    let mut random = Random::new(31);
    for capacity in 0..12usize {
        let mut cache: LruCache<usize, String> = LruCache::new(capacity);
        let mut plain: Vec<(usize, String)> = Vec::new();
        for step in 0..3000 {
            let key = random.below(18);
            let at = plain.iter().position(|entry| entry.0 == key);
            match random.below(8) {
                0..=2 => {
                    let value = format!("{key} at {step}");
                    let mut out = at.map(|at| plain.remove(at));
                    plain.insert(0, (key, value.clone()));
                    if plain.len() > capacity {
                        out = plain.pop();
                    }
                    assert_eq!(cache.insert(key, value), out);
                }
                3 | 4 => {
                    if let Some(at) = at {
                        let entry = plain.remove(at);
                        plain.insert(0, entry);
                    }
                    assert_eq!(cache.get(&key), at.map(|_| &plain[0].1));
                }
                5 => {
                    if let Some(at) = at {
                        let mut entry = plain.remove(at);
                        entry.1.push('!');
                        plain.insert(0, entry);
                    }
                    let found = cache.get_mut(&key);
                    assert_eq!(found.is_some(), at.is_some());
                    if let Some(value) = found {
                        value.push('!');
                    }
                }
                6 => assert_eq!(cache.remove(&key), at.map(|at| plain.remove(at))),
                _ => {
                    if random.below(3) == 0 {
                        assert_eq!(cache.pop_oldest(), plain.pop());
                    }
                }
            }
            assert_eq!((cache.len(), cache.is_empty(), cache.capacity()), (plain.len(), plain.is_empty(), capacity));
            for key in 0..18 {
                let there = plain.iter().find(|entry| entry.0 == key).map(|entry| &entry.1);
                assert_eq!(cache.peek(&key), there);
                assert_eq!(cache.contains_key(&key), there.is_some());
            }
        }
        while let Some(entry) = plain.pop() {
            assert_eq!(cache.pop_oldest(), Some(entry));
        }
        assert_eq!(cache.pop_oldest(), None);
    }
}

fn example() {
    let mut pages = LruCache::new(2);
    assert_eq!(pages.insert(1, "home"), None);
    assert_eq!(pages.insert(2, "news"), None);
    assert_eq!(pages.get(&1), Some(&"home"));
    assert_eq!(pages.insert(3, "about"), Some((2, "news")));
    assert_eq!(pages.peek(&1), Some(&"home"));
    assert_eq!(pages.remove(&1), Some((1, "home")));
}
