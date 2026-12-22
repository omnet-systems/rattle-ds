use crate::support::Random;
use rattle_ds::primality::{factor, is_prime};
use rattle_ds::prime_certificate::all_prime;

/// A certificate for `n` and all that it needs, if there is one.
fn certify(n: u64, numbers: &mut Vec<u64>, roots: &mut Vec<u64>) -> bool {
    if numbers.contains(&n) {
        return true;
    }
    if n < 2 {
        return false;
    }
    for q in factor(n - 1) {
        if !certify(q, numbers, roots) {
            return false;
        }
    }
    for root in 1..n.min(60) {
        numbers.push(n);
        roots.push(root);
        if all_prime(numbers, roots) {
            return true;
        }
        numbers.pop();
        roots.pop();
    }
    false
}

pub fn test() {
    assert!(all_prime(&[2, 3, 5, 17, 257, 65537], &[1, 2, 2, 3, 3, 3]));
    for n in 0..700 {
        assert_eq!(certify(n, &mut Vec::new(), &mut Vec::new()), is_prime(n), "{n}");
    }
    // The largest prime of 64 bits, and the primes that show it.
    let numbers = [2, 3, 5, 7, 11, 13, 17, 23, 31, 71, 73, 137, 547, 1427, 2131, 15331, 5594472617641, 18446744073709551557];
    let roots = [1, 2, 2, 3, 2, 2, 3, 5, 3, 7, 5, 3, 2, 2, 2, 2, 13, 2];
    assert!(all_prime(&numbers, &roots));
    // Changing any number or leaving any out breaks it, but for the last one.
    for i in 0..numbers.len() {
        let mut wrong = numbers.to_vec();
        wrong[i] += 2;
        assert!(!all_prime(&wrong, &roots));
        let mut fewer = numbers.to_vec();
        let mut other = roots.to_vec();
        fewer.remove(i);
        other.remove(i);
        assert_eq!(all_prime(&fewer, &other), i + 1 == numbers.len());
    }
    // Numbers that fool the plain power test, with every root.
    for n in [561, 1105, 1729, 2465, 2821, 6601] {
        for root in 0..200 {
            assert!(!all_prime(&[2, 3, 5, 7, 11, n], &[1, 2, 2, 3, 2, root]));
        }
    }
    let mut random = Random::new(84);
    for _ in 0..500 {
        let n = random.next() >> 34;
        assert_eq!(certify(n, &mut Vec::new(), &mut Vec::new()), is_prime(n), "{n}");
    }
    assert!(!all_prime(&[2], &[]));
    assert!(!all_prime(&[0], &[0]));
    assert!(!all_prime(&[1], &[0]));
}
