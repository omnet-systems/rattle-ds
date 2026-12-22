use crate::support::Random;
use rattle_ds::assignment::assignment;
use rattle_ds::grid::Grid;

/// The least cost for the rows from `row` on, with the columns in `taken` gone.
fn plain(costs: &Grid<u64>, row: usize, taken: usize) -> Option<u128> {
    if row == costs.height() {
        return Some(0);
    }
    (0..costs.width())
        .filter(|col| taken >> col & 1 == 0)
        .filter_map(|col| plain(costs, row + 1, taken | 1 << col).map(|rest| rest + *costs.get(row, col).unwrap() as u128))
        .min()
}

/// Against every assignment of small tables, and against the prices' bound on larger ones.
pub fn test() {
    let mut random = Random::new(97);
    for rows in 0..6usize {
        for cols in 0..7usize {
            for kind in 0..4 {
                let cells: Vec<u64> = (0..rows * cols)
                    .map(|_| match kind {
                        0 => random.below(3) as u64,
                        1 => random.below(1000) as u64,
                        2 => u64::MAX - random.below(5) as u64,
                        _ => if random.below(2) == 0 { u64::MAX } else { random.below(9) as u64 },
                    })
                    .collect();
                let costs = Grid::from_vec(rows, cols, cells).ok().unwrap();
                let answer = assignment(&costs);
                assert_eq!(answer.as_ref().map(|answer| answer.0), plain(&costs, 0, 0));
                if let Some((total, jobs)) = answer {
                    assert_eq!(jobs.len(), rows);
                    let mut seen = vec![false; cols];
                    let mut sum = 0;
                    for (row, &col) in jobs.iter().enumerate() {
                        assert!(!seen[col]);
                        seen[col] = true;
                        sum += *costs.get(row, col).unwrap() as u128;
                    }
                    assert_eq!(sum, total);
                }
            }
        }
    }
    // Costs `a[i] + b[j]` plus something: what is on the hidden diagonal costs nothing more.
    let size = 60;
    let shift = random.below(size);
    let (a, b): (Vec<u64>, Vec<u64>) = (0..size).map(|_| (random.below(100) as u64, random.below(100) as u64)).unzip();
    let mut cells = Vec::new();
    for i in 0..size {
        for j in 0..size {
            cells.push(a[i] + b[j] + if (i + shift) % size == j { 0 } else { random.below(50) as u64 });
        }
    }
    let costs = Grid::from_vec(size, size, cells).ok().unwrap();
    assert_eq!(assignment(&costs).unwrap().0, a.iter().chain(&b).map(|&x| x as u128).sum::<u128>());
    let drivers = Grid::from_vec(2, 3, vec![4, 1, 3, 2, 0, 5]).ok().unwrap();
    assert_eq!(assignment(&drivers), Some((3, vec![1, 0])));
}
