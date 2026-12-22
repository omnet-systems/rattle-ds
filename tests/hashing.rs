use crate::support::Random;
use rattle_ds::hashing::{hash_bytes, hash_number, place};

/// Against the functions that they are known as: SplitMix64, and FNV-1a before its last round.
pub fn test() {
    let mut state = 1234567u64;
    for expected in [6457827717110365317u64, 3203168211198807973, 9817491932198370423, 4593380528125082431] {
        assert_eq!(hash_number(state), expected);
        state = state.wrapping_add(0x9e3779b97f4a7c15);
    }
    assert_eq!(hash_bytes(b""), hash_number(0xcbf29ce484222325));
    assert_eq!(hash_bytes(b"a"), hash_number(0xaf63dc4c8601ec8c));
    assert_eq!(hash_bytes(b"foobar"), hash_number(0x85944171f73967e8));
    let mut random = Random::new(5);
    assert_eq!(place(99, 3, 0), 0);
    let mut hits = vec![0usize; 64];
    for i in 0..64_000 {
        let table = random.below(6);
        let at = place(hash_number(i), table, 64);
        hits[at] += 1;
    }
    assert!(hits.iter().all(|&n| n > 800 && n < 1200), "{hits:?}");
}
