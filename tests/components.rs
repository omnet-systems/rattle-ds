use crate::support::Random;
use rattle_ds::components::components;
use rattle_ds::graph::Graph;

/// Against lowering both ends of every edge to the lesser name until nothing changes.
pub fn test() {
    let mut random = Random::new(14);
    for size in 1..50usize {
        for count in [size / 3, size / 2, size, 2 * size] {
            let edges: Vec<(usize, usize, u64)> = (0..count).map(|_| (random.below(size), random.below(size), 1)).collect();
            let mut plain: Vec<usize> = (0..size).collect();
            for _ in 0..size {
                for &(from, to, _) in edges.iter() {
                    let least = plain[from].min(plain[to]);
                    plain[from] = least;
                    plain[to] = least;
                }
            }
            assert_eq!(components(&Graph::from_edges(size, &edges)), plain);
        }
    }
}
