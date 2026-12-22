use crate::support::Random;
use rattle_ds::bfs::reaches;
use rattle_ds::graph::Graph;
use rattle_ds::topological_sort::{has_cycle, topological_sort};

/// Checks each order against the edges, and each refusal against what the arcs reach.
pub fn test() {
    let mut random = Random::new(16);
    let (mut orders, mut cycles) = (0, 0);
    for round in 0..400usize {
        let size = 1 + round % 30;
        // Mostly forward in some hidden order, so that both answers are common.
        let shift = random.below(size);
        let edges: Vec<(usize, usize, u64)> = (0..random.below(3 * size + 1))
            .map(|_| {
                let (a, b) = (random.below(size), random.below(size));
                let (a, b) = if round % 3 != 0 && a > b { (b, a) } else { (a, b) };
                ((a + shift) % size, (b + shift) % size, 1)
            })
            .filter(|e| round % 3 == 0 || e.0 != e.1)
            .collect();
        let graph = Graph::from_edges(size, &edges);
        let looped = edges.iter().any(|e| reaches(&graph, e.1, e.0));
        assert_eq!(has_cycle(&graph), looped);
        match topological_sort(&graph) {
            None => {
                assert!(looped);
                cycles += 1;
            }
            Some(order) => {
                let mut place = vec![size; size];
                for (at, &node) in order.iter().enumerate() {
                    assert_eq!(place[node], size);
                    place[node] = at;
                }
                assert_eq!(order.len(), size);
                assert!(edges.iter().all(|e| place[e.0] < place[e.1]));
                orders += 1;
            }
        }
    }
    assert!(orders > 50 && cycles > 50);
}
