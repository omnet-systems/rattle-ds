use crate::support::Random;
use rattle_ds::linked_order::LinkedOrder;

/// Against a `Vec` in the same order.
pub fn test() {
    let mut random = Random::new(29);
    assert!(LinkedOrder::new(usize::MAX).is_none());
    for size in 0..14usize {
        let mut order = LinkedOrder::new(size).unwrap();
        let mut plain: Vec<usize> = Vec::new();
        for _ in 0..600 {
            let i = random.below(size + 2);
            let at = plain.iter().position(|&x| x == i);
            match random.below(3) {
                0 => {
                    let fits = i < size && at.is_none();
                    assert_eq!(order.push_front(i), fits);
                    if fits {
                        plain.insert(0, i);
                    }
                }
                1 => {
                    assert_eq!(order.remove(i), at.is_some());
                    at.map(|at| plain.remove(at));
                }
                _ => {
                    assert_eq!(order.move_to_front(i), at.is_some());
                    if let Some(at) = at {
                        plain.remove(at);
                        plain.insert(0, i);
                    }
                }
            }
            assert_eq!((order.len(), order.is_empty(), order.size()), (plain.len(), plain.is_empty(), size));
            assert_eq!((order.front(), order.back()), (plain.first().copied(), plain.last().copied()));
            for i in 0..size + 2 {
                let at = plain.iter().position(|&x| x == i);
                assert_eq!(order.contains(i), at.is_some());
                assert_eq!(order.after(i), at.and_then(|at| plain.get(at + 1).copied()));
            }
        }
    }
}
