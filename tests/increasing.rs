use crate::support::Random;
use rattle_ds::increasing::longest_increasing;

pub fn test() {
    let mut random = Random::new(23);
    for _ in 0..500 {
        let items = (0..random.below(11)).map(|_| random.next() % 8).collect::<Vec<_>>();
        let most = (0u32..1 << items.len())
            .map(|set| (0..items.len()).filter(|k| set >> k & 1 == 1).map(|k| items[k]).collect::<Vec<_>>())
            .filter(|part| part.windows(2).all(|p| p[0] < p[1]))
            .map(|part| part.len())
            .max()
            .unwrap();
        let found = longest_increasing(&items);
        assert_eq!(found.len(), most);
        assert!(found.windows(2).all(|p| p[0] < p[1] && items[p[0]] < items[p[1]]));
    }
    assert_eq!(longest_increasing(&[5u64, 2, 8, 6, 3, 6, 9, 7]).len(), 4);
}
