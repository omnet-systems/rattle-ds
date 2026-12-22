use crate::support::Random;
use rattle_ds::percent::{decode, encode};

fn slow(text: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'%' {
            let digits = std::str::from_utf8(text.get(i + 1..i + 3)?).ok()?;
            if !digits.bytes().all(|d| d.is_ascii_hexdigit()) {
                return None;
            }
            out.push(u8::from_str_radix(digits, 16).ok()?);
            i += 3;
        } else {
            out.push(text[i]);
            i += 1;
        }
    }
    Some(out)
}

pub fn test() {
    assert_eq!(encode(b"a b/c").as_slice(), b"a%20b%2Fc");
    assert_eq!(decode(b"a%20b%2fc").unwrap().as_slice(), b"a b/c");
    assert!(decode(b"100%").is_none());
    let mut random = Random::new(53);
    for _ in 0..1000 {
        let bytes: Vec<u8> = (0..random.below(30)).map(|_| random.next() as u8).collect();
        let mut text = String::new();
        for &b in &bytes {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                text.push(b as char);
            } else {
                text.push_str(&format!("%{b:02X}"));
            }
        }
        assert_eq!(encode(&bytes).as_slice(), text.as_bytes());
        assert_eq!(decode(text.as_bytes()).unwrap().as_slice(), &bytes[..]);
        let any: Vec<u8> = (0..random.below(12)).map(|_| b"%%a0Fg+"[random.below(7)]).collect();
        assert_eq!(decode(&any).map(|b| b.as_slice().to_vec()), slow(&any));
    }
}
