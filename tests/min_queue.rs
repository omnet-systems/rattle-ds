use crate::support::Random;
use rattle_ds::min_queue::MinQueue;

pub fn test() {
    let mut random = Random::new(6);
    let mut queue: MinQueue<u64> = MinQueue::new();
    let mut plain: Vec<u64> = Vec::new();
    for _ in 0..5000 {
        if random.below(5) < 3 && plain.len() < 60 {
            let value = random.next() % 50;
            queue.push(value);
            plain.push(value);
        } else if plain.is_empty() {
            assert_eq!(queue.pop(), None);
        } else {
            assert_eq!(queue.pop(), Some(plain.remove(0)));
        }
        assert_eq!(queue.len(), plain.len());
        assert_eq!(queue.is_empty(), plain.is_empty());
        assert_eq!(queue.oldest(), plain.first());
        assert_eq!(queue.newest(), plain.last());
        assert_eq!(queue.min(), plain.iter().min());
    }
}
