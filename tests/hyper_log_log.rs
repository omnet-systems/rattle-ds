use crate::support::Random;
use rattle_ds::hashing::{hash_bytes, hash_number};
use rattle_ds::hyper_log_log::HyperLogLog;

/// Order and repeats change nothing, a merge is as if both streams went into one sketch, and the estimate
/// is near the truth.
pub fn test() {
    let mut random = Random::new(37);
    for bits in [0u32, 4, 7, 11, 16, 40] {
        let width = if bits < 4 { 4 } else if bits > 16 { 16 } else { bits };
        let size = 1usize << width;
        for count in [0usize, 1, 2, 10, 100, 1000, 20_000, 200_000] {
            let mut one = HyperLogLog::new(bits);
            let mut other = HyperLogLog::new(bits);
            let mut whole = HyperLogLog::new(bits);
            assert_eq!(one.bits(), width);
            let start = random.below(1 << 40) as u64;
            for i in 0..count {
                let hash = hash_number(start + i as u64);
                if i % 3 == 0 {
                    one.add(hash);
                } else {
                    other.add(hash);
                }
            }
            for i in (0..count).rev() {
                whole.add(hash_number(start + i as u64));
                whole.add(hash_number(start + random.below(i + 1) as u64));
            }
            assert!(one.merge(&other));
            let estimate = whole.estimate();
            assert_eq!(one.estimate(), estimate);
            let away = if estimate > count { estimate - count } else { count - estimate };
            // Six standard errors, and one item for rounding.
            assert!((away.saturating_sub(1)).pow(2) * size <= 36 * 108 * count * count / 100, "{bits} {count} {estimate}");
        }
    }
    assert!(!HyperLogLog::new(5).merge(&HyperLogLog::new(6)));
    let mut today = HyperLogLog::new(12);
    today.add(hash_bytes(b"ada"));
    today.add(hash_bytes(b"bob"));
    today.add(hash_bytes(b"ada"));
    assert_eq!(today.estimate(), 2);
}
