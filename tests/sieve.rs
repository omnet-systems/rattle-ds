use rattle_ds::sieve::{prime_table, primes_below};

pub fn test() {
    let plain = |n: usize| n >= 2 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0);
    for limit in (0..130).chain([1000, 1024, 5000]) {
        let table = prime_table(limit);
        assert_eq!(table, (0..limit).map(plain).collect::<Vec<_>>());
        assert_eq!(primes_below(limit), (0..limit).filter(|&n| plain(n)).collect::<Vec<_>>());
    }
    assert_eq!(primes_below(1_000_000).len(), 78498);
}
