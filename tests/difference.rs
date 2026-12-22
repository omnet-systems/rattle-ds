use crate::support::Random;
use rattle_ds::difference::Difference;

pub fn test() {
    let mut random = Random::new(7);
    for size in 0..200usize {
        let mut items: Vec<u64> = (0..size).map(|_| random.next()).collect();
        let mut changes = if size % 4 == 0 {
            items = vec![0; size];
            Difference::zeros(size)
        } else {
            Difference::new(&items)
        };
        assert_eq!(changes.len(), size);
        assert_eq!(changes.is_empty(), size == 0);
        for _ in 0..size % 50 {
            let from = random.next() as usize % (size + 2);
            let to = random.next() as usize % (size + 2);
            let by = random.next();
            let fits = from <= to && to <= size;
            assert_eq!(changes.add(from, to, by), fits);
            if fits {
                for item in &mut items[from..to] {
                    *item = item.wrapping_add(by);
                }
            }
        }
        assert_eq!(changes.finish(), items);
    }
}
