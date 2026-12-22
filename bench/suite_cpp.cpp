// C++'s side of `scripts/bench`: the standard library where that has the thing, and else the plain code that a
// good programmer would write. The questions are those of bench/suite_data.rs.
#include <algorithm>
#include <bit>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <functional>
#include <list>
#include <map>
#include <numeric>
#include <queue>
#include <string>
#include <tuple>
#include <unordered_map>
#include <utility>
#include <vector>

using u64 = std::uint64_t;
using usize = std::size_t;
using std::pair;
using std::vector;

struct Random {
    u64 state;
    explicit Random(u64 seed) : state((seed * 0x9E3779B97F4A7C15u) | 1) {}

    u64 next() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        return state * 0x2545F4914F6CDD1Du;
    }

    u64 below(u64 bound) { return ((next() >> 32) * bound) >> 32; }

    template <typename T = u64> vector<T> numbers(usize count, u64 bound) {
        vector<T> all;
        all.reserve(count);
        for (usize k = 0; k < count; k++) all.push_back(below(bound));
        return all;
    }

    vector<pair<usize, usize>> pairs(usize count, u64 bound) {
        vector<pair<usize, usize>> all;
        all.reserve(count);
        for (usize k = 0; k < count; k++) {
            usize one = below(bound);
            all.emplace_back(one, below(bound));
        }
        return all;
    }
};

u64 mix(u64 sum, u64 value) { return std::rotl((sum ^ value) * 0x100000001B3u, 23); }

u64 mix_all(const vector<u64> &items) {
    u64 sum = 0;
    for (u64 item : items) sum = mix(sum, item);
    return sum;
}

template <typename SetUp, typename Answer> void measure(SetUp set_up, Answer answer) {
    u64 first;
    {
        auto input = set_up();
        first = answer(input);
    }
    auto input = set_up();
    auto start = std::chrono::steady_clock::now();
    u64 second = answer(input);
    auto time = std::chrono::steady_clock::now() - start;
    if (first != second) std::abort();
    std::printf("%lld %016llx\n", (long long)std::chrono::nanoseconds(time).count(), (unsigned long long)second);
}

vector<u64> wide_numbers() {
    Random random(1);
    vector<u64> all;
    all.reserve(250'000);
    for (int k = 0; k < 250'000; k++) all.push_back(random.next());
    return all;
}

vector<u64> small_numbers() { return Random(2).numbers(250'000, 1ull << 32); }

pair<vector<u64>, vector<u64>> searches() {
    Random random(3);
    auto items = random.numbers(100'000, 1ull << 32);
    std::sort(items.begin(), items.end());
    auto keys = random.numbers(200'000, 1ull << 32);
    return {items, keys};
}

vector<u64> heap_numbers() { return Random(4).numbers(100'000, 1ull << 32); }

const usize SETS = 150'000;
vector<pair<usize, usize>> unions() { return Random(5).pairs(200'000, SETS); }

pair<vector<u64>, vector<pair<usize, usize>>> ranges() {
    Random random(6);
    auto items = random.numbers(100'000, 1ull << 32);
    auto ranges = random.pairs(100'000, 100'001);
    for (auto &range : ranges)
        if (range.first > range.second) std::swap(range.first, range.second);
    return {items, ranges};
}

const usize BITS = 4'000'000;
vector<usize> bits() { return Random(7).numbers<usize>(500'000, BITS); }

vector<u64> map_keys() { return Random(8).numbers(50'000, 1ull << 32); }

pair<vector<u64>, vector<u64>> flat_keys() {
    Random random(9);
    auto keys = random.numbers(4'000, 10'000);
    auto asked = random.numbers(200'000, 10'000);
    return {keys, asked};
}

vector<u64> cache_keys() {
    Random random(10);
    vector<u64> all;
    all.reserve(200'000);
    for (int k = 0; k < 200'000; k++) {
        u64 bound = 1 + random.below(40'000);
        all.push_back(random.below(bound));
    }
    return all;
}

const usize CACHE = 5'000;
const usize NODES = 25'000;

struct Edge {
    usize from, to;
    u64 weight;
};

vector<Edge> edges() {
    Random random(11);
    vector<Edge> all;
    all.reserve(200'000);
    for (int k = 0; k < 200'000; k++) {
        usize from = random.below(NODES);
        usize to = random.below(NODES);
        all.push_back({from, to, 1 + random.below(1'000'000)});
    }
    return all;
}

using Text = vector<unsigned char>;

pair<Text, Text> text() {
    Random random(12);
    Text text;
    text.reserve(2'000'000);
    for (int k = 0; k < 2'000'000; k++) text.push_back('a' + random.below(2));
    return {text, Text(text.begin() + 1'000'000, text.begin() + 1'000'024)};
}

pair<Text, Text> even_text() {
    Text word(200, 'a');
    word[199] = 'b';
    return {Text(100'000, 'a'), word};
}

pair<Text, Text> words() {
    Random random(13);
    Text one, other;
    for (int k = 0; k < 3'000; k++) {
        one.push_back('a' + random.below(4));
        other.push_back('a' + random.below(4));
    }
    return {one, other};
}

const usize CAPACITY = 20'000;

vector<pair<usize, u64>> goods() {
    Random random(14);
    vector<pair<usize, u64>> all;
    for (int k = 0; k < 250; k++) {
        usize weight = 1 + random.below(400);
        all.emplace_back(weight, random.below(1'000'000));
    }
    return all;
}

usize limit() { return 5'000'000; }

vector<std::tuple<u64, u64, u64>> powers() {
    Random random(15);
    vector<std::tuple<u64, u64, u64>> all;
    for (int k = 0; k < 5'000; k++) {
        u64 base = random.next();
        u64 exponent = random.next();
        all.emplace_back(base, exponent, random.next() | 1);
    }
    return all;
}

void sort() {
    measure(wide_numbers, [](auto &items) {
        std::sort(items.begin(), items.end());
        return mix_all(items);
    });
}

void sort_short() {
    measure(wide_numbers, [](auto &items) {
        for (usize k = 0; k + 100 <= items.size(); k += 100) std::sort(items.begin() + k, items.begin() + k + 100);
        return mix_all(items);
    });
}

void stable_sort() {
    measure(wide_numbers, [](auto &items) {
        std::stable_sort(items.begin(), items.end());
        return mix_all(items);
    });
}

void radix_sort() {
    measure(small_numbers, [](auto &items) {
        u64 most = *std::max_element(items.begin(), items.end());
        vector<u64> spare(items.size());
        for (int shift = 0; shift < 64 && most >> shift > 0; shift += 8) {
            usize places[256] = {};
            for (u64 item : items) places[item >> shift & 255]++;
            usize total = 0;
            for (usize &place : places) total += std::exchange(place, total);
            for (u64 item : items) spare[places[item >> shift & 255]++] = item;
            std::swap(items, spare);
        }
        return mix_all(items);
    });
}

void binary_search() {
    measure(searches, [](auto &input) {
        auto &[items, keys] = input;
        u64 sum = 0;
        for (u64 key : keys) sum = mix(sum, std::lower_bound(items.begin(), items.end(), key) - items.begin());
        return sum;
    });
}

void heap() {
    measure(heap_numbers, [](auto &items) {
        std::priority_queue<u64, vector<u64>, std::greater<u64>> heap;
        for (u64 item : items) heap.push(item);
        u64 sum = 0;
        while (!heap.empty()) {
            sum = mix(sum, heap.top());
            heap.pop();
        }
        return sum;
    });
}

// By size, and with halved paths.
struct Sets {
    vector<usize> parent, size;
    explicit Sets(usize len) : parent(len), size(len, 1) { std::iota(parent.begin(), parent.end(), 0); }

    usize find(usize x) {
        while (parent[x] != x) x = parent[x] = parent[parent[x]];
        return x;
    }

    bool unite(usize one, usize other) {
        one = find(one);
        other = find(other);
        if (one == other) return false;
        if (size[one] < size[other]) std::swap(one, other);
        parent[other] = one;
        size[one] += size[other];
        return true;
    }
};

void union_find() {
    measure(unions, [](auto &pairs) {
        Sets sets(SETS);
        u64 sum = 0;
        for (auto [one, other] : pairs) sum = mix(sum, sets.unite(one, other));
        for (auto [one, other] : pairs) sum = mix(sum, sets.find(one) == sets.find(SETS - 1 - other));
        return sum;
    });
}

void prefix_sums() {
    measure(ranges, [](auto &input) {
        auto &[items, ranges] = input;
        vector<u64> sums(items.size() + 1);
        std::partial_sum(items.begin(), items.end(), sums.begin() + 1);
        u64 sum = 0;
        for (auto [from, to] : ranges) sum = mix(sum, sums[to] - sums[from]);
        return sum;
    });
}

void fenwick() {
    measure(ranges, [](auto &input) {
        auto &[items, ranges] = input;
        vector<u64> tree(items.size() + 1);
        for (usize i = 1; i < tree.size(); i++) {
            tree[i] += items[i - 1];
            usize up = i + (i & -i);
            if (up < tree.size()) tree[up] += tree[i];
        }
        auto before = [&](usize i) {
            u64 sum = 0;
            for (; i > 0; i &= i - 1) sum += tree[i];
            return sum;
        };
        u64 sum = 0;
        for (auto [from, to] : ranges) {
            for (usize i = from + 1; i < tree.size(); i += i & -i) tree[i] += to;
            sum = mix(sum, before(to) - before(from));
        }
        return sum;
    });
}

void segment_tree() {
    measure(ranges, [](auto &input) {
        auto &[items, ranges] = input;
        usize count = items.size();
        vector<u64> tree(count);
        tree.insert(tree.end(), items.begin(), items.end());
        for (usize i = count - 1; i > 0; i--) tree[i] = std::min(tree[2 * i], tree[2 * i + 1]);
        u64 sum = 0;
        for (auto [from, to] : ranges) {
            if (from < count) {
                usize i = from + count;
                tree[i] = 20'000 * to;
                while (i > 1) {
                    i /= 2;
                    tree[i] = std::min(tree[2 * i], tree[2 * i + 1]);
                }
            }
            u64 least = UINT64_MAX;
            for (usize low = from + count, high = to + count; low < high; low /= 2, high /= 2) {
                if (low & 1) least = std::min(least, tree[low++]);
                if (high & 1) least = std::min(least, tree[--high]);
            }
            sum = mix(sum, from < to ? least : 0);
        }
        return sum;
    });
}

void bit_set() {
    measure(bits, [](auto &places) {
        vector<u64> words((BITS + 63) / 64);
        for (usize place : places) words[place / 64] |= 1ull << (place % 64);
        u64 sum = 0;
        for (u64 word : words) sum += std::popcount(word);
        for (usize k = 0; k < words.size(); k++)
            for (u64 word = words[k]; word != 0; word &= word - 1) sum = mix(sum, 64 * k + std::countr_zero(word));
        for (usize place : places) {
            place = BITS - 1 - place;
            sum = mix(sum, words[place / 64] >> (place % 64) & 1);
        }
        return sum;
    });
}

void ordered_map() {
    measure(map_keys, [](auto &keys) {
        std::map<u64, u64> map;
        for (u64 key : keys) map[key] = key >> 3;
        u64 sum = map.size();
        auto get = [&](u64 key) {
            auto at = map.find(key);
            return at == map.end() ? 7 : at->second;
        };
        for (u64 key : keys) {
            sum = mix(sum, get(key ^ 1));
            sum = mix(sum, get(key));
        }
        for (u64 key : keys) {
            auto at = map.find(key);
            sum = mix(sum, at == map.end() ? 5 : at->second);
            if (at != map.end()) map.erase(at);
        }
        return sum;
    });
}

void small_map() {
    measure(flat_keys, [](auto &input) {
        auto &[keys, asked] = input;
        std::map<u64, u64> map;
        for (u64 key : keys) map[key] = key >> 3;
        u64 sum = map.size();
        for (u64 key : asked) {
            auto at = map.find(key);
            sum = mix(sum, at == map.end() ? 7 : at->second);
        }
        return sum;
    });
}

using Entries = std::list<pair<u64, u64>>;

template <typename Places>
void cache_with() {
    measure(cache_keys, [](auto &keys) {
        Entries entries;
        Places places;
        u64 sum = 0;
        for (u64 key : keys) {
            u64 found = 0;
            auto at = places.find(key);
            if (at != places.end()) {
                entries.splice(entries.begin(), entries, at->second);
                found = at->second->second;
            } else {
                if (entries.size() == CACHE) {
                    places.erase(entries.back().first);
                    entries.pop_back();
                }
                entries.emplace_front(key, key + 1);
                places[key] = entries.begin();
            }
            sum = mix(sum, found);
        }
        return sum;
    });
}

void lru_cache() { cache_with<std::unordered_map<u64, Entries::iterator>>(); }

void lru_cache_ordered() { cache_with<std::map<u64, Entries::iterator>>(); }

struct Graph {
    vector<usize> start;
    vector<pair<usize, u64>> arcs;
};

Graph graph() {
    auto list = edges();
    Graph graph{vector<usize>(NODES + 1), vector<pair<usize, u64>>(list.size())};
    for (auto &edge : list) graph.start[edge.from + 1]++;
    std::partial_sum(graph.start.begin(), graph.start.end(), graph.start.begin());
    auto next = graph.start;
    for (auto &edge : list) graph.arcs[next[edge.from]++] = {edge.to, edge.weight};
    return graph;
}

void bfs() {
    measure(graph, [](auto &graph) {
        vector<usize> steps(NODES, SIZE_MAX);
        std::queue<usize> waiting;
        steps[0] = 0;
        waiting.push(0);
        while (!waiting.empty()) {
            usize u = waiting.front();
            waiting.pop();
            for (usize k = graph.start[u]; k < graph.start[u + 1]; k++) {
                usize to = graph.arcs[k].first;
                if (steps[to] == SIZE_MAX) {
                    steps[to] = steps[u] + 1;
                    waiting.push(to);
                }
            }
        }
        u64 sum = 0;
        for (usize far : steps) sum = mix(sum, far == SIZE_MAX ? 99 : far);
        return sum;
    });
}

void dijkstra() {
    measure(graph, [](auto &graph) {
        vector<u64> costs(NODES, UINT64_MAX);
        std::priority_queue<pair<u64, usize>, vector<pair<u64, usize>>, std::greater<>> waiting;
        costs[0] = 0;
        waiting.emplace(0, 0);
        while (!waiting.empty()) {
            auto [cost, u] = waiting.top();
            waiting.pop();
            if (costs[u] != cost) continue;
            for (usize k = graph.start[u]; k < graph.start[u + 1]; k++) {
                auto [to, weight] = graph.arcs[k];
                if (cost + weight < costs[to]) {
                    costs[to] = cost + weight;
                    waiting.emplace(cost + weight, to);
                }
            }
        }
        u64 sum = 0;
        for (u64 cost : costs) sum = mix(sum, cost == UINT64_MAX ? 99 : cost);
        return sum;
    });
}

void spanning_tree() {
    measure(edges, [](auto &edges) {
        auto sorted = edges;
        std::sort(sorted.begin(), sorted.end(), [](auto &one, auto &other) { return one.weight < other.weight; });
        Sets sets(NODES);
        vector<Edge> chosen;
        for (auto &edge : sorted)
            if (sets.unite(edge.from, edge.to)) chosen.push_back(edge);
        u64 sum = 0;
        for (auto &edge : chosen) sum = mix(sum, edge.weight);
        return sum;
    });
}

u64 found(const Text &text, const Text &word) {
    vector<usize> places;
    for (auto at = text.begin();; ++at) {
        at = std::search(at, text.end(), word.begin(), word.end());
        if (at == text.end()) break;
        places.push_back(at - text.begin());
    }
    u64 sum = 1;
    for (usize place : places) sum = mix(sum, place);
    return sum;
}

void text_search() {
    measure(text, [](auto &input) { return found(input.first, input.second); });
}

void text_search_worst() {
    measure(even_text, [](auto &input) { return found(input.first, input.second); });
}

void edit_distance() {
    measure(words, [](auto &input) {
        auto &[one, other] = input;
        vector<usize> row(other.size() + 1);
        std::iota(row.begin(), row.end(), 0);
        for (usize i = 0; i < one.size(); i++) {
            usize corner = row[0];
            row[0] = i + 1;
            for (usize j = 0; j < other.size(); j++) {
                usize changed = corner + (one[i] != other[j]);
                corner = row[j + 1];
                row[j + 1] = std::min({changed, corner + 1, row[j] + 1});
            }
        }
        return (u64)row.back();
    });
}

void knapsack() {
    measure(goods, [](auto &items) {
        vector<u64> row(CAPACITY + 1);
        for (auto [weight, value] : items)
            for (usize room = CAPACITY; room >= weight; room--) row[room] = std::max(row[room], row[room - weight] + value);
        return row[CAPACITY];
    });
}

void sieve() {
    measure(limit, [](usize limit) {
        vector<char> table(limit, 1);
        table[0] = table[1] = 0;
        for (usize p = 2; p * p < limit; p++)
            if (table[p])
                for (usize k = p * p; k < limit; k += p) table[k] = 0;
        vector<usize> primes;
        for (usize k = 0; k < limit; k++)
            if (table[k]) primes.push_back(k);
        u64 sum = 0;
        for (usize prime : primes) sum = mix(sum, prime);
        return sum;
    });
}

void mod_pow() {
    measure(powers, [](auto &powers) {
        u64 sum = 0;
        for (auto [base, exponent, modulus] : powers) {
            auto times = [modulus](u64 a, u64 b) { return (u64)((unsigned __int128)a * b % modulus); };
            u64 result = 1 % modulus;
            base %= modulus;
            for (; exponent > 0; exponent >>= 1) {
                if (exponent & 1) result = times(result, base);
                base = times(base, base);
            }
            sum = mix(sum, result);
        }
        return sum;
    });
}

int main(int count, char **words) {
    const pair<const char *, void (*)()> tasks[] = {
        {"sort", sort},
        {"sort_short", sort_short},
        {"stable_sort", stable_sort},
        {"radix_sort", radix_sort},
        {"binary_search", binary_search},
        {"heap", heap},
        {"union_find", union_find},
        {"prefix_sums", prefix_sums},
        {"fenwick", fenwick},
        {"segment_tree", segment_tree},
        {"bit_set", bit_set},
        {"ordered_map", ordered_map},
        {"small_map", small_map},
        {"lru_cache", lru_cache},
        {"lru_cache_ordered", lru_cache_ordered},
        {"bfs", bfs},
        {"dijkstra", dijkstra},
        {"spanning_tree", spanning_tree},
        {"text_search", text_search},
        {"text_search_worst", text_search_worst},
        {"edit_distance", edit_distance},
        {"knapsack", knapsack},
        {"sieve", sieve},
        {"mod_pow", mod_pow},
    };
    for (auto [name, start] : tasks) {
        if (count < 2) std::puts(name);
        else if (std::strcmp(words[1], name) == 0) start();
    }
}
