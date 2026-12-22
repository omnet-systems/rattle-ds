use crate::support::Random;
use rattle_ds::z_function::z_function;

pub fn test() {
    let mut random = Random::new(13);
    for _ in 0..800 {
        let kinds = 1 + random.below(3);
        let items = (0..random.below(40)).map(|_| random.below(kinds) as u8).collect::<Vec<_>>();
        let plain = (0..items.len())
            .map(|i| items[i..].iter().zip(&items).take_while(|(a, b)| a == b).count())
            .collect::<Vec<_>>();
        assert_eq!(z_function(&items), plain);
    }
    assert_eq!(z_function(b"aabaab"), [6, 1, 0, 3, 1, 0]);
}
