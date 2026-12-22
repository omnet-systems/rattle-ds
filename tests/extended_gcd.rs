use crate::support::Random;
use rattle_ds::extended_gcd::{chinese_remainder, extended_gcd, mod_inverse};
use rattle_ds::gcd::gcd;

pub fn test() {
    let mut random = Random::new(80);
    for a in 0..40u64 {
        for m in 0..40u64 {
            let naive = (0..m).find(|x| a * x % m == 1 % m);
            assert_eq!(mod_inverse(a, m), naive);
        }
    }
    for round in 0..20000 {
        let shift = random.below(64);
        let a = if round % 9 == 0 { u64::MAX - random.below(3) as u64 } else { random.next() >> shift };
        let b = if round % 7 == 0 { u64::MAX - random.below(3) as u64 } else { random.next() >> random.below(64) };
        let (g, x, y) = extended_gcd(a, b);
        assert_eq!(g, gcd(a, b));
        // Modulo 2^128, but the numbers are far too small to go round.
        assert_eq!((a as i128).wrapping_mul(x).wrapping_add((b as i128).wrapping_mul(y)), g as i128);
        match mod_inverse(a, b) {
            Some(x) => assert!(b == 1 || (a as u128 * x as u128 % b as u128 == 1 && x < b)),
            None => assert!(b == 0 || g != 1),
        }
    }
    for _ in 0..20000 {
        let (m, n) = (random.below(30) as u64, random.below(30) as u64);
        let (a, b) = (random.below(60) as u64, random.below(60) as u64);
        let naive = if m == 0 || n == 0 { None } else { (0..m * n).find(|x| x % m == a % m && x % n == b % n) };
        assert_eq!(chinese_remainder(a, m, b, n), naive.map(|x| x as u128));
    }
    for _ in 0..5000 {
        let (a, b) = (random.next(), random.next());
        let (m, n) = (random.next() | 1 << 63, random.next() | 1 << 63);
        match chinese_remainder(a, m, b, n) {
            Some(x) => assert!(x % m as u128 == (a % m) as u128 && x % n as u128 == (b % n) as u128),
            None => assert!((a % m) % gcd(m, n) != (b % n) % gcd(m, n)),
        }
    }
}
