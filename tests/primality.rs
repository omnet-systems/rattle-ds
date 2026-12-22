use crate::support::Random;
use rattle_ds::primality::{factor, is_prime, least_factor};

pub fn test() {
    let mut random = Random::new(5);
    let some = (0..200).map(|_| random.next() >> 28).collect::<Vec<_>>();
    for n in (0..3000).chain(some) {
        let (mut rest, mut plain, mut d) = (n, Vec::new(), 2);
        while rest > 1 {
            if d * d > rest {
                d = rest;
            }
            while rest % d == 0 {
                plain.push(d);
                rest /= d;
            }
            d += 1;
        }
        assert_eq!(is_prime(n), plain.len() == 1);
        assert_eq!(least_factor(n), if n < 2 { n } else { plain[0] });
        assert_eq!(factor(n), plain);
    }
    assert!(is_prime(4_294_967_291));
    assert_eq!(factor(u64::MAX), [3, 5, 17, 257, 641, 65537, 6_700_417]);
    assert_eq!(factor(1 << 63), [2; 63]);
}
