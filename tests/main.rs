// Written by scripts/index.
mod support;
mod bfs;
mod bit_set;
mod difference;
mod fenwick;
mod gcd;
mod graph;
mod heap;
mod indexed_heap;
mod kmp;
mod max_subarray;
mod min_queue;
mod min_stack;
mod mod_pow;
mod prefix_sum;
mod primality;
mod ring_buffer;
mod search;
mod sieve;
mod sparse_set;
mod union_find;
mod z_function;

fn main() {
    let only = std::env::args().nth(1);
    support::run("bfs", &only, bfs::test);
    support::run("bit_set", &only, bit_set::test);
    support::run("difference", &only, difference::test);
    support::run("fenwick", &only, fenwick::test);
    support::run("gcd", &only, gcd::test);
    support::run("graph", &only, graph::test);
    support::run("heap", &only, heap::test);
    support::run("indexed_heap", &only, indexed_heap::test);
    support::run("kmp", &only, kmp::test);
    support::run("max_subarray", &only, max_subarray::test);
    support::run("min_queue", &only, min_queue::test);
    support::run("min_stack", &only, min_stack::test);
    support::run("mod_pow", &only, mod_pow::test);
    support::run("prefix_sum", &only, prefix_sum::test);
    support::run("primality", &only, primality::test);
    support::run("ring_buffer", &only, ring_buffer::test);
    support::run("search", &only, search::test);
    support::run("sieve", &only, sieve::test);
    support::run("sparse_set", &only, sparse_set::test);
    support::run("union_find", &only, union_find::test);
    support::run("z_function", &only, z_function::test);
}
