use crate::support::Random;
use rattle_ds::ancestry::Ancestry;
use rattle_ds::combine::{Min, Sum};
use rattle_ds::tree_paths::TreePaths;

fn up(parents: &Vec<Option<usize>>, mut v: usize) -> Vec<usize> {
    let mut way = vec![v];
    while let Some(p) = parents[v] {
        way.push(p);
        v = p;
    }
    way
}

fn sum(of: &[usize], values: &Vec<u64>) -> Option<u64> {
    if of.is_empty() { None } else { Some(of.iter().map(|v| values[*v]).sum()) }
}

pub fn test() {
    let mut cables = Ancestry::new();
    let hub = cables.add_root();
    let left = cables.add_child(hub).unwrap();
    let right = cables.add_child(hub).unwrap();
    let far = cables.add_child(left).unwrap();
    let mut delays = TreePaths::new(cables, vec![Sum(1), Sum(10), Sum(20), Sum(5)]).unwrap();
    assert!(delays.path(far, right).unwrap().0 == 36);
    assert!(delays.down(hub, far).unwrap().0 == 16);
    delays.set(left, Sum(2));
    assert!(delays.path(far, right).unwrap().0 == 28);
    assert!(delays.down(right, far).is_none());

    let mut random = Random::new(47);
    for round in 0..300usize {
        let n = round % 60;
        let shape = round % 4;
        let mut tree = Ancestry::new();
        let mut parents: Vec<Option<usize>> = Vec::new();
        for v in 0..n {
            let r = random.below(1 << 30);
            // `v` itself stands for no parent.
            let parent = if v == 0 { v } else {
                match shape {
                    0 => r % (v + 1),
                    1 => v - 1 - (r % 3).min(v - 1),
                    2 => if r % 17 == 0 { v } else { v / 2 },
                    _ => v - 1,
                }
            };
            if parent == v {
                tree.add_root();
                parents.push(None);
            } else {
                tree.add_child(parent).unwrap();
                parents.push(Some(parent));
            }
        }
        let mut values: Vec<u64> = (0..n).map(|_| random.below(1000) as u64).collect();
        let mut sums = TreePaths::new(tree, values.iter().map(|v| Sum(*v)).collect()).unwrap();
        assert!(sums.len() == n && sums.is_empty() == (n == 0));
        for _ in 0..200 {
            let a = random.below(n + 1);
            let b = random.below(n + 1);
            if random.below(3) == 0 {
                let x = random.below(1000) as u64;
                assert!(sums.set(a, Sum(x)) == (a < n));
                if a < n {
                    values[a] = x;
                }
            }
            assert!(sums.get(a).map(|v| v.0) == values.get(a).copied());
            if a >= n || b >= n {
                assert!(sums.path(a, b).is_none() && sums.down(a, b).is_none());
                continue;
            }
            let from_a = up(&parents, a);
            let from_b = up(&parents, b);
            let down = match from_b.iter().position(|v| *v == a) {
                Some(k) => sum(&from_b[..k + 1], &values),
                None => None,
            };
            assert!(sums.down(a, b).map(|v| v.0) == down);
            let mut way = None;
            for (i, v) in from_a.iter().enumerate() {
                if let Some(j) = from_b.iter().position(|w| w == v) {
                    let mut nodes = from_a[..i + 1].to_vec();
                    nodes.extend_from_slice(&from_b[..j]);
                    way = sum(&nodes, &values);
                    break;
                }
            }
            assert!(sums.path(a, b).map(|v| v.0) == way);
        }
    }

    let mut tree = Ancestry::new();
    tree.add_root();
    assert!(TreePaths::new(tree, vec![Min(1u64), Min(2)]).is_none());
}
