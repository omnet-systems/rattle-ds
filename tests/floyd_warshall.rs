use crate::support::Random;
use rattle_ds::dijkstra::distances;
use rattle_ds::floyd_warshall::all_distances;
use rattle_ds::graph::Graph;

/// Against a search from each node, with some weights so large that sums don't fit.
pub fn test() {
    let mut random = Random::new(20);
    for round in 0..120usize {
        let size = round % 30;
        let edges: Vec<(usize, usize, u64)> = (0..random.below(4 * size + 1))
            .map(|_| {
                let weight = if random.below(8) == 0 { u64::MAX / 3 + random.below(9) as u64 } else { random.below(50) as u64 };
                (random.below(size), random.below(size), weight)
            })
            .collect();
        let graph = Graph::from_edges(size, &edges);
        let table = all_distances(&graph);
        assert_eq!(table.len(), size);
        for u in 0..size {
            let row: Vec<u64> = distances(&graph, u).into_iter().map(|c| c.unwrap_or(u64::MAX)).collect();
            assert_eq!(table[u], row);
        }
    }
}
