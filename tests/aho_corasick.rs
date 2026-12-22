use crate::support::Random;
use rattle_ds::aho_corasick::AhoCorasick;

pub fn test() {
    let mut random = Random::new(31);
    for _ in 0..500 {
        let kinds = 1 + random.below(3);
        let mut some = |limit: usize| (0..random.below(limit)).map(|_| (random.below(kinds) * 127) as u8).collect::<Vec<u8>>();
        let patterns = (0..some(9).len()).map(|_| some(6)).collect::<Vec<_>>();
        let text = some(40);
        let mut plain = Vec::new();
        for end in 0..=text.len() {
            for at in 0..=end {
                for (p, pattern) in patterns.iter().enumerate() {
                    if &text[at..end] == &pattern[..] {
                        plain.push((at, p));
                    }
                }
            }
        }
        assert_eq!(AhoCorasick::new(patterns).find_all(&text), plain);
    }
    let machine = AhoCorasick::new(vec![b"he".to_vec(), b"she".to_vec(), b"hers".to_vec()]);
    assert_eq!(machine.find_all(b"ushers"), [(1, 1), (2, 0), (2, 2)]);
    assert_eq!(machine.find_all(b""), []);
    assert_eq!(AhoCorasick::new(Vec::new()).find_all(b"abc"), []);
}
