use crate::support::Random;
use rattle_ds::timer_queue::TimerQueue;

/// Against a plain list, where the first of the least times is what comes out.
pub fn test() {
    let mut random = Random::new(577);
    let mut timers = TimerQueue::new();
    let mut plain: Vec<(u64, usize)> = vec![];
    let mut ids = vec![];
    let mut now = 0u64;
    for value in 0..20_000usize {
        now += random.below(3) as u64;
        match random.below(5) {
            0 | 1 => {
                let due = now + random.below(60) as u64;
                let id = timers.insert(due, value).unwrap();
                assert_eq!(id.due(), due);
                ids.push((id, value));
                plain.push((due, value));
            }
            2 if !ids.is_empty() => {
                let (id, value) = ids[random.below(ids.len())];
                let at = plain.iter().position(|t| t.1 == value);
                assert_eq!(timers.cancel(id), at.map(|at| plain.remove(at).1));
            }
            _ => {
                let first = plain.iter().map(|t| t.0).min();
                assert_eq!(timers.next_due(), first);
                let due = first.filter(|&t| t <= now);
                let expect = due.map(|due| plain.remove(plain.iter().position(|t| t.0 == due).unwrap()));
                assert_eq!(timers.pop_due(now), expect);
            }
        }
        assert_eq!(timers.len(), plain.len());
        assert_eq!(timers.is_empty(), plain.is_empty());
        if random.below(3000) == 0 {
            timers.clear();
            plain.clear();
        }
    }
}
