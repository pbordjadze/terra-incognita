//! A boulder's skin, built as a surface and lit, not painted: what a Kinetograph's blue-sensitive film,
//! under one hard sun, would record of a weathered block of diabase. Everything sits in the rock's own
//! frame, in metres, so a near block shows it as sharply as a far one, and every mark is cut off once it
//! is finer than the cast's pixel there (`fp`, metres a pixel), its average tone kept, so a far rock is
//! never a sparkle of detail the lens could not have drawn.
//!
//! **The surface** is a height field over the block's rounded shape:
//! - its warp: a weathered joint face bows a few centimetres over half a metre;
//! - its step fractures: diabase breaks hackly, in ledges a few millimetres high where a flake came
//!   away (the contour lines of a smooth field, made into steps);
//! - its weathering pits: grains weather out of the rind in hollows a centimetre or three across and a
//!   few millimetres deep, most on the tops where the rain stands (high places of a noise, sunk);
//! - its spalls: where a flake of the rind came off lately, a shallow scar with a sharp edge;
//! - its cracks: a block splits on along its joints, a groove a centimetre deep and a few millimetres
//!   wide, running part way across.
//!
//! **The light** on it is the sun's on that surface: its normal tilted by the field's slope, and the
//! field's own relief shading itself (the sun's way along the surface is walked to see whether a ledge or
//! the far lip of a pit stands in its way), so a pit is a pool of shadow under its sunward lip with a lit
//! far wall, a ledge a bright line and a dark one, and a face turning from the sun breaks into lit grains
//! and shadow before it goes dark. The hollows see less sky (`ao`).
//!
//! **Its tone on the film** (the blue it gives back; the emulsion took only blue): the rusty rind, its
//! iron stain absorbing blue, prints dark, and its stain is blotched; a fresh spall scar is the stone's
//! own grey and prints paler; the pale plagioclase in the dark pyroxene is a speckle near to; the
//! foliose lichens (yellow-green Xanthoparmelia, brown toad-skin Lasallia, common on the boulders of
//! Pennsylvania) absorb blue and print darker than the stone, in lobed rosettes that fill the pits they
//! grow over; the grey crust lichens print a little paler; moss in the low gaps prints near black; a
//! ringer's top is pocked pale where hammers have crushed it.

use crate::field::{dot, hash, norm, Rock};

/// 3-D value noise, 0..1: a hashed lattice, faded smoothly between its points.
pub fn noise3(p: [f32; 3], seed: u32) -> f32 {
    let i = [p[0].floor(), p[1].floor(), p[2].floor()];
    let f = [p[0] - i[0], p[1] - i[1], p[2] - i[2]];
    let w = f.map(|t| t * t * (3.0 - 2.0 * t));
    let (x, y, z) = (i[0] as i32 as u32, i[1] as i32 as u32, i[2] as i32 as u32);
    let h = |dx: u32, dy: u32, dz: u32| {
        let k = hash(
            x.wrapping_add(dx).wrapping_mul(0x8DA6_B343)
                ^ y.wrapping_add(dy).wrapping_mul(0xD816_3841)
                ^ z.wrapping_add(dz).wrapping_mul(0xCB1A_B31F)
                ^ seed,
        );
        (k >> 8) as f32 / 16_777_216.0
    };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let a = l(h(0, 0, 0), h(1, 0, 0), w[0]);
    let b = l(h(0, 1, 0), h(1, 1, 0), w[0]);
    let c = l(h(0, 0, 1), h(1, 0, 1), w[0]);
    let d = l(h(0, 1, 1), h(1, 1, 1), w[0]);
    l(l(a, b, w[1]), l(c, d, w[1]), w[2])
}

/// A point turned off the lattice's axes and scaled (each layer of the skin its own turn, so no two
/// line up and none follows the lattice).
fn turn(p: [f32; 3], k: f32, which: usize) -> [f32; 3] {
    const R: [[[f32; 3]; 3]; 3] = [
        [
            [0.00, 0.80, 0.60],
            [-0.80, 0.36, -0.48],
            [-0.60, -0.48, 0.64],
        ],
        [[0.64, -0.48, 0.60], [0.48, 0.86, 0.16], [-0.60, 0.16, 0.78]],
        [[0.36, 0.48, -0.80], [-0.80, 0.60, 0.00], [0.48, 0.64, 0.60]],
    ];
    let r = &R[which % 3];
    [
        k * dot(r[0], p) + 31.7,
        k * dot(r[1], p) - 12.3,
        k * dot(r[2], p) + 5.9,
    ]
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of a mark `wave` metres across the cast can draw where a pixel covers `fp` metres.
fn band(wave: f32, fp: f32) -> f32 {
    smooth(1.3 * fp, 3.5 * fp, wave)
}

/// From the world's frame into a rock's (its yaw undone) and back.
fn into(r: &Rock, v: [f32; 3]) -> [f32; 3] {
    let (s, c) = (r.cs[0], r.cs[1]);
    [c * v[0] - s * v[2], v[1], s * v[0] + c * v[2]]
}

fn out(r: &Rock, v: [f32; 3]) -> [f32; 3] {
    let (s, c) = (r.cs[0], r.cs[1]);
    [c * v[0] + s * v[2], v[1], -s * v[0] + c * v[2]]
}

fn add(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A crack's plane (unit normal, offset, m), its half-width and its depth (m).
type Crack = ([f32; 3], f32, f32, f32);

/// The skin round one point of one rock, as the cast's pixel there can see it.
pub struct Skin {
    seed: u32,
    fp: f32,
    /// how much the face looks up (its rounded normal's height)
    up: f32,
    /// the rounded normal and two tangents, in the rock's frame
    n0: [f32; 3],
    t1: [f32; 3],
    t2: [f32; 3],
    /// the dark lichen's cover here, 0..1 (it fills the pits)
    lichen: f32,
    /// the cracks that run past here: (normal, offset, half-width, depth)
    cracks: [Option<Crack>; 2],
    ringer: bool,
    rind: f32,
    /// the height of the ground under the point (world y), for the moss
    wy: f32,
}

/// What the skin gives the light: the surface's normal (world), how much of the sun its own relief lets
/// reach the point, how open it is to the sky, and its tone on the film.
pub struct Lit {
    pub n: [f32; 3],
    pub sun: f32,
    pub ao: f32,
    pub albedo: f32,
}

impl Skin {
    /// The skin at `m` (the rock's frame, metres), on a face whose rounded normal is `n0w` (world),
    /// `fp` metres a cast pixel, the point `wy` m above the ground.
    pub fn new(r: &Rock, m: [f32; 3], n0w: [f32; 3], fp: f32, wy: f32) -> Skin {
        let n0 = into(r, n0w);
        let a = if n0[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let t1 = norm(cross(n0, a));
        let t2 = cross(n0, t1);
        let s = r.seed;
        let up = n0[1];
        // the dark foliose lichens: rosettes on the tops and the sunny shoulders, their lobed edges a
        // smooth field's contour roughened by a finer one
        let warp = noise3(turn(m, 3.0, 0), s ^ 0x1C1) - 0.5;
        let cover = 0.55 * noise3(turn(add(m, [warp; 3], 0.12), 6.0, 1), s ^ 0x1C2)
            + 0.35 * noise3(turn(m, 17.0, 2), s ^ 0x1C3)
            + 0.1 * noise3(turn(m, 26.0, 0), s ^ 0x1C4) * band(0.04, fp)
            + 0.05 * (1.0 - band(0.04, fp))
            + 0.16 * up.clamp(-0.5, 1.0)
            - 0.08 * r.rind;
        let lichen = smooth(0.62, 0.7, cover) * smooth(-0.6, 0.2, up);
        let mut cracks = [None, None];
        for (i, slot) in cracks.iter_mut().enumerate() {
            let h = hash(s ^ (0xC0C0 + i as u32));
            let u = |k: u32| (hash(h ^ k) >> 8) as f32 / 16_777_216.0;
            let n = norm([u(1) - 0.5, (u(2) - 0.5) * 0.6, u(3) - 0.5]);
            let o = (u(4) - 0.5) * r.r[0];
            // each crack runs only part way across, and some blocks have none
            let runs = noise3(turn(m, 2.2, i), h ^ 9);
            let half = 0.004 + 0.008 * u(5);
            if u(6) < 0.5 && runs > 0.55 && band(half * 4.0, fp) > 0.0 {
                let open = smooth(0.55, 0.62, runs);
                *slot = Some((n, o, half * open, 0.012 + 0.012 * u(7)));
            }
        }
        Skin {
            seed: s,
            fp,
            up,
            n0,
            t1,
            t2,
            lichen,
            cracks,
            ringer: r.ringer,
            rind: r.rind,
            wy,
        }
    }

    /// The surface's height (m) at `m` over the rounded shape, and how deep in a hollow it lies (0..1).
    fn height(&self, m: [f32; 3]) -> (f32, f32) {
        let (s, fp) = (self.seed, self.fp);
        // the warp and the roughness under it: one rough surface at every scale, its relief falling as
        // the scale to the power 0.8 (a weathered fracture's, between a cliff's and a sand's)
        let mut h = 0.0;
        for (k, wave) in [0.5f32, 0.2, 0.08, 0.032, 0.013, 0.0052]
            .into_iter()
            .enumerate()
        {
            let b = band(wave, fp);
            if b <= 0.0 {
                break;
            }
            let amp = 0.06 * (wave / 0.5).powf(0.8);
            h += amp * b * (noise3(turn(m, 1.0 / wave, k), s ^ (0xA1 + k as u32 * 16)) - 0.5);
        }
        let mut hollow = 0.0f32;
        // hackly fracture: the stone broke in creases and low ridges a few millimetres high, where two
        // smooth fields cross (each crease where one runs through its middle)
        let lb = band(0.05, fp);
        if lb > 0.0 {
            let a = 1.0 - (2.0 * noise3(turn(m, 4.0, 2), s ^ 0xA3) - 1.0).abs();
            let b = 1.0 - (2.0 * noise3(turn(m, 9.0, 0), s ^ 0xAB) - 1.0).abs();
            h += (0.006 * a * a * a + 0.003 * b * b * b * band(0.025, fp)) * lb;
        }
        // a spall's scar: a shallow step down where a flake came off
        h -= 0.005 * self.spall(m) * band(0.02, fp);
        // weathering pits, most on the tops, filled where lichen grows over them
        let fill = 1.0 - 0.75 * self.lichen;
        let tops = 0.07 * self.up.max(0.0);
        for (wave, deep, k, seed) in [(0.03, 0.006, 0.64, 0xA5u32), (0.012, 0.003, 0.62, 0xA6)] {
            let b = band(wave, fp);
            if b <= 0.0 {
                continue;
            }
            let n = noise3(turn(m, 1.0 / wave, (seed & 3) as usize), s ^ seed);
            let d = smooth(k - tops, k - tops + 0.3, n);
            h -= b * deep * d * fill;
            hollow += b * d * d * fill * 0.6;
        }
        // the cracks: a rounded groove along a wandering plane
        for c in self.cracks.iter().flatten() {
            let (n, o, half, deep) = *c;
            // a joint's crack wanders: it follows the weak grain boundaries, not a rule
            let wig = 0.16 * (noise3(turn(m, 1.6, 0), s ^ 0xA7) - 0.5)
                + 0.045 * (noise3(turn(m, 6.5, 1), s ^ 0xA8) - 0.5)
                + 0.012 * (noise3(turn(m, 26.0, 2), s ^ 0xAF) - 0.5) * band(0.04, fp);
            let d = (dot(m, n) - o + wig).abs();
            // a groove narrower than the pixel still darkens it: widened to the pixel, shallower
            // its lips are chipped: the groove widens and narrows along its length
            let ragged = 0.5 + noise3(turn(m, 30.0, 2), s ^ 0xAC);
            let w = (half * ragged).max(0.7 * fp);
            if d < w {
                let g = 1.0 - d / w;
                let k = (half * ragged / w).min(1.0);
                h -= deep * g.sqrt() * k;
                hollow = hollow.max(g * (0.4 + 0.6 * k));
            }
        }
        (h, hollow.min(1.0))
    }

    /// The light the skin lets through at `m` for the sun along `sun` (world, unit).
    pub fn light(&self, r: &Rock, m: [f32; 3], sun: [f32; 3]) -> Lit {
        let e = (0.6 * self.fp).max(0.002);
        let (h0, hollow) = self.height(m);
        let (h1, _) = self.height(add(m, self.t1, e));
        let (h2, _) = self.height(add(m, self.t2, e));
        let (g1, g2) = ((h1 - h0) / e, (h2 - h0) / e);
        let n = norm(add(add(self.n0, self.t1, -g1), self.t2, -g2));
        // the surface shading itself: walk toward the sun along the face, and see whether the relief
        // rises above the sun's line (soft: the sun is half a degree across and the pixel is wide)
        let l = into(r, sun);
        let ln = dot(l, self.n0);
        let mut vis = 1.0f32;
        if ln > 0.0 {
            let lt = add(l, self.n0, -ln);
            let len = dot(lt, lt).sqrt();
            if len > 1e-3 {
                let dir = [lt[0] / len, lt[1] / len, lt[2] / len];
                let tan = ln / len;
                for (step, far) in [(1.2, 0.006), (3.0, 0.016), (7.0, 0.04)] {
                    let s = (step * self.fp).max(far);
                    let rise = self.height(add(m, dir, s)).0 - h0;
                    let k = (s * tan - rise) / (0.15 * s + 1e-4);
                    vis = vis.min((0.5 + k).clamp(0.0, 1.0));
                }
            }
        }
        Lit {
            n: out(r, n),
            sun: vis,
            ao: 1.0 - 0.75 * hollow,
            albedo: self.albedo(m),
        }
    }

    /// A spall's scar here (0..1): where a flake of the rind came away, its edge broken, not drawn.
    fn spall(&self, m: [f32; 3]) -> f32 {
        let s = self.seed;
        let sp = noise3(turn(m, 1.7, 1), s ^ 0xA4)
            + 0.06 * (noise3(turn(m, 16.0, 0), s ^ 0xAD) - 0.5)
            + 0.025 * (noise3(turn(m, 60.0, 2), s ^ 0xAE) - 0.5) * band(0.016, self.fp);
        smooth(0.71, 0.725, sp)
    }

    /// The stone's tone on the film here (the blue it gives back), before light.
    fn albedo(&self, m: [f32; 3]) -> f32 {
        let (s, fp) = (self.seed, self.fp);
        // the rind: its iron stain blotched a hand to a metre across, a stain that drinks the blue
        let warp = noise3(turn(m, 0.9, 2), s ^ 0xB1) - 0.5;
        let blotch = 0.65 * noise3(turn(add(m, [warp; 3], 0.4), 1.5, 0), s ^ 0xB2)
            + 0.35 * noise3(turn(m, 4.5, 1), s ^ 0xB3);
        let mut a = 0.082 + 0.045 * self.rind + 0.045 * (blotch - 0.5);
        // the crystals: pale laths in dark pyroxene, a speckle only near to
        a += 0.03 * (noise3(turn(m, 220.0, 2), s ^ 0xB4) - 0.5) * band(0.0045, fp);
        a += 0.02 * (noise3(turn(m, 60.0, 0), s ^ 0xB5) - 0.5) * band(0.016, fp);
        // a fresh spall: the stone's own grey, no rust
        let sp = self.spall(m);
        a += (0.125 + 0.02 * blotch - a) * sp;
        // the grey crust lichens: small patches, a little paler, flat
        let crust = 0.7 * noise3(turn(m, 9.0, 2), s ^ 0xB6)
            + 0.3 * noise3(turn(m, 30.0, 0), s ^ 0xBB)
            + 0.06 * self.up.max(0.0)
            - 0.1 * self.lichen;
        let pale = smooth(0.66, 0.7, crust) * (1.0 - self.lichen);
        a += (0.135 + 0.02 * noise3(turn(m, 40.0, 1), s ^ 0xB7) - a) * pale * 0.55;
        // the dark foliose lichens: lobed, their thallus mottled a centimetre across
        let lobe = 0.06
            + 0.035 * (noise3(turn(m, 90.0, 0), s ^ 0xB8) - 0.5) * band(0.011, fp)
            + 0.012 * self.rind;
        a += (lobe - a) * self.lichen * 0.6;
        // moss low in the gaps, near black
        let moss = smooth(0.35, 0.05, self.wy)
            * smooth(0.45, 0.6, noise3(turn(m, 4.0, 1), s ^ 0xB9))
            * (1.0 - self.up.max(0.0));
        a *= 1.0 - 0.6 * moss;
        // a ringer's top, pocked where hammers have crushed it
        if self.ringer && self.up > 0.45 {
            let b = band(0.02, fp);
            let pk = smooth(0.82, 0.86, noise3(turn(m, 55.0, 2), s ^ 0xBA)) * b;
            a += (0.19 - a) * pk * 0.75 * (1.0 - self.lichen) * smooth(0.45, 0.7, self.up);
        }
        // the pits and cracks finer than the pixel: their shadows, averaged in
        a * (1.0 - 0.1 * (1.0 - band(0.03, fp)))
    }
}
