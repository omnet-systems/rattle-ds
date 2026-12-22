use crate::support::Random;
use rattle_ds::regex::Regex;

/// A pattern as a tree, matched the slow way: all the ends that a match from a place can have.
enum Tree {
    Byte(u8),
    OneOf(bool, Vec<(u8, u8)>),
    Start,
    End,
    Line(Vec<Tree>),
    Either(Vec<Tree>),
    Group(Box<Tree>),
    Times(usize, Option<usize>, Box<Tree>),
}

fn ends(tree: &Tree, text: &[u8], from: usize) -> Vec<usize> {
    let mut out = match tree {
        Tree::Byte(byte) => if text.get(from) == Some(byte) { vec![from + 1] } else { vec![] },
        Tree::OneOf(negated, ranges) => match text.get(from) {
            Some(c) if ranges.iter().any(|r| r.0 <= *c && *c <= r.1) != *negated => vec![from + 1],
            _ => vec![],
        },
        Tree::Start => if from == 0 { vec![0] } else { vec![] },
        Tree::End => if from == text.len() { vec![from] } else { vec![] },
        Tree::Line(items) => items.iter().fold(vec![from], |at, item| all_ends(item, text, &at)),
        Tree::Either(items) => items.iter().flat_map(|item| ends(item, text, from)).collect(),
        Tree::Group(inner) => ends(inner, text, from),
        Tree::Times(least, extra, inner) => {
            let mut at = (0..*least).fold(vec![from], |at, _| all_ends(inner, text, &at));
            let mut out = at.clone();
            for _ in 0..extra.unwrap_or(text.len() + 1) {
                at = all_ends(inner, text, &at);
                out.extend(&at);
            }
            out
        }
    };
    out.sort();
    out.dedup();
    out
}

fn all_ends(tree: &Tree, text: &[u8], at: &[usize]) -> Vec<usize> {
    let mut out: Vec<usize> = at.iter().flat_map(|from| ends(tree, text, *from)).collect();
    out.sort();
    out.dedup();
    out
}

fn slow_find(tree: &Tree, text: &[u8], from: usize) -> Option<(usize, usize)> {
    (from..text.len() + 1).find_map(|i| ends(tree, text, i).last().map(|j| (i, *j)))
}

fn atom(random: &mut Random, deep: usize, out: &mut String) -> Tree {
    let kind = random.below(if deep == 0 { 9 } else { 14 });
    let named = |out: &mut String, text: &str, negated: bool, ranges: &[(u8, u8)]| {
        out.push_str(text);
        Tree::OneOf(negated, ranges.to_vec())
    };
    match kind {
        0..=4 => {
            let c = b'a' + random.below(3) as u8;
            if random.below(6) == 0 {
                out.push_str(&format!("\\x{:02x}", c));
            } else {
                out.push(c as char);
            }
            Tree::Byte(c)
        }
        5 => match random.below(6) {
            0 => named(out, ".", true, &[(10, 10)]),
            1 => named(out, "\\w", false, &[(b'a', b'z'), (b'A', b'Z'), (b'0', b'9'), (b'_', b'_')]),
            2 => named(out, "\\D", true, &[(b'0', b'9')]),
            3 => named(out, "\\s", false, &[(9, 13), (32, 32)]),
            4 => { out.push_str("\\n"); Tree::Byte(10) }
            _ => { out.push_str("\\*"); Tree::Byte(b'*') }
        },
        6 => match random.below(5) {
            0 => named(out, "[ab]", false, &[(b'a', b'b')]),
            1 => named(out, "[^b-c]", true, &[(b'b', b'c')]),
            2 => named(out, "[-a*]", false, &[(b'-', b'-'), (b'a', b'a'), (b'*', b'*')]),
            3 => named(out, "[\\d\\]c-]", false, &[(b'0', b'9'), (b']', b']'), (b'c', b'c'), (b'-', b'-')]),
            _ => named(out, "[^\\s\\x61-\\x62]", true, &[(9, 13), (32, 32), (b'a', b'b')]),
        },
        7 => { out.push('^'); Tree::Start }
        8 => { out.push('$'); Tree::End }
        _ => {
            out.push_str(if random.below(3) == 0 { "(?:" } else { "(" });
            let inner = tree(random, deep - 1, out);
            out.push(')');
            Tree::Group(Box::new(inner))
        }
    }
}

fn item(random: &mut Random, deep: usize, out: &mut String) -> Tree {
    let inner = atom(random, deep, out);
    if matches!(inner, Tree::Start | Tree::End) {
        return inner;
    }
    let least = random.below(3);
    let more = random.below(3);
    let (least, extra) = match random.below(12) {
        0 => { out.push('*'); (0, None) }
        1 => { out.push('+'); (1, None) }
        2 => { out.push('?'); (0, Some(1)) }
        3 => { out.push_str(&format!("{{{}}}", least)); (least, Some(0)) }
        4 => { out.push_str(&format!("{{{},}}", least)); (least, None) }
        5 => { out.push_str(&format!("{{{},{}}}", least, least + more)); (least, Some(more)) }
        _ => return inner,
    };
    Tree::Times(least, extra, Box::new(inner))
}

fn tree(random: &mut Random, deep: usize, out: &mut String) -> Tree {
    let mut lines = Vec::new();
    loop {
        let count = random.below(4);
        lines.push(Tree::Line((0..count).map(|_| item(random, deep, out)).collect()));
        if random.below(3) > 0 {
            return Tree::Either(lines);
        }
        out.push('|');
    }
}

fn finds_what_the_pattern_means() {
    let mut random = Random::new(41);
    let bytes = [b'a', b'a', b'b', b'b', b'c', b'c', b'*', b'0', b' ', b'\n', b'-', b']', 200];
    let mut some = 0;
    for _ in 0..4000 {
        let mut pattern = String::new();
        let model = tree(&mut random, 3, &mut pattern);
        let regex = Regex::new(pattern.as_bytes(), 100000).unwrap_or_else(|| panic!("refused {}", pattern));
        assert!(regex.as_bytes() == pattern.as_bytes());
        for _ in 0..8 {
            let kinds = if random.below(2) == 0 { 6 } else { bytes.len() };
            let text: Vec<u8> = (0..random.below(9)).map(|_| bytes[random.below(kinds)]).collect();
            let from = random.below(text.len() + 2);
            let found = slow_find(&model, &text, 0);
            some += found.is_some() as usize;
            assert_eq!(regex.find(&text), found, "{} in {:?}", pattern, text);
            assert_eq!(regex.is_match(&text), found.is_some(), "{} in {:?}", pattern, text);
            assert_eq!(regex.find_at(&text, from), slow_find(&model, &text, from), "{} in {:?} from {}", pattern, text, from);
        }
    }
    assert!(some > 1000);
}

fn takes_patterns_and_nothing_else() {
    for good in ["", "|", "()", "a||b", "[-a]", "[a-]", "[^^]", "[a^]", "a{0}", "a{1000}", "\\x7F", "\\-", "(a*)*", "é", "[.*]", "(^)*", "($|a){2}", "\\^*", "[$]?", "^a*$", "a{2,}"] {
        assert!(Regex::new(good.as_bytes(), 5000).is_some(), "{}", good);
    }
    for bad in [
        "(", ")", "a)", "(a", "[", "[]", "[a", "[^]", "]", "{", "}", "*", "+a", "a**", "a+?", "a{", "a{}", "a{,3}", "a{3,2}", "a{1001}", "a{1,1001}",
        "a{99999999999999999999}", "\\", "\\q", "\\x1", "\\xg0", "[b-a]", "[\\D]", "[[]", "(?=a)", "|*", "\\1", "\\b", "^*", "$?", "^+a", "a$*", "^{3}", "(a|${0,1})",
    ] {
        assert!(Regex::new(bad.as_bytes(), 5000).is_none(), "{}", bad);
    }
}

fn stays_within_its_limits() {
    assert!(Regex::new(b"abc", 3).is_some());
    assert!(Regex::new(b"abc", 2).is_none());
    assert!(Regex::new(b"((a{1000}){1000}){1000}", 10000).is_none());
    assert!(Regex::new(b"((a{1000}){1000}){0}", 10000).is_none());
    assert!(Regex::new(b"(a{0}){5}", 1).is_some());
    let deep = |n: usize| ["(".repeat(n), ")".repeat(n)].concat();
    assert!(Regex::new(deep(100).as_bytes(), 0).is_some());
    assert!(Regex::new(deep(101).as_bytes(), 0).is_none());
    assert!(Regex::new("a|".repeat(100000).as_bytes(), 1000000).is_some());
    // what takes other engines ages
    let text = [b"a".repeat(20000), b"b".to_vec()].concat();
    assert!(Regex::new(b"(a+)+$", 1000).unwrap().find(&text).is_none());
    assert!(Regex::new(b"(a|a)*c|(a|aa)+$", 1000).unwrap().find(&text).is_none());
}

fn does_what_its_documents_say() {
    let date = Regex::new(b"\\d{4}-\\d\\d-\\d\\d", 1000).unwrap();
    assert!(date.is_match(b"on 2026-12-22"));
    assert!(date.find(b"on 2026-12-22, or later") == Some((3, 13)));
    assert!(Regex::new(b"(a+)+$", 1000).unwrap().find(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab").is_none());
    assert!(Regex::new(b"a|ab", 10).unwrap().find(b"ab") == Some((0, 2)));
    let whole = Regex::new(b"^(a|b+)$", 100).unwrap();
    assert!(whole.is_match(b"bbb") && !whole.is_match(b"ab") && !whole.is_match(b"a\n"));
}

pub fn test() {
    finds_what_the_pattern_means();
    takes_patterns_and_nothing_else();
    stays_within_its_limits();
    does_what_its_documents_say();
}
