use crate::support::Random;
use rattle_ds::matrix_power::{multiply, power};
use rattle_ds::recurrence::fibonacci;

fn plain(a: &[u64], b: &[u64], size: usize, modulus: u64) -> Vec<u64> {
    let mut out = Vec::new();
    for i in 0..size {
        for j in 0..size {
            let mut sum = 0u128;
            for k in 0..size {
                sum = (sum + a[i * size + k] as u128 * b[k * size + j] as u128) % modulus as u128;
            }
            out.push(sum as u64);
        }
    }
    out
}

pub fn test() {
    let mut random = Random::new(81);
    for round in 0..400 {
        let size = random.below(7);
        let modulus = match round % 4 { 0 => 1 + random.below(5) as u64, 1 => u64::MAX - random.below(9) as u64, 2 => 1_000_000_007, _ => 1 + random.next() / 2 };
        let big = round % 3 == 0;
        let a: Vec<u64> = (0..size * size).map(|_| if big { random.next() } else { random.below(4) as u64 }).collect();
        let b: Vec<u64> = (0..size * size).map(|_| if big { random.next() } else { random.below(4) as u64 }).collect();
        assert_eq!(multiply(&a, &b, size, modulus), Some(plain(&a, &b, size, modulus)));
        let mut expected: Vec<u64> = (0..size * size).map(|at| if at % (size + 1) == 0 { 1 % modulus } else { 0 }).collect();
        for n in 0..20 {
            assert_eq!(power(&a, size, n, modulus).unwrap(), expected);
            expected = plain(&expected, &a, size, modulus);
        }
    }
    for _ in 0..50 {
        let (n, modulus) = (random.next() / 2, 1 + random.next() / 2);
        let it = power(&[1, 1, 1, 0], 2, n, modulus).unwrap();
        assert_eq!(it[1], fibonacci(n, modulus).unwrap());
        assert_eq!(it[0], fibonacci(n + 1, modulus).unwrap());
    }
    assert_eq!(power(&[0, 1, 1, 1, 0, 1, 1, 1, 0], 3, 10, 1_000_000_007).unwrap()[0], 342);
    assert_eq!(power(&[1, 2, 3], 2, 1, 7), None);
    assert_eq!(power(&[1, 2, 3, 4], 2, 1, 0), None);
    assert_eq!(multiply(&[1, 2, 3, 4], &[1], 2, 5), None);
    assert_eq!(multiply(&[], &[], usize::MAX, 5), None);
}
