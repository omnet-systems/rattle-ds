use crate::support::Random;
use rattle_ds::csv::{parse, write};

fn table(text: &[u8]) -> Option<Vec<Vec<Vec<u8>>>> {
    parse(text).map(|t| (0..t.len()).map(|i| (0..t[i].len()).map(|j| t[i][j].as_slice().to_vec()).collect()).collect())
}

/// A slow reader, a byte at a time.
fn model(text: &[u8]) -> Option<Vec<Vec<Vec<u8>>>> {
    let (mut records, mut fields, mut i) = (Vec::new(), Vec::new(), 0);
    while i < text.len() || !fields.is_empty() {
        let mut field = Vec::new();
        if i < text.len() && text[i] == b'"' {
            i += 1;
            loop {
                if i >= text.len() {
                    return None;
                }
                if text[i] == b'"' {
                    if i + 1 < text.len() && text[i + 1] == b'"' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                field.push(text[i]);
                i += 1;
            }
            i += 1;
        } else {
            while i < text.len() && !b",\"\r\n".contains(&text[i]) {
                field.push(text[i]);
                i += 1;
            }
        }
        fields.push(field);
        if i < text.len() && text[i] == b',' {
            i += 1;
            continue;
        }
        if i < text.len() && text[i] == b'\r' && i + 1 < text.len() && text[i + 1] == b'\n' {
            i += 2;
        } else if i < text.len() && text[i] == b'\n' {
            i += 1;
        } else if i < text.len() {
            return None;
        }
        records.push(std::mem::take(&mut fields));
    }
    Some(records)
}

fn fields(line: &[&str]) -> Vec<Vec<u8>> {
    line.iter().map(|f| f.as_bytes().to_vec()).collect()
}

pub fn test() {
    let text = b"name,said\nAnn,\"Hi, \"\"Bo\"\"\"\n";
    assert_eq!(table(text).unwrap(), vec![fields(&["name", "said"]), fields(&["Ann", "Hi, \"Bo\""])]);
    assert_eq!(write(parse(text).unwrap().as_slice()).as_slice(), b"name,said\r\nAnn,\"Hi, \"\"Bo\"\"\"\r\n");
    assert_eq!(table(b"").unwrap().len(), 0);
    assert_eq!(table(b"\n").unwrap(), vec![fields(&[""])]);
    assert_eq!(table(b"\r\n\r\n").unwrap(), vec![fields(&[""]), fields(&[""])]);
    assert_eq!(table(b"a,").unwrap(), vec![fields(&["a", ""])]);
    assert_eq!(table(b"\"\"").unwrap(), vec![fields(&[""])]);
    assert_eq!(table(b"\"a\r\nb\", c ").unwrap(), vec![fields(&["a\r\nb", " c "])]);
    for text in ["\"", "\"a", "\"a\"b", "a\"b", "a\rb", "a\r", " \"a\"", "\"a\" ,b", "\"\"\""] {
        assert!(parse(text.as_bytes()).is_none(), "{:?}", text);
    }
    let mut random = Random::new(73);
    let bytes = b"a,\"\r\n\xff ";
    for _ in 0..5000 {
        let text: Vec<u8> = (0..random.below(10)).map(|_| bytes[random.below(bytes.len())]).collect();
        assert_eq!(table(&text), model(&text), "{:?}", text);
        let mut made = std::vec::Vec::new();
        for _ in 0..random.below(4) {
            let mut fields = std::vec::Vec::new();
            for _ in 0..1 + random.below(3) {
                let field: Vec<u8> = (0..random.below(5)).map(|_| bytes[random.below(bytes.len())]).collect();
                fields.push(field);
            }
            made.push(fields);
        }
        let text = write(&made);
        assert_eq!(table(text.as_slice()).unwrap(), made);
    }
}
