use crate::support::Random;
use rattle_ds::persistent_stack::PersistentStack;

/// Against a list of whole copies.
pub fn test() {
    let mut random = Random::new(77);
    for _ in 0..10 {
        let mut stacks = PersistentStack::new();
        let mut plain: Vec<Vec<String>> = vec![Vec::new()];
        for step in 0..400 {
            let version = random.below(plain.len() + 2);
            let made = stacks.push(version, format!("{step}"));
            if version < plain.len() {
                assert_eq!(made, Some(plain.len()));
                let mut copy = plain[version].clone();
                copy.push(format!("{step}"));
                plain.push(copy);
            } else {
                assert_eq!(made, None);
            }
            assert_eq!(stacks.newest() + 1, plain.len());
            for _ in 0..8 {
                let version = random.below(plain.len() + 2);
                let copy = plain.get(version);
                assert_eq!(stacks.len(version), copy.map(|c| c.len()));
                assert_eq!(stacks.top(version), copy.and_then(|c| c.last()));
                match stacks.pop(version) {
                    None => assert!(copy.map_or(true, |c| c.is_empty())),
                    Some(below) => {
                        let copy = copy.unwrap();
                        assert_eq!(plain[below], copy[..copy.len() - 1]);
                    }
                }
            }
        }
        stacks.clear();
        assert_eq!((stacks.newest(), stacks.len(0), stacks.len(1)), (0, Some(0), None));
    }
}
