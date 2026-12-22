//! Times Rust's own searches: `rustc -O bench/searches_baseline.rs -o build/baseline && build/baseline`.

mod searches_data;

use searches_data::time;

fn main() {
    time("partition_point <", |items, key| items.partition_point(|x| x < key));
    time("partition_point <=", |items, key| items.partition_point(|x| x <= key));
    time("binary_search", |items, key| items.binary_search(key).unwrap_or_else(|at| at));
}
