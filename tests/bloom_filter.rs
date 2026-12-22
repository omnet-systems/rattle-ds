use crate::support::Random;
use rattle_ds::bloom_filter::BloomFilter;
use rattle_ds::hashing::{hash_bytes, hash_number};

/// Nothing that went in is ever missing, and few others are found.
pub fn test() {
    let mut random = Random::new(61);
    let (mut first, mut second) = (BloomFilter::new(10_000, 7), BloomFilter::new(10_000, 7));
    let mut fresh = 0;
    for i in 0..500u64 {
        fresh += first.insert(hash_number(i)) as usize;
        second.insert(hash_bytes(format!("item {i}").as_bytes()));
        let old = random.below(i as usize + 1) as u64;
        assert!(first.contains(hash_number(old)));
        assert!(!first.insert(hash_number(old)));
    }
    assert!(fresh > 480);
    let wrong = (1000..11_000).filter(|&i| first.contains(hash_number(i))).count();
    assert!(wrong < 100, "{wrong}");
    assert!(first.merge(&second));
    for i in 0..500u64 {
        assert!(first.contains(hash_number(i)) && first.contains(hash_bytes(format!("item {i}").as_bytes())));
    }
    let wrong = (1000..11_000).filter(|&i| first.contains(hash_number(i))).count();
    assert!(wrong > 20 && wrong < 250, "{wrong}");
    assert!(!first.merge(&BloomFilter::new(10_001, 7)) && !first.merge(&BloomFilter::new(10_000, 6)));
    first.clear();
    assert!((0..500).all(|i| !first.contains(hash_number(i))));
    let mut least = BloomFilter::new(0, 0);
    assert!(!least.contains(7) && least.insert(7) && least.contains(7));
}
