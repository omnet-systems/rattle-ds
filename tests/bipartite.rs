use crate::support::Random;
use rattle_ds::bipartite::two_sides;
use rattle_ds::graph::Graph;

/// Against trying every way to put a few nodes on two sides, and against known sides for many.
pub fn test() {
    let mut random = Random::new(17);
    let (mut some, mut none) = (0, 0);
    for round in 0..600usize {
        let size = 1 + round % 9;
        let edges: Vec<(usize, usize, u64)> = (0..random.below(size + 3)).map(|_| (random.below(size), random.below(size), 1)).collect();
        let exists = (0..1usize << size).any(|sides| edges.iter().all(|e| (sides >> e.0 ^ sides >> e.1) & 1 == 1));
        match two_sides(&Graph::from_edges(size, &edges)) {
            None => {
                assert!(!exists);
                none += 1;
            }
            Some(sides) => {
                assert_eq!(sides.len(), size);
                assert!(edges.iter().all(|e| sides[e.0] != sides[e.1]));
                some += 1;
            }
        }
    }
    assert!(some > 50 && none > 50);
    let hidden: Vec<bool> = (0..2000).map(|_| random.below(2) == 1).collect();
    let mut edges: Vec<(usize, usize, u64)> = (0..5000)
        .map(|_| (random.below(2000), random.below(2000), 1))
        .filter(|e| hidden[e.0] != hidden[e.1])
        .collect();
    let sides = two_sides(&Graph::from_edges(2000, &edges)).unwrap();
    assert!(edges.iter().all(|e| sides[e.0] != sides[e.1]));
    edges.push((7, 7, 1));
    assert!(two_sides(&Graph::from_edges(2000, &edges)).is_none());
}
