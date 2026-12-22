use crate::support::Random;
use rattle_ds::sparse_set::SparseSet;

pub fn test() {
    let mut random = Random::new(7);
    let limit = 60;
    let mut set = SparseSet::new(limit);
    let mut plain = vec![false; limit];
    let mut count = 0;
    for _ in 0..5000 {
        let x = random.below(limit + 5);
        let there = x < limit && plain[x];
        let way = random.below(200);
        if way == 0 {
            set.clear();
            plain = vec![false; limit];
            count = 0;
        } else if way < 110 {
            assert_eq!(set.insert(x), x < limit && !there);
            if x < limit && !there {
                plain[x] = true;
                count += 1;
            }
        } else {
            assert_eq!(set.remove(x), there);
            if there {
                plain[x] = false;
                count -= 1;
            }
        }
        assert_eq!(set.len(), count);
        assert_eq!(set.is_empty(), count == 0);
        assert_eq!(set.limit(), limit);
        assert_eq!(set.as_slice().len(), count);
        for member in set.as_slice().iter() {
            assert!(plain[*member]);
        }
        for i in 0..limit + 5 {
            assert_eq!(set.contains(i), i < limit && plain[i]);
        }
    }
}
