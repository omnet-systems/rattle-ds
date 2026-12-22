use crate::support::Random;
use rattle_ds::max_subarray::max_subarray;

pub fn test() {
    let mut random = Random::new(7);
    for round in 0..600 {
        let limit = if round % 3 == 0 { 3 } else { 100 };
        let items = (0..random.below(24)).map(|_| random.below(limit) as i64 - limit as i64 / 2).collect::<Vec<i64>>();
        let mut most = None;
        for from in 0..items.len() {
            for to in from + 1..=items.len() {
                let sum = items[from..to].iter().map(|&x| x as i128).sum::<i128>();
                most = most.max(Some(sum));
            }
        }
        let found = max_subarray(&items);
        assert_eq!(found.map(|(_, _, sum)| sum), most);
        if let Some((from, to, sum)) = found {
            assert_eq!(items[from..to].iter().map(|&x| x as i128).sum::<i128>(), sum);
        }
    }
    assert_eq!(max_subarray(&[i64::MAX; 9]), Some((0, 9, 9 * i64::MAX as i128)));
    assert_eq!(max_subarray(&[i64::MIN; 9]).unwrap().2, i64::MIN as i128);
}
