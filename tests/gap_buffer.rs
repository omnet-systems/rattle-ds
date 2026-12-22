use crate::support::Random;
use rattle_ds::gap_buffer::GapBuffer;

/// Against a `Vec` and a position in it.
pub fn test() {
    let mut random = Random::new(17);
    for _ in 0..20 {
        let mut text: GapBuffer<String> = GapBuffer::from_vec(vec!["a".to_string(), "b".to_string()]);
        let mut plain = vec!["a".to_string(), "b".to_string()];
        let mut at = 2;
        for step in 0..500 {
            match random.below(8) {
                0..=2 => {
                    text.insert(format!("{step}"));
                    plain.insert(at, format!("{step}"));
                    at += 1;
                }
                3 => {
                    let out = if at > 0 { at -= 1; Some(plain.remove(at)) } else { None };
                    assert_eq!(text.delete_back(), out);
                }
                4 => {
                    let out = if at < plain.len() { Some(plain.remove(at)) } else { None };
                    assert_eq!(text.delete_forward(), out);
                }
                5 => {
                    assert_eq!(text.move_left(), at > 0);
                    at = at.saturating_sub(1);
                }
                6 => {
                    assert_eq!(text.move_right(), at < plain.len());
                    at = (at + 1).min(plain.len());
                }
                _ => {
                    let to = random.below(plain.len() + 3);
                    text.move_to(to);
                    at = to.min(plain.len());
                }
            }
            assert_eq!((text.cursor(), text.remaining()), (at, plain.len() - at));
            assert_eq!(text.is_empty(), plain.is_empty());
            for i in 0..plain.len() + 2 {
                assert_eq!(text.get(i), plain.get(i));
            }
        }
        assert_eq!(text.into_vec(), plain);
    }
}
