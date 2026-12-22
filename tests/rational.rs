use crate::support::Random;
use rattle_ds::big_int::BigInt;
use rattle_ds::big_uint::BigUint;
use rattle_ds::rational::Rational;

fn make(top: i128, bottom: i128) -> Rational {
    let half = BigInt::from_i64(1 << 62);
    let top = BigInt::from_i64((top >> 62) as i64).mul(&half).add(&BigInt::from_i64((top & ((1 << 62) - 1)) as i64));
    Rational::new(top, BigUint::from_words(vec![bottom as u64, (bottom >> 64) as u64])).unwrap()
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

pub fn test() {
    let mut random = Random::new(79);
    for round in 0..6000 {
        let size = if round % 2 == 0 { 12 } else { 1 << 30 };
        let mut draw = || (random.below(2 * size) as i128 - size as i128, random.below(size) as i128 + 1);
        let ((a, b), (c, d)) = (draw(), draw());
        let (x, y) = (make(a, b), make(c, d));
        let g = gcd(a, b);
        assert_eq!(x.top().to_text(), (a / g).to_string().as_bytes().to_vec());
        assert_eq!(x.bottom().to_text(), (b / g).to_string().as_bytes().to_vec());
        assert!(&x + &y == make(a * d + c * b, b * d));
        assert!(&x - &y == make(a * d - c * b, b * d));
        assert!(&x * &y == make(a * c, b * d));
        assert!(-&x == make(-a, b));
        assert!(x.cmp(&y) == (a * d).cmp(&(c * b)));
        assert!((x == y) == (a * d == c * b));
        assert_eq!(x.floor().to_i64(), Some(a.div_euclid(b) as i64));
        match x.div(&y) {
            None => assert_eq!(c, 0),
            Some(it) => {
                assert!(c != 0 && it == make(a * d * c.signum(), b * c.abs()));
                assert!(it.mul(&y) == x);
            }
        }
    }
    assert!(Rational::new(BigInt::from_i64(1), BigUint::zero()).is_none());
    assert!(Rational::default() == Rational::from_int(BigInt::zero()));
    // One and a half, one and two thirds, ... of long sums, against the one fraction they make.
    let mut sum = Rational::default();
    for n in 1..60u64 {
        let part = Rational::new(BigInt::from_i64(1), BigUint::from_u64(n * (n + 1))).unwrap();
        sum = sum.add(&part);
        assert!(sum == make(n as i128, n as i128 + 1));
    }
}
