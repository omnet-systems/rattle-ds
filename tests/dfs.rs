use crate::support::Random;
use rattle_ds::dfs::{postorder, postorder_from};
use rattle_ds::graph::Graph;

/// The order that a recursive search gives.
fn visit(graph: &Graph, u: usize, seen: &mut Vec<bool>, order: &mut Vec<usize>) {
    if seen[u] {
        return;
    }
    seen[u] = true;
    for &(v, _) in graph.arcs(u) {
        visit(graph, v, seen, order);
    }
    order.push(u);
}

pub fn test() {
    let mut random = Random::new(18);
    for round in 0..300usize {
        let size = 1 + round % 40;
        let edges: Vec<(usize, usize, u64)> = (0..random.below(3 * size)).map(|_| (random.below(size), random.below(size), 1)).collect();
        let graph = Graph::from_edges(size, &edges);
        let (mut seen, mut order) = (vec![false; size], Vec::new());
        for u in 0..size {
            visit(&graph, u, &mut seen, &mut order);
        }
        assert_eq!(postorder(&graph), order);
        let source = random.below(size);
        let (mut seen, mut order) = (vec![false; size], Vec::new());
        visit(&graph, source, &mut seen, &mut order);
        assert_eq!(postorder_from(&graph, source), order);
        assert!(postorder_from(&graph, size).is_empty());
    }
    let long: Vec<(usize, usize, u64)> = (1..200_000).map(|u| (u - 1, u, 1)).collect();
    let order = postorder(&Graph::from_edges(200_000, &long));
    assert!(order.iter().enumerate().all(|(at, &u)| u == 199_999 - at));
}
