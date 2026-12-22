use crate::support::Random;
use rattle_ds::html_escape::{escape, unescape};

pub fn test() {
    assert_eq!(escape("<b>Ann's</b>").as_str(), "&lt;b&gt;Ann&#39;s&lt;/b&gt;");
    assert_eq!(escape("\"é&😀\"").as_str(), "&quot;é&amp;😀&quot;");
    assert_eq!(escape("").as_str(), "");
    assert_eq!(unescape("1 &lt; 2 &amp;&amp; x").as_str(), "1 < 2 && x");
    assert_eq!(unescape("&amp;lt; &quot;&#39;&apos;&#x27;&gt;").as_str(), "&lt; \"'''>");
    // What isn't one of the seven names stays.
    for text in ["&", "&&", "&am", "&amp", "&lt", "&#39", "&#40;", "&eacute;", "&AMP;", "& lt;", "é&", "&é;"] {
        assert_eq!(unescape(text).as_str(), text);
    }
    let pieces = ["&", "<", ">", "\"", "'", "amp;", "lt;", "#39;", "&amp;", "&apos;", "a", " ", "é", "€", "😀", ";", "#"];
    let mut random = Random::new(71);
    for _ in 0..2000 {
        let text: String = (0..random.below(12)).map(|_| pieces[random.below(pieces.len())]).collect();
        let safe = escape(&text);
        let model = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;");
        assert_eq!(safe.as_str(), model);
        assert_eq!(unescape(safe.as_str()).as_str(), text);
        let model = text.replace("&lt;", "<").replace("&#39;", "'").replace("&apos;", "'").replace("&amp;", "&");
        assert_eq!(unescape(&text).as_str(), model);
    }
}
