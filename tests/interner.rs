use crate::support::Random;
use rattle_ds::interner::Interner;

/// Against a list that is searched from its start.
pub fn test() {
    let mut random = Random::new(313);
    let words: Vec<String> = (0..300).map(|i| (i * 7919 % 1000).to_string()).collect();
    for range in [1usize, 20, 300] {
        let mut names: Interner<&str> = Interner::new();
        let mut naive: Vec<&str> = vec![];
        for _ in 0..1500 {
            let word = words[random.below(range)].as_str();
            let place = naive.iter().position(|w| *w == word);
            if random.below(3) == 0 {
                assert_eq!(names.find(&word), place);
            } else {
                assert_eq!(names.number_of(word), place.unwrap_or(naive.len()));
                if place.is_none() {
                    naive.push(word);
                }
            }
            let number = random.below(range + 2);
            assert_eq!(names.name_of(number), naive.get(number));
            assert_eq!((names.len(), names.is_empty()), (naive.len(), naive.is_empty()));
        }
        assert_eq!(names.as_slice(), naive);
    }
}
