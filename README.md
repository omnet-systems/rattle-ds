# rattle-ds

**Data structures and algorithms that are proved correct.** Written in [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like language with machine-checked proofs.

For every public function here, a proof checker has accepted that it:

- **gives the right answer**, as its contract states it, for every input and not just the tested ones;
- **never panics**, overflows or reads out of bounds;
- **always finishes**.

You need no proofs to use it. No function has a precondition, so ordinary Rust-style code can call anything with any arguments:

```rust
use rattle_ds::union_find::UnionFind;

fn main() {
    let mut network = UnionFind::new(8);
    network.union(0, 1);
    network.union(1, 4);
    println!("0 reaches 4: {}", network.same(0, 4)); // true
    println!("0 reaches 99: {}", network.same(0, 99)); // false, and no crash
}
```

There are more than 120 modules so far:

| | |
|---|---|
| **Hold things** | linked list with handles, ring buffer, bit set, sorted map and set, LRU cache, slab, two-way map, versions that stay usable |
| **Put in order** | quick, merge, heap and radix sort, binary search, priority queues, the k least |
| **Ask about ranges** | prefix sums, Fenwick tree, segment trees, sparse table, interval set |
| **Trees and text** | ranked tree map, trie, KMP, Aho-Corasick, suffix array, edit distance |
| **Graphs** | BFS, Dijkstra, Bellman-Ford, spanning tree, strong components, max flow, matching |
| **Web formats** | JSON, CSV, regular expressions, HTML escaping, URLs, text diffs, chunked HTTP bodies in pieces of any size |
| **Encode** | hex, base64, varints, CRC-32, Huffman, LZ77 |
| **Run a service** | rate limiter, firewall rules, timers, consistent hashing, caches that expire, top k |
| **Be exact** | big numbers, fractions, convex hull, closest pair |
| **Choose and count** | knapsack, scheduling, coin change, primes, modular powers |

The basic structures are in Rattle's own standard library, proved, with the names that they have in Rust: `Vec` (also a stack), `VecDeque` (a queue with two ends), `LinkedList` (doubly linked), `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet` and `BinaryHeap`. This library adds to them and works with them: see [`examples/basics`](examples/basics/src/main.rs).

**[See everything that is in it →](CATALOG.md)** What is planned is in the [roadmap](ROADMAP.md).

## Try it

You need x86-64 Linux with AVX2, and Rattle. [rattleup](https://github.com/mikamika06/rattleup) installs an unofficial prebuilt compiler, so you can skip Rattle's own build of several hours:

```sh
curl -fsSL https://raw.githubusercontent.com/mikamika06/rattleup/main/install.sh | sh
git clone https://github.com/omnet-systems/rattle-ds && cd rattle-ds

scripts/run examples/demo/src/main.rs            # build and run, in under a second
scripts/run --proved examples/demo/src/main.rs   # prove it with the modules that it uses, then run it
scripts/new ../my-project                        # start a project of your own
```

`scripts/run` takes any `.rs` file of yours that says `use rattle_ds::..`.

**The [cookbook](COOKBOOK.md)** has 38 everyday problems, each solved in a few lines: autocomplete, leaderboards, meeting rooms, undo, shortest routes and more.

These examples solve a whole problem in steps, each step with another module:

- [`traffic`](examples/traffic/src/main.rs): how much a server sent in a period (`search`, `prefix_sum`, `ring_buffer`)
- [`hotel`](examples/hotel/src/main.rs): guests, breakfasts and quiet nights from a list of bookings (`difference`, `prefix_sum`, `heap`)
- [`maze`](examples/maze/src/main.rs): the shortest way out of a maze (`graph`, `bfs`, `sieve`). An AI assistant wrote it at its first try, from `llms.txt` and the problem alone
- [`project`](examples/project/src/main.rs): the order of a project's tasks, and what can run side by side
- [`deliveries`](examples/deliveries/src/main.rs): which driver takes which parcel, and by which roads
- [`gateway`](examples/gateway/src/main.rs): a web gateway with rate limits, cached answers and a choice of servers
- [`finder`](examples/finder/src/main.rs): a search over notes that forgives typing errors

## Building with Bazel

This is also a Bazel module, for Rattle's own rules, which are in its repository. rattleup can put its compiler there, and its proofs of the standard library:

```sh
git clone https://github.com/anthropics/rattle ../rattle
git -C ../rattle checkout 3237c1496
~/.rattle/bin/rattle-bazel-setup ../rattle/rattle

bazel build //... --override_module=rattle=../rattle/rattle --define checked=take
```

This proves the library as one crate, as `scripts/prove --whole` does, and then each example, and it fails where a proof does. On 2 CPUs, the library takes 10 minutes the first time. Its proof needs more than 3 GB of memory, so a machine with 4 GB needs some swap too. The programs are in `bazel-bin/examples/`. A Rattle that you built yourself works too, without `--define checked=take`.

To use the library in your own module, name it there, and say where Rattle is, since only your module can:

```python
# MODULE.bazel
bazel_dep(name = "rattle_ds", version = "0.1.0")
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")
```

```python
# BUILD.bazel, for a program in src/main.rs
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = ["@rattle//library/std", "@rattle_ds"],
)
```

With a Rattle set up as above, build with `--define checked=take` here too. Bazel looks for `rattle_ds` in your registries. To use a clone instead, add `local_path_override(module_name = "rattle_ds", path = "/path/to/rattle-ds")`.

## Speed

In 24 tasks, this library was faster than Rust or within 10% of it in 18, and slower in 6. Against C++ those were 19 and 5. Some examples, in milliseconds:

| | rattle-ds | Rust | C++ |
|---|---:|---:|---:|
| sorting 250,000 numbers | 4.5 | 3.6 | 14.0 |
| a large sorted map | 16.4 | 16.6 | 26.1 |
| a priority queue | 4.6 | 5.2 | 6.2 |
| shortest paths | 4.6 | 5.1 | 5.7 |
| breadth-first search | 1.0 | 1.0 | 0.8 |
| an LRU cache | 18.6 | 6.5 | 10.7 |

It is one laptop. In more than half of the tasks the standard libraries have nothing to compare with, so there it is plain code that we wrote. [All the results, with the losses and the method](BENCHMARKS.md).

## With an AI assistant

Give it [`llms.txt`](llms.txt). That one file has the whole public interface: what each module is for, every signature, and every contract. Then describe your problem:

> Read llms.txt and COOKBOOK.md in this folder. Solve my problem in steps with rattle_ds, in one file, and run it with `scripts/run --proved`.

An assistant can't misuse a function in a way that crashes, and it can check from the contract that a function does what the step needs.

## What a contract looks like

This is `find` from [`union_find`](src/union_find.rt):

```rattle
/// The least number of `x`'s group, or `x` itself if it isn't in `0..len`.
pub fn find(&mut self, x: usize) -> usize
    ensures value { result ≡ self.old.root x }
    ensures same { (y : ℕ) → self.new.root y ≡ self.old.root y }
```

The first clause says what it returns. The second says that the shortcuts it leaves behind change no number's group. The proof is in [`proofs/`](proofs/), and you don't have to read it: the checker does.

## What is and isn't proved

- **Proved:** each contract, for the code as Rattle's compiler sees it. `scripts/prove` proves the whole library, in parts that each hold all that they rest on, and then gives a verdict for a whole program, which covers the executable. `scripts/prove --whole` proves the library as one piece. There are no axioms and no skipped proofs. Run it yourself: a small program and what it uses take about ten seconds, and the whole library a few minutes the first time. Later runs only redo what changed.
- **Contracts can say too little.** A proof shows that code meets its contract, not that the contract says all that the comment does. So we have an outside reviewer look for just that in every new module. The reviews found more than 20 gaps, one of them hiding a real bug, and we closed them all. The last two rounds found nothing. If you find another, please open an issue.
- **Tested too:** each structure is compared with a plain model on random inputs, to check that the contracts describe what really runs.
- **Speed is measured, not proved.** [Our results](BENCHMARKS.md) show where it loses too, and `scripts/bench` repeats them on your machine. The costs in the comments, such as "about log n steps", are ordinary claims.
- **Memory can still run out.** A program that exhausts the heap or the stack stops.
- **You trust** Rattle's proof checker, its model of the processor and Linux, and the prebuilt standard library's proofs that the installation contains. Rattle is a research preview that Anthropic doesn't maintain or recommend for production, and this library is as young as it is.
- **A verdict for your program** says that it has no undefined behavior. What your own code computes is up to you, unless you write contracts for it.

## Adding to it

[CONTRIBUTING.md](CONTRIBUTING.md) says how a structure is laid out, specified and proved. MIT licensed. This project is independent of Anthropic.
