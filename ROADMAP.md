# The list

Everything planned, by the kind of problem that it solves. `CATALOG.md` has what is finished: nothing is listed there until its proofs pass. Each name is a module.

Rattle's standard library already has a proved hash map, B-tree map, double-ended queue, binary heap and linked list, so those aren't repeated here unless ours adds something.

## Hold things

| Module | What it is |
|---|---|
| `linked_list` | A doubly linked list with handles, to change it anywhere |
| `ring_buffer` | A queue of fixed size that drops the oldest |
| `slab` | Items kept under stable numbers |
| `bit_set` | A set of small numbers, one bit each |
| `sparse_set` | A set of small numbers that clears at once |
| `flat_map`, `flat_set` | A sorted map and set in one block of memory |
| `lru_cache` | A cache that forgets the least recently used |
| `gap_buffer` | A text editor's buffer |
| `min_stack`, `min_queue` | A stack and a queue that know their least item |
| `grid` | A matrix, with its transpose and products |
| `multiset`, `bi_map` | A set that counts, and a map in both directions |

## Put things in order

| Module | What it is |
|---|---|
| `search` | Lower and upper bounds, equal range, exponential search |
| `insertion_sort`, `merge_sort`, `heap_sort`, `quick_sort` | Sorting by comparison |
| `counting_sort`, `radix_sort` | Sorting numbers without comparing |
| `select` | The k-th least item, and the k least |
| `merge` | Merging, union, intersection and difference of sorted lists |
| `heap`, `indexed_heap` | Priority queues, one whose priorities can change |
| `permutation` | Next permutation, rotation, inversion count |

## Answer questions about ranges

| Module | What it is |
|---|---|
| `prefix_sum`, `difference` | Sums of ranges, and adding to ranges |
| `fenwick` | Sums of prefixes that can change |
| `segment_tree`, `lazy_segment_tree` | Any combining operation on ranges, and updates of ranges |
| `sparse_table` | The least of a range at once |
| `interval_set` | Sets of ranges |

## Trees and text

| Module | What it is |
|---|---|
| `trie` | Words by their prefixes |
| `tree_map`, `tree_list` | Balanced trees: a sorted map with ranks, and a list that is fast to change anywhere |
| `persistent_stack`, `persistent_vector` | Old versions stay usable |
| `kmp`, `z_function`, `rolling_hash`, `aho_corasick` | Finding text |
| `palindrome`, `suffix_array` | The structure of a text |
| `edit_distance`, `lcs`, `diff` | How two texts differ |

## Graphs

| Module | What it is |
|---|---|
| `graph` | Compact graphs |
| `bfs`, `dfs`, `components`, `bipartite` | Reaching and splitting |
| `topological_sort`, `strong_components`, `bridges` | The structure of a graph |
| `dijkstra`, `bellman_ford`, `floyd_warshall` | Shortest paths |
| `union_find`, `spanning_tree` | Joining things cheaply |
| `max_flow`, `min_cost_flow`, `matching`, `assignment` | Flows and pairs |
| `a_star`, `articulation`, `euler_path`, `ancestry` | Guided search, weak points, a walk over every arc, trees |

## Run a service

| Module | What it is |
|---|---|
| `rate_limiter` | How many requests each caller may make |
| `timer_queue` | What is due next, with cancelling |
| `consistent_hash` | Which server has which key, with few moves when servers change |
| `moving_window` | The sum, mean and least of the last readings |
| `top_k` | The greatest of a stream |
| `cache_ttl` | A cache whose entries expire |

## Encode and compress

| Module | What it is |
|---|---|
| `hex`, `base64`, `percent` | Bytes as text, and in web addresses |
| `varint` | Small numbers in few bytes |
| `crc32` | A checksum |
| `run_length`, `huffman`, `lz77` | Making data shorter, and getting it back |
| `json`, `csv`, `url`, `html_escape` | The formats of the web |
| `regex` | Patterns, with no input that makes them slow |

## Geometry

| Module | What it is |
|---|---|
| `orientation` | Which way three points turn, and whether segments cross |
| `convex_hull`, `closest_pair` | The outline of many points, and the nearest two |
| `polygon`, `rectangles` | Areas, and what is inside |
| `point_index` | The nearest point, and the points in a box |

## Exact arithmetic

| Module | What it is |
|---|---|
| `big_uint`, `big_int`, `rational` | Numbers and fractions of any size |
| `extended_gcd` | Inverses, and numbers from their remainders |
| `recurrence`, `matrix_power`, `convolution` | Far terms of sequences, and fast products of polynomials |
| `prime_certificate` | Proof that a large number is prime |

## Numbers and choices

| Module | What it is |
|---|---|
| `gcd`, `mod_pow`, `sieve`, `primality`, `binomial` | Number theory |
| `max_subarray`, `increasing`, `knapsack`, `coin_change`, `scheduling` | Best choices |
| `bloom_filter`, `count_min`, `hyper_log_log` | Small summaries of large data |
