use crate::support::Random;
use rattle_ds::prefix_sum::PrefixSum;

pub fn test() {
    let mut random = Random::new(3);
    for size in 0..60usize {
        // Items near 2^64 make the sums wrap.
        let items: Vec<u64> = (0..size).map(|i| if i % 5 == 0 { random.next() } else { random.next() % 100 }).collect();
        let sums = PrefixSum::new(&items);
        assert_eq!(sums.len(), size);
        assert_eq!(sums.is_empty(), size == 0);
        for from in 0..size + 3 {
            assert_eq!(sums.get(from), items.get(from).copied());
            for to in 0..size + 3 {
                let expected = if from <= to && to <= size {
                    let mut total = 0u64;
                    for i in from..to {
                        total = total.wrapping_add(items[i]);
                    }
                    Some(total)
                } else {
                    None
                };
                assert_eq!(sums.sum(from, to), expected);
            }
        }
    }
}
