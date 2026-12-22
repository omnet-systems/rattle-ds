//! Times the searches: `scripts/run bench/searches.rs`. bench/searches_baseline.rs times Rust's own.

mod searches_data;

use rattle_ds::search::{exponential_search, lower_bound, upper_bound};
use searches_data::time;

fn main() {
    time("lower_bound", lower_bound);
    time("upper_bound", upper_bound);
    time("exponential_search", exponential_search);
}
