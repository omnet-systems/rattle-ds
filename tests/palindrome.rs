use crate::support::Random;
use rattle_ds::palindrome::{is_palindrome, longest_palindrome};

pub fn test() {
    let mut random = Random::new(17);
    for _ in 0..1500 {
        let kinds = 1 + random.below(3);
        let items = (0..random.below(26)).map(|_| random.below(kinds) as u8).collect::<Vec<_>>();
        let plain = |run: &[u8]| run.iter().eq(run.iter().rev());
        assert_eq!(is_palindrome(&items), plain(&items));
        let (from, to) = longest_palindrome(&items);
        assert!(is_palindrome(&items[from..to]));
        for a in 0..=items.len() {
            for b in a..=items.len() {
                assert!(b - a <= to - from || !plain(&items[a..b]));
            }
        }
    }
    assert_eq!(longest_palindrome(b"bananas"), (1, 6));
    assert_eq!(longest_palindrome(b""), (0, 0));
    // Quadratic work would take minutes here.
    assert_eq!(longest_palindrome(&vec![7u8; 3_000_000]), (0, 3_000_000));
    assert_eq!(longest_palindrome(&vec![(); 9]), (0, 9));
}
