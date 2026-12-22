//! Times Rust's own sorts on the same numbers: `rustc -O bench/sorts_baseline.rs -o build/baseline && build/baseline`.

mod sorts_data;

use sorts_data::time;

fn main() {
    time("rust unstable", |items| items.sort_unstable());
    time("rust stable", |items| items.sort());
}
