use crate::support::Random;
use rattle_ds::convex_hull::convex_hull;
use rattle_ds::orientation::{cross, on_segment};
use rattle_ds::polygon::{contains, twice_area};

type Point = (i32, i32);

/// The rule by fractions: how many sides have a point of the same height further to the right.
fn by_hand(corners: &[Point], p: Point) -> bool {
    let mut count = 0;
    for i in 0..corners.len() {
        let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
        if on_segment(p, a, b) {
            return true;
        }
        if (a.1 > p.1) != (b.1 > p.1) {
            let x = a.0 as f64 + (p.1 - a.1) as f64 * (b.0 - a.0) as f64 / (b.1 - a.1) as f64;
            count += (x > p.0 as f64) as u32;
        }
    }
    count % 2 == 1
}

pub fn test() {
    let corners = [(0, 0), (4, 0), (4, 3), (0, 3)];
    assert_eq!(twice_area(&corners), 24);
    assert!(contains(&corners, (1, 1)) && contains(&corners, (4, 2)) && contains(&corners, (0, 0)));
    assert!(!contains(&corners, (5, 2)) && !contains(&corners, (-1, 0)) && !contains(&corners, (-1, 3)));
    assert_eq!(twice_area(&[]), 0);
    assert_eq!(twice_area(&[(3, 4)]), 0);
    assert_eq!(twice_area(&[(3, 4), (7, 9)]), 0);
    assert!(!contains(&[], (0, 0)));
    assert!(contains(&[(3, 4)], (3, 4)) && !contains(&[(3, 4)], (3, 5)));
    let (low, high) = (i32::MIN, i32::MAX);
    let all = [(low, low), (high, low), (high, high), (low, high)];
    assert_eq!(twice_area(&all), 2 * 4_294_967_295i128 * 4_294_967_295);
    assert!(contains(&all, (0, 0)) && contains(&all, (high, high)));
    // A notch: the ray goes out, in and out again, and passes corners.
    let notch = [(0, 0), (6, 0), (6, 4), (4, 2), (2, 2), (0, 4)];
    assert!(contains(&notch, (1, 2)) && contains(&notch, (5, 2)) && !contains(&notch, (3, 3)) && contains(&notch, (3, 2)));
    let mut random = Random::new(53);
    for _ in 0..3000 {
        let size = random.below(9);
        let corners = (0..size).map(|_| (random.below(8) as i32, random.below(8) as i32)).collect::<Vec<Point>>();
        for _ in 0..12 {
            let p = (random.below(9) as i32 - 1, random.below(9) as i32 - 1);
            assert_eq!(contains(&corners, p), by_hand(&corners, p), "{corners:?} {p:?}");
        }
        let mut turned = corners.clone();
        turned.reverse();
        assert_eq!(twice_area(&turned), -twice_area(&corners));
        let hull = convex_hull(&corners);
        assert!(hull.len() < 3 || twice_area(&hull) > 0);
        assert!(hull.is_empty() || corners.iter().all(|&p| contains(&hull, p)));
        if corners.len() == 3 {
            assert_eq!(twice_area(&corners), cross(corners[0], corners[1], corners[2]));
        }
    }
}
