use crate::support::Random;
use rattle_ds::graph::Graph;

/// Against a filter over the whole list of edges, with some ends that don't exist.
pub fn test() {
    let mut random = Random::new(11);
    for size in 0..40usize {
        for count in [0, size, 5 * size] {
            let edges: Vec<(usize, usize, u64)> =
                (0..count).map(|_| (random.below(size + 2), random.below(size + 2), random.below(100) as u64)).collect();
            let graph = Graph::from_edges(size, &edges);
            assert_eq!(graph.len(), size);
            let back = graph.reversed();
            assert_eq!(back.len(), size);
            for u in 0..size + 3 {
                let turned: Vec<(usize, u64)> =
                    (0..size).flat_map(|v| graph.arcs(v).iter().filter(|a| a.0 == u).map(move |a| (v, a.1)).collect::<Vec<_>>()).collect();
                assert_eq!(back.arcs(u), turned.as_slice());
                let plain: Vec<(usize, u64)> =
                    edges.iter().filter(|e| e.0 == u && u < size && e.1 < size).map(|e| (e.1, e.2)).collect();
                assert_eq!(graph.arcs(u), plain.as_slice());
            }
        }
    }
}
