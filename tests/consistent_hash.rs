use crate::support::Random;
use rattle_ds::consistent_hash::{NamedServers, Servers};
use rattle_ds::hashing::hash_number;

/// Keys only move to a server that comes or from one that goes, and each server has about its share.
pub fn test() {
    let mut random = Random::new(401);
    let mut servers = Servers::new();
    let mut plain: Vec<u64> = vec![];
    assert_eq!(servers.pick(1), None);
    let keys: Vec<u64> = (0..3000).map(hash_number).collect();
    let mut homes: Vec<Option<u64>> = vec![None; keys.len()];
    for _ in 0..400 {
        let id = random.below(20) as u64;
        let there = plain.contains(&id);
        assert_eq!(servers.contains(id), there);
        let comes = random.below(2) == 0;
        if comes {
            assert_eq!(servers.add(id), !there);
            if !there {
                plain.push(id);
            }
        } else {
            assert_eq!(servers.remove(id), there);
            plain.retain(|&s| s != id);
        }
        assert_eq!(servers.as_slice(), plain.as_slice());
        assert_eq!((servers.len(), servers.is_empty()), (plain.len(), plain.is_empty()));
        let mut counts = [0usize; 20];
        for (key, home) in keys.iter().zip(homes.iter_mut()) {
            let now = servers.pick(*key);
            if now != *home {
                assert!(if comes { now == Some(id) } else { *home == Some(id) });
            }
            assert_eq!(now.is_none(), plain.is_empty());
            if let Some(now) = now {
                assert!(plain.contains(&now));
                counts[now as usize] += 1;
            }
            *home = now;
        }
        for &id in plain.iter() {
            let share = keys.len() / plain.len();
            assert!(counts[id as usize] * 2 > share && counts[id as usize] < share * 2);
        }
    }
    let mut back = Servers::new();
    for &id in plain.iter().rev() {
        back.add(id);
    }
    assert!(keys.iter().all(|&key| back.pick(key) == servers.pick(key)));
    named();
}

fn named() {
    let mut random = Random::new(314);
    let names: Vec<String> = (0..12).map(|i| format!("cache-{i}.example")).collect();
    let keys: Vec<String> = (0..500).map(|i| format!("user:{i}")).collect();
    let mut servers = NamedServers::new();
    let mut plain: Vec<&str> = vec![];
    let mut homes: Vec<Option<String>> = vec![None; keys.len()];
    for _ in 0..300 {
        let name = names[random.below(names.len())].as_str();
        let there = plain.contains(&name);
        assert_eq!(servers.contains(name.as_bytes()), there);
        let comes = random.below(2) == 0;
        if comes {
            assert_eq!(servers.add(name.as_bytes()), !there);
            if !there {
                plain.push(name);
            }
        } else {
            assert_eq!(servers.remove(name.as_bytes()), there);
            plain.retain(|n| *n != name);
        }
        assert_eq!((servers.len(), servers.is_empty()), (plain.len(), plain.is_empty()));
        for (key, home) in keys.iter().zip(homes.iter_mut()) {
            let now = servers.pick(key.as_bytes()).map(|n| String::from_utf8(n.to_vec()).unwrap());
            assert_eq!(now.is_none(), plain.is_empty());
            assert!(now.iter().all(|n| plain.contains(&n.as_str())));
            if now != *home {
                assert!(if comes { now.as_deref() == Some(name) } else { home.as_deref() == Some(name) });
            }
            *home = now;
        }
    }
}
