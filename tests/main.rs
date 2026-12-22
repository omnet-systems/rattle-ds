// Written by scripts/index.
mod support;
mod ring_buffer;
mod search;
mod union_find;

fn main() {
    let only = std::env::args().nth(1);
    support::run("ring_buffer", &only, ring_buffer::test);
    support::run("search", &only, search::test);
    support::run("union_find", &only, union_find::test);
}
