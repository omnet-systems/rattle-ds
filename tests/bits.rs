use crate::support::Random;
use rattle_ds::bits::{pack, unpack};

pub fn test() {
    assert_eq!(pack(&[true, false, true]).as_slice(), &[0b1010_0000]);
    assert_eq!(unpack(&[0b1010_0000], 3).unwrap().as_slice(), &[true, false, true]);
    assert!(unpack(&[0b1010_0000], 9).is_none() && unpack(&[], usize::MAX).is_none());
    let mut random = Random::new(58);
    for _ in 0..1000 {
        let bits: Vec<bool> = (0..random.below(40)).map(|_| random.below(2) == 0).collect();
        let bytes = pack(&bits);
        let mut naive = vec![0u8; bits.len().div_ceil(8)];
        for (i, &bit) in bits.iter().enumerate() {
            naive[i / 8] |= (bit as u8) << (7 - i % 8);
        }
        assert_eq!(bytes.as_slice(), &naive[..]);
        let count = random.below(60);
        let got = unpack(&bytes, count);
        assert_eq!(got.is_some(), count <= 8 * naive.len());
        if let Some(got) = got {
            assert!((0..count).all(|i| got[i] == (i < bits.len() && bits[i])));
        }
    }
}
