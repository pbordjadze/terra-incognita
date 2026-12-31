//! Hashes and value noise, the same in Rust and in the page's shader (`page.wgsl` has the twin of each), so
//! the paper's tooth a stamp presses into is the tooth the reader sees.

/// A 32-bit integer hash of a lattice point and a seed (the shader's `hash3`).
#[inline]
pub fn hash3(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        .wrapping_add((y as u32).wrapping_mul(0xd816_3841))
        .wrapping_add(s.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    h
}

/// A hash as a number in 0..1.
#[inline]
pub fn unit3(x: i32, y: i32, s: u32) -> f32 {
    (hash3(x, y, s) >> 8) as f32 / 16_777_216.0
}

/// Value noise in 0..1 at `(x, y)` (lattice spacing 1), smoothly interpolated.
pub fn value(x: f32, y: f32, s: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (tx, ty) = (x - fx, y - fy);
    let (wx, wy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let a = unit3(ix, iy, s);
    let b = unit3(ix + 1, iy, s);
    let c = unit3(ix, iy + 1, s);
    let d = unit3(ix + 1, iy + 1, s);
    let top = a + (b - a) * wx;
    let bottom = c + (d - c) * wx;
    top + (bottom - top) * wy
}

/// Value noise summed over octaves, in about -1..1.
pub fn fbm(x: f32, y: f32, s: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut f, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += amp * (value(x * f, y * f, s.wrapping_add(o * 101)) * 2.0 - 1.0);
        norm += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / norm
}

/// The paper's tooth at a point of the page, in points (about -1..1): laid paper, made on a mould of fine
/// wires (the laid lines, here across the page) tied to heavier ones (the chain lines, down it), its pulp
/// felted into fibres. Where the wires were the sheet is a little thinner and its face a little lower, so a
/// stamp pressed lightly takes on the ribs between them. The shader's `tooth` is the same sum.
pub fn tooth(x: f32, y: f32) -> f32 {
    // fibres: long in one direction, as a sheet's pulp settles on the shaken mould
    let fibre = fbm(x * 0.9 + y * 0.15, y * 2.2, 11, 3);
    // laid lines: about four to the millimetre in the paper, drawn at the page's scale
    let laid = (y * std::f32::consts::TAU / LAID).sin();
    // chain lines: a wire every couple of centimetres, wandering a little as a hand-tied one does
    let wander = value(y * 0.02, 0.0, 5) * 3.0;
    let c = ((x + wander) / CHAIN).fract() - 0.5;
    let chain = (1.0 - (c * CHAIN / 1.6).powi(2)).max(0.0);
    (0.55 * fibre + 0.32 * laid - 0.10 * chain).clamp(-1.0, 1.0)
}

/// The laid lines' spacing, in points.
pub const LAID: f32 = 2.6;
/// The chain lines' spacing, in points.
pub const CHAIN: f32 = 72.0;

/// A small seeded generator for carving and pressing (xorshift).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn bits(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..1
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / 16_777_216.0
    }
    /// -1..1
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_stays_in_range() {
        for i in 0..2000 {
            let (x, y) = (i as f32 * 0.37 - 300.0, i as f32 * 0.91 - 50.0);
            let v = value(x, y, 3);
            assert!((0.0..=1.0).contains(&v));
            let t = tooth(x, y);
            assert!((-1.0..=1.0).contains(&t));
        }
    }
}
