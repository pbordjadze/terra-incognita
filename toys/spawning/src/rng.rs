//! A small seeded random stream (splitmix64): the reef, the night and the water draw from it, so two phones
//! given the same seed grow the same reef and the same night.

#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in 0..1.
    pub fn f(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in a..b.
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }

    /// About normal, mean 0 and spread 1 (the sum of four uniforms).
    pub fn normal(&mut self) -> f32 {
        (self.f() + self.f() + self.f() + self.f() - 2.0) * 1.732
    }

    /// 0..n.
    pub fn below(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

/// One number from another, to seed the next night from this one.
pub fn mix(x: u32) -> u32 {
    let mut z = x.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    z ^= z >> 15;
    z = z.wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 13)
}

/// A uniform 0..1 from two numbers, with no stream behind it: the same on every phone for the same two.
pub fn hash(a: u64, b: u64) -> f32 {
    Rng::new(a.wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ b).f()
}
