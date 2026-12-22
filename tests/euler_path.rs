use crate::support::Random;
use rattle_ds::euler_path::euler_path;
use rattle_ds::graph::Graph;

/// Whether some path from `at` takes all arcs that aren't `taken`.
fn plain(arcs: &[(usize, usize, u64)], at: usize, taken: usize) -> bool {
    taken + 1 == 1 << arcs.len()
        || (0..arcs.len()).any(|k| taken >> k & 1 == 0 && arcs[k].0 == at && plain(arcs, arcs[k].1, taken | 1 << k))
}

fn check(len: usize, arcs: &[(usize, usize, u64)], possible: bool) {
    let answer = euler_path(&Graph::from_edges(len, arcs));
    assert_eq!(answer.is_some(), possible, "{len} {arcs:?}");
    if let Some(nodes) = answer {
        assert_eq!(nodes.len(), if arcs.is_empty() { 0 } else { arcs.len() + 1 });
        let mut steps: Vec<_> = nodes.windows(2).map(|step| (step[0], step[1])).collect();
        let mut all: Vec<_> = arcs.iter().map(|arc| (arc.0, arc.1)).collect();
        steps.sort();
        all.sort();
        assert_eq!(steps, all);
    }
}

/// Against a search through every order of a few arcs, and on long walks, which have a path for sure.
pub fn test() {
    let mut random = Random::new(211);
    for round in 0..3000 {
        let len = random.below(5) + 1;
        let count = random.below(8);
        let mut arcs = Vec::new();
        let mut at = random.below(len);
        for _ in 0..count {
            let to = random.below(len);
            // Half of the graphs are walks, some of them with an arc turned around.
            let from = if round % 2 == 0 { at } else { random.below(len) };
            arcs.push(if round % 8 == 0 && random.below(6) == 0 { (to, from, 1) } else { (from, to, 1) });
            at = to;
        }
        let possible = (0..len).any(|start| plain(&arcs, start, 0));
        check(len, &arcs, possible);
    }
    for _ in 0..20 {
        let len = random.below(300) + 2;
        let mut arcs = Vec::new();
        let mut at = random.below(len);
        for _ in 0..random.below(3000) + 1 {
            let to = random.below(len);
            arcs.push((at, to, 0));
            at = to;
        }
        check(len, &arcs, true);
    }
    assert_eq!(euler_path(&Graph::from_edges(3, &[(0, 1, 1), (1, 2, 1), (2, 0, 1), (0, 2, 1)])), Some(vec![0, 1, 2, 0, 2]));
    assert_eq!(euler_path(&Graph::from_edges(0, &[])), Some(vec![]));
}
