use crate::support::Random;
use rattle_ds::lz77::{compress, decompress};

pub fn test() {
    let code = compress(b"abcabcabcabcabcabc");
    assert_eq!(code.len(), 6);
    assert_eq!(decompress(&code, 1000).unwrap().as_slice(), b"abcabcabcabcabcabc");
    assert!(decompress(&code, 17).is_none() && decompress(&code, 18).is_some());
    assert!(compress(b"").is_empty() && decompress(b"", 0).unwrap().is_empty());
    let page = "<li class=\"item\"><a href=\"/item\">Item</a></li>\n".repeat(200);
    let code = compress(page.as_bytes());
    assert!(code.len() < page.len() / 50);
    assert_eq!(decompress(&code, page.len()).unwrap().as_slice(), page.as_bytes());
    let mut random = Random::new(59);
    for _ in 0..600 {
        let letters = 1 + random.below(4);
        let data: Vec<u8> = (0..random.below(300)).map(|_| random.below(letters) as u8).collect();
        let mut code: Vec<u8> = compress(&data).as_slice().to_vec();
        assert_eq!(decompress(&code, data.len()).unwrap().as_slice(), &data[..]);
        if !data.is_empty() {
            assert!(decompress(&code, data.len() - 1).is_none());
        }
        // Whatever the code is, no more comes out than the limit.
        for _ in 0..3 {
            if !code.is_empty() {
                let i = random.below(code.len());
                code[i] = random.below(256) as u8;
            }
        }
        if let Some(out) = decompress(&code, 1000) {
            assert!(out.len() <= 1000);
        }
    }
    // A code that asks for far more than there is.
    assert!(decompress(&[2, 7, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1, 1], 1 << 20).is_none());
}
