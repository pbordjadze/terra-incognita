//! One pencil mark, as the GPU takes it (`pencil.wgsl`): a short stroke on the frosted cel, its middle and
//! half its length as a vector (design points), half its width, its colour in the shade and in the sun, how
//! hard it was pressed, how far it moves between drawings, and the bough it is drawn on (which sags).

use crate::rng::hash;

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Mark {
    pub p: [f32; 2],
    pub d: [f32; 2],
    pub w: f32,
    /// rgb in the shade, and the pencil's pressure (a).
    pub shade: u32,
    /// rgb in full sun, and the boil: how far the mark wanders between drawings (a, 40ths of a point).
    pub lit: u32,
    /// The bough (its index + 1, 0 none) in bits 0..8, the share of the way out along it in 8..15, whether
    /// the mark is a monarch hung there (bit 15: its place sags already, only the sway moves it), and the
    /// mark's own seed in 16..32.
    pub tag: u32,
}

pub fn rgba(c: [f32; 3], a: f32) -> u32 {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    q(c[0]) | q(c[1]) << 8 | q(c[2]) << 16 | q(a) << 24
}

/// A colour varied a little, as one pencil differs from the next stroke to stroke.
pub fn vary(c: [f32; 3], h: u32, by: f32) -> [f32; 3] {
    let f = |k: u32| ((hash(h ^ k) >> 8) as f32 / (1u32 << 24) as f32 - 0.5) * 2.0 * by;
    let l = f(0x51);
    [
        c[0] + l + f(1) * 0.4,
        c[1] + l + f(2) * 0.4,
        c[2] + l + f(3) * 0.4,
    ]
}

/// A mark's makings.
#[derive(Clone, Copy)]
pub struct Pencil {
    pub shade: [f32; 3],
    pub lit: [f32; 3],
    pub press: f32,
    /// How far it boils (points).
    pub boil: f32,
}

impl Pencil {
    pub const fn new(shade: [f32; 3], lit: [f32; 3], press: f32, boil: f32) -> Pencil {
        Pencil {
            shade,
            lit,
            press,
            boil,
        }
    }
    /// A mark at `p`, at angle `a`, `len` long (half) and `w` wide (half), seeded by `seed`, on a bough
    /// (its index and the share of the way out; the share negative for a monarch hung there).
    pub fn mark(
        &self,
        p: [f32; 2],
        a: f32,
        len: f32,
        w: f32,
        seed: u32,
        bough: Option<(usize, f32)>,
    ) -> Mark {
        let tag = match bough {
            Some((b, s)) => {
                let hung = if s < 0.0 { 1 << 15 } else { 0 };
                ((b as u32 + 1) & 0xff) | (((s.abs().min(1.0) * 127.0) as u32) << 8) | hung
            }
            None => 0,
        } | (seed & 0xffff) << 16;
        Mark {
            p,
            d: [a.cos() * len, a.sin() * len],
            w,
            shade: rgba(self.shade, self.press),
            lit: rgba(self.lit, (self.boil * 40.0 / 255.0).min(1.0)),
            tag,
        }
    }
}
