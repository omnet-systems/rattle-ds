use crate::support::Random;
use rattle_ds::crc32::{crc32, extend};

fn slow(bytes: &[u8]) -> u32 {
    let mut state = u32::MAX;
    for &b in bytes {
        state ^= b as u32;
        for _ in 0..8 {
            state = state >> 1 ^ if state & 1 == 1 { 0xedb88320 } else { 0 };
        }
    }
    !state
}

pub fn test() {
    assert_eq!(crc32(b"123456789"), 0xcbf43926);
    assert_eq!(crc32(b""), 0);
    let mut random = Random::new(55);
    for _ in 0..500 {
        let bytes: Vec<u8> = (0..random.below(100)).map(|_| random.next() as u8).collect();
        assert_eq!(crc32(&bytes), slow(&bytes));
        let (one, two) = bytes.split_at(random.below(bytes.len() + 1));
        assert_eq!(extend(crc32(one), two), slow(&bytes));
    }
}
