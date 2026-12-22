use crate::support::Random;
use rattle_ds::graph::Graph;
use rattle_ds::matching::{match_pairs, maximum_matching};

/// The most pairs, by trying each choice for one number after another.
fn most(graph: &Graph, u: usize, taken: u32) -> usize {
    if u == graph.len() {
        return 0;
    }
    let mut best = most(graph, u + 1, taken);
    for &(v, _) in graph.arcs(u) {
        if taken >> v & 1 == 0 {
            best = best.max(1 + most(graph, u + 1, taken | 1 << v));
        }
    }
    best
}

fn valid(graph: &Graph, pairs: &[Option<usize>]) -> usize {
    let mut taken = vec![false; graph.len()];
    assert_eq!(pairs.len(), graph.len());
    for (u, pair) in pairs.iter().enumerate() {
        if let Some(v) = *pair {
            assert!(!taken[v]);
            taken[v] = true;
            assert!(graph.arcs(u).iter().any(|a| a.0 == v));
        }
    }
    taken.iter().filter(|&&t| t).count()
}

pub fn test() {
    let mut random = Random::new(22);
    for round in 0..400usize {
        let size = 1 + round % 8;
        let edges: Vec<(usize, usize, u64)> = (0..random.below(2 * size + 1)).map(|_| (random.below(size), random.below(size), 1)).collect();
        let graph = Graph::from_edges(size, &edges);
        assert_eq!(valid(&graph, &maximum_matching(&graph)), most(&graph, 0, 0));
        let mut pairs: Vec<(usize, usize)> = edges.iter().map(|e| (e.0, e.1)).collect();
        pairs.push((random.below(size), size + random.below(3)));
        pairs.push((size, random.below(size)));
        assert_eq!(valid(&graph, &match_pairs(size, &pairs)), most(&graph, 0, 0));
    }
    // A hidden perfect matching among many other arcs.
    let mut edges: Vec<(usize, usize, u64)> = (0..3000).map(|u| (u, (u * 7 + 5) % 3000, 1)).collect();
    edges.extend((0..6000).map(|_| (random.below(3000), random.below(3000), 1)));
    for i in 0..edges.len() {
        let j = random.below(edges.len());
        edges.swap(i, j);
    }
    let graph = Graph::from_edges(3000, &edges);
    assert_eq!(valid(&graph, &maximum_matching(&graph)), 3000);
}
