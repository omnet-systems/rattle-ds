use crate::support::Random;
use rattle_ds::articulation::articulation;

/// The nodes that paths past `gone` lead to from `start`.
fn reached(len: usize, edges: &[(usize, usize, u64)], start: usize, gone: usize) -> Vec<bool> {
    let mut seen = vec![false; len];
    seen[start] = true;
    loop {
        let mut more = false;
        for &(a, b, _) in edges {
            if a < len && b < len && a != gone && b != gone && seen[a] != seen[b] {
                seen[a] = true;
                seen[b] = true;
                more = true;
            }
        }
        if !more {
            return seen;
        }
    }
}

fn plain(len: usize, edges: &[(usize, usize, u64)], v: usize) -> bool {
    (0..len).filter(|&a| a != v).any(|a| {
        let with = reached(len, edges, a, len);
        let without = reached(len, edges, a, v);
        (0..len).any(|b| b != v && with[b] && !without[b])
    })
}

/// Against taking each node away and looking at what is still connected.
pub fn test() {
    let mut random = Random::new(223);
    for _ in 0..1500 {
        let len = random.below(9);
        let count = random.below(14);
        let edges: Vec<_> = (0..count).map(|_| (random.below(len + 1), random.below(len + 1), 1)).collect();
        let answer = articulation(len, &edges);
        assert_eq!(answer.len(), len);
        for v in 0..len {
            assert_eq!(answer[v], plain(len, &edges, v), "{v} of {len}: {edges:?}");
        }
    }
    for _ in 0..30 {
        let len = random.below(40) + 1;
        let edges: Vec<_> = (0..random.below(60)).map(|_| (random.below(len), random.below(len), 1)).collect();
        let answer = articulation(len, &edges);
        for v in 0..len {
            assert_eq!(answer[v], plain(len, &edges, v));
        }
    }
    assert_eq!(articulation(4, &[(0, 1, 1), (1, 2, 1), (2, 0, 1), (2, 3, 1)]), vec![false, false, true, false]);
}
