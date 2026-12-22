use crate::support::Random;
use rattle_ds::grid::Grid;

pub fn test() {
    let mut random = Random::new(11);
    assert!(Grid::new(usize::MAX, 2, 0u8).is_none());
    assert!(Grid::from_vec(2, 2, vec![1, 2, 3]).is_err());
    let small = match Grid::from_vec(2, 2, vec![1, 2, 3, 4]) {
        Ok(it) => it,
        Err(_) => panic!(),
    };
    assert_eq!(small.get(1, 0), Some(&3));
    for _ in 0..50 {
        let height = random.below(9);
        let width = random.below(9);
        let mut grid = Grid::new(height, width, 7u64).unwrap();
        let mut plain = vec![vec![7u64; width]; height];
        assert_eq!(grid.height(), height);
        assert_eq!(grid.width(), width);
        for _ in 0..100 {
            let row = random.below(10);
            let col = random.below(10);
            let value = random.next();
            let inside = row < height && col < width;
            if random.below(2) == 0 {
                let was = if inside { Some(plain[row][col]) } else { None };
                assert_eq!(grid.set(row, col, value), was);
            } else if let Some(it) = grid.get_mut(row, col) {
                *it = value;
            }
            if inside {
                plain[row][col] = value;
            }
            for r in 0..11 {
                for c in 0..11 {
                    let there = if r < height && c < width { Some(&plain[r][c]) } else { None };
                    assert_eq!(grid.get(r, c), there);
                }
                let there = if r < height { Some(plain[r].as_slice()) } else { None };
                assert_eq!(grid.row(r), there);
            }
        }
        assert_eq!(grid.as_slice().len(), height * width);
    }
}
