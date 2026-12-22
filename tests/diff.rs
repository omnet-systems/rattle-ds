use crate::support::Random;
use rattle_ds::diff::{apply, diff, Edit};

/// The least number of lines to remove and insert, by the plain recurrence.
fn least(old: &[&[u8]], new: &[&[u8]]) -> usize {
    let mut row: Vec<usize> = (0..=new.len()).collect();
    for i in 0..old.len() {
        let mut next = vec![i + 1];
        for j in 0..new.len() {
            next.push(if old[i] == new[j] { row[j] } else { 1 + row[j + 1].min(next[j]) });
        }
        row = next;
    }
    row[new.len()]
}

fn check(old: &[u8], new: &[u8]) {
    let script = diff(old, new);
    assert_eq!(apply(old, script.as_slice()).unwrap().as_slice(), new);
    let mut changes = 0;
    for i in 0..script.len() {
        match &script[i] {
            Edit::Keep => {}
            Edit::Remove => changes += 1,
            Edit::Insert(line) => {
                changes += 1;
                let line = line.as_slice();
                assert!(!line.is_empty() && !line[..line.len() - 1].contains(&b'\n'));
            }
        }
    }
    let (a, b): (Vec<&[u8]>, Vec<&[u8]>) = (old.split_inclusive(|c| *c == b'\n').collect(), new.split_inclusive(|c| *c == b'\n').collect());
    assert_eq!(changes, least(&a, &b));
}

pub fn test() {
    let script = diff(b"a\nb\nc\n", b"a\nx\nc\n");
    assert!(script.len() == 4 && matches!(script[0], Edit::Keep) && matches!(script[1], Edit::Remove) && matches!(script[3], Edit::Keep));
    assert!(matches!(&script[2], Edit::Insert(line) if line.as_slice() == b"x\n"));
    assert!(apply(b"a\nb\nc\nd\n", script.as_slice()).is_none() && apply(b"a\nb\n", script.as_slice()).is_none());
    assert!(apply(b"", script.as_slice()).is_none() && diff(b"", b"").is_empty());
    for (old, new) in [("", "a"), ("a", ""), ("a", "a\n"), ("a\n", "a"), ("\n\n", "\n"), ("a\na\na\n", "a\n"), ("a\nb\n", "b\na\n")] {
        check(old.as_bytes(), new.as_bytes());
    }
    let mut random = Random::new(79);
    for _ in 0..1500 {
        let letters = 2 + random.below(4);
        let mut text = |most: usize| -> Vec<u8> {
            (0..random.below(most)).map(|_| if random.below(2) == 0 { b'\n' } else { b'a' + random.below(letters) as u8 }).collect()
        };
        let (old, new, front, back) = (text(20), text(20), text(8), text(8));
        check(&old, &new);
        check(&[&front[..], &old, &back].concat(), &[&front[..], &new, &back].concat());
    }
}
