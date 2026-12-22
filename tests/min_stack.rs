use crate::support::Random;
use rattle_ds::min_stack::MinStack;

pub fn test() {
    let mut random = Random::new(4);
    let mut stack: MinStack<u64> = MinStack::new();
    let mut plain: Vec<u64> = Vec::new();
    for _ in 0..5000 {
        if random.below(5) < 3 {
            let value = random.next() % 50;
            stack.push(value);
            plain.push(value);
        } else {
            assert_eq!(stack.pop(), plain.pop());
        }
        assert_eq!(stack.len(), plain.len());
        assert_eq!(stack.is_empty(), plain.is_empty());
        assert_eq!(stack.top(), plain.last());
        assert_eq!(stack.min(), plain.iter().min());
    }
}
