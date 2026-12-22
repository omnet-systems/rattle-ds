use crate::support::Random;
use rattle_ds::history::History;

/// Against a plain list of all the values, with the place of the present one.
pub fn test() {
    let mut random = Random::new(311);
    for limit in [0usize, 1, 3, 1000] {
        let mut history = History::new(0usize, limit);
        let mut line = vec![0usize];
        let mut at = 0;
        for step in 1..5000 {
            match random.below(5) {
                0..=1 => {
                    history.change(step);
                    line.truncate(at + 1);
                    line.push(step);
                    if at == limit {
                        line.remove(0);
                    } else {
                        at += 1;
                    }
                }
                2..=3 => {
                    assert_eq!(history.undo(), at > 0);
                    at = at.saturating_sub(1);
                }
                _ => {
                    assert_eq!(history.redo(), at + 1 < line.len());
                    at = (at + 1).min(line.len() - 1);
                }
            }
            assert_eq!(*history.current(), line[at]);
            assert_eq!((history.undo_count(), history.redo_count()), (at, line.len() - 1 - at));
        }
    }
}
