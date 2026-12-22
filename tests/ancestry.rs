use crate::support::Random;
use rattle_ds::ancestry::Ancestry;

/// Against lists of each node's ancestors.
pub fn test() {
    let mut random = Random::new(29);
    for near in [1usize, 2, 5, 200] {
        let mut forest = Ancestry::new();
        let mut ways: Vec<Vec<usize>> = Vec::new();
        assert_eq!(forest.add_child(0), None);
        for node in 0..200usize {
            if node == 0 || random.below(60) == 0 {
                assert_eq!(forest.add_root(), node);
                ways.push(vec![node]);
            } else {
                let parent = node - 1 - random.below(near.min(node));
                assert_eq!(forest.add_child(parent), Some(node));
                let mut way = vec![node];
                way.extend(&ways[parent]);
                ways.push(way);
            }
            assert_eq!(forest.add_child(node + 1), None);
        }
        assert_eq!(forest.len(), 200);
        for a in 0..200usize {
            assert_eq!(forest.depth(a), Some(ways[a].len() - 1));
            assert_eq!(forest.parent(a), ways[a].get(1).copied());
            for steps in 0..ways[a].len() + 2 {
                assert_eq!(forest.ancestor(a, steps), ways[a].get(steps).copied());
            }
            for b in 0..200usize {
                assert_eq!(forest.is_above(a, b), ways[b].contains(&a));
                assert_eq!(forest.lowest_common(a, b), ways[a].iter().copied().find(|x| ways[b].contains(x)));
            }
        }
        assert_eq!(forest.lowest_common(0, 200), None);
        assert_eq!(forest.depth(200), None);
    }
}
