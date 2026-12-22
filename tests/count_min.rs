use crate::support::Random;
use rattle_ds::count_min::CountMin;
use rattle_ds::hashing::{hash_bytes, hash_number};

/// Against true counts: never less, and seldom much more.
pub fn test() {
    let mut random = Random::new(97);
    let mut counts = CountMin::new(500, 5).unwrap();
    let mut plain = vec![0usize; 2000];
    let mut total = 0;
    for _ in 0..20_000 {
        let item = random.below(2000).min(random.below(2000));
        let more = random.below(4);
        let before = counts.estimate(hash_number(item as u64));
        counts.add(hash_number(item as u64), more);
        assert_eq!(counts.estimate(hash_number(item as u64)), before + more);
        plain[item] += more;
        total += more;
    }
    let mut far = 0;
    for (item, &count) in plain.iter().enumerate() {
        let guess = counts.estimate(hash_number(item as u64));
        assert!(guess >= count);
        far += (guess - count > 2 * total / 500) as usize;
    }
    assert!(far < 100, "{far}");
    let mut least = CountMin::new(0, 0).unwrap();
    assert_eq!(least.estimate(9), 0);
    least.add(hash_bytes(b"x"), 7);
    least.add(9, usize::MAX);
    assert_eq!(least.estimate(9), usize::MAX);
    assert!(CountMin::new(usize::MAX, 2).is_none());
}
