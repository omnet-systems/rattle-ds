//! The shortest way out of a maze.
//!
//! 1. `graph` holds the cells, with arcs between neighbours that aren't walls.
//! 2. `bfs` finds a shortest path, and what can't be reached.
//! 3. `sieve` tells which cells of the path have a prime number, just for the puzzle.
//!
//! An AI assistant wrote this program at its first try. It had seen only `llms.txt` and the problem.

use rattle_ds::bfs::{shortest_path, steps_from};
use rattle_ds::graph::Graph;
use rattle_ds::sieve::prime_table;

fn main() {
    let map: [&[u8]; 5] = [
        b"S.#.....",
        b"..#.###.",
        b"....#...",
        b".##.#.##",
        b"...#...E",
    ];

    let rows = map.len();
    let cols = map[0].len();
    let total = rows * cols;

    let mut start = 0;
    let mut exit = 0;
    let mut edges = Vec::new();

    for r in 0..rows {
        for c in 0..cols {
            let cell = map[r][c];
            if cell == b'#' {
                continue;
            }
            let u = r * cols + c;
            if cell == b'S' {
                start = u;
            } else if cell == b'E' {
                exit = u;
            }
            if r + 1 < rows && map[r + 1][c] != b'#' {
                let v = (r + 1) * cols + c;
                edges.push((u, v, 1));
                edges.push((v, u, 1));
            }
            if c + 1 < cols && map[r][c + 1] != b'#' {
                let v = r * cols + (c + 1);
                edges.push((u, v, 1));
                edges.push((v, u, 1));
            }
        }
    }

    let graph = Graph::from_edges(total, &edges);
    let path = shortest_path(&graph, start, exit);
    let steps = steps_from(&graph, start);
    let primes = prime_table(total);

    let mut unreachable = 0usize;
    for r in 0..rows {
        for c in 0..cols {
            if map[r][c] != b'#' && steps[r * cols + c].is_none() {
                unreachable += 1;
            }
        }
    }

    match path {
        Some(nodes) => {
            println!("moves: {}", nodes.len().saturating_sub(1));
            let formatted: Vec<String> = nodes
                .iter()
                .map(|&u| format!("{},{}", u / cols, u % cols))
                .collect();
            println!("path: {}", formatted.join(" "));
            println!("unreachable: {}", unreachable);
            let prime_cells = nodes.iter().filter(|&&u| primes[u]).count();
            println!("prime cells: {}", prime_cells);
        }
        None => {
            println!("moves: none");
            println!("path: ");
            println!("unreachable: {}", unreachable);
            println!("prime cells: 0");
        }
    }
}
