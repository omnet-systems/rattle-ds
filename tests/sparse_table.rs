use crate::support::Random;
use rattle_ds::combine::{Max, Min};
use rattle_ds::sparse_table::SparseTable;

pub fn test() {
    let mut random = Random::new(13);
    for size in 0..100usize {
        let items: Vec<u64> = (0..size).map(|_| random.next() % 50).collect();
        let least = SparseTable::new(items.iter().enumerate().map(|(i, x)| Min((*x, i))).collect());
        let greatest = SparseTable::new(items.iter().map(|x| Max(*x)).collect());
        assert_eq!(least.len(), size);
        assert_eq!(least.is_empty(), size == 0);
        for from in 0..size + 2 {
            assert_eq!(greatest.get(from).map(|x| x.0), items.get(from).copied());
            for to in 0..size + 2 {
                let part = if from <= to && to <= size { &items[from..to] } else { &[] };
                assert_eq!(least.query(from, to).map(|x| x.0), part.iter().copied().zip(from..).min());
                assert_eq!(greatest.query(from, to).map(|x| x.0), part.iter().max().copied());
            }
        }
    }
}
