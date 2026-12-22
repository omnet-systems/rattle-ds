use crate::support::Random;
use rattle_ds::varint::{read, size, unzigzag, write, zigzag};

fn slow(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let low = (value & 127) as u8;
        value >>= 7;
        out.push(if value > 0 { low | 128 } else { low });
        if value == 0 {
            return out;
        }
    }
}

pub fn test() {
    let mut random = Random::new(54);
    assert_eq!(read(&[172, 2]), Some((300, 2)));
    assert_eq!(read(&[172, 0]), None);
    assert_eq!(read(&[172]), None);
    assert_eq!(read(&[]), None);
    assert_eq!((zigzag(0), zigzag(-1), zigzag(1), zigzag(i64::MIN), zigzag(i64::MAX)), (0, 1, 2, u64::MAX, u64::MAX - 1));
    let mut out = Vec::new();
    let mut all = Vec::new();
    for round in 0..3000 {
        let value = if round == 0 { u64::MAX } else { random.next() >> random.below(64) };
        let code = slow(value);
        assert_eq!(size(value), code.len());
        write(value, &mut out);
        all.extend_from_slice(&code);
        let mut bytes = code.clone();
        bytes.extend((0..random.below(3)).map(|_| random.next() as u8));
        assert_eq!(read(&bytes), Some((value, code.len())));
        assert_eq!(read(&code[..code.len() - 1]), None);
        assert_eq!(unzigzag(zigzag(value as i64)), value as i64);
        assert_eq!(zigzag(unzigzag(value)), value);
        let mut any: Vec<u8> = (0..7 + random.below(4)).map(|_| random.next() as u8 | 128).collect();
        any.push(random.below(3) as u8);
        if let Some((value, n)) = read(&any) {
            assert_eq!(slow(value), &any[..n]);
        }
    }
    assert_eq!(out.as_slice(), &all[..]);
}

