use crate::support::Random;
use rattle_ds::convolution_any::multiply_modulo;

fn naive(a: &[u64], b: &[u64], m: u32) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u64; a.len() + b.len() - 1];
    for i in 0..a.len() {
        for j in 0..b.len() {
            let product = a[i] as u128 * b[j] as u128 % m as u128;
            out[i + j] = ((out[i + j] as u128 + product) % m as u128) as u64;
        }
    }
    out
}

pub fn test() {
    assert_eq!(multiply_modulo(&[1, 2], &[3, 4], 5), Some(vec![3, 0, 3]));
    assert_eq!(multiply_modulo(&[u64::MAX], &[2], 1_000_000_007), Some(vec![164_688_007]));
    assert_eq!(multiply_modulo(&[1], &[1], 0), None);

    let mut random = Random::new(49);
    let moduli = [1u32, 2, 3, 65_535, 65_536, 65_537, 1_000_000_007, 998_244_353, u32::MAX];
    for round in 0..200usize {
        let m = if round % 2 == 0 { moduli[random.below(9)] } else { 1 + random.next() as u32 % (u32::MAX - 1) };
        let mut list = |most: usize| -> Vec<u64> {
            let n = random.below(most);
            // Often the largest that there is, where sums would overflow first.
            (0..n).map(|_| if random.below(3) == 0 { m as u64 - 1 } else { random.next() }).collect()
        };
        let a = list(if round % 5 == 0 { 3 } else { 90 });
        let b = list(140);
        assert_eq!(multiply_modulo(&a, &b, m), Some(naive(&a, &b, m)));
    }
    let long = vec![u32::MAX as u64 - 1; 3000];
    assert_eq!(multiply_modulo(&long, &long, u32::MAX), Some(naive(&long, &long, u32::MAX)));
}
