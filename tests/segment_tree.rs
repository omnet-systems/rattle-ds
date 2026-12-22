use crate::support::Random;
use rattle_ds::combine::{Max, Min, Sum};
use rattle_ds::segment_tree::SegmentTree;

pub fn test() {
    let mut random = Random::new(11);
    for size in 0..70usize {
        let mut items: Vec<u64> = (0..size).map(|_| random.next() % 1000).collect();
        let mut least = SegmentTree::new(items.iter().map(|x| Min(*x)).collect());
        let mut greatest = SegmentTree::new(items.iter().map(|x| Max(*x)).collect());
        let mut sums = SegmentTree::new(items.iter().map(|x| Sum(*x)).collect());
        // The least with where it is: the first of those that are equal.
        let mut places = SegmentTree::new(items.iter().enumerate().map(|(i, x)| Min((*x, i))).collect());
        for _ in 0..40 {
            assert_eq!(least.len(), size);
            assert_eq!(least.is_empty(), size == 0);
            assert_eq!(least.query_all().map(|x| x.0), items.iter().min().copied());
            for _ in 0..20 {
                let from = random.next() as usize % (size + 2);
                let to = random.next() as usize % (size + 2);
                let part = if from <= to && to <= size { &items[from..to] } else { &[] };
                assert_eq!(least.query(from, to).map(|x| x.0), part.iter().min().copied());
                assert_eq!(greatest.query(from, to).map(|x| x.0), part.iter().max().copied());
                assert_eq!(sums.query(from, to).map(|x| x.0), (!part.is_empty()).then(|| part.iter().sum()));
                assert_eq!(places.query(from, to).map(|x| x.0), part.iter().copied().zip(from..).min());
                assert_eq!(least.get(from).map(|x| x.0), items.get(from).copied());
            }
            let index = random.next() as usize % (size + 2);
            let value = random.next() % 1000;
            assert_eq!(least.set(index, Min(value)), index < size);
            assert_eq!(greatest.set(index, Max(value)), index < size);
            assert_eq!(sums.set(index, Sum(value)), index < size);
            assert_eq!(places.set(index, Min((value, index))), index < size);
            if index < size {
                items[index] = value;
            }
        }
    }
}
