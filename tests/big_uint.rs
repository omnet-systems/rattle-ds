use crate::support::Random;
use rattle_ds::big_uint::BigUint;

/// The product by the school method, in words of 32 bits.
fn naive_mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let halves = |l: &[u64]| -> Vec<u64> {
        let mut out = Vec::new();
        for w in l {
            out.push(w & 0xffff_ffff);
            out.push(w >> 32);
        }
        out
    };
    let (a, b) = (halves(a), halves(b));
    let mut out = vec![0u64; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry = 0;
        for j in 0..b.len() {
            let sum = out[i + j] + a[i] * b[j] + carry;
            out[i + j] = sum & 0xffff_ffff;
            carry = sum >> 32;
        }
        out[i + b.len()] = carry;
    }
    let mut words = Vec::new();
    for i in 0..out.len() / 2 {
        words.push(out[2 * i] | out[2 * i + 1] << 32);
    }
    while words.last() == Some(&0) {
        words.pop();
    }
    words
}

/// Random words, often with all bits or none, which is where carries go wrong.
fn number(random: &mut Random, words: usize) -> BigUint {
    let kind = random.below(4);
    let mut list = Vec::new();
    for _ in 0..words {
        list.push(match random.below(8) {
            0 if kind > 0 => 0,
            1 | 2 if kind > 1 => u64::MAX,
            3 if kind > 2 => 1 << 63,
            _ => random.next(),
        });
    }
    BigUint::from_words(list)
}

fn wide(n: u128) -> BigUint {
    BigUint::from_words(vec![n as u64, (n >> 64) as u64])
}

pub fn test() {
    let mut random = Random::new(77);
    // Against numbers of 128 bits.
    for _ in 0..4000 {
        let shift = random.below(128) as u32;
        let a = (random.next() as u128) << 64 | random.next() as u128;
        let b = ((random.next() as u128) << 64 | random.next() as u128) >> shift;
        let (x, y) = (wide(a), wide(b));
        assert!(x.cmp(&y) == a.cmp(&b));
        assert!((x == y) == (a == b));
        assert!(wide(b >> 1).add(&wide(a >> 1)) == wide((a >> 1) + (b >> 1)));
        match x.checked_sub(&y) {
            Some(rest) => assert!(a >= b && rest == wide(a - b)),
            None => assert!(a < b),
        }
        if b == 0 {
            assert!(x.div_rem(&y).is_none());
        } else {
            let (q, r) = x.div_rem(&y).unwrap();
            assert!(q == wide(a / b) && r == wide(a % b));
        }
        assert!(x.shr(shift as usize) == wide(a >> shift));
        assert!(x.is_even() == (a % 2 == 0));
        assert_eq!(x.to_u64(), if a >> 64 == 0 { Some(a as u64) } else { None });
        assert_eq!(x.to_text(), a.to_string().as_bytes().to_vec());
        assert_eq!(y.to_text(), b.to_string().as_bytes().to_vec());
        assert!(BigUint::parse(b.to_string().as_bytes()).unwrap() == y);
    }
    // Products of all shapes, and division as the way back.
    for (n, m) in [(0usize, 5usize), (1, 1), (2, 2), (3, 2), (7, 1), (31, 31), (32, 32), (33, 33), (65, 64), (100, 37), (130, 129), (200, 40), (300, 299)] {
        for _ in 0..12 {
            let (a, b) = (number(&mut random, n), number(&mut random, m));
            let product = a.mul(&b);
            assert_eq!(product.as_words().to_vec(), naive_mul(a.as_words(), b.as_words()));
            assert!(&b * &a == product);
            if b.is_zero() {
                continue;
            }
            let less = number(&mut random, m).div_rem(&b).unwrap().1;
            let (q, r) = product.add(&less).div_rem(&b).unwrap();
            assert!(q == a && r == less);
            assert!((&a + &b).checked_sub(&b).unwrap() == a);
            assert!(a.checked_sub(&(&a + &b)).is_none());
            let word = b.as_words()[0].max(1);
            let (q, r) = a.div_rem_word(word).unwrap();
            assert!(r < word && q.mul_word(word).add(&BigUint::from_u64(r)) == a);
        }
    }
    // The digits that are guessed too high are rare, but not next to powers of the word.
    for n in 2..6 {
        for m in 2..=n {
            for _ in 0..200 {
                let mut a = vec![0; n];
                let mut b = vec![0; m];
                for w in a.iter_mut().chain(b.iter_mut()) {
                    *w = [0, 1, u64::MAX, u64::MAX - 1, 1 << 63, (1 << 63) - 1][random.below(6)];
                }
                b[m - 1] |= 1;
                let (a, b) = (BigUint::from_words(a), BigUint::from_words(b));
                let (q, r) = a.div_rem(&b).unwrap();
                assert!(r < b && q.mul(&b).add(&r) == a);
            }
        }
    }
    // Shifts, powers, texts and common divisors.
    let two = BigUint::from_u64(2);
    for _ in 0..150 {
        let words = random.below(12);
        let a = number(&mut random, words);
        let bits = random.below(400);
        let power = two.pow(bits as u32);
        assert!(a.shl(bits) == a.mul(&power));
        assert!(a.shr(bits) == a.div_rem(&power).unwrap().0);
        let text = a.to_text();
        assert!(text.len() == 1 || text[0] != b'0');
        assert!(BigUint::parse(&text).unwrap() == a);
        let mut long = vec![b'0'; random.below(45)];
        long.extend_from_slice(&text);
        assert!(BigUint::parse(&long).unwrap() == a);
        let at = random.below(long.len());
        long[at] = [b'/', b':', b'-', b' ', 0, 255][random.below(6)];
        assert!(BigUint::parse(&long).is_none());

        let b = number(&mut random, 3);
        let c = number(&mut random, 2);
        let g = a.mul(&c).gcd(&b.mul(&c));
        if !g.is_zero() {
            assert!(g.div_rem(&a.gcd(&b)).unwrap().1.is_zero());
            assert!(g == a.gcd(&b).mul(&c));
        }
    }
    assert!(BigUint::parse(b"").is_none());
    let mut naive = BigUint::from_u64(1);
    let seven = BigUint::from_u64(7_000_000_007);
    let modulus = number(&mut random, 3);
    for exponent in 0..70 {
        assert!(seven.pow(exponent) == naive);
        assert!(seven.mod_pow(&BigUint::from_u64(exponent as u64), &modulus).unwrap() == naive.div_rem(&modulus).unwrap().1);
        naive = naive.mul(&seven);
    }
    assert!(seven.mod_pow(&two, &BigUint::zero()).is_none());
    // Fermat: 2^521 - 1 is a prime.
    let prime = two.pow(521).checked_sub(&BigUint::from_u64(1)).unwrap();
    let less = prime.checked_sub(&BigUint::from_u64(1)).unwrap();
    assert!(seven.mod_pow(&less, &prime).unwrap() == BigUint::from_u64(1));
    assert!(BigUint::default().is_zero());
}
