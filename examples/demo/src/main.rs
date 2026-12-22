//! Which computers can reach each other? Joins them by cable, then asks.

use rattle_ds::union_find::UnionFind;

fn main() {
    let cables = [(0, 1), (2, 3), (1, 4), (5, 6), (4, 0)];
    let mut network = UnionFind::new(8);
    for (a, b) in cables {
        if !network.union(a, b) {
            println!("the cable {a}-{b} is spare");
        }
    }
    println!("0 reaches 4: {}", network.same(0, 4));
    println!("0 reaches 3: {}", network.same(0, 3));
}
