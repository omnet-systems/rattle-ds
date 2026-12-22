//! Finds notes by their words, also when a word is spelled wrong.
//!
//! 1. `multiset` counts the words of each note, and `tree_map` keeps for each word the notes that have it.
//! 2. `edit_distance` and `select` find the nearest word, when nobody wrote the one that was asked for.
//! 3. `merge` finds the notes that have every word.
//! 4. `top_k` keeps those that have them most often.
//! 5. `aho_corasick` and `interval_set` mark the words where they stand.

use rattle_ds::aho_corasick::AhoCorasick;
use rattle_ds::edit_distance::edit_distance;
use rattle_ds::interval_set::IntervalSet;
use rattle_ds::merge::intersection;
use rattle_ds::multiset::Multiset;
use rattle_ds::select::least;
use rattle_ds::top_k::TopK;
use rattle_ds::tree_map::TreeMap;

struct Finder {
    notes: Vec<&'static str>,
    counts: Vec<Multiset<&'static str>>,
    // For each word, the notes that have it, in ascending order.
    with_word: TreeMap<&'static str, Vec<usize>>,
}

impl Finder {
    fn new(notes: &[&'static str]) -> Finder {
        let mut finder = Finder { notes: notes.to_vec(), counts: Vec::new(), with_word: TreeMap::new() };
        for (note, text) in notes.iter().enumerate() {
            let mut words = Multiset::new();
            for word in text.split(' ') {
                words.insert(word);
            }
            for &(word, _) in words.as_slice() {
                match finder.with_word.get_mut(&word) {
                    Some(list) => list.push(note),
                    None => drop(finder.with_word.insert(word, vec![note])),
                }
            }
            finder.counts.push(words);
        }
        finder
    }

    /// The word itself if a note has it, or else the nearest one that is at most 2 edits away.
    fn known(&self, asked: &str) -> Option<&'static str> {
        let mut near = Vec::new();
        for rank in 0..self.with_word.len() {
            if let Some(&(word, _)) = self.with_word.at(rank) {
                near.push((edit_distance(asked.as_bytes(), word.as_bytes()), word));
            }
        }
        let (edits, word) = *least(&near, 1).first()?;
        if edits <= 2 { Some(word) } else { None }
    }

    /// The best `count` notes that have every word, with how often they have them.
    fn find(&self, words: &[&'static str], count: usize) -> Vec<(usize, usize)> {
        let mut found: Vec<usize> = (0..self.notes.len()).collect();
        for word in words {
            found = match self.with_word.get(word) {
                Some(list) => intersection(&found, list),
                None => Vec::new(),
            };
        }
        let mut best = TopK::new(count);
        for note in found {
            best.add((words.iter().map(|word| self.counts[note].count(word)).sum(), note));
        }
        best.into_sorted_vec()
    }

    fn marked(&self, note: usize, words: &[&'static str]) -> String {
        let text = self.notes[note];
        let machine = AhoCorasick::new(words.iter().map(|word| word.as_bytes().to_vec()).collect());
        let mut places = IntervalSet::new();
        for (start, word) in machine.find_all(text.as_bytes()) {
            places.insert(start as u64, (start + words[word].len()) as u64);
        }
        let (mut out, mut at) = (String::new(), 0);
        for &(from, to) in places.ranges() {
            out = out + &text[at..from as usize] + "[" + &text[from as usize..to as usize] + "]";
            at = to as usize;
        }
        out + &text[at..]
    }
}

fn main() {
    let finder = Finder::new(&[
        "soup with lentils and carrots",
        "carrots with butter and more carrots",
        "bread with butter",
        "lentils and rice and butter",
        "carrots and rice with butter",
    ]);
    for asked in ["butter", "carots butter", "rice and lentils", "bread soup", "chocolate"] {
        println!("? {asked}");
        let mut words = Vec::new();
        for word in asked.split(' ') {
            match finder.known(word) {
                Some(known) => {
                    if known != word {
                        println!("  {word}: did you mean {known}?");
                    }
                    words.push(known);
                }
                None => println!("  {word}: no note has that"),
            }
        }
        if words.is_empty() {
            continue;
        }
        let found = finder.find(&words, 2);
        if found.is_empty() {
            println!("  no note has them all");
        }
        for (_, note) in found {
            println!("  note {note}: {}", finder.marked(note, &words));
        }
    }
}
