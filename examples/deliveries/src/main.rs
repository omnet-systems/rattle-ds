//! Which van should bring which order, and along which roads, so that all vans together drive least?
//!
//! 1. `graph` holds the roads, which go both ways.
//! 2. `dijkstra` finds how far each van is from each customer, and later the way there.
//! 3. `grid` holds those distances as a table, and `assignment` picks the best order for each van.
//!
//! To give each van in turn the nearest order that is left is worse here, as the last line shows.

use rattle_ds::assignment::assignment;
use rattle_ds::dijkstra::{distances, shortest_path};
use rattle_ds::graph::Graph;
use rattle_ds::grid::Grid;

fn main() {
    let places = ["depot", "harbour", "market", "school", "station", "museum", "airport", "park"];
    // Two places and the minutes between them.
    let roads = [
        (0, 1, 7),
        (0, 2, 3),
        (0, 3, 6),
        (1, 2, 2),
        (2, 3, 4),
        (2, 4, 6),
        (3, 5, 5),
        (4, 5, 2),
        (4, 6, 15),
        (5, 6, 11),
        (3, 7, 3),
    ];
    let vans = [("Ada", 0), ("Ben", 2), ("Cleo", 5)];
    let orders = [("flowers", 3), ("books", 4), ("cake", 1), ("suitcase", 6)];

    let mut edges = Vec::new();
    for (a, b, minutes) in roads {
        edges.push((a, b, minutes));
        edges.push((b, a, minutes));
    }
    let map = Graph::from_edges(places.len(), &edges);

    // A place that no road leads to is a year away, so it is chosen only if nothing else is left.
    let far = 365 * 24 * 60;
    let mut minutes = Vec::new();
    for (_, at) in vans {
        let from_here = distances(&map, at);
        for (_, to) in orders {
            minutes.push(from_here[to].unwrap_or(far));
        }
    }
    let Ok(table) = Grid::from_vec(vans.len(), orders.len(), minutes) else {
        return;
    };

    let Some((total, chosen)) = assignment(&table) else {
        println!("there are more vans than orders");
        return;
    };
    println!("{total} minutes of driving");
    for (van, &order) in chosen.iter().enumerate() {
        let (driver, at) = vans[van];
        let (what, to) = orders[order];
        if let Some((minutes, way)) = shortest_path(&map, at, to) {
            let stops: Vec<&str> = way.iter().map(|&place| places[place]).collect();
            println!("{driver} brings the {what} in {minutes} minutes: {}", stops.join(", "));
        }
    }
    for (order, (what, _)) in orders.iter().enumerate() {
        if !chosen.contains(&order) {
            println!("the {what} has to wait for the next round");
        }
    }

    let mut left = vec![true; orders.len()];
    let mut greedy = 0;
    for van in 0..vans.len() {
        let nearest = (0..orders.len()).filter(|&order| left[order]).min_by_key(|&order| table.get(van, order));
        if let Some(order) = nearest {
            left[order] = false;
            greedy += table.get(van, order).copied().unwrap_or(far);
        }
    }
    println!("nearest first would take {greedy} minutes");
}
