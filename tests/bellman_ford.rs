use crate::support::Random;
use rattle_ds::bellman_ford::signed_distances;

/// Against a table of the least costs over paths with ever more edges, which keeps falling if there is a negative cycle.
pub fn test() {
    let mut random = Random::new(21);
    let (mut some, mut none) = (0, 0);
    for round in 0..500usize {
        let size = 1 + round % 12;
        let low = if round % 2 == 0 { 2 } else { 12 };
        let edges: Vec<(usize, usize, i64)> = (0..random.below(3 * size + 1))
            .map(|_| (random.below(size + 1), random.below(size + 1), random.below(40) as i64 - low))
            .collect();
        let source = random.below(size);
        let mut plain: Vec<Option<i128>> = vec![None; size];
        plain[source] = Some(0);
        let mut stable = false;
        for _ in 0..size + 1 {
            let before = plain.clone();
            for &(u, v, w) in edges.iter().filter(|e| e.0 < size && e.1 < size) {
                if let Some(d) = before[u] {
                    if plain[v].map_or(true, |c| d + (w as i128) < c) {
                        plain[v] = Some(d + w as i128);
                    }
                }
            }
            stable = before == plain;
        }
        match signed_distances(size, &edges, source) {
            Some(costs) => {
                assert!(stable);
                assert_eq!(costs, plain);
                some += 1;
            }
            None => {
                assert!(!stable);
                none += 1;
            }
        }
    }
    assert!(some > 50 && none > 50);
    assert_eq!(signed_distances(2, &[(0, 1, i64::MIN)], 0), Some(vec![Some(0), Some(i64::MIN as i128)]));
    assert_eq!(signed_distances(2, &[], 5), Some(vec![None, None]));
}
