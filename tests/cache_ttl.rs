use crate::support::Random;
use rattle_ds::cache_ttl::CacheTtl;

/// Against a `Vec` with the entry that was used last first.
pub fn test() {
    let mut random = Random::new(4242);
    for capacity in 0..10usize {
        let mut cache: CacheTtl<usize, String> = CacheTtl::new(capacity);
        let mut plain: Vec<(usize, String, u64)> = vec![];
        let mut now = 0u64;
        for step in 0..4000 {
            now += random.below(3) as u64;
            let key = random.below(14);
            let at = plain.iter().position(|entry| entry.0 == key);
            match random.below(6) {
                0 | 1 => {
                    let until = now + random.below(30) as u64;
                    if let Some(at) = at {
                        plain.remove(at);
                    }
                    plain.insert(0, (key, format!("{step}"), until));
                    plain.truncate(capacity);
                    cache.insert(key, format!("{step}"), until);
                }
                2 | 3 => {
                    let entry = at.map(|at| plain.remove(at)).filter(|entry| now < entry.2);
                    assert_eq!(cache.get(&key, now), entry.as_ref().map(|entry| &entry.1));
                    if let Some(entry) = entry {
                        plain.insert(0, entry);
                    }
                }
                4 => {
                    let good = plain.iter().find(|entry| entry.0 == key && now < entry.2);
                    assert_eq!(cache.peek(&key, now), good.map(|entry| &entry.1));
                    assert_eq!(cache.contains_key(&key, now), good.is_some());
                }
                _ => assert_eq!(cache.remove(&key), at.map(|at| plain.remove(at)).is_some()),
            }
            assert_eq!((cache.len(), cache.is_empty(), cache.capacity()), (plain.len(), plain.is_empty(), capacity));
        }
    }
}
