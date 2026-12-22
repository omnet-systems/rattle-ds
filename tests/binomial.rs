use rattle_ds::binomial::binomial;

pub fn test() {
    let mut row = vec![Some(1u64)];
    for n in 0..200u64 {
        for k in 0..=n + 2 {
            assert_eq!(binomial(n, k), row.get(k as usize).copied().unwrap_or(Some(0)));
        }
        let mut next = vec![Some(1)];
        for pair in row.windows(2) {
            next.push(pair[0].and_then(|a| pair[1].and_then(|b| a.checked_add(b))));
        }
        next.push(Some(1));
        row = next;
    }
    assert_eq!(binomial(u64::MAX, 1), Some(u64::MAX));
    assert_eq!(binomial(u64::MAX, u64::MAX - 1), Some(u64::MAX));
    assert_eq!(binomial(u64::MAX, 2), None);
    assert_eq!(binomial(u64::MAX, u64::MAX / 2), None);
}
