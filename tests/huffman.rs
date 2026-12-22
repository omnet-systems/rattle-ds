use crate::support::Random;
use rattle_ds::huffman::Huffman;

pub fn test() {
    let code = Huffman::new(&[5, 1, 1]);
    assert_eq!(code.word(0).unwrap().len(), 1);
    let bits = code.encode(&[0, 2, 0]).unwrap();
    assert_eq!(bits.len(), 4);
    let (symbols, used) = code.decode(&bits, 3).unwrap();
    assert_eq!((symbols.as_slice(), used), (&[0, 2, 0][..], 4));
    assert!(code.encode(&[3]).is_none() && code.word(3).is_none());
    assert!(Huffman::new(&[]).is_empty() && Huffman::new(&[]).decode(&[true], 1).is_none());
    assert_eq!(Huffman::new(&[9]).word(0).unwrap().len(), 0);
    assert_eq!(Huffman::new(&[u64::MAX; 4]).word(3).unwrap().len(), 2);
    let mut random = Random::new(57);
    for _ in 0..400 {
        let n = 1 + random.below(20);
        let weights: Vec<u64> = (0..n).map(|_| random.below(50) as u64).collect();
        let code = Huffman::new(&weights);
        assert_eq!(code.len(), n);
        // The cost is the sum of what is put together, the two least each time.
        let mut left = weights.clone();
        let mut cost = 0;
        while left.len() > 1 {
            left.sort();
            let both = left[0] + left[1];
            cost += both;
            left.splice(0..2, [both]);
        }
        let got: u64 = (0..n).map(|s| weights[s] * code.word(s).unwrap().len() as u64).sum();
        assert_eq!(got, cost);
        let text: Vec<usize> = (0..random.below(40)).map(|_| random.below(n)).collect();
        let mut bits = code.encode(&text).unwrap();
        let size = bits.len();
        assert_eq!(size, text.iter().map(|&s| code.word(s).unwrap().len()).sum::<usize>());
        for _ in 0..random.below(5) {
            bits.push(random.below(2) == 0);
        }
        let (symbols, used) = code.decode(&bits, text.len()).unwrap();
        assert_eq!((symbols.as_slice(), used), (&text[..], size));
        if n > 1 {
            assert!(code.decode(&bits[..size], text.len() + 1).is_none());
        }
    }
}
