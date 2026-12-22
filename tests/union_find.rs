use crate::support::Random;
use rattle_ds::union_find::UnionFind;

/// Against a list that names each number's group outright.
pub fn test() {
    let mut random = Random::new(2);
    for size in 1..60usize {
        let mut sets = UnionFind::new(size);
        let mut plain: Vec<usize> = (0..size).collect();
        for _ in 0..2 * size {
            let (x, y) = (random.below(size), random.below(size));
            let (a, b) = (plain[x], plain[y]);
            assert_eq!(sets.same(x, y), a == b);
            assert_eq!(sets.union(x, y), a != b);
            let (low, high) = (a.min(b), a.max(b));
            for group in plain.iter_mut() {
                if *group == high {
                    *group = low;
                }
            }
            for z in 0..size {
                assert_eq!(sets.find(z), plain[z]);
            }
        }
        assert_eq!(sets.len(), size);
    }
}
