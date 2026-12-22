use crate::support::Random;
use rattle_ds::max_flow::max_flow;
use rattle_ds::min_cost_flow::min_cost_flow;

/// The least cost by trying every flow. Edges are taken one after the other; `extra` has what each node still has to pass on.
fn least(edges: &[(usize, usize, u64)], costs: &[u64], extra: &mut Vec<i64>) -> Option<u128> {
    let Some((&(from, to, most), rest)) = edges.split_first() else {
        return extra.iter().all(|&x| x == 0).then_some(0);
    };
    let valid = from < extra.len() && to < extra.len();
    let cost = costs.first().copied().unwrap_or(0) as u128;
    let mut best: Option<u128> = None;
    for flow in 0..=if valid { most } else { 0 } {
        if valid {
            extra[from] -= flow as i64;
            extra[to] += flow as i64;
        }
        if let Some(more) = least(rest, costs.get(1..).unwrap_or(&[]), extra) {
            let total = more + cost * flow as u128;
            best = Some(best.map_or(total, |b| b.min(total)));
        }
        if valid {
            extra[from] += flow as i64;
            extra[to] -= flow as i64;
        }
    }
    best
}

fn check(len: usize, edges: &[(usize, usize, u64)], costs: &[u64], source: usize, sink: usize, amount: u64, answer: &Option<(u128, Vec<u64>)>) {
    let Some((cost, flows)) = answer else { return };
    assert_eq!(flows.len(), edges.len());
    let mut extra = vec![0i128; len.max(source + 1).max(sink + 1)];
    let mut sum = 0u128;
    for (i, &(from, to, most)) in edges.iter().enumerate() {
        assert!(flows[i] <= most);
        if from >= len || to >= len {
            assert_eq!(flows[i], 0);
            continue;
        }
        extra[from] -= flows[i] as i128;
        extra[to] += flows[i] as i128;
        sum += flows[i] as u128 * costs.get(i).copied().unwrap_or(0) as u128;
    }
    extra[source] += amount as i128;
    extra[sink] -= amount as i128;
    assert!(extra.iter().all(|&x| x == 0));
    assert_eq!(sum, *cost);
}

/// Against trying every flow of a small network, and against the greatest flow of larger ones.
pub fn test() {
    let mut random = Random::new(227);
    for _ in 0..1500 {
        let len = random.below(5) + 1;
        let edges: Vec<_> = (0..random.below(7)).map(|_| (random.below(len + 1), random.below(len + 1), random.below(4) as u64)).collect();
        let costs: Vec<_> = (0..random.below(edges.len() + 2)).map(|_| random.below(6) as u64).collect();
        let (source, sink, amount) = (random.below(len), random.below(len), random.below(5) as u64);
        let answer = min_cost_flow(len, &edges, &costs, source, sink, amount);
        let mut extra = vec![0; len];
        extra[source] += amount as i64;
        extra[sink] -= amount as i64;
        let plain = least(&edges, &costs, &mut extra);
        if source != sink {
            assert_eq!(answer.as_ref().map(|a| a.0), plain, "{len} {edges:?} {costs:?} {source} {sink} {amount}");
        } else {
            assert_eq!(answer.is_some(), amount == 0);
        }
        check(len, &edges, &costs, source, sink, amount, &answer);
    }
    for _ in 0..60 {
        let len = random.below(40) + 2;
        let edges: Vec<_> = (0..random.below(200)).map(|_| (random.below(len), random.below(len), random.below(50) as u64)).collect();
        let costs: Vec<_> = edges.iter().map(|_| random.below(1000) as u64).collect();
        let most = max_flow(len, &edges, 0, len - 1).0 as u64;
        let answer = min_cost_flow(len, &edges, &costs, 0, len - 1, most);
        assert!(answer.is_some());
        check(len, &edges, &costs, 0, len - 1, most, &answer);
        assert!(min_cost_flow(len, &edges, &costs, 0, len - 1, most + 1).is_none());
    }
    let roads = [(0, 1, 3), (0, 2, 2), (1, 2, 5), (1, 3, 2), (2, 3, 3)];
    assert_eq!(min_cost_flow(4, &roads, &[1, 4, 1, 5, 1], 0, 3, 4), Some((17, vec![3, 1, 2, 1, 3])));
    assert_eq!(min_cost_flow(4, &roads, &[1, 4, 1, 5, 1], 0, 3, 6), None);
    let huge = u64::MAX;
    assert_eq!(min_cost_flow(3, &[(0, 1, huge), (1, 2, huge)], &[huge, huge], 0, 2, huge).map(|a| a.0), Some(u128::MAX));
}
