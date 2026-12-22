use crate::support::Random;
use rattle_ds::point_index::PointIndex;

fn far(a: (i32, i32), b: (i32, i32)) -> i128 {
    let x = a.0 as i128 - b.0 as i128;
    let y = a.1 as i128 - b.1 as i128;
    x * x + y * y
}

pub fn test() {
    let shops = PointIndex::new(vec![(0, 0), (10, 0), (10, 10), (3, 4)]);
    assert_eq!(shops.nearest((8, 1)), Some(1));
    assert_eq!(shops.nearest((5, 0)), Some(3));
    let mut found = shops.in_box((2, 0), (10, 5));
    found.sort();
    assert_eq!(found, vec![1, 3]);

    let mut random = Random::new(48);
    for round in 0..200usize {
        let n = if round < 20 { round } else { random.below(400) };
        // Small ranges give many equal points and equal distances, and the last one all of `i32`.
        let wide = [3usize, 20, 1000, 1 << 32][round % 4];
        let mut place = || {
            let mut one = || if wide == 1 << 32 { (random.below(wide) as i64 - (1i64 << 31)) as i32 } else { random.below(wide) as i32 - (wide / 2) as i32 };
            (one(), one())
        };
        let points: Vec<(i32, i32)> = (0..n).map(|_| place()).collect();
        let index = PointIndex::new(points.clone());
        assert_eq!(index.len(), n);
        assert_eq!(index.is_empty(), n == 0);
        assert!(index.points() == points.as_slice());
        let mut places = vec![(i32::MIN, i32::MAX), (i32::MAX, i32::MIN), (0, 0)];
        places.extend((0..60).map(|_| place()));
        for to in places.iter() {
            let naive = (0..n).min_by_key(|i| (far(points[*i], *to), *i));
            assert_eq!(index.nearest(*to), naive);
        }
        for pair in places.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let low = (a.0.min(b.0), a.1.min(b.1));
            let high = (a.0.max(b.0), a.1.max(b.1));
            for (low, high) in [(low, high), (a, b)] {
                let mut found = index.in_box(low, high);
                found.sort();
                let naive: Vec<usize> =
                    (0..n).filter(|i| low.0 <= points[*i].0 && points[*i].0 <= high.0 && low.1 <= points[*i].1 && points[*i].1 <= high.1).collect();
                assert_eq!(found, naive);
            }
        }
    }
}
