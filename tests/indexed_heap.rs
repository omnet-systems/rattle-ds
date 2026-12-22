use crate::support::Random;
use rattle_ds::indexed_heap::IndexedHeap;

fn least(model: &Vec<Option<u64>>) -> Option<u64> {
    model.iter().filter_map(|p| *p).min()
}

pub fn test() {
    let mut random = Random::new(12);
    for size in 0..60 {
        let mut heap = IndexedHeap::new(size);
        let mut model: Vec<Option<u64>> = vec![None; size];
        for _ in 0..600 {
            let item = random.below(size + 2);
            let inside = item < size;
            let priority = random.below(50) as u64;
            match random.below(7) {
                0 | 1 | 2 => {
                    assert_eq!(heap.set(item, priority), inside);
                    if inside {
                        model[item] = Some(priority);
                    }
                }
                3 | 4 => {
                    let lowers = inside && model[item].map_or(true, |now| priority < now);
                    assert_eq!(heap.lower(item, priority), lowers);
                    if lowers {
                        model[item] = Some(priority);
                    }
                }
                5 => {
                    let had = if inside { model[item].take() } else { None };
                    assert_eq!(heap.remove(item), had);
                }
                _ => match heap.pop() {
                    Some((item, priority)) => {
                        assert_eq!(Some(priority), least(&model));
                        assert_eq!(model[item].take(), Some(priority));
                    }
                    None => assert_eq!(least(&model), None),
                },
            }
            assert_eq!(heap.size(), size);
            assert_eq!(heap.is_empty(), least(&model).is_none());
            assert_eq!(heap.peek().map(|top| top.1), least(&model));
            for item in 0..size + 2 {
                assert_eq!(heap.get(item), if item < size { model[item] } else { None });
            }
        }
        heap.clear();
        assert_eq!(heap.pop(), None);
    }
}
