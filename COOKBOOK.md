# Cookbook

Everyday problems, each solved in a few steps with modules of this library. Look for the words of your problem:

- [Autocomplete, with the most popular first](#autocomplete-with-the-most-popular-first): `search`, `top_k`
- [Average, and an alarm when it gets too high](#average-and-an-alarm-when-it-gets-too-high): `moving_window`
- [Bookings that must not overlap, and the next free time](#bookings-that-must-not-overlap-and-the-next-free-time): `interval_set`
- [Budget: the best choice that fits](#budget-the-best-choice-that-fits): `knapsack`
- [Cheapest network, and the cables it can't lose](#cheapest-network-and-the-cables-it-cant-lose): `spanning_tree`, `bridges`
- [Compare two lists: who is new, who left](#compare-two-lists-who-is-new-who-left): `merge`
- [Compress data, and notice damage](#compress-data-and-notice-damage): `base64`, `crc32`, `lz77`
- [Count different visitors in little memory](#count-different-visitors-in-little-memory): `hashing`, `hyper_log_log`
- [Deduplicate events that arrive twice](#deduplicate-events-that-arrive-twice): `cache_ttl`
- [Did you mean? Correct a typing error](#did-you-mean-correct-a-typing-error): `edit_distance`, `select`
- [Diff of two texts](#diff-of-two-texts): `lcs`
- [Find groups: accounts that belong to one person](#find-groups-accounts-that-belong-to-one-person): `bi_map`, `union_find`
- [Free hour that suits everyone](#free-hour-that-suits-everyone): `interval_set`
- [Highlight several words in a text](#highlight-several-words-in-a-text): `aho_corasick`, `interval_set`
- [Leaderboard with everyone's rank](#leaderboard-with-everyones-rank): `flat_map`, `tree_map`
- [Limit how often a user may try](#limit-how-often-a-user-may-try): `flat_map`, `rate_limiter`
- [Match people to shifts](#match-people-to-shifts): `graph`, `matching`
- [Meeting rooms: how many are needed, and who gets which](#meeting-rooms-how-many-are-needed-and-who-gets-which): `heap`
- [Most common words](#most-common-words): `multiset`, `top_k`
- [Order of tasks that depend on each other](#order-of-tasks-that-depend-on-each-other): `bi_map`, `graph`, `topological_sort`
- [Percentile of the last requests](#percentile-of-the-last-requests): `ring_buffer`, `tree_map`
- [Reminders, timeouts and retries](#reminders-timeouts-and-retries): `timer_queue`
- [Route a web address to its handler](#route-a-web-address-to-its-handler): `percent`, `trie`
- [Sales in any period, while new ones come in](#sales-in-any-period-while-new-ones-come-in): `fenwick`
- [Search the same text many times](#search-the-same-text-many-times): `suffix_array`
- [Shortest route between places with names](#shortest-route-between-places-with-names): `bi_map`, `dijkstra`, `graph`
- [Slowest requests of a long log](#slowest-requests-of-a-long-log): `top_k`
- [Split work or data over servers](#split-work-or-data-over-servers): `consistent_hash`, `hashing`
- [Undo and redo](#undo-and-redo): `gap_buffer`, `persistent_vector`
- [Watch the lowest price of any period](#watch-the-lowest-price-of-any-period): `combine`, `search`, `sparse_table`
- [Where is it? Inside a zone on a map](#where-is-it-inside-a-zone-on-a-map): `convex_hull`, `orientation`

Each piece of code is the body of a function: put it in `fn main() { .. }` in a file of yours, and run that with `scripts/run FILE.rs`. `scripts/cookbook` runs them all and checks that they print what this page shows. For whole programs, see [`examples/`](examples/).

## Autocomplete, with the most popular first

Modules: `search`, `top_k`

Keep the words sorted. Those that start with what was typed are next to each other, so `lower_bound` finds the first one, and `top_k` keeps the most popular.

```rust
use rattle_ds::search::lower_bound;
use rattle_ds::top_k::TopK;

let words = ["banana", "car", "card", "care", "carpet", "cat"]; // sorted
let searches = [50, 900, 120, 80, 200, 700];
let typed = "car";
let mut best = TopK::new(3);
let mut at = lower_bound(&words, &typed);
while at < words.len() && words[at].starts_with(typed) {
    best.add((searches[at], words[at]));
    at += 1;
}
for (count, word) in best.into_sorted_vec() {
    println!("{word} ({count})");
}
```

```text
car (900)
carpet (200)
card (120)
```

## Average, and an alarm when it gets too high

Modules: `moving_window`

`TimeWindow` keeps the readings of the last minute, however many there are, and knows their mean at once.

```rust
use rattle_ds::moving_window::TimeWindow;

let readings = [(0, 120), (20, 130), (45, 700), (70, 900), (140, 110)]; // seconds, milliseconds
let mut minute = TimeWindow::new(60);
for (now, took) in readings {
    minute.push(now, took);
    if let Some(mean) = minute.mean() {
        let alarm = if mean > 500 { "  ALARM" } else { "" };
        println!("at {now}: {mean} ms, from {} readings{alarm}", minute.len());
    }
}
```

```text
at 0: 120 ms, from 1 readings
at 20: 125 ms, from 2 readings
at 45: 316 ms, from 3 readings
at 70: 576 ms, from 3 readings  ALARM
at 140: 110 ms, from 1 readings
```

## Bookings that must not overlap, and the next free time

Modules: `interval_set`

One set has all the taken times. `overlaps` answers whether a wish fits, and `first_free` where to go on looking.

```rust
use rattle_ds::interval_set::IntervalSet;

let mut taken = IntervalSet::new(); // minutes of the day
for (from, to) in [(540, 600), (630, 690), (590, 620), (600, 630)] {
    if taken.overlaps(from, to) {
        println!("{from} to {to}: taken, the next free minute is {}", taken.first_free(from));
    } else {
        taken.insert(from, to);
        println!("{from} to {to}: booked");
    }
}
println!("busy: {:?}", taken.ranges());
```

```text
540 to 600: booked
630 to 690: booked
590 to 620: taken, the next free minute is 600
600 to 630: booked
busy: [(540, 690)]
```

## Budget: the best choice that fits

Modules: `knapsack`

Each thing has a price and a worth. `best_items` picks those that are worth the most for the money.

```rust
use rattle_ds::knapsack::best_items;

let wishes = [("tent", 90), ("stove", 40), ("lamp", 25), ("boots", 70), ("map", 5)];
let options = [(90, 60), (40, 30), (25, 18), (70, 55), (5, 4)]; // price, worth
let picked = best_items(&options, 140);
let mut left = 140;
for ((name, price), pick) in wishes.into_iter().zip(picked) {
    if pick {
        left -= price;
        println!("buy the {name} for {price}");
    }
}
println!("left: {left}");
```

```text
buy the stove for 40
buy the lamp for 25
buy the boots for 70
buy the map for 5
left: 0
```

## Cheapest network, and the cables it can't lose

Modules: `spanning_tree`, `bridges`

`spanning_tree` picks the cheapest cables that still connect every house. `bridges` says which cables of the full plan have no way around them.

```rust
use rattle_ds::bridges::bridges;
use rattle_ds::spanning_tree::spanning_tree;

let houses = 5;
let cables = [(0, 1, 40), (1, 2, 25), (0, 2, 30), (2, 3, 60), (3, 4, 10)]; // from, to, cost
let chosen = spanning_tree(houses, &cables);
let mut cost = 0;
for (a, b, price) in &chosen {
    println!("lay {a}-{b} for {price}");
    cost += price;
}
println!("total {cost}, connected: {}", chosen.len() == houses - 1);
for ((a, b, _), critical) in cables.iter().zip(bridges(houses, &cables)) {
    if critical {
        println!("{a}-{b} has no way around it");
    }
}
```

```text
lay 3-4 for 10
lay 1-2 for 25
lay 0-2 for 30
lay 2-3 for 60
total 125, connected: true
2-3 has no way around it
3-4 has no way around it
```

## Compare two lists: who is new, who left

Modules: `merge`

Sort both lists. Then they are sets, and each question is one call.

```rust
use rattle_ds::merge::{difference, intersection, union};

let mut before = ["mia", "ada", "tom", "zoe"];
let mut after = ["zoe", "ben", "ada", "kim"];
before.sort();
after.sort();
println!("new: {:?}", difference(&after, &before));
println!("left: {:?}", difference(&before, &after));
println!("stayed: {:?}", intersection(&before, &after));
println!("ever: {:?}", union(&before, &after));
```

```text
new: ["ben", "kim"]
left: ["mia", "tom"]
stayed: ["ada", "zoe"]
ever: ["ada", "ben", "kim", "mia", "tom", "zoe"]
```

## Compress data, and notice damage

Modules: `base64`, `crc32`, `lz77`

Compress, turn it into text that fits in JSON, and send the checksum of the original with it. On the other side, undo each step and compare.

```rust
use rattle_ds::base64;
use rattle_ds::crc32::crc32;
use rattle_ds::lz77::{compress, decompress};

let page = "<li>red</li><li>green</li><li>blue</li>".repeat(20);
let sum = crc32(page.as_bytes());
let sent = base64::encode(&compress(page.as_bytes()));
println!("small: {}", sent.len() < page.len() / 5);

let limit = 1_000_000; // don't unpack more than this
let got = base64::decode(&sent).and_then(|code| decompress(&code, limit));
println!("whole: {}", got.is_some_and(|bytes| crc32(&bytes) == sum));
```

```text
small: true
whole: true
```

## Count different visitors in little memory

Modules: `hashing`, `hyper_log_log`

A sketch of 4 KB counts millions of different visitors, about right. Sketches of two days merge into one for both, where who came twice counts once.

```rust
use rattle_ds::hashing::hash_number;
use rattle_ds::hyper_log_log::HyperLogLog;

let mut monday = HyperLogLog::new(12);
let mut tuesday = HyperLogLog::new(12);
for visitor in 0..60_000 {
    monday.add(hash_number(visitor));
    monday.add(hash_number(visitor)); // a second visit
    tuesday.add(hash_number(visitor + 30_000));
}
monday.merge(&tuesday); // 90,000 different ones
let about = monday.estimate();
println!("within 5%: {}", about > 85_500 && about < 94_500);
```

```text
within 5%: true
```

## Deduplicate events that arrive twice

Modules: `cache_ttl`

Remember each event's id for as long as a repeat may come. There is room for 10,000 ids here: if more come within that time, those not looked at for longest are forgotten.

```rust
use rattle_ds::cache_ttl::CacheTtl;

let events = [(0, 71, "paid"), (2, 72, "sent"), (5, 71, "paid"), (400, 71, "paid")]; // time, id
let mut seen = CacheTtl::new(10_000);
for (now, id, what) in events {
    if seen.contains_key(&id, now) {
        println!("at {now}: skip {id}");
    } else {
        seen.insert(id, (), now + 300);
        println!("at {now}: handle {id}, {what}");
    }
}
```

```text
at 0: handle 71, paid
at 2: handle 72, sent
at 5: skip 71
at 400: handle 71, paid
```

## Did you mean? Correct a typing error

Modules: `edit_distance`, `select`

The distance to a word is the number of letters to change, put in or take out. The least one is the best guess.

```rust
use rattle_ds::edit_distance::edit_distance;
use rattle_ds::select::least;

let commands = ["install", "inspect", "update", "uninstall", "list"];
let typed = "instal";
let mut near = Vec::new();
for name in commands {
    near.push((edit_distance(typed.as_bytes(), name.as_bytes()), name));
}
for (edits, name) in least(&near, 2) {
    println!("{name}: {edits} edits away");
}
```

```text
install: 1 edits away
uninstall: 3 edits away
```

## Diff of two texts

Modules: `lcs`

`lcs` gives the lines that both texts keep. What is between them in the old text was removed, and in the new one added.

```rust
use rattle_ds::lcs::lcs;

let old: Vec<&str> = "milk\neggs\nbread\njam".split('\n').collect();
let new: Vec<&str> = "milk\nbread\nhoney\njam".split('\n').collect();
let mut kept = lcs(&old, &new);
kept.push((old.len(), new.len()));
let (mut i, mut j) = (0, 0);
for (to_i, to_j) in kept {
    old[i..to_i].iter().for_each(|line| println!("- {line}"));
    new[j..to_j].iter().for_each(|line| println!("+ {line}"));
    if to_i < old.len() {
        println!("  {}", old[to_i]);
    }
    (i, j) = (to_i + 1, to_j + 1);
}
```

```text
  milk
- eggs
  bread
+ honey
  jam
```

## Find groups: accounts that belong to one person

Modules: `bi_map`, `union_find`

Whoever shares an address or a phone is one person. Give each name a number with `bi_map`, and join the numbers with `union_find`.

```rust
use rattle_ds::bi_map::BiMap;
use rattle_ds::union_find::UnionFind;

let shared = [("ann", "a@x.org"), ("ann2", "a@x.org"), ("bob", "555"), ("ann2", "777"), ("a.k.", "777")];
let mut ids = BiMap::new();
for (account, contact) in shared {
    ids.insert(account, ids.len());
    ids.insert(contact, ids.len());
}
let mut people = UnionFind::new(ids.len());
for (account, contact) in shared {
    if let (Some(&a), Some(&c)) = (ids.get_by_left(&account), ids.get_by_left(&contact)) {
        people.union(a, c);
    }
}
for account in ["ann", "ann2", "a.k.", "bob"] {
    let id = ids.get_by_left(&account).copied().unwrap_or(usize::MAX);
    let first = people.find(id);
    println!("{account} is {}", ids.get_by_right(&first).unwrap_or(&"unknown"));
}
```

```text
ann is ann
ann2 is ann
a.k. is ann
bob is bob
```

## Free hour that suits everyone

Modules: `interval_set`

Put everyone's meetings in one set. Then step from one free time to the next until a whole hour is free.

```rust
use rattle_ds::interval_set::IntervalSet;

let ann = [(540, 600), (660, 720)]; // minutes of the day
let bob = [(570, 630), (780, 840)];
let mut busy = IntervalSet::new();
for (from, to) in ann.into_iter().chain(bob) {
    busy.insert(from, to);
}
let mut at = busy.first_free(540);
while busy.overlaps(at, at + 60) {
    at = busy.first_free(at + 1);
}
println!("meet at {}:{:02}", at / 60, at % 60);
```

```text
meet at 12:00
```

## Highlight several words in a text

Modules: `aho_corasick`, `interval_set`

`aho_corasick` finds all the words in one pass, however many there are. Matches may overlap, and `interval_set` joins those into one range.

```rust
use rattle_ds::aho_corasick::AhoCorasick;
use rattle_ds::interval_set::IntervalSet;

let text = "the rainbow after the rain";
let words = ["rain", "rainbow", "bow", "after"];
let machine = AhoCorasick::new(words.iter().map(|word| word.as_bytes().to_vec()).collect());
let mut marked = IntervalSet::new();
for (start, word) in machine.find_all(text.as_bytes()) {
    marked.insert(start as u64, (start + words[word].len()) as u64);
}
let (mut out, mut at) = (String::new(), 0);
for &(from, to) in marked.ranges() {
    out = out + &text[at..from as usize] + "[" + &text[from as usize..to as usize] + "]";
    at = to as usize;
}
println!("{out}{}", &text[at..]);
```

```text
the [rainbow] [after] the [rain]
```

## Leaderboard with everyone's rank

Modules: `flat_map`, `tree_map`

`tree_map` keeps the players in order of their points and knows the rank of each. `flat_map` finds the points of a player.

```rust
use core::cmp::Reverse;
use rattle_ds::flat_map::FlatMap;
use rattle_ds::tree_map::TreeMap;

let mut points = FlatMap::new();
let mut order = TreeMap::new(); // the most points first
for (player, won) in [("ada", 50), ("bob", 80), ("cy", 65), ("ada", 40), ("dan", 10)] {
    let had = points.get(&player).copied().unwrap_or(0);
    order.remove(&(Reverse(had), player));
    order.insert((Reverse(had + won), player), ());
    points.insert(player, had + won);
}
let ada = points.get(&"ada").copied().unwrap_or(0);
println!("ada is number {} of {}", order.rank(&(Reverse(ada), "ada")) + 1, order.len());
for rank in 0..3 {
    if let Some(((Reverse(points), player), _)) = order.at(rank) {
        println!("{}. {player} {points}", rank + 1);
    }
}
```

```text
ada is number 1 of 4
1. ada 90
2. bob 80
3. cy 65
```

## Limit how often a user may try

Modules: `flat_map`, `rate_limiter`

A `SlidingWindow` for each user. `when` says how long to wait, for the `Retry-After` of the answer.

```rust
use rattle_ds::flat_map::FlatMap;
use rattle_ds::rate_limiter::SlidingWindow;

let mut users = FlatMap::new();
for (now, user) in [(0, "eve"), (1, "eve"), (2, "ann"), (3, "eve"), (4, "eve"), (61, "eve")] {
    if !users.contains_key(&user) {
        users.insert(user, SlidingWindow::new(3, 60)); // 3 times a minute
    }
    if let Some(window) = users.get_mut(&user) {
        if window.allow(now) {
            println!("{now}: {user} may try");
        } else if let Some(then) = window.when(now) {
            println!("{now}: {user} has to wait {} s", then - now);
        }
    }
}
```

```text
0: eve may try
1: eve may try
2: ann may try
3: eve may try
4: eve has to wait 56 s
61: eve may try
```

## Match people to shifts

Modules: `graph`, `matching`

An edge for each shift that someone could take. `maximum_matching` fills as many as can be filled at all.

```rust
use rattle_ds::graph::Graph;
use rattle_ds::matching::maximum_matching;

let people = ["ann", "bob", "cy"];
let shifts = ["early", "late", "night"];
let can = [(0, 0, 1), (0, 1, 1), (1, 0, 1), (2, 1, 1), (2, 2, 1)]; // person, shift, any weight
let plan = maximum_matching(&Graph::from_edges(3, &can));
for (person, shift) in people.iter().zip(plan) {
    match shift {
        Some(shift) => println!("{person}: {}", shifts[shift]),
        None => println!("{person}: free"),
    }
}
```

```text
ann: late
bob: early
cy: night
```

## Meeting rooms: how many are needed, and who gets which

Modules: `heap`

Go through the meetings by their start. A heap has the rooms by the time when they are free again, so the first one to be free is always on top.

```rust
use rattle_ds::heap::MinHeap;

let mut meetings = [(9, 11), (10, 12), (11, 13), (9, 10), (12, 14)];
meetings.sort();
let mut rooms = MinHeap::new(); // when it is free, and its number
for (start, end) in meetings {
    let room = match rooms.peek().copied() {
        Some((free, room)) if free <= start => {
            rooms.pop();
            room
        }
        _ => rooms.len() + 1,
    };
    rooms.push((end, room));
    println!("{start} to {end}: room {room}");
}
println!("{} rooms", rooms.len());
```

```text
9 to 10: room 1
9 to 11: room 2
10 to 12: room 1
11 to 13: room 2
12 to 14: room 1
2 rooms
```

## Most common words

Modules: `multiset`, `top_k`

`multiset` counts, and `top_k` keeps the greatest counts.

```rust
use rattle_ds::multiset::Multiset;
use rattle_ds::top_k::TopK;

let text = "the cat and the dog and the bird";
let mut words = Multiset::new();
for word in text.split(' ') {
    words.insert(word);
}
let mut top = TopK::new(2);
for &(word, count) in words.as_slice() {
    top.add((count, word));
}
println!("{} words, {} different", words.len(), words.distinct());
println!("{:?}", top.into_sorted_vec());
```

```text
8 words, 5 different
[(3, "the"), (2, "and")]
```

## Order of tasks that depend on each other

Modules: `bi_map`, `graph`, `topological_sort`

Give each task a number, and make an edge from each task to those that wait for it. If they wait for each other in a circle, the answer is `None`.

```rust
use rattle_ds::bi_map::BiMap;
use rattle_ds::graph::Graph;
use rattle_ds::topological_sort::topological_sort;

let first_then = [("dig", "walls"), ("walls", "roof"), ("dig", "pipes"), ("pipes", "roof")];
let mut ids = BiMap::new();
let mut edges = Vec::new();
for (first, then) in first_then {
    ids.insert(first, ids.len()); // false if it has a number already
    ids.insert(then, ids.len());
    if let (Some(&a), Some(&b)) = (ids.get_by_left(&first), ids.get_by_left(&then)) {
        edges.push((a, b, 1));
    }
}
match topological_sort(&Graph::from_edges(ids.len(), &edges)) {
    Some(order) => order.iter().filter_map(|id| ids.get_by_right(id)).for_each(|task| println!("{task}")),
    None => println!("they wait for each other"),
}
```

```text
dig
walls
pipes
roof
```

## Percentile of the last requests

Modules: `ring_buffer`, `tree_map`

`tree_map` keeps the last readings sorted, and `at` picks the one at any rank. `ring_buffer` says which one is the oldest, to take it out again. The number of the request tells equal readings apart.

```rust
use rattle_ds::ring_buffer::RingBuffer;
use rattle_ds::tree_map::TreeMap;

let mut last = RingBuffer::new(100);
let mut sorted = TreeMap::new();
for request in 0..1000 {
    let took = request * 37 % 501; // some milliseconds
    if let Some(oldest) = last.push((took, request)) {
        sorted.remove(&oldest);
    }
    sorted.insert((took, request), ());
}
for percent in [50, 95, 99] {
    if let Some(((took, _), _)) = sorted.at((sorted.len() - 1) * percent / 100) {
        println!("{percent}% took at most {took} ms");
    }
}
```

```text
50% took at most 251 ms
95% took at most 470 ms
99% took at most 490 ms
```

## Reminders, timeouts and retries

Modules: `timer_queue`

Put in what is to be done and when. `pop_due` gives what is due by now, the first one first, and `cancel` takes one back.

```rust
use rattle_ds::timer_queue::TimerQueue;

let mut timers = TimerQueue::new();
timers.insert(30, "close the idle connection");
let retry = timers.insert(10, "try again");
timers.insert(20, "send the reminder");
if let Some(id) = retry {
    timers.cancel(id); // it worked in the meantime
}
for now in [5, 25, 60] {
    while let Some((due, what)) = timers.pop_due(now) {
        println!("at {now}: {what} (was due at {due})");
    }
}
```

```text
at 25: send the reminder (was due at 20)
at 60: close the idle connection (was due at 30)
```

## Route a web address to its handler

Modules: `percent`, `trie`

`longest_prefix` finds the most specific route. `percent` decodes what is left of the path.

```rust
use rattle_ds::percent;
use rattle_ds::trie::Trie;

let mut routes = Trie::new();
routes.insert(b"/", "home");
routes.insert(b"/files/", "files");
routes.insert(b"/files/shared/", "shared files");
for path in ["/files/my%20notes.txt", "/files/shared/a.txt", "/about"] {
    if let Some((matched, handler)) = routes.longest_prefix(path.as_bytes()) {
        let rest = percent::decode(path[matched..].as_bytes()).and_then(|b| String::from_utf8(b).ok());
        println!("{handler}: {}", rest.as_deref().unwrap_or("bad address"));
    }
}
```

```text
files: my notes.txt
shared files: a.txt
home: about
```

## Sales in any period, while new ones come in

Modules: `fenwick`

Changing a day and adding up any run of days both take a few steps, also with a million days.

```rust
use rattle_ds::fenwick::Fenwick;

let mut days = Fenwick::new(&[120, 80, 0, 200, 150, 90, 60]);
println!("the first three days: {:?}", days.sum(0, 3));
days.add(2, 500); // a late order for day 2
println!("the first three days: {:?}", days.sum(0, 3));
println!("the whole week: {:?}", days.sum(0, days.len()));
println!("days 5 to 9: {:?}", days.sum(5, 9)); // there is no day 8
```

```text
the first three days: Some(200)
the first three days: Some(700)
the whole week: Some(1200)
days 5 to 9: None
```

## Search the same text many times

Modules: `suffix_array`

Sort the endings of the text once. Then each search takes a few steps, however long the text is.

```rust
use rattle_ds::suffix_array::{matches, suffix_array};

let text = b"she sells sea shells by the sea shore";
let order = suffix_array(text);
for word in ["sea", "she", "shell", "ship"] {
    let (first, end) = matches(text, &order, word.as_bytes());
    let mut places = order[first..end].to_vec();
    places.sort();
    println!("{word}: {places:?}");
}
```

```text
sea: [10, 28]
she: [0, 14]
shell: [14]
ship: []
```

## Shortest route between places with names

Modules: `bi_map`, `dijkstra`, `graph`

`bi_map` turns names into numbers and back. A road that goes both ways is two edges.

```rust
use rattle_ds::bi_map::BiMap;
use rattle_ds::dijkstra::shortest_path;
use rattle_ds::graph::Graph;

let roads = [("home", "park", 5), ("park", "shop", 4), ("home", "shop", 12), ("shop", "work", 3)];
let mut ids = BiMap::new();
let mut edges = Vec::new();
for (a, b, minutes) in roads {
    ids.insert(a, ids.len()); // false if it has a number already
    ids.insert(b, ids.len());
    if let (Some(&a), Some(&b)) = (ids.get_by_left(&a), ids.get_by_left(&b)) {
        edges.extend([(a, b, minutes), (b, a, minutes)]);
    }
}
let map = Graph::from_edges(ids.len(), &edges);
if let (Some(&from), Some(&to)) = (ids.get_by_left(&"home"), ids.get_by_left(&"work")) {
    if let Some((minutes, path)) = shortest_path(&map, from, to) {
        let names: Vec<&str> = path.iter().filter_map(|id| ids.get_by_right(id).copied()).collect();
        println!("{} takes {minutes} minutes", names.join(" - "));
    }
}
```

```text
home - park - shop - work takes 12 minutes
```

## Slowest requests of a long log

Modules: `top_k`

Only the slowest ones are kept, so the log may be as long as it likes.

```rust
use rattle_ds::top_k::TopK;

let log = [("/", 12), ("/search", 840), ("/cart", 95), ("/report", 2300), ("/search", 910)];
let mut slowest = TopK::new(3);
for (path, took) in log {
    slowest.add((took, path));
}
for (took, path) in slowest.into_sorted_vec() {
    println!("{took} ms  {path}");
}
```

```text
2300 ms  /report
910 ms  /search
840 ms  /search
```

## Split work or data over servers

Modules: `consistent_hash`, `hashing`

Every machine that knows the list of servers finds the same one for a key. When a server goes, only its own keys move.

```rust
use rattle_ds::consistent_hash::Servers;
use rattle_ds::hashing::hash_bytes;

let mut servers = Servers::new();
for id in [1, 2, 3, 4] {
    servers.add(id);
}
let keys: Vec<u64> = (0..1000).map(|user| hash_bytes(format!("user {user}").as_bytes())).collect();
let before: Vec<Option<u64>> = keys.iter().map(|&key| servers.pick(key)).collect();
servers.remove(3);
let moved = keys.iter().zip(&before).filter(|(key, was)| servers.pick(**key) != **was).count();
let on_3 = before.iter().filter(|was| **was == Some(3)).count();
println!("moved only what was on server 3: {}", moved == on_3);
println!("about a quarter: {}", moved > 200 && moved < 300);
```

```text
moved only what was on server 3: true
about a quarter: true
```

## Undo and redo

Modules: `gap_buffer`, `persistent_vector`

Every change makes a new version of the document, and the old ones stay. `gap_buffer` holds the versions with a cursor: undo moves it left, redo moves it right, and a new change drops what was ahead.

```rust
use rattle_ds::gap_buffer::GapBuffer;
use rattle_ds::persistent_vector::PersistentVector;

let mut text = PersistentVector::new();
let mut history = GapBuffer::from_vec(vec![0]); // version 0 is empty
let mut shown = 0;
for key in "cat<<ub<>".chars() {
    match key {
        '<' if history.cursor() > 1 => drop(history.move_left()),
        '<' => {} // nothing to undo
        '>' => drop(history.move_right()),
        letter => {
            while history.delete_forward().is_some() {}
            history.insert(text.push(shown, letter).unwrap_or(shown));
        }
    }
    shown = history.get(history.cursor() - 1).copied().unwrap_or(0);
    let letters: String = (0..).map_while(|i| text.get(shown, i)).collect();
    println!("{key} {letters}");
}
```

```text
c c
a ca
t cat
< ca
< c
u cu
b cub
< cu
> cub
```

## Watch the lowest price of any period

Modules: `combine`, `search`, `sparse_table`

`search` turns two dates into places in the list. `sparse_table` then knows the least price between them, and with the pair also when it was.

```rust
use rattle_ds::combine::Min;
use rattle_ds::search::lower_bound;
use rattle_ds::sparse_table::SparseTable;

let dates = [20260105, 20260112, 20260203, 20260220, 20260301];
let prices = [310, 295, 320, 280, 305];
let table = SparseTable::new((0..dates.len()).map(|day| Min((prices[day], dates[day]))).collect());
for (from, to) in [(20260101, 20260201), (20260201, 20260301), (20260401, 20260501)] {
    match table.query(lower_bound(&dates, &from), lower_bound(&dates, &to)) {
        Some(Min((price, date))) => println!("least {price}, on {date}"),
        None => println!("no prices from {from} to {to}"),
    }
}
```

```text
least 295, on 20260112
least 280, on 20260220
no prices from 20260401 to 20260501
```

## Where is it? Inside a zone on a map

Modules: `convex_hull`, `orientation`

`convex_hull` draws the zone around some points. Something is inside if it is to the left of every side.

```rust
use core::cmp::Ordering;
use rattle_ds::convex_hull::convex_hull;
use rattle_ds::orientation::orientation;

let stops = [(0, 0), (8, 1), (9, 7), (2, 6), (4, 3)];
let zone = convex_hull(&stops);
println!("corners: {zone:?}");
for place in [(5, 5), (1, 6)] {
    let inside = (0..zone.len()).all(|i| {
        orientation(zone[i], zone[(i + 1) % zone.len()], place) != Ordering::Less
    });
    println!("{place:?} is {}", if inside { "inside" } else { "outside" });
}
```

```text
corners: [(0, 0), (8, 1), (9, 7), (2, 6)]
(5, 5) is inside
(1, 6) is outside
```
