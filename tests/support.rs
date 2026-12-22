//! What the tests share: a source of repeatable random numbers, and a line for each test that passes.

pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Random {
        Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number less than `limit`.
    pub fn below(&mut self, limit: usize) -> usize {
        ((self.next() >> 11) % limit as u64) as usize
    }
}

pub fn run(name: &str, only: &Option<String>, test: fn()) {
    if let Some(wanted) = only {
        if wanted.as_str() != name {
            return;
        }
    }
    test();
    println!("ok {name}");
}
