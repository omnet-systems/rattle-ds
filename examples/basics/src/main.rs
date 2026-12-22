//! The basic structures, which Rattle's standard library already has, proved, under the same names as in Rust.
//! They work side by side with this library's.

use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};

fn main() {
    // A growing array, which is also a stack.
    let mut numbers = vec![3, 1, 2];
    numbers.push(5);
    println!("vector: last {:?}, then {} left", numbers.pop(), numbers.len());

    // A queue with two ends.
    let mut line = VecDeque::new();
    line.push_back("Ada");
    line.push_back("Bo");
    line.push_front("Cy");
    println!("queue: first {:?}, last {:?}", line.pop_front(), line.pop_back());

    // A doubly linked list, which joins another at once.
    let mut list = LinkedList::new();
    list.push_back(2);
    list.push_front(1);
    let mut more = LinkedList::new();
    more.push_back(3);
    list.append(&mut more);
    println!("linked list: {:?} to {:?}, {} items", list.front(), list.back(), list.len());

    // A hash map and a hash set.
    let mut ages = HashMap::new();
    ages.insert("Ada", 36);
    let mut seen = HashSet::new();
    println!("hash map: {:?}; hash set: {} then {}", ages.get("Ada"), seen.insert(7), seen.insert(7));

    // A sorted map, and a heap that gives the greatest first.
    let mut sorted = BTreeMap::new();
    sorted.insert(20, "b");
    sorted.insert(10, "a");
    let mut heap = BinaryHeap::new();
    heap.push(4);
    heap.push(9);
    println!("sorted map: {:?}; heap: {:?}", sorted.first_key_value(), heap.pop());
}
