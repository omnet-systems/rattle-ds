# Catalog

130 modules with 670 public functions. Each function is proved never to panic, to finish, and to do what its contract says. Written by `scripts/catalog` from the source.

The basic structures are in `std`, proved: `Vec`, `VecDeque`, `LinkedList`, `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet` and `BinaryHeap`.

## Hold things

| Module | What it does | Functions |
|---|---|---|
| [`ring_buffer`](src/ring_buffer.rt) | A queue of fixed size. | `new`, `capacity`, `len`, `is_empty`, `is_full`, `push`, `pop`, `get`, `oldest`, `newest`, `as_slices`, `clear` |
| [`linked_list`](src/linked_list.rt) | A doubly linked list whose items have handles: put an item right before or after another one, take one out of the middle, or move it to an end, all without searching. | `new`, `len`, `is_empty`, `contains`, `get`, `get_mut`, `front`, `back`, `next`, `previous`, `push_front`, `push_back`, `insert_after`, `insert_before`, `remove`, `pop_front`, `pop_back`, `move_to_front`, `move_to_back`, `entries`, `clear` |
| [`interner`](src/interner.rt) | Gives names the numbers 0, 1, 2 and so on, and gets the names back: so that what has names, such as cities, tasks or users, can go into a graph, a grid, or a table, which want numbers. | `new`, `len`, `is_empty`, `number_of`, `find`, `name_of`, `as_slice` |
| [`history`](src/history.rt) | Undo and redo: for a text field, a drawing, a form, or the moves of a game. | `new`, `current`, `change`, `undo`, `redo`, `undo_count`, `redo_count` |
| [`bit_set`](src/bit_set.rt) | A set of numbers below a fixed size, with one bit for each. | `new`, `size`, `contains`, `insert`, `remove`, `clear`, `count`, `next`, `members`, `union_with`, `intersect_with`, `subtract` |
| [`slab`](src/slab.rt) | Storage that gives each value a small number as its key: for nodes that point to one another, open connections, or anything that needs a stable handle. | `new`, `len`, `is_empty`, `slots`, `get`, `get_mut`, `contains`, `insert`, `remove`, `clear` |
| [`sparse_set`](src/sparse_set.rt) | A set of numbers below a fixed limit that is fast to clear and to walk through. | `new`, `limit`, `len`, `is_empty`, `contains`, `insert`, `remove`, `clear`, `as_slice` |
| [`flat_map`](src/flat_map.rt) | A map kept as one sorted list of entries: the smallest and the fastest to read of the ordered maps. | `new`, `len`, `is_empty`, `get`, `get_mut`, `contains_key`, `insert`, `get_or_insert`, `remove`, `rank`, `first`, `last`, `range`, `as_slice`, `clear` |
| [`flat_set`](src/flat_set.rt) | A set kept as one sorted list: the smallest and the fastest to read of the ordered sets. | `new`, `len`, `is_empty`, `contains`, `insert`, `remove`, `rank`, `get`, `first`, `last`, `clear` |
| [`multiset`](src/multiset.rt) | A set that remembers how many times each thing was put in: word counts, votes, an inventory, or the sorted contents of a window that slides over a list. | `new`, `len`, `distinct`, `is_empty`, `count`, `contains`, `insert`, `remove`, `remove_all`, `at`, `rank`, `as_slice`, `clear` |
| [`bi_map`](src/bi_map.rt) | A map that can be asked in both directions: a user's name and their number, a word and its code, or a host and its address. | `new`, `len`, `is_empty`, `get_by_left`, `get_by_right`, `insert`, `remove_by_left`, `remove_by_right`, `by_left`, `by_right`, `clear` |
| [`lru_cache`](src/lru_cache.rt) | A cache that keeps the entries that were used last, up to a number of them: for pages, for answers of a database or of another service, or for anything that is slow to make again. | `new`, `len`, `is_empty`, `capacity`, `contains_key`, `peek`, `get`, `get_mut`, `insert`, `remove`, `pop_oldest` |
| [`linked_order`](src/linked_order.rt) | An order of numbers below a size, where one can be taken out of the middle or moved to the front in constant time: what an `lru_cache` keeps its slots in, or the turns of the tasks of a scheduler. | `new`, `len`, `is_empty`, `size`, `contains`, `front`, `back`, `after`, `before`, `push_front`, `push_back`, `insert_after`, `insert_before`, `grow`, `remove`, `move_to_front`, `move_to_back` |
| [`gap_buffer`](src/gap_buffer.rt) | A sequence with a cursor, where changes at the cursor are fast: the text of an editor or of an input line, or an undo and redo history. | `new`, `from_vec`, `cursor`, `remaining`, `is_empty`, `get`, `insert`, `delete_back`, `delete_forward`, `move_left`, `move_right`, `move_to`, `into_vec` |
| [`min_stack`](src/min_stack.rt) | A stack that always knows its least item. | `new`, `len`, `is_empty`, `push`, `pop`, `top`, `get`, `min` |
| [`min_queue`](src/min_queue.rt) | A queue that always knows its least item, such as for the least of the last hundred readings. | `new`, `len`, `is_empty`, `push`, `pop`, `oldest`, `newest`, `min` |
| [`scored`](src/scored.rt) | A value with a score to order it by, where the value itself needs no order: a request with its time, or a word with its count. | `new` |
| [`grid`](src/grid.rt) | A table of rows and columns in one block of memory: for boards, images, matrices and the tables of dynamic programming. | `new`, `from_vec`, `height`, `width`, `get`, `get_mut`, `set`, `row`, `as_slice` |
| [`persistent_stack`](src/persistent_stack.rt) | Stacks that never change: a push or a pop gives a new version, and every older one is still there. | `new`, `newest`, `push`, `top`, `pop`, `len`, `clear` |
| [`persistent_vector`](src/persistent_vector.rt) | Lists that never change: a change anywhere gives a new version, and every older one is still there. | `new`, `newest`, `len`, `get`, `set`, `push`, `insert`, `remove`, `clear` |
| [`persistent_map`](src/persistent_map.rt) | Sorted maps that never change: a change gives a new version, and every older one is still there. | `new`, `newest`, `len`, `get`, `contains_key`, `insert`, `remove`, `rank`, `at`, `clear` |
| [`bloom_filter`](src/bloom_filter.rt) | A set in very little memory that may be wrong in one direction: `contains` is always true for what was put in, and sometimes true for something that wasn't. | `new`, `insert`, `contains`, `merge`, `clear` |
| [`count_min`](src/count_min.rt) | How often each thing came by, in a fixed and small amount of memory, however many different things there are: the busiest addresses, the commonest words, or a limit on each user's requests. | `new`, `add`, `estimate` |
| [`hyper_log_log`](src/hyper_log_log.rt) | Counts different items in a stream, in a few kilobytes however long the stream is: the visitors of a site, or the values of a column. | `new`, `bits`, `add`, `merge`, `estimate` |

## Put things in order

| Module | What it does | Functions |
|---|---|---|
| [`search`](src/search.rt) | Binary search over sorted slices, for any type with an order. | `lower_bound`, `upper_bound`, `equal_range`, `find`, `exponential_search` |
| [`insertion_sort`](src/insertion_sort.rt) | A simple stable sort for short or nearly sorted slices. | `insertion_sort` |
| [`merge_sort`](src/merge_sort.rt) | A fast stable sort. | `merge_sort` |
| [`heap_sort`](src/heap_sort.rt) | A sort that needs no memory and never takes more than O(n log n) steps. | `heap_sort` |
| [`quick_sort`](src/quick_sort.rt) | A fast sort that needs no extra memory. | `quick_sort` |
| [`counting_sort`](src/counting_sort.rt) | Sorting small numbers by counting them. | `counting_sort` |
| [`radix_sort`](src/radix_sort.rt) | Sorting many large numbers without comparing them. | `radix_sort` |
| [`select`](src/select.rt) | The k-th least element, and the k least, without sorting everything. | `select`, `least` |
| [`merge`](src/merge.rt) | Merging sorted lists, and treating them as sets. | `merge`, `dedup`, `union`, `intersection`, `difference` |
| [`heap`](src/heap.rt) | A priority queue whose least element comes out first. | `new`, `from_vec`, `len`, `is_empty`, `peek`, `push`, `pop`, `push_pop`, `replace_least`, `clear`, `into_vec`, `into_sorted_vec` |
| [`indexed_heap`](src/indexed_heap.rt) | A priority queue of numbered items whose priorities can change. | `new`, `size`, `is_empty`, `get`, `peek`, `set`, `lower`, `remove`, `pop`, `clear` |
| [`permutation`](src/permutation.rt) | Going through all the orders of a list, and counting how far a list is from sorted. | `next_permutation`, `inversions` |

## Answer questions about ranges

| Module | What it does | Functions |
|---|---|---|
| [`prefix_sum`](src/prefix_sum.rt) | Sums of any range of a list that doesn't change. | `new`, `len`, `is_empty`, `sum`, `get` |
| [`difference`](src/difference.rt) | A list to whose ranges you add numbers, before you read it. | `new`, `zeros`, `len`, `is_empty`, `add`, `finish` |
| [`fenwick`](src/fenwick.rt) | Sums of any range of a list whose items change. | `new`, `len`, `is_empty`, `add`, `set`, `get`, `sum` |
| [`segment_tree`](src/segment_tree.rt) | Combines any range of a list whose items change: the least of them, their sum, or whatever you define. | `new`, `len`, `is_empty`, `get`, `set`, `query`, `query_all` |
| [`lazy_segment_tree`](src/lazy_segment_tree.rt) | Changes whole ranges of a list, and combines any range of it: add to a range, then ask for its least. | `new`, `len`, `is_empty`, `get`, `set`, `apply`, `query`, `query_all` |
| [`sparse_table`](src/sparse_table.rt) | The least or the greatest of any range of a list that doesn't change, in constant time. | `new`, `len`, `is_empty`, `get`, `query` |
| [`interval_set`](src/interval_set.rt) | A set of numbers kept as ranges: bookings, free memory, or lines that were covered. | `new`, `ranges`, `is_empty`, `contains`, `find`, `first_free`, `first_gap`, `covers`, `overlaps`, `insert`, `remove` |
| [`coverage`](src/coverage.rt) | How much of a line is covered by ranges that are switched on and off, where what lies under several counts once. | `new`, `len`, `get`, `switch`, `covered` |
| [`combine`](src/combine.rt) | Ways to combine two values into one, for the structures that answer questions about ranges. | `one` |
| [`act`](src/act.rt) | Changes that apply to a whole range at once, for `lazy_segment_tree`. |  |

## Trees

| Module | What it does | Functions |
|---|---|---|
| [`tree_map`](src/tree_map.rt) | A map in order of its keys, in which everything is fast, and that also counts: `rank` says how many keys are less than a given one, and `at` gives the entry with a given rank. | `new`, `len`, `is_empty`, `get`, `get_mut`, `contains_key`, `insert`, `get_or_insert`, `remove`, `rank`, `at`, `slice`, `range`, `clear` |
| [`tree_list`](src/tree_list.rt) | A list in which items can be put in and taken out anywhere, all fast: for a text being edited, a playlist, or a queue in which some may jump ahead. | `new`, `len`, `is_empty`, `get`, `get_mut`, `insert`, `push`, `remove`, `slice`, `clear` |
| [`trie`](src/trie.rt) | A map whose keys are strings of bytes, for finding the longest key that a text begins with: for the routes of a server, the words of a tokenizer, or the prefixes of phone numbers. | `new`, `get`, `get_mut`, `contains_key`, `insert`, `remove`, `longest_prefix`, `with_prefix` |
| [`ancestry`](src/ancestry.rt) | A forest that grows, and answers which nodes are above which: ancestors, and the lowest common one. | `new`, `len`, `is_empty`, `add_root`, `add_child`, `parent`, `depth`, `ancestor`, `is_above`, `lowest_common` |
| [`tree_paths`](src/tree_paths.rt) | Asks about the way between two nodes of a tree whose nodes have values: the sum along it, the least, or whatever you define with `Combine`. | `new`, `len`, `is_empty`, `tree`, `get`, `set`, `down`, `path` |

## Graphs

| Module | What it does | Functions |
|---|---|---|
| [`graph`](src/graph.rt) | Compact directed graphs with weights, for the graph algorithms in this library. | `from_edges`, `len`, `arc_count`, `arcs`, `reversed` |
| [`bfs`](src/bfs.rt) | Breadth-first search: what can be reached in a graph, and the fewest steps to get there. | `steps_from`, `shortest_path`, `reaches` |
| [`dfs`](src/dfs.rt) | Depth-first search: a graph's nodes in the order in which the search leaves them. | `postorder`, `postorder_from` |
| [`components`](src/components.rt) | The connected parts of a graph, whatever way its arcs point. | `components` |
| [`bipartite`](src/bipartite.rt) | Splits a graph's nodes into two sides, so that every arc leads from one side to the other. | `two_sides` |
| [`topological_sort`](src/topological_sort.rt) | An order of a graph's nodes in which every arc leads forward, by taking away nodes that no arc leads to. | `topological_sort`, `has_cycle` |
| [`strong_components`](src/strong_components.rt) | The strongly connected parts of a graph: the largest groups of nodes that all lead to each other. | `strong_components` |
| [`bridges`](src/bridges.rt) | The bridges of an undirected graph: the edges without which some nodes are no longer connected. | `bridges` |
| [`dijkstra`](src/dijkstra.rt) | Shortest paths by weight, from one node to every other, by Dijkstra's algorithm. | `distances`, `shortest_path` |
| [`bellman_ford`](src/bellman_ford.rt) | Shortest paths from one node when weights may be negative, by the algorithm of Bellman and Ford. | `signed_distances` |
| [`floyd_warshall`](src/floyd_warshall.rt) | Shortest paths by weight between every two nodes, by the algorithm of Floyd and Warshall. | `all_distances` |
| [`union_find`](src/union_find.rt) | Disjoint sets of the numbers `0..n`, which can be joined but not split. | `new`, `len`, `find`, `union`, `same` |
| [`spanning_tree`](src/spanning_tree.rt) | The lightest set of edges that keeps everything connected that can be, by Kruskal's algorithm. | `spanning_tree` |
| [`max_flow`](src/max_flow.rt) | The most that can flow through a network from one node to another, and the cheapest way to cut the two apart. | `max_flow`, `min_cut` |
| [`min_cost_flow`](src/min_cost_flow.rt) | The cheapest way to send a given amount through a network, where each edge has a capacity and a cost for each unit. | `min_cost_flow` |
| [`matching`](src/matching.rt) | The largest set of pairs between two groups, as for workers and tasks: a maximum matching in a bipartite graph. | `maximum_matching`, `match_pairs` |
| [`assignment`](src/assignment.rt) | The cheapest way to give everyone a different task: a one-to-one assignment of least total cost. | `assignment` |
| [`a_star`](src/a_star.rt) | The least-cost path between two nodes, found sooner with the help of estimates, by the A* algorithm. | `a_star` |
| [`articulation`](src/articulation.rt) | The articulation points of an undirected graph: the nodes without which some others are no longer connected. | `articulation` |
| [`euler_path`](src/euler_path.rt) | A path that goes along every arc of a graph exactly once, by Hierholzer's algorithm. | `euler_path` |

## Text

| Module | What it does | Functions |
|---|---|---|
| [`kmp`](src/kmp.rt) | Finds a pattern in a text by the Knuth-Morris-Pratt algorithm, for any items that can be compared. | `find`, `find_all`, `borders` |
| [`z_function`](src/z_function.rt) | The Z function: for each index, how many items from there on equal the first items of the list. | `z_function` |
| [`rolling_hash`](src/rolling_hash.rt) | Hashes of any range of a text, each in constant time once the text has been read. | `hash`, `join`, `new`, `text`, `range` |
| [`aho_corasick`](src/aho_corasick.rt) | Finds many patterns in a text at once, by the Aho-Corasick machine. | `new`, `find_all` |
| [`palindrome`](src/palindrome.rt) | Palindromes: runs of items that are the same read in both directions, and the longest one by Manacher's algorithm. | `is_palindrome`, `longest_palindrome` |
| [`suffix_array`](src/suffix_array.rt) | The suffix array: where each ending of a text starts, in the order of a dictionary. | `suffix_array`, `matches` |
| [`edit_distance`](src/edit_distance.rt) | The edit distance of two lists: the fewest single items to change, remove or insert to get from one to the other. | `edit_distance` |
| [`lcs`](src/lcs.rt) | A longest common subsequence of two lists: the most items that both have in the same order, though not always next to each other. | `lcs_length`, `lcs` |
| [`diff`](src/diff.rt) | What changed between two texts, line by line: `diff` finds a shortest script, and `apply` carries it out. | `diff`, `apply` |

## Run a service

| Module | What it does | Functions |
|---|---|---|
| [`rate_limiter`](src/rate_limiter.rt) | Limits how often something may happen: requests of one user, attempts to log in, or calls to a paid service. | `new`, `allow`, `when`, `available`, `len`, `is_empty` |
| [`packet_rules`](src/packet_rules.rt) | Firewall rules: whether a change of them lets any packet through, or stops any, that it shouldn't. | `allows`, `compare`, `without_rule` |
| [`timer_queue`](src/timer_queue.rt) | Things to do at some time: timeouts of connections, retries, or reminders. | `due`, `new`, `len`, `is_empty`, `insert`, `cancel`, `next_due`, `pop_due`, `clear` |
| [`consistent_hash`](src/consistent_hash.rt) | Shares out keys among servers so that few of them move when a server comes or goes: for caches, shards or sessions that live on many machines. | `new`, `len`, `is_empty`, `contains`, `add`, `remove`, `pick`, `as_slice` |
| [`moving_window`](src/moving_window.rt) | The sum, the mean and the least of the latest readings: of response times, of a load, or of a price. | `new`, `len`, `is_empty`, `push`, `sum`, `mean`, `min`, `advance` |
| [`percentile`](src/percentile.rt) | Percentiles: the time that 95 of 100 requests stay within, or the median of some prices. | `percentile`, `new`, `len`, `is_empty`, `push`, `median` |
| [`top_k`](src/top_k.rt) | The k greatest of a stream: the slowest requests, the best scores, or the largest files. | `new`, `len`, `is_empty`, `add`, `least`, `into_sorted_vec` |
| [`cache_ttl`](src/cache_ttl.rt) | A cache whose entries expire: for sessions, for answers of another service, or for names that were looked up, which are good for some time only. | `new`, `len`, `is_empty`, `capacity`, `contains_key`, `peek`, `get`, `insert`, `remove` |

## Encode and compress

| Module | What it does | Functions |
|---|---|---|
| [`hex`](src/hex.rt) | Hexadecimal text for bytes, two digits for each, as in RFC 4648's base16. | `encode`, `encode_upper`, `decode` |
| [`base64`](src/base64.rt) | Base64 text for bytes, four characters for every three, as in RFC 4648. | `encode`, `encode_url`, `decode`, `decode_url` |
| [`percent`](src/percent.rt) | Percent-encoding of bytes for URLs, as in RFC 3986. | `encode`, `decode` |
| [`varint`](src/varint.rt) | Numbers in as few bytes as they need, seven bits in each, as in LEB128 and Protocol Buffers. | `write`, `read`, `size`, `zigzag`, `unzigzag` |
| [`crc32`](src/crc32.rt) | The CRC-32 checksum of zlib, gzip, PNG and Ethernet, to notice bytes that were damaged by accident. | `crc32`, `extend` |
| [`adler32`](src/adler32.rt) | The Adler-32 checksum of zlib streams, to notice bytes that were damaged by accident. | `adler32`, `extend` |
| [`run_length`](src/run_length.rt) | Run-length encoding: a list as its runs of equal items, each with its length. | `encode`, `decode` |
| [`huffman`](src/huffman.rt) | Huffman codes: words of bits for symbols, short for the frequent ones, to make data smaller. | `new`, `len`, `is_empty`, `word`, `encode`, `decode` |
| [`bits`](src/bits.rt) | Bits packed into bytes, eight to each, to store or send what a [`crate::huffman`] code gives. | `pack`, `unpack` |
| [`lz77`](src/lz77.rt) | Compression by pointing back at what came before (LZ77), the idea behind gzip, LZ4 and Zstandard. | `compress`, `decompress` |
| [`json`](src/json.rt) | JSON: a parser, a printer and the values between them, after RFC 8259. | `new`, `as_bytes`, `as_u64`, `as_i64`, `from_u64`, `from_i64`, `parse`, `parse_or_explain`, `is_null`, `as_bool`, `as_number`, `as_str`, `as_array`, `as_object`, `at`, `get`, `print` |
| [`regex`](src/regex.rt) | Regular expressions that no text can make slow: patterns over bytes, and where they match. | `new`, `as_bytes`, `is_match`, `find`, `find_at` |
| [`csv`](src/csv.rt) | Tables as comma-separated values (CSV), after RFC 4180: `parse` and `write`. | `parse`, `write` |
| [`html_escape`](src/html_escape.rt) | Text in HTML pages: `escape` makes a text safe to put into one, and `unescape` gives it back. | `escape`, `unescape` |
| [`url`](src/url.rt) | The parts of a URL, and the names and values of its query. | `split`, `join`, `parse_query`, `write_query` |
| [`chunked`](src/chunked.rt) | Reads a body in HTTP/1.1's chunked coding, from pieces of any size as they arrive. | `new`, `push`, `is_done`, `is_refused`, `is_too_large`, `bytes` |
| [`hashing`](src/hashing.rt) | Hashes that are the same on every machine and in every run, for the structures here that take a hash: `bloom_filter`, `count_min` and `hyper_log_log`. | `hash_number`, `hash_bytes`, `place` |

## Geometry

| Module | What it does | Functions |
|---|---|---|
| [`orientation`](src/orientation.rt) | Which way three points turn, and whether segments meet, without rounding. | `cross`, `orientation`, `on_segment`, `segments_meet` |
| [`convex_hull`](src/convex_hull.rt) | The smallest convex shape around some points: what a rubber band around them would touch. | `convex_hull` |
| [`closest_pair`](src/closest_pair.rt) | The two of some points that are nearest to each other. | `closest_pair`, `square_of_distance` |
| [`polygon`](src/polygon.rt) | The area of a polygon, and whether a point is inside, without rounding. | `twice_area`, `contains` |
| [`rectangles`](src/rectangles.rt) | The area that rectangles cover together, where what lies under several counts once. | `union_area` |
| [`point_index`](src/point_index.rt) | Finds the point nearest to a place, and the points in a rectangle, among points that stay as they are. | `new`, `len`, `is_empty`, `points`, `nearest`, `in_box` |

## Numbers

| Module | What it does | Functions |
|---|---|---|
| [`gcd`](src/gcd.rt) | Greatest common divisor and least common multiple. | `gcd`, `coprime`, `lcm` |
| [`mod_pow`](src/mod_pow.rt) | Arithmetic modulo a number: products and powers that never overflow. | `mod_mul`, `mod_pow` |
| [`sieve`](src/sieve.rt) | All the primes below a limit, by the sieve of Eratosthenes. | `prime_table`, `primes_below` |
| [`primality`](src/primality.rt) | Whether a number is prime, and its prime factors, by trial division. | `is_prime`, `least_factor`, `factor` |
| [`binomial`](src/binomial.rt) | Binomial coefficients: in how many ways `k` of `n` things can be chosen. | `binomial` |

## Exact arithmetic

| Module | What it does | Functions |
|---|---|---|
| [`big_uint`](src/big_uint.rt) | Whole numbers of any size: they never overflow, and use only as much memory as they need. | `zero`, `from_u64`, `from_words`, `as_words`, `to_u64`, `is_zero`, `add`, `checked_sub`, `mul`, `mul_word`, `div_rem`, `div_rem_word`, `shl`, `shr`, `is_even`, `pow`, `mod_pow`, `gcd`, `parse`, `to_text` |
| [`big_int`](src/big_int.rt) | Whole numbers of any size that may be negative. | `new`, `zero`, `from_i64`, `to_i64`, `is_zero`, `is_negative`, `size`, `add`, `sub`, `neg`, `mul`, `div_rem`, `div_rem_euclid`, `pow`, `parse`, `to_text` |
| [`rational`](src/rational.rt) | Exact fractions, which never round: a third times three is one. | `new`, `from_int`, `top`, `bottom`, `add`, `sub`, `mul`, `neg`, `div`, `floor` |
| [`extended_gcd`](src/extended_gcd.rt) | Bézout's identity, inverses modulo a number, and the Chinese remainder theorem. | `extended_gcd`, `mod_inverse`, `chinese_remainder` |
| [`recurrence`](src/recurrence.rt) | Far terms of sequences like Fibonacci's, in which each term is a sum of the terms before it, each times a constant. | `nth_term`, `fibonacci` |
| [`matrix_power`](src/matrix_power.rt) | Products and powers of square matrices of whole numbers, modulo a number. | `multiply`, `power` |
| [`convolution`](src/convolution.rt) | The product of two polynomials, or in other words every sum of products `a[0] b[l] + a[1] b[l - 1] + …`, in O(n log n) by a number-theoretic transform. | `multiply` |
| [`convolution_any`](src/convolution_any.rt) | The product of two polynomials modulo any number up to 2^32 - 1, in O(n log n): every sum of products `a[0] b[l] + a[1] b[l - 1] + …`, reduced. | `multiply_modulo` |
| [`prime_certificate`](src/prime_certificate.rt) | Checks proofs that large numbers are prime, without trial division. | `all_prime` |

## Best choices

| Module | What it does | Functions |
|---|---|---|
| [`max_subarray`](src/max_subarray.rt) | The run of neighbouring items with the largest sum, by Kadane's algorithm. | `max_subarray` |
| [`increasing`](src/increasing.rt) | A longest increasing subsequence: the most items that increase from each to the next, in the order they stand in, though not always next to each other. | `longest_increasing` |
| [`knapsack`](src/knapsack.rt) | The 0/1 knapsack: which items, each a weight and a value, are worth the most within a total weight. | `best_value`, `best_items` |
| [`coin_change`](src/coin_change.rt) | Pays an amount in the fewest coins, when there are as many of each coin as needed. | `fewest_coins` |
| [`scheduling`](src/scheduling.rt) | Interval scheduling: the most intervals that don't overlap, such as the most talks that one can hear. | `most_intervals` |
