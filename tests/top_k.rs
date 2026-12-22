use crate::support::Random;
use rattle_ds::top_k::TopK;

/// Against sorting the whole stream.
pub fn test() {
    let mut random = Random::new(90);
    for size in [0usize, 1, 2, 5, 40] {
        for range in [3, 1000] {
            let mut top = TopK::new(size);
            let mut stream: Vec<u64> = vec![];
            for _ in 0..600 {
                let value = random.below(range) as u64;
                let before: Vec<u64> = stream.iter().copied().take(size).collect();
                let least = before.last().copied();
                let out = top.add(value);
                stream.push(value);
                stream.sort_unstable_by(|a, b| b.cmp(a));
                if before.len() < size {
                    assert_eq!(out, None);
                } else {
                    assert_eq!(out, Some(least.map_or(value, |l| l.min(value))));
                }
                let kept = &stream[..stream.len().min(size)];
                assert_eq!((top.len(), top.is_empty()), (kept.len(), kept.is_empty()));
                assert_eq!(top.least(), kept.last());
            }
            stream.truncate(size);
            assert_eq!(top.into_sorted_vec(), stream);
        }
    }
}
