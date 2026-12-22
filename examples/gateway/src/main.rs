//! A gateway in front of three backends works through a log of requests.
//!
//! 1. `rate_limiter` refuses a caller who asks too often, and says when to come back. It remembers a caller only
//!    while that makes a difference.
//! 2. `cache_ttl` answers from memory what was fetched a short time ago.
//! 3. `consistent_hash` picks the backend for everything else, always the same one for a path. When one goes
//!    down, only its own paths move.
//! 4. `multiset` and `top_k` tell which paths were asked for most.

use rattle_ds::cache_ttl::CacheTtl;
use rattle_ds::consistent_hash::Servers;
use rattle_ds::hashing::hash_bytes;
use rattle_ds::multiset::Multiset;
use rattle_ds::rate_limiter::CallerLimits;
use rattle_ds::top_k::TopK;

/// An answer stays good for this many milliseconds.
const GOOD_FOR: u64 = 1_000;

struct Gateway {
    limits: CallerLimits<&'static str>,
    answers: CacheTtl<&'static str, u64>,
    backends: Servers,
    asked: Multiset<&'static str>,
}

enum Outcome {
    Refused { wait: Option<u64> },
    Cached { backend: u64 },
    Fetched { backend: u64 },
    NoBackend,
}

impl Gateway {
    fn new(backends: &[u64]) -> Gateway {
        let mut servers = Servers::new();
        for &id in backends {
            servers.add(id);
        }
        // 4 at once, and then one each 250 ms. No more than 10,000 callers are ever remembered.
        let limits = CallerLimits::new(4, 250, 10_000);
        Gateway { limits, answers: CacheTtl::new(100), backends: servers, asked: Multiset::new() }
    }

    fn request(&mut self, now: u64, caller: &'static str, path: &'static str) -> Outcome {
        if !self.limits.allow(caller, now, 1) {
            return Outcome::Refused { wait: self.limits.when(&caller, now, 1).map(|then| then - now) };
        }
        self.asked.insert(path);
        if let Some(&backend) = self.answers.get(&path, now) {
            return Outcome::Cached { backend };
        }
        match self.backends.pick(hash_bytes(path.as_bytes())) {
            Some(backend) => {
                self.answers.insert(path, backend, now + GOOD_FOR);
                Outcome::Fetched { backend }
            }
            None => Outcome::NoBackend,
        }
    }

    fn busiest(&self, count: usize) -> Vec<(usize, &'static str)> {
        let mut top = TopK::new(count);
        for &(path, times) in self.asked.as_slice() {
            top.add((times, path));
        }
        top.into_sorted_vec()
    }
}

fn main() {
    // The time in milliseconds, who asks, and for what.
    let log = [
        (0, "ann", "/"),
        (40, "bot", "/prices"),
        (60, "bot", "/prices"),
        (90, "bot", "/stock"),
        (95, "bot", "/news"),
        (120, "bot", "/prices"),
        (300, "cy", "/"),
        (450, "ann", "/prices"),
        (700, "cy", "/news"),
        (1_010, "ann", "/"),
        (1_039, "bot", "/stock"),
        (1_040, "bot", "/stock"),
        (1_300, "cy", "/prices"),
        (2_200, "ann", "/prices"),
        (2_250, "cy", "/news"),
        (2_300, "ann", "/stock"),
        (2_400, "cy", "/"),
    ];
    let mut gateway = Gateway::new(&[1, 2, 3]);
    let (mut fetched, mut cached, mut refused) = (0, 0, 0);
    let mut is_down = false;
    for (now, caller, path) in log {
        if now >= 2_000 && !is_down {
            is_down = gateway.backends.remove(3);
            println!("{now:>5}  backend 3 is down");
        }
        match gateway.request(now, caller, path) {
            Outcome::Refused { wait } => {
                refused += 1;
                println!("{now:>5}  {caller} {path}: refused, wait {} ms", wait.unwrap_or(u64::MAX));
            }
            Outcome::Cached { backend } => {
                cached += 1;
                println!("{now:>5}  {caller} {path}: from memory, first from backend {backend}");
            }
            Outcome::Fetched { backend } => {
                fetched += 1;
                println!("{now:>5}  {caller} {path}: from backend {backend}");
            }
            Outcome::NoBackend => println!("{now:>5}  {caller} {path}: no backend is left"),
        }
    }
    println!("{fetched} fetched, {cached} from memory, {refused} refused");
    println!("{} callers remembered", gateway.limits.len());
    for (times, path) in gateway.busiest(2) {
        println!("busy: {path}, {times} times");
    }
}
