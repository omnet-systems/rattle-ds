use crate::support::Random;
use rattle_ds::edit_distance::edit_distance;
use std::collections::HashSet;

/// Every word over `kinds` letters that single edits reach, one ring after another.
fn plain(one: &[u8], other: &[u8], kinds: u8) -> usize {
    let mut seen = HashSet::from([one.to_vec()]);
    let mut ring = vec![one.to_vec()];
    for count in 0.. {
        if ring.iter().any(|word| word == other) {
            return count;
        }
        let mut next = Vec::new();
        for word in ring {
            for at in 0..=word.len() {
                let mut tries = Vec::new();
                for letter in 0..kinds {
                    let mut longer = word.clone();
                    longer.insert(at, letter);
                    tries.push(longer);
                    if at < word.len() {
                        let mut changed = word.clone();
                        changed[at] = letter;
                        tries.push(changed);
                    }
                }
                if at < word.len() {
                    let mut shorter = word.clone();
                    shorter.remove(at);
                    tries.push(shorter);
                }
                next.extend(tries.into_iter().filter(|word| word.len() <= 6 && seen.insert(word.clone())));
            }
        }
        ring = next;
    }
    unreachable!()
}

pub fn test() {
    let mut random = Random::new(17);
    for _ in 0..60 {
        let mut word = |limit| (0..random.below(limit)).map(|_| random.below(2) as u8).collect::<Vec<_>>();
        let (one, other) = (word(6), word(6));
        assert_eq!(edit_distance(&one, &other), plain(&one, &other, 2), "{one:?} {other:?}");
    }
    assert_eq!(edit_distance(b"kitten", b"sitting"), 3);
    assert_eq!(edit_distance(b"", b"abc"), 3);
    assert_eq!(edit_distance(b"intention", b"execution"), 5);
}
