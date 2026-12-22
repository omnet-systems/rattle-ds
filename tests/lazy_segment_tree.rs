use crate::support::Random;
use rattle_ds::act::{Add, Assign};
use rattle_ds::combine::{Max, Min, Total};
use rattle_ds::lazy_segment_tree::LazySegmentTree;

pub fn test() {
    let mut random = Random::new(13);
    for size in 0..70usize {
        let mut items: Vec<u64> = (0..size).map(|_| random.next() % 1000).collect();
        let mut least: LazySegmentTree<Min<u64>, Add> = LazySegmentTree::new(&items.iter().map(|x| Min(*x)).collect::<Vec<_>>());
        let mut greatest: LazySegmentTree<Max<u64>, Add> = LazySegmentTree::new(&items.iter().map(|x| Max(*x)).collect::<Vec<_>>());
        let mut sums: LazySegmentTree<Total, Add> = LazySegmentTree::new(&items.iter().map(|x| Total::one(*x)).collect::<Vec<_>>());
        let mut placed = items.clone();
        let mut placed_sums: LazySegmentTree<Total, Assign<u64>> = LazySegmentTree::new(&items.iter().map(|x| Total::one(*x)).collect::<Vec<_>>());
        let mut placed_least: LazySegmentTree<Min<u64>, Assign<Min<u64>>> = LazySegmentTree::new(&items.iter().map(|x| Min(*x)).collect::<Vec<_>>());
        for _ in 0..60 {
            assert_eq!(least.len(), size);
            assert_eq!(least.is_empty(), size == 0);
            assert_eq!(least.query_all().map(|x| x.0), items.iter().min().copied());
            let (from, to) = (random.next() as usize % (size + 2), random.next() as usize % (size + 2));
            let fits = from <= to && to <= size;
            let by = random.next() % 1000;
            assert_eq!(least.apply(from, to, Add(by)), fits);
            assert_eq!(greatest.apply(from, to, Add(by)), fits);
            assert_eq!(sums.apply(from, to, Add(by)), fits);
            assert_eq!(placed_sums.apply(from, to, Assign(by)), fits);
            assert_eq!(placed_least.apply(from, to, Assign(Min(by))), fits);
            if fits {
                items[from..to].iter_mut().for_each(|x| *x += by);
                placed[from..to].fill(by);
            }
            for _ in 0..8 {
                let (from, to) = (random.next() as usize % (size + 2), random.next() as usize % (size + 2));
                let fits = from <= to && to <= size;
                let part = if fits { &items[from..to] } else { &[] };
                assert_eq!(least.query(from, to).map(|x| x.0), part.iter().min().copied());
                assert_eq!(greatest.query(from, to).map(|x| x.0), part.iter().max().copied());
                assert_eq!(sums.query(from, to).map(|x| x.sum), (!part.is_empty()).then(|| part.iter().sum()));
                assert_eq!(least.get(from).map(|x| x.0), items.get(from).copied());
                let part = if fits { &placed[from..to] } else { &[] };
                assert_eq!(placed_least.query(from, to).map(|x| x.0), part.iter().min().copied());
                assert_eq!(placed_sums.query(from, to).map(|x| (x.sum, x.count)), (!part.is_empty()).then(|| (part.iter().sum(), part.len() as u64)));
            }
            let index = random.next() as usize % (size + 2);
            let value = random.next() % 1000;
            assert_eq!(least.set(index, Min(value)), index < size);
            assert_eq!(greatest.set(index, Max(value)), index < size);
            assert_eq!(sums.set(index, Total::one(value)), index < size);
            assert_eq!(placed_sums.set(index, Total::one(value)), index < size);
            assert_eq!(placed_least.set(index, Min(value)), index < size);
            if index < size {
                items[index] = value;
                placed[index] = value;
            }
        }
    }
    // Adding stops at the greatest number.
    let mut near: LazySegmentTree<Min<u64>, Add> = LazySegmentTree::new(&[Min(u64::MAX - 1), Min(3)]);
    near.apply(0, 2, Add(5));
    assert_eq!((near.get(0).map(|x| x.0), near.get(1).map(|x| x.0)), (Some(u64::MAX), Some(8)));
}
