use crate::support::Random;
use rattle_ds::bridges::bridges;
use rattle_ds::union_find::UnionFind;

/// Against leaving out each edge in turn.
pub fn test() {
    let mut random = Random::new(41);
    for size in 1..40usize {
        for count in [size / 2, size, size + 3, 2 * size] {
            let edges: Vec<(usize, usize, u64)> = (0..count).map(|_| (random.below(size + 1), random.below(size), 1)).collect();
            let plain: Vec<bool> = (0..count)
                .map(|i| {
                    let mut sets = UnionFind::new(size);
                    for (k, &(from, to, _)) in edges.iter().enumerate() {
                        if k != i {
                            sets.union(from, to);
                        }
                    }
                    edges[i].0 < size && !sets.same(edges[i].0, edges[i].1)
                })
                .collect();
            assert_eq!(bridges(size, &edges), plain);
        }
    }
}
