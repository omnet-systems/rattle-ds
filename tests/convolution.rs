use crate::support::Random;
use rattle_ds::convolution::{multiply, PRIME};

fn plain(a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u64; a.len() + b.len() - 1];
    for i in 0..a.len() {
        for j in 0..b.len() {
            let product = (a[i] as u128 * b[j] as u128) % PRIME as u128;
            out[i + j] = ((out[i + j] as u128 + product) % PRIME as u128) as u64;
        }
    }
    out
}

pub fn test() {
    let mut random = Random::new(83);
    let item = |random: &mut Random, kind: usize| match kind {
        0 => random.next(),
        1 => random.below(3) as u64,
        2 => u64::MAX - random.below(3) as u64,
        _ => PRIME - 1 + random.below(3) as u64,
    };
    for round in 0..160 {
        let kind = round % 4;
        let (most_a, most_b) = if round < 80 { (12, 12) } else { (400, 300) };
        let a: Vec<u64> = (0..random.below(most_a)).map(|_| item(&mut random, kind)).collect();
        let b: Vec<u64> = (0..random.below(most_b)).map(|_| item(&mut random, kind)).collect();
        assert_eq!(multiply(&a, &b), plain(&a, &b));
    }
    // Every length just above where the transform takes over, so that pieces of all sizes come up.
    for n in 47..90 {
        let a: Vec<u64> = (0..n).map(|_| random.next()).collect();
        let b: Vec<u64> = (0..n + n % 5).map(|_| random.next()).collect();
        assert_eq!(multiply(&a, &b), plain(&a, &b));
    }
    let a: Vec<u64> = (0..3000).map(|_| random.next()).collect();
    let b: Vec<u64> = (0..2500).map(|_| random.next()).collect();
    assert_eq!(multiply(&a, &b), plain(&a, &b));
    assert_eq!(multiply(&[1, 2], &[3, 4]), vec![3, 10, 8]);
    let die = [0, 1, 1, 1, 1, 1, 1];
    assert_eq!(multiply(&die, &die)[7], 6);
}
