use crate::support::Random;
use rattle_ds::lcs::{lcs, lcs_length};

fn is_part(part: &[u8], whole: &[u8]) -> bool {
    let mut items = whole.iter();
    part.iter().all(|x| items.any(|y| x == y))
}

pub fn test() {
    let mut random = Random::new(19);
    for _ in 0..300 {
        let mut word = |limit| (0..random.below(limit)).map(|_| random.below(3) as u8).collect::<Vec<_>>();
        let (one, other) = (word(9), word(9));
        let most = (0u32..1 << one.len())
            .map(|set| (0..one.len()).filter(|k| set >> k & 1 == 1).map(|k| one[k]).collect::<Vec<_>>())
            .filter(|part| is_part(part, &other))
            .map(|part| part.len())
            .max()
            .unwrap();
        assert_eq!(lcs_length(&one, &other), most);
        let pairs = lcs(&one, &other);
        assert_eq!(pairs.len(), most);
        assert!(pairs.iter().all(|&(i, j)| one[i] == other[j]));
        assert!(pairs.windows(2).all(|p| p[0].0 < p[1].0 && p[0].1 < p[1].1));
    }
    assert_eq!(lcs(b"nematode", b"empty"), [(1, 0), (2, 1), (4, 3)]);
}
