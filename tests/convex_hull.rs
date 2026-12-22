use crate::support::Random;
use rattle_ds::convex_hull::convex_hull;
use rattle_ds::orientation::{cross, on_segment};

type Point = (i32, i32);

/// The corners by the definition: a point is one just when it is on no segment between two others and in no
/// triangle of three.
fn corners(points: &[Point]) -> Vec<Point> {
    let mut distinct = points.to_vec();
    distinct.sort();
    distinct.dedup();
    let inside = |p: Point| {
        let others = || distinct.iter().filter(move |&&q| q != p);
        others().any(|&a| {
            others().any(|&b| {
                on_segment(p, a, b)
                    || others().any(|&c| cross(a, b, p) > 0 && cross(b, c, p) > 0 && cross(c, a, p) > 0)
            })
        })
    };
    distinct.iter().copied().filter(|&p| !inside(p)).collect()
}

pub fn test() {
    assert_eq!(convex_hull(&[]), []);
    assert_eq!(convex_hull(&[(5, 5), (5, 5)]), [(5, 5)]);
    assert_eq!(convex_hull(&[(0, 0), (4, 0), (2, 1), (4, 4), (0, 4), (2, 0)]), [(0, 0), (4, 0), (4, 4), (0, 4)]);
    assert_eq!(convex_hull(&[(3, 3), (1, 1), (2, 2), (1, 1)]), [(1, 1), (3, 3)]);
    assert_eq!(convex_hull(&[(1, 5), (1, -5), (1, 0)]), [(1, -5), (1, 5)]);
    let mut random = Random::new(43);
    for round in 0..600 {
        let side = 2 + round % 9;
        let points = (0..random.below(12)).map(|_| (random.below(side) as i32 - 3, random.below(side) as i32 - 3)).collect::<Vec<_>>();
        let hull = convex_hull(&points);
        let mut sorted = hull.clone();
        sorted.sort();
        assert_eq!(sorted, corners(&points), "{points:?}");
        for i in 0..hull.len() {
            let (a, b, c) = (hull[i], hull[(i + 1) % hull.len()], hull[(i + 2) % hull.len()]);
            assert!(hull.len() < 3 || cross(a, b, c) > 0);
            assert!(points.iter().all(|&p| cross(a, b, p) >= 0));
        }
    }
    // The corners of the plane, and points that are almost on one line.
    let (low, high) = (i32::MIN, i32::MAX);
    let square = [(low, low), (high, low), (high, high), (low, high)];
    let mut points = square.to_vec();
    points.extend((0..1000).map(|_| (random.next() as i32, random.next() as i32)));
    assert_eq!(convex_hull(&points), square);
    assert_eq!(convex_hull(&[(low, low), (0, 0), (high, high)]), [(low, low), (high, high)]);
    assert_eq!(convex_hull(&[(low, low), (0, 1), (high, high)]), [(low, low), (high, high), (0, 1)]);
}
