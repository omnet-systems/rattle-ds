use crate::support::Random;
use rattle_ds::bit_set::BitSet;

fn same(set: &BitSet, plain: &Vec<bool>) {
    let mut count = 0;
    let mut i = 0;
    while i < plain.len() + 70 {
        let has = i < plain.len() && plain[i];
        assert_eq!(set.contains(i), has);
        if has {
            count += 1;
        }
        i += 1;
    }
    assert_eq!(set.size(), plain.len());
    assert_eq!(set.count(), count);
    let mut from = 0;
    while let Some(member) = set.next(from) {
        while from < member {
            assert!(!plain[from]);
            from += 1;
        }
        assert!(plain[member]);
        count -= 1;
        from = member + 1;
    }
    assert_eq!(count, 0);
    let all: Vec<usize> = (0..plain.len()).filter(|&i| plain[i]).collect();
    assert_eq!(set.members().collect::<Vec<_>>(), all);
    let mut rest = set.members();
    for &member in &all {
        assert_eq!(rest.next(), Some(member));
    }
    assert_eq!((rest.next(), rest.next()), (None, None));
    assert_eq!(set.next(usize::MAX), None);
}

fn some(random: &mut Random, size: usize, tries: usize) -> (BitSet, Vec<bool>) {
    let mut set = BitSet::new(size);
    let mut plain = vec![false; size];
    for _ in 0..tries {
        let i = random.below(size + 10);
        let there = i < size && plain[i];
        if random.below(4) < 3 {
            assert_eq!(set.insert(i), i < size && !there);
            if i < size {
                plain[i] = true;
            }
        } else {
            assert_eq!(set.remove(i), there);
            if i < size {
                plain[i] = false;
            }
        }
    }
    (set, plain)
}

pub fn test() {
    let mut random = Random::new(5);
    for round in 0..200 {
        let size = random.below(300);
        let (mut set, mut plain) = some(&mut random, size, round);
        same(&set, &plain);
        let other_size = random.below(300);
        let (other, other_plain) = some(&mut random, other_size, 200);
        let way = random.below(3);
        if way == 0 {
            set.union_with(&other);
        } else if way == 1 {
            set.intersect_with(&other);
        } else {
            set.subtract(&other);
        }
        let mut i = 0;
        while i < size {
            let there = i < other_size && other_plain[i];
            plain[i] = if way == 0 {
                plain[i] || there
            } else if way == 1 {
                plain[i] && there
            } else {
                plain[i] && !there
            };
            i += 1;
        }
        same(&set, &plain);
        set.clear();
        same(&set, &vec![false; size]);
    }
}
