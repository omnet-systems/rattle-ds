use crate::support::Random;
use rattle_ds::chunked::Chunked;

/// The whole text by a plain reader that sees it all at once and knows only what this test sends: sizes in hex, an
/// extension after a semicolon, data and trailers.
fn plain(text: &[u8]) -> Option<(Vec<u8>, usize)> {
    let mut body = Vec::new();
    let mut at = 0;
    loop {
        let end = line(text, at)?;
        let whole = std::str::from_utf8(&text[at..end]).ok()?;
        let size = usize::from_str_radix(whole.split(';').next()?.trim_end(), 16).ok()?;
        at = end + 2;
        if size == 0 {
            break;
        }
        if text.len() < at + size + 2 || text[at + size] != 13 || text[at + size + 1] != 10 {
            return None;
        }
        body.extend_from_slice(&text[at..at + size]);
        at += size + 2;
    }
    loop {
        let end = line(text, at)?;
        let empty = end == at;
        at = end + 2;
        if empty {
            return Some((body, at));
        }
    }
}

fn line(text: &[u8], from: usize) -> Option<usize> {
    let mut i = from;
    while i + 1 < text.len() {
        if text[i] == 13 && text[i + 1] == 10 {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Whether it is done, refused or too large, the body, and how many bytes it took, with the text cut at random.
fn pieces(random: &mut Random, text: &[u8], limit: usize, most: usize) -> (bool, bool, bool, Vec<u8>, usize) {
    let mut reader = Chunked::new(limit);
    let mut at = 0;
    let mut took = 0;
    while at < text.len() {
        let mut n = random.below(most) + 1;
        if n > text.len() - at {
            n = text.len() - at;
        }
        took += reader.push(&text[at..at + n]);
        at += n;
    }
    (reader.is_done(), reader.is_refused(), reader.is_too_large(), reader.bytes().to_vec(), took)
}

pub fn test() {
    let mut random = Random::new(16);
    for round in 0..3000 {
        let mut text = Vec::new();
        for _ in 0..random.below(4) {
            let size = random.below(40) + 1;
            let head = if random.below(2) == 0 { format!("{:x}", size) } else { format!("00{:X} ;a=\"b\"", size) };
            text.extend_from_slice(head.as_bytes());
            text.extend_from_slice(b"\r\n");
            for _ in 0..size {
                text.push(random.next() as u8);
            }
            text.extend_from_slice(b"\r\n");
        }
        text.extend_from_slice(if random.below(2) == 0 { b"0\r\n".as_slice() } else { b"0\r\nEtag: x\r\nB:\r\n".as_slice() });
        text.extend_from_slice(b"\r\n");
        let (body, end) = plain(&text).unwrap();
        assert_eq!(end, text.len());
        text.extend_from_slice(b"GET / HTTP/1.1");
        let got = pieces(&mut random, &text, 1000, 1 + round % 50);
        assert_eq!(got, (true, false, false, body.clone(), end));
        if body.len() > 0 {
            let got = pieces(&mut random, &text, body.len() - 1, 1 + round % 50);
            assert!(got.1 && got.2 && !got.0);
        }

        // A damaged text has the same outcome however it is cut.
        let at = random.below(text.len());
        text[at] = random.next() as u8;
        let whole = pieces(&mut random, &text, 1000, 100_000);
        for _ in 0..4 {
            assert_eq!(pieces(&mut random, &text, 1000, 5), whole);
        }
    }

    for bad in [
        b"\r\n".as_slice(), b"g\r\n", b"5\n", b"5\r\r", b"5 x\r\n", b"5 \r\n", b"00000000000000001\r\n", b"-1\r\n", b"0x5\r\n", b"3\r\nabcd\r\n", b"3\r\nabc\n",
        b"0\r\nbad\r\n\r\n", b"0\r\n: x\r\n", b"0\r\nA: \n", b"5;\x01\r\n", b"fffffffffffffffff\r\n",
    ] {
        let got = pieces(&mut random, bad, 1000, 3);
        assert!(!got.0 && got.1, "{:?}", bad);
    }
}
