use crate::support::Random;
use rattle_ds::heap::MinHeap;

pub fn test() {
    let mut random = Random::new(11);
    for round in 0..200 {
        let size = random.below(60) as usize;
        let start: Vec<u64> = (0..size).map(|_| random.below(40) as u64).collect();
        let mut heap = MinHeap::from_vec(start.clone());
        let mut model = start;
        model.sort();
        for _ in 0..200 {
            let value = random.below(40) as u64;
            match random.below(6) {
                0 | 1 => {
                    heap.push(value);
                    model.push(value);
                }
                2 | 3 => {
                    let least = if model.is_empty() { None } else { Some(model.remove(0)) };
                    assert_eq!(heap.pop(), least);
                }
                4 => {
                    model.push(value);
                    model.sort();
                    assert_eq!(heap.push_pop(value), model.remove(0));
                }
                _ => {
                    let least = if model.is_empty() { None } else { Some(model.remove(0)) };
                    model.push(value);
                    assert_eq!(heap.replace_least(value), least);
                }
            }
            model.sort();
            assert_eq!(heap.len(), model.len());
            assert_eq!(heap.is_empty(), model.is_empty());
            assert_eq!(heap.peek(), model.first());
        }
        if round % 2 == 0 {
            assert_eq!(heap.into_sorted_vec(), model);
        } else {
            let mut all = heap.into_vec();
            all.sort();
            assert_eq!(all, model);
        }
    }
    let mut heap = MinHeap::new();
    heap.push(1u8);
    heap.clear();
    assert_eq!(heap.pop(), None);
}
