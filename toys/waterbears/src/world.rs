//! What every part shares: the field of view in micrometres, a seeded generator, a hash for marks that must
//! land the same way within a drawing and differently in the next, and small vector helpers.

/// The screen's shorter side is this many micrometres of moss under the objective.
pub const VIEW_UM: f32 = 1200.0;

/// A small seeded generator (xorshift), so a run is the same every time it is played.
#[derive(Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.max(1))
    }
    pub fn u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 / 16_777_216.0
    }
    /// a..b
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// -1..1
    pub fn sym(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

/// A hash of a number to 0..1.
pub fn h(x: u32) -> f32 {
    let mut v = x.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    v = v.wrapping_mul(0x297A_2D39);
    v ^= v >> 15;
    (v & 0xFF_FFFF) as f32 / 16_777_216.0
}

/// Two numbers mixed into one seed.
pub fn mix(a: u32, b: u32) -> u32 {
    a.wrapping_mul(0x01_00_01_93) ^ b.wrapping_mul(0x9E37_79B1).rotate_left(13)
}

pub fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn scale(a: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] * k, a[1] * k]
}
pub fn len(a: [f32; 2]) -> f32 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}
pub fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    len(sub(a, b))
}
/// The unit vector at angle `a`.
pub fn dir(a: f32) -> [f32; 2] {
    [a.cos(), a.sin()]
}
/// `p` in a frame at `o` turned by unit vector `d`: `x` along `d`, `y` to its left.
pub fn at(o: [f32; 2], d: [f32; 2], x: f32, y: f32) -> [f32; 2] {
    [o[0] + d[0] * x - d[1] * y, o[1] + d[1] * x + d[0] * y]
}
/// The angle from `a` to `b`, wrapped to -pi..pi.
pub fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    let mut a = a % t;
    if a > std::f32::consts::PI {
        a -= t;
    } else if a < -std::f32::consts::PI {
        a += t;
    }
    a
}
pub fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Eases `v` toward `to` with time constant `tau` over `dt`.
pub fn ease(v: &mut f32, to: f32, tau: f32, dt: f32) {
    *v += (to - *v) * (1.0 - (-dt / tau.max(1e-4)).exp());
}
/// A finite number, or `or`.
pub fn fin(x: f32, or: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        or
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generator_and_hash_stay_in_range() {
        let mut r = Rng::new(7);
        for i in 0..1000 {
            let f = r.f();
            assert!((0.0..1.0).contains(&f));
            assert!((0.0..1.0).contains(&h(i)));
        }
        assert!((wrap(7.0) - (7.0 - std::f32::consts::TAU)).abs() < 1e-5);
    }
}
