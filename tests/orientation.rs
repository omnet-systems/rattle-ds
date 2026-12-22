use crate::support::Random;
use rattle_ds::orientation::{cross, on_segment, orientation, segments_meet};
use std::cmp::Ordering;

type Point = (i32, i32);

/// Tries every point of both segments with a small denominator, which is enough on a small grid.
fn meet(a: Point, b: Point, c: Point, d: Point) -> bool {
    let at = |from: i32, to: i32, part: i32, whole: i32| whole * from + part * (to - from);
    (1..=18).any(|m| {
        (0..=m).any(|s| {
            let there = (at(a.0, b.0, s, m), at(a.1, b.1, s, m));
            (0..=m).any(|t| there == (at(c.0, d.0, t, m), at(c.1, d.1, t, m)))
        })
    })
}

pub fn test() {
    let mut random = Random::new(41);
    let mut found = [0, 0];
    for _ in 0..4000 {
        let mut point = || (random.below(4) as i32 - 1, random.below(4) as i32 - 2);
        let (a, b, c, d) = (point(), point(), point(), point());
        assert_eq!(segments_meet(a, b, c, d), meet(a, b, c, d), "{a:?} {b:?} {c:?} {d:?}");
        assert_eq!(on_segment(a, b, c), meet(a, a, b, c), "{a:?} {b:?} {c:?}");
        let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        assert_eq!(cross(a, b, c), area as i128);
        assert_eq!(orientation(a, b, c), area.cmp(&0));
        found[segments_meet(a, b, c, d) as usize] += 1;
    }
    assert!(found[0] > 500 && found[1] > 500);
    // The corners of the plane.
    let (low, high) = (i32::MIN, i32::MAX);
    let side = u32::MAX as i128;
    assert_eq!(cross((low, low), (high, low), (high, high)), side * side);
    assert_eq!(cross((low, low), (high, low), (low, high)), side * side);
    assert_eq!(cross((low, high), (high, low), (high, high)), side * side);
    assert_eq!(cross((high, high), (high, low), (low, high)), -side * side);
    assert_eq!(orientation((low, low), (0, 0), (high, high)), Ordering::Equal);
    assert_eq!(orientation((low, low), (0, 0), (high, high - 1)), Ordering::Less);
    assert!(segments_meet((low, low), (high, high), (low, high), (high, low)));
    assert!(!segments_meet((low, low), (0, 0), (low, high), (high, 0)));
    assert!(on_segment((0, 0), (low, low), (high, high)));
    assert!(!on_segment((0, 1), (low, low), (high, high)));
}
