use crate::support::Random;
use rattle_ds::kmp::{borders, find, find_all};

pub fn test() {
    let mut random = Random::new(11);
    for _ in 0..800 {
        let kinds = 1 + random.below(3);
        let text = (0..random.below(30)).map(|_| random.below(kinds) as u8).collect::<Vec<_>>();
        let pattern = (0..random.below(6)).map(|_| random.below(kinds) as u8).collect::<Vec<_>>();
        let plain = (0..=text.len()).filter(|&at| text[at..].starts_with(&pattern)).collect::<Vec<_>>();
        assert_eq!(find(&text, &pattern), plain.first().copied());
        assert_eq!(find_all(&text, &pattern), plain);
        let table = borders(&text);
        assert_eq!(table.len(), text.len());
        for (i, &border) in table.iter().enumerate() {
            let part = &text[..=i];
            assert_eq!(Some(border), (0..=i).rev().find(|&n| part.ends_with(&part[..n])));
        }
    }
    assert_eq!(find(b"abcabd", b"abd"), Some(3));
    assert_eq!(find::<u8>(&[], &[]), Some(0));
}
