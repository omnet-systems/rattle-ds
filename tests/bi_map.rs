use crate::support::Random;
use rattle_ds::bi_map::BiMap;

/// Against a plain list of pairs.
pub fn test() {
    let mut random = Random::new(23);
    for _ in 0..20 {
        let mut map = BiMap::new();
        let mut plain: Vec<(usize, i32)> = Vec::new();
        for _ in 0..500 {
            let (left, right) = (random.below(25), random.below(25) as i32 - 9);
            match random.below(4) {
                0 | 1 => {
                    let free = plain.iter().all(|&(l, r)| l != left && r != right);
                    assert_eq!(map.insert(left, right), free);
                    if free {
                        plain.push((left, right));
                    }
                }
                2 => {
                    let at = plain.iter().position(|&(l, _)| l == left);
                    assert_eq!(map.remove_by_left(&left), at.map(|at| plain.remove(at).1));
                }
                _ => {
                    let at = plain.iter().position(|&(_, r)| r == right);
                    assert_eq!(map.remove_by_right(&right), at.map(|at| plain.remove(at).0));
                }
            }
            assert_eq!(map.len(), plain.len());
            assert_eq!(map.is_empty(), plain.is_empty());
            assert_eq!(map.get_by_left(&left), plain.iter().find(|&&(l, _)| l == left).map(|(_, r)| r));
            assert_eq!(map.get_by_right(&right), plain.iter().find(|&&(_, r)| r == right).map(|(l, _)| l));
            plain.sort();
            assert_eq!(map.by_left(), &plain[..]);
            let mut turned: Vec<(i32, usize)> = plain.iter().map(|&(l, r)| (r, l)).collect();
            turned.sort();
            assert_eq!(map.by_right(), &turned[..]);
        }
        map.clear();
        assert!(map.is_empty() && map.by_right().is_empty());
    }
}
