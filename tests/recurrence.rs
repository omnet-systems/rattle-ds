use rattle_ds::recurrence::{fibonacci, nth_term};

use crate::support::Random;

fn plain(rule: &[u64], start: &[u64], n: usize, modulus: u64) -> u64 {
    let mut terms: Vec<u64> = start.iter().map(|x| x % modulus).collect();
    while terms.len() <= n {
        let from = terms.len() - rule.len();
        let next = rule.iter().zip(&terms[from..]).fold(0u128, |sum, (a, b)| (sum + *a as u128 * *b as u128) % modulus as u128);
        terms.push(next as u64);
    }
    terms[n]
}

fn like_adding_up_one_by_one() {
    let mut random = Random::new(5);
    for round in 0..600 {
        let k = 1 + random.below(6);
        let modulus = match round % 4 { 0 => 1 + random.below(5) as u64, 1 => u64::MAX - random.below(9) as u64, 2 => 1_000_000_007, _ => 1 + random.next() / 2 };
        let big = |random: &mut Random| if round % 3 == 0 { random.next() } else { random.below(4) as u64 };
        let rule: Vec<u64> = (0..k).map(|_| big(&mut random)).collect();
        let start: Vec<u64> = (0..k).map(|_| big(&mut random)).collect();
        for n in [0, 1, k - 1, k, k + 1, random.below(300)] {
            assert_eq!(nth_term(&rule, &start, n as u64, modulus), Some(plain(&rule, &start, n, modulus)));
        }
    }
}

fn edges() {
    assert_eq!(nth_term(&[1, 1], &[0], 3, 10), None);
    assert_eq!(nth_term(&[1, 1], &[0, 1], 3, 0), None);
    assert_eq!(nth_term(&[], &[], u64::MAX, 10), Some(0));
    assert_eq!(nth_term(&[1, 1, 1], &[1, 1, 2], 10, 1000), Some(274));
}

fn fibonacci_numbers() {
    let (mut a, mut b) = (0u128, 1u128);
    for n in 0..180 {
        for modulus in [1, 2, 10, 1_000_000_007, u64::MAX] {
            assert_eq!(fibonacci(n, modulus), Some((a % modulus as u128) as u64));
        }
        (a, b) = (b, a + b);
    }
    assert_eq!(fibonacci(7, 0), None);
    assert_eq!(fibonacci(90, 1_000_000_007), Some(210_345_902));
    let mut random = Random::new(6);
    for _ in 0..200 {
        let (n, modulus) = (random.next(), 1 + random.next() / 2);
        assert_eq!(fibonacci(n, modulus), nth_term(&[1, 1], &[0, 1], n, modulus));
    }
}

pub fn test() {
    like_adding_up_one_by_one();
    edges();
    fibonacci_numbers();
}
