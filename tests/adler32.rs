use crate::support::Random;
use rattle_ds::adler32::{adler32, extend};

fn slow(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in bytes {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    b << 16 | a
}

pub fn test() {
    assert_eq!(adler32(b"123456789"), 0x091e01de);
    assert_eq!(adler32(b""), 1);
    let mut random = Random::new(55);
    for _ in 0..100 {
        let bytes: Vec<u8> = (0..random.below(9000)).map(|_| random.next() as u8 | 240).collect();
        assert_eq!(adler32(&bytes), slow(&bytes));
        let (one, two) = bytes.split_at(random.below(bytes.len() + 1));
        assert_eq!(extend(adler32(one), two), slow(&bytes));
    }
}
