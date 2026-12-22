use crate::support::Random;
use rattle_ds::bfs::{reaches, shortest_path, steps_from};
use rattle_ds::graph::Graph;

/// Against relaxing every edge until nothing changes.
pub fn test() {
    let mut random = Random::new(12);
    for size in 1..40usize {
        for count in [size / 2, size, 3 * size] {
            let edges: Vec<(usize, usize, u64)> =
                (0..count).map(|_| (random.below(size), random.below(size), random.below(100) as u64)).collect();
            let graph = Graph::from_edges(size, &edges);
            let source = random.below(size + 1);
            let mut plain: Vec<Option<usize>> = vec![None; size];
            if source < size {
                plain[source] = Some(0);
            }
            for _ in 0..size {
                for &(from, to, _) in edges.iter() {
                    if let Some(steps) = plain[from] {
                        if plain[to].is_none() || plain[to] > Some(steps + 1) {
                            plain[to] = Some(steps + 1);
                        }
                    }
                }
            }
            assert_eq!(steps_from(&graph, source), plain);
            for to in 0..size + 1 {
                assert_eq!(reaches(&graph, source, to), to < size && plain[to].is_some());
                match shortest_path(&graph, source, to) {
                    None => assert!(to == size || plain[to].is_none()),
                    Some(nodes) => {
                        assert_eq!(plain[to], Some(nodes.len() - 1));
                        assert_eq!((nodes[0], nodes[nodes.len() - 1]), (source, to));
                        for at in 1..nodes.len() {
                            assert!(graph.arcs(nodes[at - 1]).iter().any(|arc| arc.0 == nodes[at]));
                        }
                    }
                }
            }
        }
    }
}
