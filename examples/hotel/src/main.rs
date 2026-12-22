//! A hotel plans its month from a list of bookings.
//!
//! 1. `difference` turns the bookings into the number of guests on each night.
//! 2. `prefix_sum` gives the guests of any week, to order breakfasts.
//! 3. `heap` gives the three quietest nights, to repair rooms.

use rattle_ds::difference::Difference;
use rattle_ds::heap::MinHeap;
use rattle_ds::prefix_sum::PrefixSum;

fn main() {
    let nights = 14;
    // The first night, the morning of leaving, and the guests.
    let bookings = [(0, 5, 2), (1, 3, 4), (4, 9, 3), (7, 14, 1), (10, 12, 5), (12, 20, 2)];

    let mut guests = Difference::zeros(nights);
    for (from, to, people) in bookings {
        if !guests.add(from, to, people) {
            println!("refused: a stay from {from} to {to} doesn't fit in the month");
        }
    }
    let guests = guests.finish();

    let breakfasts = PrefixSum::new(&guests);
    for week in 0..2 {
        if let Some(count) = breakfasts.sum(week * 7, week * 7 + 7) {
            println!("week {}: {count} breakfasts", week + 1);
        }
    }

    let mut by_guests = Vec::new();
    for (night, &people) in guests.iter().enumerate() {
        by_guests.push((people, night));
    }
    let mut quietest = MinHeap::from_vec(by_guests);
    for _ in 0..3 {
        if let Some((people, night)) = quietest.pop() {
            println!("quiet night {night}: {people} guests");
        }
    }
}
