use crate::support::Random;
use rattle_ds::json::{Decimal, Json, Trouble};

/// The value of the text, which has to be one.
fn read(text: &str) -> Json {
    match Json::parse(text.as_bytes(), 128) {
        Some(value) => value,
        None => panic!("refused {}", text),
    }
}

fn same(one: &Json, other: &Json) -> bool {
    match (one, other) {
        (Json::Null, Json::Null) => true,
        (Json::Bool(a), Json::Bool(b)) => a == b,
        (Json::Number(a), Json::Number(b)) => a.as_bytes() == b.as_bytes(),
        (Json::Text(a), Json::Text(b)) => a.as_str() == b.as_str(),
        (Json::Array(a), Json::Array(b)) => a.len() == b.len() && (0..a.len()).all(|i| same(&a[i], &b[i])),
        (Json::Object(a), Json::Object(b)) => {
            a.len() == b.len() && (0..a.len()).all(|i| a[i].0.as_str() == b[i].0.as_str() && same(&a[i].1, &b[i].1))
        }
        _ => false,
    }
}

fn string(random: &mut Random) -> String {
    let letters = ['a', '"', '\\', '/', '\n', '\u{1}', '\u{1f}', '\u{7f}', 'é', '€', '😀', '\u{ffff}', '\u{10ffff}', ' '];
    (0..random.below(6)).map(|_| letters[random.below(letters.len())]).collect()
}

/// A random value, the depth it has and a text of it with random spaces and escapes.
fn value(random: &mut Random, most: usize, text: &mut String) -> (Json, usize) {
    let kind = random.below(if most == 0 { 5 } else { 9 });
    if kind == 0 {
        text.push_str("null");
        return (Json::Null, 0);
    }
    if kind == 1 {
        let truth = random.below(2) == 0;
        text.push_str(if truth { "true" } else { "false" });
        return (Json::Bool(truth), 0);
    }
    if kind == 2 {
        let numbers = ["0", "-0", "12", "-7.50", "1e9", "0.1E-2", "10E+05", "123456789012345678901234567890"];
        let number = numbers[random.below(numbers.len())];
        text.push_str(number);
        return (Json::Number(Decimal::new(number.as_bytes()).unwrap()), 0);
    }
    if kind == 3 || kind == 4 {
        let string = string(random);
        quote(random, &string, text);
        return (Json::Text(string), 0);
    }
    let count = random.below(4);
    let mut depth = 0;
    let object = kind > 6;
    let (mut items, mut members) = (Vec::new(), Vec::new());
    text.push(if object { '{' } else { '[' });
    space(random, text);
    for i in 0..count {
        if i > 0 {
            text.push(',');
            space(random, text);
        }
        let mut name = String::new();
        if object {
            name = string(random);
            quote(random, &name, text);
            space(random, text);
            text.push(':');
            space(random, text);
        }
        let (item, its) = value(random, most - 1, text);
        space(random, text);
        depth = depth.max(its);
        if object {
            members.push((name, item));
        } else {
            items.push(item);
        }
    }
    text.push(if object { '}' } else { ']' });
    (if object { Json::Object(members) } else { Json::Array(items) }, depth + 1)
}

fn space(random: &mut Random, text: &mut String) {
    for _ in 0..random.below(3) {
        text.push([' ', '\t', '\n', '\r'][random.below(4)]);
    }
}

fn quote(random: &mut Random, string: &str, text: &mut String) {
    text.push('"');
    for c in string.chars() {
        if c < ' ' || c == '"' || c == '\\' || random.below(4) == 0 {
            let mut units = [0; 2];
            for unit in c.encode_utf16(&mut units).iter() {
                if random.below(2) == 0 {
                    text.push_str(&format!("\\u{:04x}", unit));
                } else {
                    text.push_str(&format!("\\u{:04X}", unit));
                }
            }
        } else {
            text.push(c);
        }
    }
    text.push('"');
}

pub fn test() {
    let page = read(" {\"name\": \"Ann\", \"ages\": [3, 5], \"ok\": true, \"none\": null, \"name\": \"Bo\"}\n");
    assert_eq!(page.get("name").unwrap().as_str(), Some("Bo"));
    assert_eq!(page.as_object().unwrap().len(), 5);
    assert_eq!(page.as_object().unwrap()[0].1.as_str(), Some("Ann"));
    let ages = page.get("ages").unwrap();
    assert_eq!(ages.at(1).unwrap().as_number().unwrap().as_u64(), Some(5));
    assert!(ages.at(2).is_none() && ages.get("name").is_none() && page.at(0).is_none() && page.get("nam").is_none());
    assert!(page.get("none").unwrap().is_null() && !ages.is_null() && ages.as_array().unwrap().len() == 2);
    assert!(page.get("ok").unwrap().as_bool() == Some(true) && ages.as_bool().is_none() && ages.as_str().is_none());
    assert_eq!(page.print().as_str(), "{\"name\":\"Ann\",\"ages\":[3,5],\"ok\":true,\"none\":null,\"name\":\"Bo\"}");

    // Strings and their escapes.
    assert_eq!(read(r#""\"\\\/\b\f\n\r\t\u0041\u00e9\u20AC\ud83d\uDE00""#).as_str(), Some("\"\\/\u{8}\u{c}\n\r\tAé€😀"));
    assert_eq!(read(r#""\u0000""#).as_str(), Some("\0"));
    assert_eq!(read(r#""\ud800\udc00\udbff\udfff\ud7ff\ue000""#).as_str(), Some("\u{10000}\u{10ffff}\u{d7ff}\u{e000}"));
    assert_eq!(Json::Text(String::from("\"\\/\u{8}\n\r\t\u{1f}é😀\u{7f}")).print().as_str(), "\"\\\"\\\\/\\u0008\\n\\r\\t\\u001fé😀\u{7f}\"");
    let refused = [
        "", " ", "nul", "nulll", "True", "truefalse", "[", "]", "[1", "[1,", "[1,]", "[,1]", "[1 2]", "[1}", "{", "{}}", "{\"a\"}",
        "{\"a\":}", "{\"a\":1,}", "{a:1}", "{1:1}", "{\"a\" 1}", "{\"a\":1 \"b\":2}", "{,}", "1 2", "01", "-", "-01", "+1", ".5",
        "1.", "1.e1", "1e", "1e+", "0x1", "NaN", "Infinity", "-Infinity", "\"", "\"a", "\"\\\"", "\"\\x\"", "\"\\u12\"", "\"\\u12g4\"",
        "\"\\ud800\"", "\"\\udc00\"", "\"\\ud800\\ud800\"", "\"\\ud800x\"", "\"\\ud83d\\n\"", "'a'", "\"a\nb\"", "\"\t\"", "\"\0\"",
        "// a\n1", "1 // a", "/**/1", "\u{feff}1", "\u{a0}1", "1\u{c}", "1\0", "[\"\\\\\\\"]",
    ];
    for text in refused {
        assert!(Json::parse(text.as_bytes(), 128).is_none(), "accepted {}", text);
    }
    // Bytes that aren't UTF-8: a lone byte, too long a form, a surrogate, beyond the last character, and one cut short.
    let bad: [&[u8]; 6] = [b"\"\xff\"", b"\"\x80\"", b"\"\xc0\xaf\"", b"\"\xed\xa0\x80\"", b"\"\xf4\x90\x80\x80\"", b"\"\xe2\x82\""];
    for text in bad {
        assert!(Json::parse(text, 128).is_none());
    }

    // Numbers.
    let whole = |text: &str| Decimal::new(text.as_bytes()).unwrap();
    assert_eq!(whole("18446744073709551615").as_u64(), Some(u64::MAX));
    assert_eq!(whole("18446744073709551616").as_u64(), None);
    assert_eq!(whole("99999999999999999999999").as_u64(), None);
    assert_eq!(whole("9223372036854775807").as_i64(), Some(i64::MAX));
    assert_eq!(whole("9223372036854775808").as_i64(), None);
    assert_eq!(whole("-9223372036854775808").as_i64(), Some(i64::MIN));
    assert_eq!(whole("-9223372036854775809").as_i64(), None);
    for text in ["1.0", "1e2", "-0", "-0.0"] {
        assert!(whole(text).as_u64().is_none() && whole(text).as_i64().is_none());
    }
    assert!(whole("0").as_u64() == Some(0) && whole("0").as_i64() == Some(0) && whole("-1").as_u64().is_none());
    assert!(Decimal::new(b"").is_none() && Decimal::new(b"1 ").is_none() && Decimal::new(b"-").is_none() && Decimal::new(b"00").is_none());

    // Nesting.
    let nested = |depth: usize| [vec![b'['; depth], vec![b']'; depth]].concat();
    for depth in 0..5 {
        for limit in 0..5 {
            assert_eq!(depth > 0 && Json::parse(&nested(depth), limit).is_some(), depth > 0 && depth <= limit);
        }
    }
    assert!(Json::parse(b"1", 0).is_some() && Json::parse(b"{}", 0).is_none() && Json::parse(b"[{}]", 1).is_none());
    assert!(Json::parse(&vec![b'['; 1000000], 128).is_none());
    assert!(Json::parse("{\"a\":".repeat(200000).as_bytes(), 128).is_none());

    // Why a text was refused, and where.
    for (text, limit, trouble) in [
        ("", 9, Trouble::Syntax(0)),
        ("  ", 9, Trouble::Syntax(2)),
        ("[1, 2,]", 9, Trouble::Syntax(6)),
        ("[1 2]", 9, Trouble::Syntax(3)),
        ("[1, tru]", 9, Trouble::Syntax(4)),
        ("[1", 9, Trouble::Syntax(2)),
        ("{\"a\" 1}", 9, Trouble::Syntax(5)),
        ("{\"a\": 1, b: 2}", 9, Trouble::Syntax(9)),
        ("{\"a\": \"\\q\"}", 9, Trouble::Syntax(6)),
        ("1 2", 9, Trouble::Syntax(2)),
        ("[[1]]", 1, Trouble::TooDeep(1)),
        ("{\"a\": {}", 1, Trouble::TooDeep(6)),
        ("[1, x, []]", 1, Trouble::Syntax(4)),
        ("[[[", 3, Trouble::Syntax(3)),
        ("[[[", 2, Trouble::TooDeep(2)),
    ] {
        assert!(Json::parse_or_explain(text.as_bytes(), limit).err() == Some(trouble), "{}", text);
    }
    assert!(Json::parse_or_explain(b"[1]", 1).is_ok());

    let mut random = Random::new(61);
    for _ in 0..1000 {
        let n = random.next() >> random.below(64);
        assert_eq!(Decimal::from_u64(n).as_bytes(), n.to_string().as_bytes());
        assert_eq!(Decimal::from_u64(n).as_u64(), Some(n));
        let i = n as i64;
        assert_eq!(Decimal::from_i64(i).as_bytes(), i.to_string().as_bytes());
        assert_eq!(Decimal::from_i64(i).as_i64(), Some(i));
    }
    assert_eq!(Decimal::from_i64(i64::MIN).as_bytes(), i64::MIN.to_string().as_bytes());
    let marks = b"[]{},:\"\\ue0123456789-+.tfn \n\x00\x80\xff";
    for _ in 0..1500 {
        let mut text = String::new();
        space(&mut random, &mut text);
        let (made, depth) = value(&mut random, 4, &mut text);
        space(&mut random, &mut text);
        let found = Json::parse(text.as_bytes(), depth).unwrap();
        assert!(same(&found, &made), "{}", text);
        assert!(depth == 0 || Json::parse(text.as_bytes(), depth - 1).is_none());
        if depth > 0 {
            match Json::parse_or_explain(text.as_bytes(), depth - 1) {
                Err(Trouble::TooDeep(at)) => assert!(text.as_bytes()[at] == b'[' || text.as_bytes()[at] == b'{'),
                _ => panic!("{}", text),
            }
        }
        let printed = made.print();
        assert!(same(&Json::parse(printed.as_bytes(), depth).unwrap(), &made), "{}", printed);
        // A text that something went wrong with: whatever is still read can be printed and read again.
        let mut broken = text.into_bytes();
        for _ in 0..1 + random.below(2) {
            if !broken.is_empty() {
                let i = random.below(broken.len());
                broken[i] = marks[random.below(marks.len())];
            }
        }
        if let Err(trouble) = Json::parse_or_explain(&broken, 128) {
            assert!(matches!(trouble, Trouble::Syntax(at) if at <= broken.len()));
        }
        if let Some(read) = Json::parse(&broken, 128) {
            assert!(same(&Json::parse(read.print().as_bytes(), 128).unwrap(), &read));
        }
    }
}
