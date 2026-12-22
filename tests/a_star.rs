use crate::support::Random;
use rattle_ds::a_star::a_star;
use rattle_ds::dijkstra::distances;
use rattle_ds::graph::Graph;

/// Against `dijkstra`, with fair estimates, and with any.
pub fn test() {
    let mut random = Random::new(71);
    for size in 1..40usize {
        for most in [3usize, 100] {
            let edges: Vec<(usize, usize, u64)> =
                (0..3 * size).map(|_| (random.below(size), random.below(size), random.below(most) as u64)).collect();
            let graph = Graph::from_edges(size, &edges);
            let (from, to) = (random.below(size), random.below(size));
            let best = distances(&graph, from)[to];
            // The cost to `to` from each node, less something.
            let rest = distances(&graph.reversed(), to);
            let fair: Vec<u64> = rest.iter().map(|cost| cost.map_or(u64::MAX, |cost| cost - random.below(cost as usize + 1) as u64)).collect();
            let short: Vec<u64> = rest.iter().take(size / 2).map(|cost| cost.unwrap_or(9)).collect();
            let wild: Vec<u64> = (0..size).map(|_| random.below(200) as u64).collect();
            for (estimates, good) in [(&fair, true), (&short, true), (&wild, false), (&vec![], true)] {
                let answer = a_star(&graph, from, to, estimates);
                assert_eq!(answer.is_none(), best.is_none());
                if let Some((cost, nodes)) = answer {
                    assert!(cost >= best.unwrap() && (!good || cost == best.unwrap()));
                    assert_eq!((nodes[0], nodes[nodes.len() - 1]), (from, to));
                    // The cheapest arcs between the nodes cost no more than was said.
                    let steps = nodes.windows(2).map(|pair| {
                        edges.iter().filter(|edge| (edge.0, edge.1) == (pair[0], pair[1])).map(|edge| edge.2).min().unwrap()
                    });
                    assert!(steps.sum::<u64>() <= cost);
                }
            }
            assert_eq!(a_star(&graph, size, to, &[]), None);
            assert_eq!(a_star(&graph, from, size, &[]), None);
        }
    }
    let roads = Graph::from_edges(4, &[(0, 1, 4), (0, 2, 1), (2, 1, 2), (1, 3, 5)]);
    assert_eq!(a_star(&roads, 0, 3, &[7, 4, 6, 0]), Some((8, vec![0, 2, 1, 3])));
    let long = Graph::from_edges(3, &[(0, 1, u64::MAX), (1, 2, 1)]);
    assert_eq!(a_star(&long, 0, 2, &[]), None);
    assert_eq!(a_star(&long, 0, 1, &[u64::MAX, 0]), Some((u64::MAX, vec![0, 1])));
}
