//! Times the sorts: `scripts/run bench/sorts.rs [NAME]`. bench/sorts_baseline.rs times Rust's own.

mod sorts_data;

use rattle_ds::merge_sort::merge_sort;
use rattle_ds::quick_sort::quick_sort;
use rattle_ds::radix_sort::radix_sort;
use sorts_data::time;

fn main() {
    let only = std::env::args().nth(1).unwrap_or(String::new());
    let wanted = |name: &str| only.is_empty() || only.as_str() == name;
    if wanted("quick_sort") {
        time("quick_sort", quick_sort);
    }
    if wanted("merge_sort") {
        time("merge_sort", merge_sort);
    }
    if wanted("radix_sort") {
        time("radix_sort", radix_sort);
    }
    if wanted("rattle") {
        time("rattle unstable", |items| items.sort_unstable());
        time("rattle stable", |items| items.sort());
    }
}
