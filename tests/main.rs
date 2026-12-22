// Written by scripts/index.
mod support;
mod search;
mod union_find;

fn main() {
    let only = std::env::args().nth(1);
    support::run("search", &only, search::test);
    support::run("union_find", &only, union_find::test);
}
