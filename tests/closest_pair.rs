use crate::support::Random;
use rattle_ds::closest_pair::{closest_pair, square_of_distance};

type Point = (i32, i32);

fn least(points: &[Point]) -> Option<i128> {
    (0..points.len()).flat_map(|i| (0..i).map(move |j| square_of_distance(points[i], points[j]))).min()
}

pub fn test() {
    let points = [(0, 0), (9, 1), (4, 7), (8, 3), (20, 2)];
    assert_eq!(closest_pair(&points), Some((1, 3)));
    assert_eq!(square_of_distance(points[1], points[3]), 5);
    assert_eq!(closest_pair(&[]), None);
    assert_eq!(closest_pair(&[(3, 4)]), None);
    assert_eq!(closest_pair(&[(3, 4), (0, 0), (3, 4)]), Some((0, 2)));
    let (low, high) = (i32::MIN, i32::MAX);
    assert_eq!(closest_pair(&[(low, low), (high, high)]), Some((0, 1)));
    let side = 4_294_967_295i128;
    assert_eq!(square_of_distance((low, low), (high, high)), 2 * side * side);
    let mut random = Random::new(47);
    for size in 0..110 {
        for (wide, tall) in [(5, 5), (1000, 1000), (1, 5000), (5000, 1), (3, 4000), (1_000_000, 1_000_000)] {
            let points = (0..size).map(|_| (random.below(wide) as i32 - 2, random.below(tall) as i32 - 2)).collect::<Vec<_>>();
            let found = closest_pair(&points);
            assert!(found.is_none_or(|(i, j)| i < j));
            assert_eq!(found.map(|(i, j)| square_of_distance(points[i], points[j])), least(&points), "{points:?}");
        }
    }
}
