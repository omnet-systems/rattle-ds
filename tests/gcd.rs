use crate::support::Random;
use rattle_ds::gcd::{coprime, gcd, lcm};

pub fn test() {
    assert_eq!((lcm(0, 5), lcm(5, 0), lcm(0, 0)), (Some(0), Some(0), Some(0)));
    for a in 0..40u64 {
        for b in 0..40u64 {
            let plain = (1..=a.max(b)).rev().find(|d| a % d == 0 && b % d == 0).unwrap_or(0);
            assert_eq!(gcd(a, b), plain);
            assert_eq!(coprime(a, b), plain == 1);
            let multiple = if a * b == 0 { 0 } else { a * b / plain };
            assert_eq!(lcm(a, b), Some(multiple));
        }
    }
    let mut random = Random::new(3);
    for _ in 0..1000 {
        let (a, b) = (random.next(), random.next());
        let g = gcd(a, b);
        assert!(a % g == 0 && b % g == 0 && gcd(a / g, b / g) == 1);
        let wide = (a / g) as u128 * b as u128;
        assert_eq!(lcm(a, b), u64::try_from(wide).ok());
    }
    assert_eq!(lcm(u64::MAX, u64::MAX - 1), None);
}
