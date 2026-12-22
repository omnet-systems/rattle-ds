use crate::support::Random;
use rattle_ds::run_length::{decode, encode};

pub fn test() {
    assert_eq!(encode(b"aaab").as_slice(), &[(b'a', 3), (b'b', 1)]);
    assert!(decode(&[(b'a', usize::MAX), (b'b', usize::MAX)], 100).is_none());
    assert!(encode::<u8>(&[]).is_empty());
    let mut random = Random::new(56);
    for _ in 0..1000 {
        let items: Vec<u8> = (0..random.below(30)).map(|_| random.below(2) as u8).collect();
        let runs = encode(&items);
        let changes = items.windows(2).filter(|w| w[0] != w[1]).count();
        assert_eq!(runs.len(), if items.is_empty() { 0 } else { changes + 1 });
        assert_eq!(decode(runs.as_slice(), items.len()).unwrap().as_slice(), &items[..]);
        let limit = random.below(40);
        assert_eq!(decode(runs.as_slice(), limit).is_some(), items.len() <= limit);
        let any: Vec<(u8, usize)> = (0..random.below(6)).map(|_| (7, random.below(4))).collect();
        let whole: Vec<u8> = any.iter().flat_map(|&(x, n)| std::iter::repeat(x).take(n)).collect();
        assert_eq!(decode(&any, 20).unwrap().as_slice(), &whole[..]);
    }
}
