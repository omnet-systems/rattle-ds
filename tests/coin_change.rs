use crate::support::Random;
use rattle_ds::coin_change::fewest_coins;

/// The fewest of coins `kinds` that make `amount`, by every count of each kind.
fn plain(coins: &[usize], amount: usize) -> Option<usize> {
    if amount == 0 {
        return Some(0);
    }
    let (&coin, rest) = coins.split_first()?;
    if coin == 0 {
        return plain(rest, amount);
    }
    (0..=amount / coin).filter_map(|n| plain(rest, amount - n * coin).map(|more| n + more)).min()
}

pub fn test() {
    let mut random = Random::new(31);
    for _ in 0..500 {
        let coins = (0..random.below(5)).map(|_| random.below(12)).collect::<Vec<_>>();
        let amount = random.below(40);
        let found = fewest_coins(&coins, amount);
        assert_eq!(found.as_ref().map(|paid| paid.len()), plain(&coins, amount));
        if let Some(paid) = found {
            assert_eq!(paid.iter().sum::<usize>(), amount);
            assert!(paid.iter().all(|coin| coins.contains(coin)));
        }
    }
    assert_eq!(fewest_coins(&[1, 5, 12], 15), Some(vec![5, 5, 5]));
}
