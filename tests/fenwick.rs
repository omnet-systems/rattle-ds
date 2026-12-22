use crate::support::Random;
use rattle_ds::fenwick::Fenwick;

pub fn test() {
    let mut random = Random::new(5);
    for size in 0..70usize {
        let mut items: Vec<u64> = (0..size).map(|i| if i % 5 == 0 { random.next() } else { random.next() % 100 }).collect();
        let mut sums = Fenwick::new(&items);
        for round in 0..60 {
            assert_eq!(sums.len(), size);
            assert_eq!(sums.is_empty(), size == 0);
            for i in 0..size + 3 {
                assert_eq!(sums.get(i), items.get(i).copied());
            }
            for _ in 0..20 {
                let from = random.next() as usize % (size + 3);
                let to = random.next() as usize % (size + 3);
                let expected = (from <= to && to <= size)
                    .then(|| items[from..to].iter().fold(0u64, |total, item| total.wrapping_add(*item)));
                assert_eq!(sums.sum(from, to), expected);
            }
            let index = random.next() as usize % (size + 3);
            let value = random.next();
            if round % 2 == 0 {
                assert_eq!(sums.add(index, value), index < size);
                if index < size {
                    items[index] = items[index].wrapping_add(value);
                }
            } else {
                assert_eq!(sums.set(index, value), index < size);
                if index < size {
                    items[index] = value;
                }
            }
        }
    }
}
