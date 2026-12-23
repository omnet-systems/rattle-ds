use crate::support::Random;
use rattle_ds::packet_rules::{allows, compare, without_rule, Answer, Packet, Range, Rule, Zone, ANY, EVERYTHING};

const SMALL: Zone = ((0, 3), (0, 3), (0, 3), (0, 3));

fn range(random: &mut Random) -> Range {
    if random.below(3) == 0 {
        return ANY;
    }
    (random.below(5) as u32, random.below(5) as u32)
}

fn rules(random: &mut Random, count: usize) -> Vec<Rule> {
    let mut rules = Vec::new();
    for _ in 0..count {
        rules.push((random.below(2) == 0, (range(random), range(random), range(random), range(random))));
    }
    rules
}

/// By trying all rules on the packet, last to first.
fn plain(rules: &[Rule], p: Packet) -> bool {
    let mut allowed = false;
    for i in 0..rules.len() {
        let (allow, z) = rules[rules.len() - 1 - i];
        let fits = z.0.0 <= p.0 && p.0 <= z.0.1 && z.1.0 <= p.1 && p.1 <= z.1.1 && z.2.0 <= p.2 && p.2 <= z.2.1 && z.3.0 <= p.3 && p.3 <= z.3.1;
        if fits {
            allowed = allow;
        }
    }
    allowed
}

fn differs(old: &[Rule], new: &[Rule]) -> bool {
    for n in 0..256u32 {
        let packet = (n % 4, n / 4 % 4, n / 16 % 4, n / 64);
        assert_eq!(allows(old, packet), plain(old, packet));
        if plain(old, packet) != plain(new, packet) {
            return true;
        }
    }
    false
}

pub fn test() {
    let mut random = Random::new(77);
    let mut same = 0;
    for round in 0..3000 {
        let count = random.below(6);
        let old = rules(&mut random, count);
        let mut new = old.clone();
        if round % 3 == 0 {
            new = rules(&mut random, count);
        } else if count > 0 {
            new.remove(random.below(count));
        }
        match compare(SMALL, &old, &new, 100_000) {
            Answer::Same => {
                assert!(!differs(&old, &new));
                same += 1;
            }
            Answer::Differs(p) => {
                assert!(p.0 < 4 && p.1 < 4 && p.2 < 4 && p.3 < 4);
                assert!(plain(&old, p) != plain(&new, p));
            }
            Answer::TooManySteps => panic!("too many steps"),
        }
        if count > 0 {
            let at = random.below(count);
            let mut rest = old.clone();
            rest.remove(at);
            assert_eq!(without_rule(&old, at, 100_000), compare(EVERYTHING, &old, &rest, 100_000));
        }
    }
    assert!(same > 300);

    let ssh: Rule = (true, ((167772160, 184549375), ANY, (6, 6), (22, 22)));
    let web: Rule = (true, (ANY, ANY, (6, 6), (443, 443)));
    let deny: Rule = (false, (ANY, ANY, ANY, ANY));
    assert_eq!(compare(EVERYTHING, &[ssh, web, deny], &[web, ssh], 1000), Answer::Same);
    assert_eq!(without_rule(&[ssh, web, deny], 2, 1000), Answer::Same);
    assert_eq!(without_rule(&[ssh, web, deny], 9, 1000), Answer::Same);
    assert_eq!(compare(EVERYTHING, &[web], &[], 1000), Answer::Differs((0, 0, 6, 443)));
    assert_eq!(compare(EVERYTHING, &[web], &[], 0), Answer::TooManySteps);
}
