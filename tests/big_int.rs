use crate::support::Random;
use rattle_ds::big_int::BigInt;
use rattle_ds::big_uint::BigUint;

fn wide(n: i128) -> BigInt {
    let size = n.unsigned_abs();
    BigInt::new(n < 0, BigUint::from_words(vec![size as u64, (size >> 64) as u64]))
}

pub fn test() {
    assert_eq!(BigInt::zero().to_text(), b"0".to_vec());
    assert_eq!(BigInt::from_i64(0).neg().to_text(), b"0".to_vec());
    let mut random = Random::new(78);
    for round in 0..6000 {
        let mut draw = || {
            let bits = random.below(63) as u32;
            let n = (random.next() >> bits) as i64 as i128;
            if random.below(2) == 0 { n } else { -n }
        };
        // Often close to each other or equal in size, and often 0.
        let a = draw();
        let b = if round % 5 == 0 { -a } else if round % 7 == 0 { a + 1 } else if round % 11 == 0 { 0 } else { draw() };
        let (x, y) = (wide(a), wide(b));
        assert!(&x + &y == wide(a + b));
        assert!(&x - &y == wide(a - b));
        assert!(&x * &y == wide(a * b));
        assert!(-&x == wide(-a));
        assert!(x.cmp(&y) == a.cmp(&b));
        assert!((x == y) == (a == b));
        assert!(x.is_negative() == (a < 0) && x.is_zero() == (a == 0));
        assert!(BigInt::new(false, x.size().clone()) == wide(a.abs()));
        assert_eq!(x.to_text(), a.to_string().as_bytes().to_vec());
        assert!(BigInt::parse(a.to_string().as_bytes()).unwrap() == x);
        assert_eq!(x.to_i64(), if a >= i64::MIN as i128 && a <= i64::MAX as i128 { Some(a as i64) } else { None });
        if b == 0 {
            assert!(x.div_rem(&y).is_none() && x.div_rem_euclid(&y).is_none());
        } else {
            let (q, r) = x.div_rem(&y).unwrap();
            assert!(q == wide(a / b) && r == wide(a % b));
            let (q, r) = x.div_rem_euclid(&y).unwrap();
            assert!(q == wide(a.div_euclid(b)) && BigInt::new(false, r) == wide(a.rem_euclid(b)));
        }
    }
    for n in [0, 1, -1, i64::MIN, i64::MAX, i64::MIN + 1] {
        assert!(BigInt::from_i64(n) == wide(n as i128));
        assert_eq!(BigInt::from_i64(n).to_i64(), Some(n));
    }
    assert_eq!(wide(i64::MAX as i128 + 1).to_i64(), None);
    assert_eq!(wide(i64::MIN as i128 - 1).to_i64(), None);
    for base in -5i64..=5 {
        for exponent in 0..30 {
            assert!(BigInt::from_i64(base).pow(exponent) == wide((base as i128).pow(exponent)));
        }
    }
    for wrong in ["", "-", "+1", "--1", "1-", " 1", "1 ", "-+1", "0x1", "1_000"] {
        assert!(BigInt::parse(wrong.as_bytes()).is_none());
    }
    assert!(BigInt::parse(b"-0").unwrap().is_zero());
    assert!(BigInt::parse(b"-007").unwrap() == wide(-7));
    assert!(BigInt::default() == BigInt::zero());
}
