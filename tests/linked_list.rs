use crate::support::Random;
use rattle_ds::linked_list::{Handle, LinkedList};

/// The same as `list` holds, by each way to see it.
fn same(list: &LinkedList<u64>, plain: &[(Handle, u64)]) {
    assert_eq!(list.len(), plain.len());
    assert_eq!(list.is_empty(), plain.is_empty());
    assert!(list.front() == plain.first().map(|e| e.0));
    assert!(list.back() == plain.last().map(|e| e.0));
    let entries = list.entries();
    assert_eq!(entries.len(), plain.len());
    assert!(entries.iter().zip(plain).all(|(a, b)| a.0 == b.0 && *a.1 == b.1));
    let mut at = list.front();
    for (handle, item) in plain {
        assert!(at == Some(*handle));
        assert_eq!(list.get(*handle), Some(item));
        assert!(list.contains(*handle));
        at = list.next(*handle);
    }
    assert!(at.is_none());
    let mut at = list.back();
    for (handle, _) in plain.iter().rev() {
        assert!(at == Some(*handle));
        at = list.previous(*handle);
    }
    assert!(at.is_none());
}

/// Against a `Vec` of the handles and items in order, with handles of items that were removed.
pub fn test() {
    let mut random = Random::new(83);
    for _ in 0..12 {
        let mut list = LinkedList::new();
        let mut plain: Vec<(Handle, u64)> = Vec::new();
        let mut gone: Vec<Handle> = Vec::new();
        let most = random.below(12) + 1;
        for step in 0..900u64 {
            let old = !gone.is_empty() && random.below(4) == 0;
            let handle = if old || plain.is_empty() {
                gone.get(random.below(gone.len() + 1)).copied()
            } else {
                Some(plain[random.below(plain.len())].0)
            };
            let at = handle.and_then(|h| plain.iter().position(|e| e.0 == h));
            let room = plain.len() < most;
            let made = match (random.below(if room { 14 } else { 10 }), handle) {
                (0 | 1, Some(h)) => {
                    assert_eq!(list.remove(h), at.map(|i| plain[i].1));
                    if let Some(i) = at {
                        gone.push(plain.remove(i).0);
                    }
                    None
                }
                (2, _) => {
                    assert_eq!(list.pop_front(), plain.first().map(|e| e.1));
                    if !plain.is_empty() {
                        gone.push(plain.remove(0).0);
                    }
                    None
                }
                (3, _) => {
                    let last = plain.pop();
                    assert_eq!(list.pop_back(), last.map(|e| e.1));
                    gone.extend(last.map(|e| e.0));
                    None
                }
                (4 | 5, Some(h)) => {
                    assert_eq!(list.move_to_front(h), at.is_some());
                    if let Some(i) = at {
                        let entry = plain.remove(i);
                        plain.insert(0, entry);
                    }
                    None
                }
                (6 | 7, Some(h)) => {
                    assert_eq!(list.move_to_back(h), at.is_some());
                    if let Some(i) = at {
                        let entry = plain.remove(i);
                        plain.push(entry);
                    }
                    None
                }
                (8, Some(h)) => {
                    match (list.get_mut(h), at) {
                        (Some(item), Some(i)) => {
                            *item += 1000;
                            plain[i].1 += 1000;
                        }
                        (item, at) => assert!(item.is_none() && at.is_none()),
                    }
                    None
                }
                (9, Some(h)) => {
                    assert_eq!(list.contains(h), at.is_some());
                    assert_eq!(list.get(h), at.map(|i| &plain[i].1));
                    assert!(list.next(h) == at.and_then(|i| plain.get(i + 1)).map(|e| e.0));
                    assert!(list.previous(h) == at.and_then(|i| plain[..i].last()).map(|e| e.0));
                    None
                }
                (10, _) => {
                    let new = list.push_front(step);
                    plain.insert(0, (new, step));
                    Some(new)
                }
                (11, _) => {
                    let new = list.push_back(step);
                    plain.push((new, step));
                    Some(new)
                }
                (12, Some(h)) => {
                    let new = list.insert_after(h, step);
                    assert_eq!(new.is_some(), at.is_some());
                    if let (Some(new), Some(i)) = (new, at) {
                        plain.insert(i + 1, (new, step));
                    }
                    new
                }
                (13, Some(h)) => {
                    let new = list.insert_before(h, step);
                    assert_eq!(new.is_some(), at.is_some());
                    if let (Some(new), Some(i)) = (new, at) {
                        plain.insert(i, (new, step));
                    }
                    new
                }
                _ => None,
            };
            if let Some(new) = made {
                assert!(!gone.contains(&new));
                assert_eq!(plain.iter().filter(|e| e.0 == new).count(), 1);
            }
            if step % 400 == 399 {
                list.clear();
                gone.extend(plain.drain(..).map(|e| e.0));
            }
            same(&list, &plain);
        }
    }
}
