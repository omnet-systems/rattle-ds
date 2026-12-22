use crate::support::Random;
use rattle_ds::url::{join, parse_query, split, write_query, Url};

type Parts = (Option<Vec<u8>>, Option<Vec<u8>>, Vec<u8>, Option<Vec<u8>>, Option<Vec<u8>>);

fn parts(url: &Url) -> Parts {
    (url.scheme.clone(), url.authority.clone(), url.path.clone(), url.query.clone(), url.fragment.clone())
}

/// Splits by searching for each mark in what the earlier ones left.
fn model(text: &[u8]) -> Parts {
    let find = |t: &[u8], marks: &[u8]| t.iter().position(|c| marks.contains(c));
    let mut rest = text;
    let mut fragment = None;
    if let Some(i) = find(rest, b"#") {
        fragment = Some(rest[i + 1..].to_vec());
        rest = &rest[..i];
    }
    let mut query = None;
    if let Some(i) = find(rest, b"?") {
        query = Some(rest[i + 1..].to_vec());
        rest = &rest[..i];
    }
    let mut scheme = None;
    if let Some(i) = find(rest, b":") {
        let s = &rest[..i];
        if i > 0 && s[0].is_ascii_alphabetic() && s.iter().all(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) {
            scheme = Some(s.to_vec());
            rest = &rest[i + 1..];
        }
    }
    let mut authority = None;
    if rest.starts_with(b"//") {
        let end = find(&rest[2..], b"/").map_or(rest.len(), |i| i + 2);
        authority = Some(rest[2..end].to_vec());
        rest = &rest[end..];
    }
    (scheme, authority, rest.to_vec(), query, fragment)
}

fn pairs(text: &str) -> Option<Vec<(String, String)>> {
    let own = |bytes: &Vec<u8>| String::from_utf8(bytes.to_vec()).unwrap();
    parse_query(text.as_bytes()).map(|pairs| pairs.iter().map(|(n, v)| (own(n), own(v))).collect())
}

/// Reads a query with the library's own splitting.
fn query_model(text: &[u8]) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let plain = |part: &[u8]| -> Option<Vec<u8>> {
        let mut out = std::vec::Vec::new();
        let mut i = 0;
        while i < part.len() {
            if part[i] == b'%' {
                let digits = part.get(i + 1..i + 3)?;
                let value = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
                out.push(value(digits[0])? * 16 + value(digits[1])?);
                i += 3;
            } else {
                out.push(if part[i] == b'+' { b' ' } else { part[i] });
                i += 1;
            }
        }
        Some(out)
    };
    let mut all = std::vec::Vec::new();
    for piece in text.split(|c| *c == b'&').filter(|p| !p.is_empty()) {
        let mut two = piece.splitn(2, |c| *c == b'=');
        let name = plain(two.next().unwrap())?;
        all.push((name, plain(two.next().unwrap_or(b""))?));
    }
    Some(all)
}

pub fn test() {
    let some = |t: &str| Some(t.as_bytes().to_vec());
    let url = split(b"https://a.org/shop?item=3&note=a+b%21#top");
    assert_eq!(parts(&url), (some("https"), some("a.org"), b"/shop".to_vec(), some("item=3&note=a+b%21"), some("top")));
    assert_eq!(parts(&split(b"mailto:ann@a.org")), (some("mailto"), None, b"ann@a.org".to_vec(), None, None));
    assert_eq!(parts(&split(b"//a?#")), (None, some("a"), b"".to_vec(), some(""), some("")));
    assert_eq!(parts(&split(b"/a:b")), (None, None, b"/a:b".to_vec(), None, None));
    assert_eq!(parts(&split(b"1a:b")), (None, None, b"1a:b".to_vec(), None, None));
    assert_eq!(parts(&split(b"")), (None, None, b"".to_vec(), None, None));
    let own = |n: &str, v: &str| (n.to_string(), v.to_string());
    assert_eq!(pairs("item=3&note=a+b%21").unwrap(), [own("item", "3"), own("note", "a b!")]);
    assert_eq!(pairs("&a&&=b&c=d=e&").unwrap(), [own("a", ""), own("", "b"), own("c", "d=e")]);
    assert_eq!(pairs("").unwrap(), []);
    assert!(pairs("a=%2").is_none() && pairs("%zz").is_none());
    let mut random = Random::new(79);
    let mut text = |bytes: &[u8], most: usize| -> Vec<u8> { (0..random.below(most)).map(|_| bytes[random.below(bytes.len())]).collect() };
    for _ in 0..20000 {
        let t = text(b"aZ1:/?#.+\xff", 12);
        let url = split(&t);
        assert_eq!(parts(&url), model(&t), "{:?}", t);
        assert_eq!(join(&url), t);
        let t = text(b"ab&=+%2f4", 12);
        assert_eq!(parse_query(&t), query_model(&t), "{:?}", t);
        let made: Vec<(Vec<u8>, Vec<u8>)> = (0..t.len() / 3).map(|_| (text(b"a&=+% \xff", 5), text(b"a&=+% \xff", 5))).collect();
        assert_eq!(parse_query(&write_query(&made)).unwrap(), made);
    }
}
