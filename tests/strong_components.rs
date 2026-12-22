use crate::support::Random;
use rattle_ds::graph::Graph;
use rattle_ds::strong_components::strong_components;

/// Against which nodes reach which, worked out for every pair.
pub fn test() {
    let mut random = Random::new(19);
    for round in 0..300usize {
        let size = 1 + round % 25;
        let edges: Vec<(usize, usize, u64)> = (0..random.below(2 * size + 1)).map(|_| (random.below(size), random.below(size), 1)).collect();
        let mut leads = vec![vec![false; size]; size];
        for u in 0..size {
            leads[u][u] = true;
        }
        for e in edges.iter() {
            leads[e.0][e.1] = true;
        }
        for k in 0..size {
            for u in 0..size {
                for v in 0..size {
                    leads[u][v] |= leads[u][k] && leads[k][v];
                }
            }
        }
        let parts = strong_components(&Graph::from_edges(size, &edges));
        assert_eq!(parts.len(), size);
        for u in 0..size {
            for v in 0..size {
                assert_eq!(parts[u] == parts[v], leads[u][v] && leads[v][u]);
                assert!(!leads[u][v] || parts[u] <= parts[v]);
            }
        }
        let most = *parts.iter().max().unwrap();
        assert!((0..=most).all(|part| parts.contains(&part)));
    }
}
