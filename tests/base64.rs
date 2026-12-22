use crate::support::Random;
use rattle_ds::base64::{decode, decode_url, encode, encode_url};

const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn slow(bytes: &[u8], url: bool) -> Vec<u8> {
    let mut bits = Vec::new();
    for b in bytes {
        for k in (0..8).rev() {
            bits.push(b >> k & 1);
        }
    }
    let mut out = Vec::new();
    for six in bits.chunks(6) {
        let mut v = 0;
        for k in 0..6 {
            v = v * 2 + six.get(k).copied().unwrap_or(0) as usize;
        }
        out.push(match LETTERS[v] {
            b'+' if url => b'-',
            b'/' if url => b'_',
            c => c,
        });
    }
    while !url && out.len() % 4 != 0 {
        out.push(b'=');
    }
    out
}

pub fn test() {
    assert_eq!(encode(b"light").as_slice(), b"bGlnaHQ=");
    assert_eq!(encode_url(&[251, 255]).as_slice(), b"-_8");
    assert_eq!(decode(b"bGlnaHQ=").unwrap().as_slice(), b"light");
    assert!(decode(b"bGlnaHQ").is_none());
    assert!(decode(b"bGlnaHR=").is_none());
    assert!(decode(b"====").is_none());
    assert!(decode(b"").unwrap().is_empty());
    let mut random = Random::new(52);
    for _ in 0..1000 {
        let n = random.below(30);
        let bytes: Vec<u8> = (0..n).map(|_| random.next() as u8).collect();
        for url in [false, true] {
            let text = if url { encode_url(&bytes) } else { encode(&bytes) };
            assert_eq!(text.as_slice(), &slow(&bytes, url)[..]);
            let read = |t: &[u8]| (if url { decode_url(t) } else { decode(t) }).map(|b| b.as_slice().to_vec());
            assert_eq!(read(text.as_slice()), Some(bytes.clone()));
            let mut near = text.as_slice().to_vec();
            if !near.is_empty() {
                let at = near.len() - 1 - random.below(near.len().min(4));
                near[at] = if random.below(2) == 0 { LETTERS[random.below(64)] } else { random.next() as u8 };
                near.truncate(near.len() - random.below(2));
            }
            if let Some(back) = read(&near) {
                assert_eq!(slow(&back, url), near);
            }
        }
    }
}
