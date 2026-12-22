use crate::support::Random;
use rattle_ds::mod_pow::{mod_mul, mod_pow};

pub fn test() {
    for base in 0..12u64 {
        for modulus in 0..30u64 {
            let mut plain = if modulus == 0 { 0 } else { 1 % modulus };
            for exponent in 0..25 {
                assert_eq!(mod_pow(base, exponent, modulus), plain);
                plain = if modulus == 0 { 0 } else { plain * base % modulus };
            }
        }
    }
    let mut random = Random::new(4);
    for _ in 0..200 {
        let (a, e, m) = (random.next(), random.next() % 200, random.next() | 1);
        let mut plain = 1 % m;
        for _ in 0..e {
            plain = mod_mul(plain, a, m);
        }
        assert_eq!(mod_pow(a, e, m), plain);
        assert_eq!(mod_mul(a, a, m), ((a as u128 * a as u128) % m as u128) as u64);
    }
}
