use crate::support::Random;
use rattle_ds::ring_buffer::RingBuffer;

/// Against a `Vec` that is cut by hand.
pub fn test() {
    let mut random = Random::new(3);
    for capacity in 0..12usize {
        let mut ring = RingBuffer::new(capacity);
        let mut plain: Vec<String> = Vec::new();
        for step in 0..400 {
            if random.below(3) < 2 {
                let value = format!("{step}");
                plain.push(value.clone());
                let out = if plain.len() > capacity { Some(plain.remove(0)) } else { None };
                assert_eq!(ring.push(value), out);
            } else {
                let out = if plain.is_empty() { None } else { Some(plain.remove(0)) };
                assert_eq!(ring.pop(), out);
            }
            assert_eq!(ring.len(), plain.len());
            assert_eq!(ring.is_full(), plain.len() == capacity);
            assert_eq!(ring.newest(), plain.last());
            assert_eq!(ring.oldest(), plain.first());
            for i in 0..capacity + 2 {
                assert_eq!(ring.get(i), plain.get(i));
            }
            let (front, back) = ring.as_slices();
            assert_eq!(front.len() + back.len(), plain.len());
        }
        ring.clear();
        assert!(ring.is_empty() && ring.capacity() == capacity);
    }
}
