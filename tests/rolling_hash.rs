use crate::support::Random;
use rattle_ds::rolling_hash::{hash, join, RollingHash};

pub fn test() {
    const PRIME: u128 = (1 << 61) - 1;
    let mut random = Random::new(23);
    for round in 0..60 {
        let base = if round % 3 == 0 { random.below(5) as u64 } else { random.next() };
        let text = (0..random.below(30)).map(|_| random.next() as u8).collect::<Vec<_>>();
        let plain = |run: &[u8]| run.iter().fold(0u128, |h, x| (h * (base as u128 % PRIME) + *x as u128 + 1) % PRIME) as u64;
        let hashes = RollingHash::new(&text, base);
        assert_eq!(hashes.text(), &text[..]);
        assert_eq!(hash(&text, base), plain(&text));
        for from in 0..text.len() + 2 {
            for to in 0..text.len() + 2 {
                let expected = if from <= to && to <= text.len() { Some(plain(&text[from..to])) } else { None };
                assert_eq!(hashes.range(from, to), expected);
            }
        }
        for at in 0..=text.len() {
            let (left, right) = text.split_at(at);
            assert_eq!(join(hash(left, base), hash(right, base), right.len() as u64, base), hash(&text, base));
        }
    }
    assert!(hash(b"\0a", 1000) != hash(b"a", 1000));
    // Only equal arguments are promised a useful answer, but none may overflow.
    join(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
}
