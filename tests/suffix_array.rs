use crate::support::Random;
use rattle_ds::suffix_array::{matches, suffix_array};

pub fn test() {
    let mut random = Random::new(29);
    for round in 0..400 {
        let kinds = if round % 4 == 0 { 256 } else { 1 + random.below(3) };
        let text = (0..random.below(60)).map(|_| random.below(kinds) as u8).collect::<Vec<_>>();
        let mut plain = (0..text.len()).collect::<Vec<_>>();
        plain.sort_by_key(|&i| &text[i..]);
        assert_eq!(suffix_array(&text), plain);
        for _ in 0..8 {
            let pattern = (0..random.below(5)).map(|_| random.below(kinds) as u8).collect::<Vec<_>>();
            let (from, to) = matches(&text, &plain, &pattern);
            let mut found = plain[from..to].to_vec();
            found.sort();
            assert_eq!(found, (0..text.len()).filter(|&i| text[i..].starts_with(&pattern)).collect::<Vec<_>>());
            // Any other list gets a range inside it.
            let other = (0..random.below(9)).map(|_| random.next() as usize >> random.below(64)).collect::<Vec<_>>();
            let (from, to) = matches(&text, &other, &pattern);
            assert!(from <= to && to <= other.len());
        }
    }
    assert_eq!(suffix_array(b"banana"), [5, 3, 1, 0, 4, 2]);
    let same = suffix_array(&vec![b'a'; 20_000]);
    assert!(same.iter().rev().enumerate().all(|(i, &start)| i == start));
}
