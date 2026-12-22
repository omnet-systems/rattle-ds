use crate::support::Random;
use rattle_ds::rectangles::union_area;

type Rectangle = ((i32, i32), (i32, i32));

fn by_hand(rectangles: &[Rectangle]) -> u64 {
    let inside = |a: i32, b: i32, x: i32| a.min(b) <= x && x < a.max(b);
    let mut count = 0;
    for x in -4..12 {
        for y in -4..12 {
            count += rectangles.iter().any(|&(a, b)| inside(a.0, b.0, x) && inside(a.1, b.1, y)) as u64;
        }
    }
    count
}

pub fn test() {
    assert_eq!(union_area(&[]), 0);
    assert_eq!(union_area(&[((0, 0), (4, 3)), ((2, 1), (6, 5))]), 24);
    assert_eq!(union_area(&[((4, 3), (0, 0)), ((0, 3), (4, 0))]), 12);
    assert_eq!(union_area(&[((4, 3), (4, 9)), ((1, 1), (1, 1))]), 0);
    let (low, high) = (i32::MIN, i32::MAX);
    let side = 4_294_967_295u64;
    assert_eq!(union_area(&[((low, high), (high, low))]), side * side);
    assert_eq!(union_area(&[((low, low), (high, low + 1)), ((low, low), (low + 1, high))]), 2 * side - 1);
    let mut random = Random::new(59);
    for _ in 0..3000 {
        let at = |random: &mut Random| random.below(15) as i32 - 4;
        let rectangles = (0..random.below(9))
            .map(|_| ((at(&mut random), at(&mut random)), (at(&mut random), at(&mut random))))
            .collect::<Vec<Rectangle>>();
        assert_eq!(union_area(&rectangles), by_hand(&rectangles), "{rectangles:?}");
    }
}
