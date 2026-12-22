use crate::support::Random;
use rattle_ds::dijkstra::{distances, shortest_path};
use rattle_ds::graph::Graph;

/// Against relaxing every edge until nothing changes, with weights that are often zero and sometimes huge.
pub fn test() {
    let mut random = Random::new(13);
    for size in 1..40usize {
        for count in [size, 3 * size, 8 * size] {
            let edges: Vec<(usize, usize, u64)> = (0..count)
                .map(|_| {
                    let weight = match random.below(12) {
                        0 => u64::MAX - random.below(4) as u64,
                        1 => 0,
                        _ => random.below(20) as u64,
                    };
                    (random.below(size), random.below(size), weight)
                })
                .collect();
            let graph = Graph::from_edges(size, &edges);
            let source = random.below(size + 1);
            let mut plain: Vec<Option<u64>> = vec![None; size];
            if source < size {
                plain[source] = Some(0);
            }
            for _ in 0..size {
                for &(from, to, weight) in edges.iter() {
                    if let Some(total) = plain[from].and_then(|cost| cost.checked_add(weight)) {
                        if plain[to].is_none() || plain[to] > Some(total) {
                            plain[to] = Some(total);
                        }
                    }
                }
            }
            assert_eq!(distances(&graph, source), plain);
            for to in 0..size + 1 {
                match shortest_path(&graph, source, to) {
                    None => assert!(to == size || plain[to].is_none()),
                    Some((total, nodes)) => {
                        assert_eq!(plain[to], Some(total));
                        assert_eq!((nodes[0], nodes[nodes.len() - 1]), (source, to));
                        let mut sum = 0;
                        for at in 1..nodes.len() {
                            let arcs = graph.arcs(nodes[at - 1]).iter().filter(|arc| arc.0 == nodes[at]);
                            sum += arcs.map(|arc| arc.1).min().unwrap();
                        }
                        assert_eq!(sum, total);
                    }
                }
            }
        }
    }
}
