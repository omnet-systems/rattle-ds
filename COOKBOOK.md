# Cookbook

Everyday problems, each solved in a few steps with modules of this library. Look for the words of your problem:

- [Autocomplete, with the most popular first](#autocomplete-with-the-most-popular-first): `top_k`, `trie`
- [Average, and an alarm when it gets too high](#average-and-an-alarm-when-it-gets-too-high): `moving_window`
- [Bookings that must not overlap, and the next free time](#bookings-that-must-not-overlap-and-the-next-free-time): `interval_set`
- [Budget: the best choice that fits](#budget-the-best-choice-that-fits): `knapsack`
- [Cheapest network, and the cables it can't lose](#cheapest-network-and-the-cables-it-cant-lose): `spanning_tree`, `bridges`
- [Compare two lists: who is new, who left](#compare-two-lists-who-is-new-who-left): `merge`
- [Compress data, and notice damage](#compress-data-and-notice-damage): `base64`, `crc32`, `lz77`
- [Count different visitors in little memory](#count-different-visitors-in-little-memory): `hashing`, `hyper_log_log`
- [Deduplicate events that arrive twice](#deduplicate-events-that-arrive-twice): `cache_ttl`
- [Did you mean? Correct a typing error](#did-you-mean-correct-a-typing-error): `edit_distance`, `select`
- [Diff of two texts](#diff-of-two-texts): `diff`
- [Find groups: accounts that belong to one person](#find-groups-accounts-that-belong-to-one-person): `interner`, `union_find`
- [Free hour that suits everyone](#free-hour-that-suits-everyone): `interval_set`
- [Highlight several words in a text](#highlight-several-words-in-a-text): `aho_corasick`, `interval_set`
- [Is this firewall change safe?](#is-this-firewall-change-safe)
- [Leaderboard with everyone's rank](#leaderboard-with-everyones-rank): `flat_map`, `tree_map`
- [Limit how often a user may try](#limit-how-often-a-user-may-try): `rate_limiter`
- [Match people to shifts](#match-people-to-shifts): `matching`
- [Meeting rooms: how many are needed, and who gets which](#meeting-rooms-how-many-are-needed-and-who-gets-which): `heap`
- [Most common words](#most-common-words): `multiset`, `top_k`
- [Order of tasks that depend on each other](#order-of-tasks-that-depend-on-each-other): `graph`, `interner`, `topological_sort`
- [Pattern: find every date in a text](#pattern-find-every-date-in-a-text): `regex`
- [Percentile of the last requests](#percentile-of-the-last-requests): `percentile`
- [Playlist, or any list that a user puts in order](#playlist-or-any-list-that-a-user-puts-in-order): `linked_list`
- [Read an upload that arrives in pieces](#read-an-upload-that-arrives-in-pieces)
- [Read JSON, and say what is wrong with it](#read-json-and-say-what-is-wrong-with-it): `json`
- [Reminders, timeouts and retries](#reminders-timeouts-and-retries): `timer_queue`
- [Route a web address to its handler](#route-a-web-address-to-its-handler): `percent`, `trie`
- [Sales in any period, while new ones come in](#sales-in-any-period-while-new-ones-come-in): `fenwick`
- [Search the same text many times](#search-the-same-text-many-times): `suffix_array`
- [Shortest route between places with names](#shortest-route-between-places-with-names): `dijkstra`, `graph`, `interner`
- [Slowest requests of a long log](#slowest-requests-of-a-long-log): `scored`, `top_k`
- [Split work or data over servers](#split-work-or-data-over-servers): `consistent_hash`
- [Spreadsheet export: totals from a CSV file](#spreadsheet-export-totals-from-a-csv-file): `csv`, `flat_map`
- [Undo and redo](#undo-and-redo): `history`
- [Watch the lowest price of any period](#watch-the-lowest-price-of-any-period): `combine`, `search`, `sparse_table`
- [Web page: show what a user wrote, safely](#web-page-show-what-a-user-wrote-safely): `html_escape`
- [Where is it? Inside a zone on a map](#where-is-it-inside-a-zone-on-a-map): `convex_hull`, `orientation`

Each piece of code is the body of a function: put it in `fn main() { .. }` in a file of yours, and run that with `scripts/run FILE.rs`. `scripts/cookbook` runs them all and checks that they print what this page shows. For whole programs, see [`examples/`](examples/).

## Autocomplete, with the most popular first

Modules: `top_k`, `trie`

`with_prefix` gives the words that start with what was typed, however many others there are. `top_k` keeps the most popular of them. For the first few in order of the alphabet, `with_prefix` is enough: give it that limit.

```rust
use rattle_ds::top_k::TopK;
use rattle_ds::trie::Trie;

let mut words = Trie::new(); // each with how often it was searched
for (word, searches) in [("banana", 50), ("car", 900), ("card", 120), ("care", 80), ("carpet", 200), ("cat", 700)] {
    words.insert(word.as_bytes(), (searches, word));
}
let mut best = TopK::new(3);
for (_, &entry) in words.with_prefix(b"car", usize::MAX) {
    best.add(entry);
}
for (searches, word) in best.into_sorted_vec() {
    println!("{word} ({searches})");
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

Modules: `diff`

`diff` gives a shortest list of steps from the old text to the new one, line by line. `apply` carries it out, so you can send only the steps.

```rust
use rattle_ds::diff::{apply, diff, Edit};

let old = "milk\neggs\nbread\njam\n";
let new = "milk\nbread\nhoney\njam\n";
let script = diff(old.as_bytes(), new.as_bytes());
let mut lines = old.lines();
for edit in &script {
    match edit {
        Edit::Keep => println!("  {}", lines.next().unwrap_or("")),
        Edit::Remove => println!("- {}", lines.next().unwrap_or("")),
        Edit::Insert(line) => print!("+ {}", String::from_utf8_lossy(line)),
    }
}
println!("same: {}", apply(old.as_bytes(), &script).as_deref() == Some(new.as_bytes()));
```

```text
  milk
- eggs
  bread
+ honey
  jam
same: true
```

## Find groups: accounts that belong to one person

Modules: `interner`, `union_find`

Whoever shares an address or a phone is one person. `interner` gives each name a number, and `union_find` joins the numbers.

```rust
use rattle_ds::interner::Interner;
use rattle_ds::union_find::UnionFind;

let shared = [("ann", "a@x.org"), ("ann2", "a@x.org"), ("bob", "555"), ("ann2", "777"), ("a.k.", "777")];
let mut names = Interner::new();
let links = shared.map(|(account, contact)| (names.number_of(account), names.number_of(contact)));
let mut people = UnionFind::new(names.len());
for (account, contact) in links {
    people.union(account, contact);
}
for account in ["ann", "ann2", "a.k.", "bob"] {
    let first = people.find(names.number_of(account));
    println!("{account} is {}", names.name_of(first).unwrap_or(&"unknown"));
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

Put everyone's meetings in one set. `first_gap` finds the first place with a whole hour free.

```rust
use rattle_ds::interval_set::IntervalSet;

let ann = [(540, 600), (660, 720)]; // minutes of the day
let bob = [(570, 630), (780, 840)];
let mut busy = IntervalSet::new();
for (from, to) in ann.into_iter().chain(bob) {
    busy.insert(from, to);
}
if let Some(at) = busy.first_gap(540, 60) {
    println!("meet at {}:{:02}", at / 60, at % 60);
}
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

## Is this firewall change safe?

Modules: `packet_rules`

`compare` looks at every packet there is, without trying them one by one. If two lists of rules differ, it shows a packet that they treat differently. If it says `Same`, there is none, and that is proved. Here someone moved a rule up to tidy the list.

```rust
use rattle_ds::packet_rules::{compare, without_rule, Answer, Rule, ANY, EVERYTHING};

let office = (167772160, 184549375); // 10.0.0.0/8
let tcp = (6, 6);
let web: Rule = (true, (ANY, ANY, tcp, (443, 443)));
let no_office: Rule = (false, (office, ANY, ANY, ANY));
let ssh: Rule = (true, (ANY, ANY, tcp, (22, 22)));

let old = [web, no_office, ssh];
let new = [web, ssh, no_office];
match compare(EVERYTHING, &old, &new, 10_000) {
    Answer::Differs((from, _, _, port)) => println!("not the same: {}.x.x.x, port {port}", from >> 24),
    other => println!("{other:?}"),
}
println!("without the last rule: {:?}", without_rule(&new, 2, 10_000));
```

```text
not the same: 10.x.x.x, port 22
without the last rule: Same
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
    let sum = points.get_or_insert(player, 0);
    order.remove(&(Reverse(*sum), player));
    *sum += won;
    order.insert((Reverse(*sum), player), ());
}
if let Some(&sum) = points.get(&"ada") {
    println!("ada is number {} of {}", order.rank(&(Reverse(sum), "ada")) + 1, order.len());
}
for ((Reverse(sum), player), _) in order.slice(0, 3) {
    println!("{player} {sum}");
}
```

```text
ada is number 1 of 4
ada 90
bob 80
cy 65
```

## Limit how often a user may try

Modules: `rate_limiter`

`CallerLimits` keeps a limit for each user, and forgets those who have their full allowance again, so strangers can't fill the memory. `when` says how long to wait, for the `Retry-After` of the answer.

```rust
use rattle_ds::rate_limiter::CallerLimits;

let mut users = CallerLimits::new(3, 20, 100_000); // 3 at once, then one each 20 s
for (now, user) in [(0, "eve"), (1, "eve"), (2, "ann"), (3, "eve"), (4, "eve"), (61, "eve")] {
    if users.allow(user, now, 1) {
        println!("{now}: {user} may try");
    } else if let Some(then) = users.when(&user, now, 1) {
        println!("{now}: {user} has to wait {} s", then - now);
    }
}
println!("remembers {}", users.len());
```

```text
0: eve may try
1: eve may try
2: ann may try
3: eve may try
4: eve has to wait 16 s
61: eve may try
remembers 1
```

## Match people to shifts

Modules: `matching`

Say who could take which shift. `match_pairs` fills as many as can be filled at all.

```rust
use rattle_ds::matching::match_pairs;

let people = ["ann", "bob", "cy"];
let shifts = ["early", "late", "night"];
let can = [(0, 0), (0, 1), (1, 0), (2, 1), (2, 2)]; // person, shift
let plan = match_pairs(3, &can);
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

Modules: `graph`, `interner`, `topological_sort`

Give each task a number with `interner`, and make an edge from each task to those that wait for it. If they wait for each other in a circle, the answer is `None`.

```rust
use rattle_ds::graph::Graph;
use rattle_ds::interner::Interner;
use rattle_ds::topological_sort::topological_sort;

let first_then = [("dig", "walls"), ("walls", "roof"), ("dig", "pipes"), ("pipes", "roof")];
let mut names = Interner::new();
let edges = first_then.map(|(first, then)| (names.number_of(first), names.number_of(then), 1));
match topological_sort(&Graph::from_edges(names.len(), &edges)) {
    Some(order) => order.iter().filter_map(|&task| names.name_of(task)).for_each(|name| println!("{name}")),
    None => println!("they wait for each other"),
}
```

```text
dig
walls
pipes
roof
```

## Pattern: find every date in a text

Modules: `regex`

`find_at` gives each match in turn. No text can make a pattern slow, so this is safe for text from strangers. The number is a limit on the pattern's size.

```rust
use rattle_ds::regex::Regex;

let text = b"Paid 2026-12-01, due 2026-12-24.";
if let Some(date) = Regex::new(b"\\d{4}-\\d\\d-\\d\\d", 1000) {
    let mut from = 0;
    while let Some((start, end)) = date.find_at(text, from) {
        println!("{}", String::from_utf8_lossy(&text[start..end]));
        from = end;
    }
}
```

```text
2026-12-01
2026-12-24
```

## Percentile of the last requests

Modules: `percentile`

`Percentiles` keeps the last readings in order. For a list that you have already, call `percentile`.

```rust
use rattle_ds::percentile::{percentile, Percentiles};

let mut last = Percentiles::new(100);
for request in 0..1000 {
    last.push(request * 37 % 501); // some milliseconds
}
for p in [50, 95, 99] {
    if let Some(took) = last.percentile(p) {
        println!("{p}% took at most {took} ms");
    }
}
println!("{:?}", percentile(&[120, 80, 700, 95], 50));
```

```text
50% took at most 251 ms
95% took at most 470 ms
99% took at most 490 ms
Some(95)
```

## Playlist, or any list that a user puts in order

Modules: `linked_list`

Each item has a handle, for the button or the row that shows it. Through that you insert next to it, move it or take it out in constant time, wherever it is by now. The handle of a removed item finds nothing, even when other items came since.

```rust
use rattle_ds::linked_list::LinkedList;

let mut songs = LinkedList::new();
let intro = songs.push_back("Intro");
let ballad = songs.push_back("Ballad");
let finale = songs.push_back("Finale");
songs.insert_after(intro, "Waltz"); // play this next
songs.move_to_front(finale);
songs.remove(ballad);
println!("{:?}", songs.remove(ballad)); // a second click changes nothing
let mut at = songs.front();
while let Some(song) = at {
    if let Some(title) = songs.get(song) {
        println!("{title}");
    }
    at = songs.next(song);
}
```

```text
None
Finale
Intro
Waltz
```

## Read an upload that arrives in pieces

Modules: `chunked`

A network cuts data at any place, here even inside a size. `chunked` reads HTTP's chunked coding, and is proved to give the same body wherever the cuts are, and to leave alone what comes after it.

```rust
use rattle_ds::chunked::Chunked;

let mut upload = Chunked::new(1000);
for piece in ["1", "0\r\nsixteen", " letters", "!\r", "\n0\r\n\r", "\nGET /next"] {
    let took = upload.push(piece.as_bytes());
    println!("took {took} of {}, done: {}", piece.len(), upload.is_done());
}
println!("{}", String::from_utf8_lossy(upload.bytes()));
```

```text
took 1 of 1, done: false
took 10 of 10, done: false
took 8 of 8, done: false
took 2 of 2, done: false
took 5 of 5, done: false
took 1 of 10, done: true
sixteen letters!
```

## Read JSON, and say what is wrong with it

Modules: `json`

`parse_or_explain` gives the value, or the place of the trouble. The limit bounds how deep it may go, so a hostile text can't exhaust the stack.

```rust
use rattle_ds::json::{Json, Trouble};

for text in ["{\"user\": \"Ann\", \"age\": 36}", "{\"user\": \"Bo\",}", "[[[[1]]]]"] {
    match Json::parse_or_explain(text.as_bytes(), 3) {
        Ok(value) => {
            let user = value.get("user").and_then(|it| it.as_str()).unwrap_or("nobody");
            let age = value.get("age").and_then(|it| it.as_number()).and_then(|it| it.as_u64()).unwrap_or(0);
            println!("{user} is {age}");
        }
        Err(Trouble::Syntax(place)) => println!("not JSON, seen at byte {place}"),
        Err(Trouble::TooDeep(place)) => println!("too deep at byte {place}"),
    }
}
```

```text
Ann is 36
not JSON, seen at byte 14
too deep at byte 3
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

Modules: `dijkstra`, `graph`, `interner`

`interner` turns names into numbers and back. A road that goes both ways is two edges.

```rust
use rattle_ds::dijkstra::shortest_path;
use rattle_ds::graph::Graph;
use rattle_ds::interner::Interner;

let roads = [("home", "park", 5), ("park", "shop", 4), ("home", "shop", 12), ("shop", "work", 3)];
let mut places = Interner::new();
let mut edges = Vec::new();
for (a, b, minutes) in roads {
    let (a, b) = (places.number_of(a), places.number_of(b));
    edges.extend([(a, b, minutes), (b, a, minutes)]);
}
let (from, to) = (places.number_of("home"), places.number_of("work"));
if let Some((minutes, path)) = shortest_path(&Graph::from_edges(places.len(), &edges), from, to) {
    let names: Vec<&str> = path.iter().filter_map(|&place| places.name_of(place).copied()).collect();
    println!("{} takes {minutes} minutes", names.join(" - "));
}
```

```text
home - park - shop - work takes 12 minutes
```

## Slowest requests of a long log

Modules: `scored`, `top_k`

Only the slowest ones are kept, so the log may be as long as it likes. `Scored` orders things by a number and lets them be of any kind.

```rust
use rattle_ds::scored::Scored;
use rattle_ds::top_k::TopK;

let log = [("/", 0.2, 12), ("/search", 1.5, 840), ("/cart", 1.9, 95), ("/report", 2.4, 2300), ("/search", 3.1, 910)];
let mut slowest = TopK::new(3);
for (path, at, took) in log {
    slowest.add(Scored::new(took, (path, at)));
}
for Scored { score, value: (path, at) } in slowest.into_sorted_vec() {
    println!("{score} ms  {path} at {at}");
}
```

```text
2300 ms  /report at 2.4
910 ms  /search at 3.1
840 ms  /search at 1.5
```

## Split work or data over servers

Modules: `consistent_hash`

Every machine that knows the list of servers finds the same one for a key. When a server goes, only its own keys move.

```rust
use rattle_ds::consistent_hash::NamedServers;

let mut servers = NamedServers::new();
for name in ["cache-a", "cache-b", "cache-c", "cache-d"] {
    servers.add(name.as_bytes());
}
let keys: Vec<String> = (0..1000).map(|user| format!("user {user}")).collect();
let place = |servers: &NamedServers| -> Vec<Option<Vec<u8>>> {
    keys.iter().map(|key| servers.pick(key.as_bytes()).map(<[u8]>::to_vec)).collect()
};
let before = place(&servers);
servers.remove(b"cache-c");
let after = place(&servers);
let moved = (0..keys.len()).filter(|&i| before[i] != after[i]).count();
let on_c = before.iter().filter(|was| was.as_deref() == Some(b"cache-c")).count();
println!("moved only what was on cache-c: {}", moved == on_c);
println!("about a quarter: {}", moved > 200 && moved < 300);
```

```text
moved only what was on cache-c: true
about a quarter: true
```

## Spreadsheet export: totals from a CSV file

Modules: `csv`, `flat_map`

`csv` reads the table, with quotes and commas in fields, and a sorted map adds up the amounts for each name.

```rust
use rattle_ds::csv::parse;
use rattle_ds::flat_map::FlatMap;

let file = b"customer,amount\n\"Lee, Ann\",20\nBo,5\n\"Lee, Ann\",7\n";
let mut totals = FlatMap::new();
for record in parse(file).unwrap_or_default().iter().skip(1) {
    if let [name, amount] = record.as_slice() {
        let amount: u64 = String::from_utf8_lossy(amount).parse().unwrap_or(0);
        *totals.get_or_insert(name.clone(), 0) += amount;
    }
}
for (name, total) in totals.as_slice() {
    println!("{}: {total}", String::from_utf8_lossy(name));
}
```

```text
Bo: 5
Lee, Ann: 27
```

## Undo and redo

Modules: `history`

`History` keeps what the document was before each change, up to a limit. A new change drops what could be redone.

```rust
use rattle_ds::history::History;

let mut text = History::new(String::new(), 100);
for key in "cat<<ub<>".chars() {
    match key {
        '<' => drop(text.undo()),
        '>' => drop(text.redo()),
        letter => text.change(format!("{}{letter}", text.current())),
    }
    println!("{key} {}", text.current());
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

## Web page: show what a user wrote, safely

Modules: `html_escape`

Escape the text just before it goes into the page. The result is proved to have no `<`, `>` or quotes left, so it can't open a tag or end a quoted attribute. Inside `<script>`, or as a link's address, other rules hold.

```rust
use rattle_ds::html_escape::escape;

let comment = "<script>alert('hi')</script> & more";
println!("<p>{}</p>", escape(comment));
```

```text
<p>&lt;script&gt;alert(&#39;hi&#39;)&lt;/script&gt; &amp; more</p>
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
