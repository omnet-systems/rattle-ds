use crate::support::Random;
use rattle_ds::tree_list::TreeList;

pub fn test() {
    agrees_with_a_vec();
    stays_fast_when_all_the_changes_are_at_one_end();
}

fn compare(list: &TreeList<String>, naive: &[String]) {
    assert_eq!(list.len(), naive.len());
    assert_eq!(list.is_empty(), naive.is_empty());
    for index in 0..naive.len() + 2 {
        assert_eq!(list.get(index), naive.get(index));
    }
}

fn agrees_with_a_vec() {
    let mut random = Random::new(29);
    for round in 0..60 {
        let mut list = TreeList::new();
        let mut naive: Vec<String> = Vec::new();
        // Some rounds mostly put items in, others mostly take them out.
        let bias = 3 + round % 5;
        for step in 0..400u64 {
            let index = (random.next() % (naive.len() as u64 + 2)) as usize;
            let item = step.to_string();
            match random.next() % 10 {
                n if n < bias => {
                    let inside = index <= naive.len();
                    assert_eq!(list.insert(index, item.clone()), inside);
                    if inside {
                        naive.insert(index, item);
                    }
                }
                8 => {
                    list.push(item.clone());
                    naive.push(item);
                }
                9 => match (list.get_mut(index), naive.get_mut(index)) {
                    (Some(one), Some(other)) => {
                        one.push('!');
                        other.push('!');
                    }
                    (None, None) => {}
                    _ => panic!("only one of them has an item at {index}"),
                },
                _ => {
                    let expected = (index < naive.len()).then(|| naive.remove(index));
                    assert_eq!(list.remove(index), expected);
                }
            }
            let (from, to) = (random.below(naive.len() + 3), random.below(naive.len() + 3));
            assert_eq!(list.slice(from, to), naive.iter().take(to).skip(from).collect::<Vec<_>>());
            if step % 7 == 0 {
                compare(&list, &naive);
            }
        }
        compare(&list, &naive);
        list.clear();
        compare(&list, &[]);
    }
}

fn stays_fast_when_all_the_changes_are_at_one_end() {
    const COUNT: usize = 200_000;
    let mut list = TreeList::new();
    for i in 0..COUNT {
        assert!(list.insert(0, i));
    }
    for i in 0..COUNT {
        list.push(COUNT + i);
    }
    assert_eq!(list.get(0), Some(&(COUNT - 1)));
    assert_eq!(list.get(COUNT), Some(&COUNT));
    assert!(list.slice(0, usize::MAX).iter().enumerate().all(|(i, item)| **item == if i < COUNT { COUNT - 1 - i } else { i }));
    for i in 0..COUNT {
        assert_eq!(list.remove(0), Some(COUNT - 1 - i));
    }
    assert_eq!(list.len(), COUNT);
}
