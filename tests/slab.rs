use crate::support::Random;
use rattle_ds::slab::Slab;

pub fn test() {
    let mut random = Random::new(10);
    let mut slab: Slab<u64> = Slab::new();
    let mut plain: Vec<Option<u64>> = Vec::new();
    let mut most = 0;
    let mut count = 0;
    for _ in 0..5000 {
        let way = random.below(1000);
        if way == 0 {
            slab.clear();
            plain.clear();
            count = 0;
            most = 0;
        } else if way < 520 {
            let value = random.next();
            let key = slab.insert(value);
            if key == plain.len() {
                plain.push(None);
            }
            assert_eq!(plain[key], None);
            plain[key] = Some(value);
            count += 1;
        } else if plain.len() > 0 {
            let key = random.below(plain.len() + 3);
            if way < 600 {
                let value = random.next();
                if let Some(it) = slab.get_mut(key) {
                    *it = value;
                }
                if key < plain.len() && plain[key].is_some() {
                    plain[key] = Some(value);
                }
            } else {
                let there = if key < plain.len() { plain[key].take() } else { None };
                assert_eq!(slab.remove(key), there);
                if there.is_some() {
                    count -= 1;
                }
            }
        }
        if count > most {
            most = count;
        }
        assert_eq!(slab.len(), count);
        assert_eq!(slab.is_empty(), count == 0);
        // Memory is used again: there are never more slots than there were values at once.
        assert_eq!(slab.slots(), most);
        for key in 0..plain.len() + 3 {
            let there = if key < plain.len() { plain[key].as_ref() } else { None };
            assert_eq!(slab.get(key), there);
            assert_eq!(slab.contains(key), there.is_some());
        }
    }
}
