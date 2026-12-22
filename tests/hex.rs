use crate::support::Random;
use rattle_ds::hex::{decode, encode, encode_upper};

fn value(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|d| d as u8)
}

fn slow(text: &[u8]) -> Option<Vec<u8>> {
    if text.len() % 2 == 1 {
        return None;
    }
    let mut out = Vec::new();
    for pair in text.chunks(2) {
        out.push(value(pair[0])? * 16 + value(pair[1])?);
    }
    Some(out)
}

pub fn test() {
    assert_eq!(encode(&[0, 171, 255]).as_slice(), b"00abff");
    assert_eq!(encode_upper(&[0, 171, 255]).as_slice(), b"00ABFF");
    let mut random = Random::new(51);
    for _ in 0..500 {
        let n = random.below(40);
        let bytes: Vec<u8> = (0..n).map(|_| random.next() as u8).collect();
        let text: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(encode(&bytes).as_slice(), text.as_bytes());
        assert_eq!(encode_upper(&bytes).as_slice(), text.to_uppercase().as_bytes());
        assert_eq!(decode(text.as_bytes()).unwrap().as_slice(), &bytes[..]);
        let mut near: Vec<u8> = text.into_bytes();
        for _ in 0..random.below(3) {
            if !near.is_empty() {
                let at = random.below(near.len());
                near[at] = random.next() as u8;
            }
        }
        near.truncate(2 * n - random.below(2).min(n));
        assert_eq!(decode(&near).map(|b| b.as_slice().to_vec()), slow(&near));
    }
}
