# Speed

This library's proved code against Rust and C++, on the same data, with one thread. All three gave the same answers.

| | faster | about the same | slower |
|---|---:|---:|---:|
| than Rust, in 24 tasks | 8 | 10 | 6 |
| than C++, in 24 tasks | 15 | 4 | 5 |

"About the same" is within 10%.

| Task | What it does | rattle-ds, ms | Rust, ms | C++, ms | against Rust | against C++ |
|---|---|---:|---:|---:|---|---|
| `sort` | 250,000 random u64 | 4.53 | 3.62 | 14.02 | 1.25× slower | **3.1× faster** |
| `sort_short` | 2,500 slices of 100 random u64 | 2.83 | 1.93 | 5.72 | 1.47× slower | **2.0× faster** |
| `stable_sort` | 250,000 random u64 | 6.04 | 5.04 | 16.69 | 1.20× slower | **2.8× faster** |
| `radix_sort` | 250,000 random numbers below 2^32 | 2.83 | 2.82 | 2.94 | same | same |
| `binary_search` | 200,000 searches in 100,000 numbers | 4.44 | 4.45 | 17.39 | same | **3.9× faster** |
| `heap` | 100,000 pushes, then pops | 4.59 | 5.16 | 6.18 | 1.12× faster | 1.35× faster |
| `union_find` | 200,000 unions and 200,000 questions, 150,000 nodes | 3.15 | 3.97 | 3.74 | 1.26× faster | 1.19× faster |
| `prefix_sums` | 100,000 numbers, 100,000 sums | 0.35 | 0.37 | 0.18 | same | 1.90× slower |
| `fenwick` | 100,000 numbers, 100,000 changes and sums | 3.19 | 3.08 | 2.77 | same | 1.15× slower |
| `segment_tree` | 100,000 numbers, 100,000 changes and minima | 12.24 | 12.69 | 12.19 | same | same |
| `bit_set` | 500,000 inserts of 4,000,000, count, visit, 500,000 questions | 1.88 | 2.03 | 1.96 | same | same |
| `ordered_map` | 50,000 inserts, 100,000 gets, 50,000 removes | 16.42 | 16.58 | 26.05 | same | 1.59× faster |
| `small_map` | 3,300 keys, 200,000 gets | 2.92 | 10.07 | 13.25 | **3.5× faster** | **4.5× faster** |
| `lru_cache` | 200,000 gets, 5,000 places | 18.62 | 6.55 | 10.68 | 2.84× slower | 1.74× slower |
| `lru_cache_ordered` | the same | 18.59 | 33.09 | 47.80 | 1.78× faster | **2.6× faster** |
| `bfs` | 25,000 nodes, 200,000 arcs | 1.05 | 1.00 | 0.82 | same | 1.29× slower |
| `dijkstra` | the same graph | 4.59 | 5.07 | 5.69 | 1.10× faster | 1.24× faster |
| `spanning_tree` | 25,000 nodes, 200,000 edges | 8.44 | 7.03 | 13.78 | 1.20× slower | 1.63× faster |
| `text_search` | 24 letters in 2,000,000 random ones of 2 kinds | 9.33 | 9.06 | 11.66 | same | 1.25× faster |
| `text_search_worst` | 200 letters in 100,000 equal ones | 0.16 | 6.86 | 9.17 | **43.0× faster** | **57.5× faster** |
| `edit_distance` | two words of 3,000 letters | 9.50 | 8.72 | 14.41 | same | 1.52× faster |
| `knapsack` | 250 items, capacity 20,000 | 1.25 | 4.94 | 1.37 | **4.0× faster** | same |
| `sieve` | the primes below 5,000,000 | 15.07 | 17.10 | 18.94 | 1.13× faster | 1.26× faster |
| `mod_pow` | 5,000 powers of 64-bit numbers | 2.42 | 2.09 | 2.07 | 1.16× slower | 1.17× slower |

## Read this with care

- **What it is compared with.** Rust and C++ use their standard libraries where those have the thing, such as `sort_unstable`, `BTreeMap` and `std::map`. Where they don't, it is plain code that we wrote ourselves. That is so for `radix_sort`, `union_find`, `prefix_sums`, `fenwick`, `segment_tree`, `bit_set`, `bfs`, `dijkstra`, `spanning_tree`, `edit_distance`, `knapsack`, `sieve`, `mod_pow`, and in Rust also for `text_search`, `text_search_worst`. A specialised library, or someone who tunes one of them for days, could be faster.
- **`text_search_worst`** is an input chosen to be bad for a simple search. It shows what the KMP algorithm guards against, and not a usual text: that is `text_search`.
- **`lru_cache` is slower on purpose.** The caches that it is compared with find keys by a hash. Ours goes by their order, so it has no slow case for anyone to look for: `std::unordered_map` can be slowed down with chosen keys, and Rust's `HashMap` guards against that with a random seed. If you need the fastest cache, use a hash. `lru_cache_ordered` compares it with caches that go by order too.
- **`small_map`** compares a sorted array with trees: it is quick to read but slow to change when it is large.
- **It is one laptop**, and one size for each task. Other sizes and processors will give other results.

## How it was measured

On 2026-12-22, on an Intel(R) Core(TM) 7 150U with little else running. Each time is the median of 15 rounds, in which the three programs took turns on one core. A second run gave medians within 1.4% of the first. Every single time is in [`bench/results`](bench/results).

- rattle-ds: proved, then built by `rattle verdict -O3 --whole-program`, which targets x86-64-v3
- Rust: rustc 1.96.0, `rustc -O -C target-cpu=x86-64-v3`
- C++: g++ 15.2.0, `g++ -std=c++23 -O3 -march=x86-64-v3`

Run it yourself with `scripts/bench`. It needs `rustc` and `g++`.
