use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Seed64(pub u64);

impl Seed64 {
    pub const fn new(value: u64) -> Self {
        Self(if value == 0 { 0x9E37_79B9_7F4A_7C15 } else { value })
    }
}

/// Pure, platform-agnostic RNG trait.
pub trait RngSource {
    fn next_u64(&mut self) -> u64;

    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Unbiased rejection-sampled integer in `[0, upper)`.
    fn gen_range_usize(&mut self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        let bound = upper as u64;
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = self.next_u64();
            if r >= threshold {
                return (r % bound) as usize;
            }
        }
    }

    fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = self.gen_range_usize(i + 1);
            slice.swap(i, j);
        }
    }
}

/// Deterministic fast SplitMix64 PRNG seeded from `Seed64`.
#[derive(Debug, Clone, Copy)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub const fn from_seed(seed: Seed64) -> Self {
        Self { state: seed.0 }
    }
}

impl RngSource for SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix_is_deterministic_and_bounded() {
        let mut a = SplitMix64::from_seed(Seed64::new(42));
        let mut b = SplitMix64::from_seed(Seed64::new(42));
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
            let v = a.gen_range_usize(7);
            assert!(v < 7);
            let _ = b.gen_range_usize(7);
        }
    }
}
