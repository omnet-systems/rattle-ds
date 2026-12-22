use crate::support::Random;
use rattle_ds::radix_sort::radix_sort;

pub fn test() {
    let mut random = Random::new(19);
    for round in 0..300 {
        let size = random.below(if round % 5 == 0 { 3000 } else { 200 });
        // From one byte to eight, and sometimes the greatest number there is.
        let bits = 1 + random.below(64) as u32;
        let mut items: Vec<u64> = (0..size)
            .map(|_| {
                let wide = (random.below(1 << 32) as u64) << 32 | random.below(1 << 32) as u64;
                if random.below(50) == 0 && bits > 60 { u64::MAX } else { wide >> (64 - bits) }
            })
            .collect();
        let mut sorted = items.clone();
        sorted.sort();
        radix_sort(&mut items);
        assert_eq!(items, sorted);
    }
}
