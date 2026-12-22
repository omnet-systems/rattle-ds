//! How much did a web server send between two moments? Answers each question without reading the log again.
//!
//! 1. `search` finds where the period starts and ends in the log, which is in order of time.
//! 2. `prefix_sum` adds up the bytes between those two places at once.
//! 3. `ring_buffer` keeps the last few requests, to show what was going on.

use rattle_ds::prefix_sum::PrefixSum;
use rattle_ds::ring_buffer::RingBuffer;
use rattle_ds::search::lower_bound;

fn main() {
    // The second of the day, the bytes sent, and the page.
    let log: [(u64, u64, &str); 7] = [
        (100, 512, "/"),
        (103, 2048, "/logo.png"),
        (103, 700, "/style.css"),
        (250, 512, "/"),
        (251, 90000, "/video"),
        (400, 512, "/"),
        (407, 1500, "/about"),
    ];

    let mut times = Vec::new();
    let mut sizes = Vec::new();
    let mut recent = RingBuffer::new(3);
    for (time, bytes, page) in log {
        times.push(time);
        sizes.push(bytes);
        recent.push(page);
    }
    let sent = PrefixSum::new(&sizes);

    for (from, to) in [(100, 200), (200, 300), (103, 104), (500, 600)] {
        let first = lower_bound(&times, &from);
        let end = lower_bound(&times, &to);
        if let Some(bytes) = sent.sum(first, end) {
            println!("{from} to {to}: {} requests, {bytes} bytes", end - first);
        }
    }

    let (older, newer) = recent.as_slices();
    for page in older.iter().chain(newer) {
        println!("recent: {page}");
    }
}
