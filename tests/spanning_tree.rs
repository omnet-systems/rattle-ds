use crate::support::Random;
use rattle_ds::components::components;
use rattle_ds::graph::Graph;
use rattle_ds::spanning_tree::spanning_tree;

/// Against every subset of the edges on small graphs, and the number of parts on larger ones.
pub fn test() {
    let mut random = Random::new(15);
    for round in 0..150usize {
        let size = 1 + round % 5;
        let count = random.below(9);
        let edges = edges(&mut random, size, count);
        let real: Vec<(usize, usize, u64)> = edges.iter().copied().filter(|e| e.0 < size && e.1 < size).collect();
        let chosen = spanning_tree(size, &edges);
        let all = components(&Graph::from_edges(size, &edges));
        assert_eq!(components(&Graph::from_edges(size, &chosen)), all);
        assert!(chosen.iter().all(|e| real.contains(e)));
        let total: u64 = chosen.iter().map(|e| e.2).sum();
        let mut least = u64::MAX;
        for pick in 0..1usize << real.len() {
            let some: Vec<(usize, usize, u64)> = (0..real.len()).filter(|i| pick >> i & 1 == 1).map(|i| real[i]).collect();
            if components(&Graph::from_edges(size, &some)) == all {
                least = least.min(some.iter().map(|e| e.2).sum());
            }
        }
        assert_eq!(total, least);
    }
    for size in [50, 200usize] {
        let edges = edges(&mut random, size, size);
        let chosen = spanning_tree(size, &edges);
        let all = components(&Graph::from_edges(size, &edges));
        assert_eq!(components(&Graph::from_edges(size, &chosen)), all);
        let parts = (0..size).filter(|&u| all[u] == u).count();
        assert_eq!(chosen.len() + parts, size);
    }
}

fn edges(random: &mut Random, size: usize, count: usize) -> Vec<(usize, usize, u64)> {
    (0..count).map(|_| (random.below(size + 1), random.below(size), random.below(9) as u64)).collect()
}
