use crate::support::Random;
use rattle_ds::trie::Trie;
use std::collections::BTreeMap;

pub fn test() {
    let mut random = Random::new(37);
    // Few letters give many shared prefixes. The two ends of a byte's range are among them.
    let letters = [0u8, 1, 15, 16, 255, b'a', b'b'];
    for count in [1usize, 2, 4, 7] {
        for _ in 0..20 {
            let mut trie = Trie::new();
            let mut naive: BTreeMap<Vec<u8>, String> = BTreeMap::new();
            for step in 0..400 {
                let length = random.below(9);
                let key: Vec<u8> = (0..length).map(|_| letters[random.below(count)]).collect();
                match random.below(8) {
                    0..=1 => assert_eq!(trie.insert(&key, step.to_string()), naive.insert(key, step.to_string())),
                    2..=3 => assert_eq!(trie.remove(&key), naive.remove(&key)),
                    4 => match (trie.get_mut(&key), naive.get_mut(&key)) {
                        (Some(one), Some(other)) => {
                            one.push('!');
                            other.push('!');
                        }
                        (None, None) => {}
                        _ => panic!("only one of them has {key:?}"),
                    },
                    5 => {
                        assert_eq!(trie.get(&key), naive.get(&key));
                        assert_eq!(trie.contains_key(&key), naive.contains_key(&key));
                    }
                    6 => {
                        let limit = if random.below(3) == 0 { usize::MAX } else { random.below(12) };
                        let key = &key[..length.min(random.below(4))];
                        let expected: Vec<_> =
                            naive.iter().filter(|e| e.0.starts_with(key)).take(limit).map(|e| (e.0.clone(), e.1)).collect();
                        assert_eq!(trie.with_prefix(key, limit), expected);
                    }
                    _ => {
                        let expected = (0..=length).rev().find_map(|n| naive.get(&key[..n]).map(|value| (n, value)));
                        assert_eq!(trie.longest_prefix(&key), expected);
                    }
                }
                if step % 80 == 0 {
                    for (key, value) in &naive {
                        assert_eq!(trie.get(key), Some(value));
                    }
                }
            }
        }
    }
}
