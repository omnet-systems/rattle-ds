use crate::support::Random;
use rattle_ds::max_flow::{max_flow, min_cut};

/// Against every cut of small networks.
pub fn test() {
    let mut random = Random::new(53);
    for size in 2..9usize {
        for count in [size, 2 * size, 4 * size] {
            for most in [3usize, 1000] {
                let edges: Vec<(usize, usize, u64)> =
                    (0..count).map(|_| (random.below(size + 1), random.below(size), random.below(most) as u64)).collect();
                let (source, sink) = (random.below(size), random.below(size));
                let (total, flows) = max_flow(size, &edges, source, sink);
                let cut = min_cut(size, &edges, source, sink);
                for (&(from, to, capacity), &flow) in edges.iter().zip(&flows) {
                    assert!(flow <= if from < size && to < size { capacity } else { 0 });
                }
                let net = |x: usize| -> i128 {
                    edges.iter().zip(&flows).map(|(e, &f)| (e.0 == x) as i128 * f as i128 - (e.1 == x) as i128 * f as i128).sum()
                };
                if source == sink {
                    assert_eq!((total, cut), (0, None));
                    continue;
                }
                assert_eq!(net(source), total as i128);
                for x in 0..size {
                    assert!(x == source || x == sink || net(x) == 0);
                }
                let cost = |inside: &dyn Fn(usize) -> bool| -> u128 {
                    edges.iter().filter(|e| e.0 < size && inside(e.0) && !inside(e.1)).map(|e| e.2 as u128).sum()
                };
                let least = (0..1usize << size).filter(|s| s >> source & 1 == 1 && s >> sink & 1 == 0).map(|s| cost(&|x| s >> x & 1 == 1)).min();
                let (price, sides) = cut.unwrap();
                assert_eq!((Some(total), price), (least, total));
                assert!(sides[source] && !sides[sink]);
                assert_eq!(cost(&|x| sides[x]), total);
            }
        }
    }
    let pipes = [(0, 1, 3), (0, 2, 2), (1, 2, 5), (1, 3, 2), (2, 3, 3)];
    assert_eq!(max_flow(4, &pipes, 0, 3), (5, vec![3, 2, 1, 2, 3]));
    assert_eq!(min_cut(4, &pipes, 0, 3), Some((5, vec![true, false, false, false])));
    let big = u64::MAX;
    assert_eq!(max_flow(2, &[(0, 1, big), (0, 1, big), (0, 1, big)], 0, 1).0, 3 * big as u128);
    assert_eq!(max_flow(2, &[(0, 1, 5)], 0, 7), (0, vec![0]));
}
