//! The library's side of `scripts/bench`: each task is one function of the library, or a few.

mod suite_data;

use rattle_ds::bfs::steps_from;
use rattle_ds::bit_set::BitSet;
use rattle_ds::combine::Min;
use rattle_ds::dijkstra::distances;
use rattle_ds::edit_distance::edit_distance;
use rattle_ds::fenwick::Fenwick;
use rattle_ds::flat_map::FlatMap;
use rattle_ds::graph::Graph;
use rattle_ds::heap::MinHeap;
use rattle_ds::kmp::find_all;
use rattle_ds::knapsack::best_value;
use rattle_ds::lru_cache::LruCache;
use rattle_ds::merge_sort::merge_sort;
use rattle_ds::mod_pow::mod_pow;
use rattle_ds::prefix_sum::PrefixSum;
use rattle_ds::quick_sort::quick_sort;
use rattle_ds::radix_sort::radix_sort;
use rattle_ds::search::lower_bound;
use rattle_ds::segment_tree::SegmentTree;
use rattle_ds::sieve::primes_below;
use rattle_ds::spanning_tree::spanning_tree;
use rattle_ds::tree_map::TreeMap;
use rattle_ds::union_find::UnionFind;
use suite_data::*;

fn sort() {
    measure(wide_numbers, |items| {
        quick_sort(items.as_mut_slice());
        mix_all(items.as_slice())
    });
}

fn sort_short() {
    measure(wide_numbers, |items| {
        for part in items.chunks_exact_mut(100) {
            quick_sort(part);
        }
        mix_all(items.as_slice())
    });
}

fn stable_sort() {
    measure(wide_numbers, |items| {
        merge_sort(items.as_mut_slice());
        mix_all(items.as_slice())
    });
}

fn radix() {
    measure(small_numbers, |items| {
        radix_sort(items.as_mut_slice());
        mix_all(items.as_slice())
    });
}

fn binary_search() {
    measure(searches, |(items, keys)| {
        let mut sum = 0;
        for key in keys.iter() {
            sum = mix(sum, lower_bound(items.as_slice(), key) as u64);
        }
        sum
    });
}

fn heap() {
    measure(heap_numbers, |items| {
        let mut heap = MinHeap::new();
        for &item in items.iter() {
            heap.push(item);
        }
        let mut sum = 0;
        while let Some(item) = heap.pop() {
            sum = mix(sum, item);
        }
        sum
    });
}

fn union_find() {
    measure(unions, |pairs| {
        let mut sets = UnionFind::new(SETS);
        let mut sum = 0;
        for &(one, other) in pairs.iter() {
            sum = mix(sum, sets.union(one, other) as u64);
        }
        for &(one, other) in pairs.iter() {
            sum = mix(sum, sets.same(one, SETS - 1 - other) as u64);
        }
        sum
    });
}

fn prefix_sums() {
    measure(ranges, |(items, ranges)| {
        let sums = PrefixSum::new(items.as_slice());
        let mut sum = 0;
        for &(from, to) in ranges.iter() {
            sum = mix(sum, sums.sum(from, to).unwrap_or(0));
        }
        sum
    });
}

fn fenwick() {
    measure(ranges, |(items, ranges)| {
        let mut tree = Fenwick::new(items.as_slice());
        let mut sum = 0;
        for &(from, to) in ranges.iter() {
            tree.add(from, to as u64);
            sum = mix(sum, tree.sum(from, to).unwrap_or(0));
        }
        sum
    });
}

fn segment_tree() {
    measure(ranges, |(items, ranges)| {
        let mut leaves = Vec::with_capacity(items.len());
        for &item in items.iter() {
            leaves.push(Min(item));
        }
        let mut tree = SegmentTree::new(leaves);
        let mut sum = 0;
        for &(from, to) in ranges.iter() {
            tree.set(from, Min(20_000 * to as u64));
            sum = mix(sum, tree.query(from, to).unwrap_or(Min(0)).0);
        }
        sum
    });
}

fn bit_set() {
    measure(bits, |places| {
        let mut set = BitSet::new(BITS);
        for &place in places.iter() {
            set.insert(place);
        }
        let mut sum = set.count() as u64;
        let mut from = 0;
        while let Some(place) = set.next(from) {
            sum = mix(sum, place as u64);
            from = place + 1;
        }
        for &place in places.iter() {
            sum = mix(sum, set.contains(BITS - 1 - place) as u64);
        }
        sum
    });
}

fn ordered_map() {
    measure(map_keys, |keys| {
        let mut map = TreeMap::new();
        for &key in keys.iter() {
            map.insert(key, key >> 3);
        }
        let mut sum = map.len() as u64;
        for key in keys.iter() {
            sum = mix(sum, *map.get(&(key ^ 1)).unwrap_or(&7));
            sum = mix(sum, *map.get(key).unwrap_or(&7));
        }
        for key in keys.iter() {
            sum = mix(sum, map.remove(key).unwrap_or(5));
        }
        sum
    });
}

fn small_map() {
    measure(flat_keys, |(keys, asked)| {
        let mut map = FlatMap::new();
        for &key in keys.iter() {
            map.insert(key, key >> 3);
        }
        let mut sum = map.len() as u64;
        for key in asked.iter() {
            sum = mix(sum, *map.get(key).unwrap_or(&7));
        }
        sum
    });
}

fn lru_cache() {
    measure(cache_keys, |keys| {
        let mut cache = LruCache::new(CACHE);
        let mut sum = 0;
        for &key in keys.iter() {
            let found = match cache.get(&key) {
                Some(value) => *value,
                None => 0,
            };
            if found == 0 {
                cache.insert(key, key + 1);
            }
            sum = mix(sum, found);
        }
        sum
    });
}

fn graph() -> Graph {
    Graph::from_edges(NODES, edges().as_slice())
}

fn bfs() {
    measure(graph, |graph| {
        let mut sum = 0;
        for steps in steps_from(graph, 0).iter() {
            sum = mix(sum, steps.unwrap_or(99) as u64);
        }
        sum
    });
}

fn dijkstra() {
    measure(graph, |graph| {
        let mut sum = 0;
        for cost in distances(graph, 0).iter() {
            sum = mix(sum, cost.unwrap_or(99));
        }
        sum
    });
}

fn spanning() {
    measure(edges, |edges| {
        let mut sum = 0;
        for &(_, _, weight) in spanning_tree(NODES, edges.as_slice()).iter() {
            sum = mix(sum, weight);
        }
        sum
    });
}

fn found(text: &[u8], word: &[u8]) -> u64 {
    let mut sum = 1;
    for &place in find_all(text, word).iter() {
        sum = mix(sum, place as u64);
    }
    sum
}

fn text_search() {
    measure(text, |(text, word)| found(text.as_slice(), word.as_slice()));
}

fn text_search_worst() {
    measure(even_text, |(text, word)| found(text.as_slice(), word.as_slice()));
}

fn edits() {
    measure(words, |(one, other)| edit_distance(one.as_slice(), other.as_slice()) as u64);
}

fn knapsack() {
    measure(goods, |items| best_value(items.as_slice(), CAPACITY) as u64);
}

fn sieve() {
    measure(limit, |limit| {
        let mut sum = 0;
        for &prime in primes_below(*limit).iter() {
            sum = mix(sum, prime as u64);
        }
        sum
    });
}

fn mod_powers() {
    measure(powers, |powers| {
        let mut sum = 0;
        for &(base, exponent, modulus) in powers.iter() {
            sum = mix(sum, mod_pow(base, exponent, modulus));
        }
        sum
    });
}

fn main() {
    run(&[
        ("sort", sort),
        ("sort_short", sort_short),
        ("stable_sort", stable_sort),
        ("radix_sort", radix),
        ("binary_search", binary_search),
        ("heap", heap),
        ("union_find", union_find),
        ("prefix_sums", prefix_sums),
        ("fenwick", fenwick),
        ("segment_tree", segment_tree),
        ("bit_set", bit_set),
        ("ordered_map", ordered_map),
        ("small_map", small_map),
        ("lru_cache", lru_cache),
        ("bfs", bfs),
        ("dijkstra", dijkstra),
        ("spanning_tree", spanning),
        ("text_search", text_search),
        ("text_search_worst", text_search_worst),
        ("edit_distance", edits),
        ("knapsack", knapsack),
        ("sieve", sieve),
        ("mod_pow", mod_powers),
    ]);
}
