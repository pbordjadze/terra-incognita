//! The giant honey bee's comb (Apis dorsata), as the pat would paint it: one great half-moon of pale wax
//! hung flat side up from under a branch, its honey kept in a darker crown along the top, its whole face
//! covered by its dark bees, honey dripping from its lower edge. The smoke drives the bees off it from
//! below and shows the wax. And the honey pots the crew bring it home in, which count the go's combs.

use crate::figures::{figure, Place, CHALK, INK, TURMERIC, WOOD};
use crate::go::Hive;
use toy_kit::paint::Painter;

/// New wax, pale, as the comb is under its bees.
pub const WAX: [f32; 4] = [0.97, 0.91, 0.70, 1.0];
/// Honey, darker than the turmeric it is painted beside.
pub const HONEY: [f32; 4] = [0.85, 0.52, 0.09, 1.0];
/// A honey pot's fired clay.
const POT: [f32; 4] = [0.62, 0.30, 0.16, 1.0];

/// A number in 0..1 from `k`, the same every frame.
fn hash(k: u32) -> f32 {
    let mut x = k.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// How deep the half-moon is at `v` across it (-1..1), as a share of its depth.
fn depth_at(v: f32) -> f32 {
    (1.0 - v * v).max(0.0).sqrt()
}

/// The comb's place: its flat top's middle (px), half its width and its depth (px).
#[derive(Clone, Copy)]
pub struct Moon {
    pub top: [f32; 2],
    pub r: f32,
    pub d: f32,
    /// which of its bees and drips, the same every frame
    pub seed: u32,
}

impl Moon {
    /// The point `v` across (-1..1) and `u` down (0 at the top .. 1 at the edge below).
    fn at(&self, v: f32, u: f32) -> [f32; 2] {
        [
            self.top[0] + v * self.r,
            self.top[1] + u * self.d * depth_at(v),
        ]
    }
}

/// A half-moon of wax: `bare` how much of its face the bees have left, from below (0..1), `bees`
/// whether any are on it, `drips` how many honey drips hang from its edge.
pub fn wax(p: &mut Painter, s: f32, m: Moon, bare: f32, bees: bool, drips: u32, t: f32) {
    let seed = m.seed;
    // the wax, in upright strokes laid side by side so its edge below is one smooth curve
    let cols = 22;
    let half = m.r / cols as f32;
    let hh = half * 1.15;
    let sg = if m.d < 0.0 { -1.0 } else { 1.0 };
    figure(p, s, |p, b| {
        for i in 0..cols {
            let v = -1.0 + (2 * i + 1) as f32 / cols as f32;
            let a = m.top[1] + sg * hh;
            let z = m.at(v, 1.0)[1] - sg * hh;
            let z = if (z - a) * sg < 0.0 { a } else { z };
            let x = m.top[0] + v * m.r;
            b.line(p, [x, a], [x, z], hh, WAX);
        }
        for k in 0..drips {
            let (q, len, drop) = drip(m, k, seed, bare, t);
            b.line(p, q, [q[0], q[1] + len], s * 0.1, HONEY);
            b.disc(p, [q[0], q[1] + len + drop * s * 0.4], s * 0.2, HONEY);
        }
    });
    // the honey's crown along the top, darker, where the bees are gone from it
    let crown = 0.34;
    // under its bees the crown hardly shows; bare, the honey is plain
    let crown_shows = if bees { 0.25 + 0.75 * bare } else { 1.0 };
    for i in 0..cols {
        let v = -1.0 + (2 * i + 1) as f32 / cols as f32;
        let a = m.at(v, 0.0);
        let z = m.at(v, crown);
        let x = a[0];
        p.line(
            [x, a[1] + sg * hh * 0.7],
            [x, z[1]],
            half * 1.05,
            0.7,
            [HONEY[0], HONEY[1], HONEY[2], 0.85 * crown_shows],
        );
    }
    // a few of the honey's cells drawn in, and the wax's sheen down its face
    for k in 0..10u32 {
        let v = hash(seed ^ (k * 31 + 7)) * 1.6 - 0.8;
        let u = 0.08 + hash(seed ^ (k * 17 + 3)) * (crown - 0.12);
        p.ring(
            m.at(v, u),
            s * 0.14,
            s * 0.05,
            0.6,
            [0.55, 0.30, 0.05, 0.8 * crown_shows],
        );
    }
    p.line(
        m.at(-0.55, 0.45),
        m.at(-0.3, 0.8),
        s * 0.12,
        0.9,
        [1.0, 1.0, 0.95, 0.55],
    );
    if !bees {
        return;
    }
    // the bees on it, a living curtain of dark bodies that peels off from below in the smoke
    let n = (m.r * m.d / (s * s) * 1.9).clamp(20.0, 90.0) as u32;
    for k in 0..n {
        let h0 = hash(seed ^ (k * 2654 + 11));
        let h1 = hash(seed ^ (k * 977 + 5));
        let h2 = hash(seed ^ (k * 131 + 1));
        // more of them toward the top, where they cling thickest round the honey
        let u = h0.powf(1.4) * 0.94;
        if u > 1.0 - bare * 1.1 + 0.08 * h2 {
            continue;
        }
        let v = (h1 * 2.0 - 1.0) * 0.92;
        let mut q = m.at(v, u + 0.04);
        q[0] += (t * 5.0 + k as f32 * 1.7).sin() * s * 0.06;
        let a = h2 * std::f32::consts::TAU + (t * 1.3 + k as f32).sin() * 0.3;
        let d = [a.cos() * s * 0.22, a.sin() * s * 0.22];
        p.disc(
            [q[0] - d[1] * 0.9, q[1] + d[0] * 0.9],
            s * 0.16,
            0.6,
            [CHALK[0], CHALK[1], CHALK[2], 0.75],
        );
        p.line(
            [q[0] - d[0], q[1] - d[1]],
            [q[0] + d[0], q[1] + d[1]],
            s * 0.17,
            0.6,
            INK,
        );
        p.disc(q, s * 0.08, 0.6, TURMERIC);
    }
}

/// One honey drip from the comb's edge: where it hangs from, how long it is and how far its drop has
/// fallen (0..1). Each slowly lengthens, lets its drop go and begins again.
fn drip(m: Moon, k: u32, seed: u32, bare: f32, t: f32) -> ([f32; 2], f32, f32) {
    let v = -0.55 + 1.1 * hash(seed ^ (k * 73 + 19));
    // from the curved edge below a hanging comb, from the cut flat edge below one held up
    let q = if m.d < 0.0 {
        m.at(v, 0.0)
    } else {
        m.at(v, 1.0)
    };
    let period = 3.0 + 2.0 * hash(seed ^ (k * 41 + 2));
    let u = ((t + period * hash(seed ^ (k * 13))) / period).fract();
    let grow = (u / 0.8).min(1.0);
    let len = m.d.abs() * (0.08 + 0.22 * grow) * (0.6 + 0.4 * bare);
    let drop = ((u - 0.8) / 0.2).max(0.0);
    ([q[0], q[1] - m.d.abs() * 0.04], len, drop * drop * 4.0)
}

/// A giant honey bee's comb under its branch, its bees on it, a few always in the air round it and a
/// swarm in the smoke; once cut, the branch with the comb's pale stub.
pub fn hive(p: &mut Painter, pl: &Place, h: &Hive, t: f32) {
    let s = pl.s;
    let c = pl.px(h.p);
    let r = s * 3.2 * h.size;
    let top = c[1] - r * 0.6;
    figure(p, s, |p, b| {
        b.line(
            p,
            [c[0] - r * 1.25, top - r * 0.05],
            [c[0] + r * 1.15, top - r * 0.22],
            s * 0.3,
            WOOD,
        );
        b.line(
            p,
            [c[0] + r * 0.6, top - r * 0.14],
            [c[0] + r * 0.95, top - r * 0.5],
            s * 0.16,
            WOOD,
        );
    });
    let seed = (h.p[0] * 131.0 + h.p[1] * 17.0) as u32;
    if h.taken {
        let m = Moon {
            top: [c[0], top + s * 0.1],
            r: r * 0.45,
            d: r * 0.18,
            seed,
        };
        wax(p, s, m, 1.0, false, 0, t);
        return;
    }
    let pulse = 0.5 + 0.5 * (t * 2.2 + h.p[0]).sin();
    p.glow(
        c,
        c,
        r * 1.6,
        r * 1.6,
        [1.0, 0.8, 0.35, 0.12 + 0.08 * pulse],
    );
    let bare = (h.smoke / 2.4).min(1.0);
    let m = Moon {
        top: [c[0], top + s * 0.1],
        r,
        d: r * 1.2,
        seed,
    };
    wax(p, s, m, bare, true, 2 + (bare * 2.0) as u32, t);
    // the bees in the air: a few always, a swarm in the smoke
    let flying = 8 + (bare * 26.0) as usize;
    for k in 0..flying {
        let kf = k as f32;
        let a = t * (1.0 + 0.13 * (kf % 7.0)) * if k % 2 == 0 { 1.0 } else { -1.0 } + kf * 2.3;
        let rad = r * (1.15 + 0.3 * (kf * 1.7).sin()) + bare * r * (0.5 + (kf * 0.37).fract());
        let q = [c[0] + a.cos() * rad, c[1] + a.sin() * rad * 0.75];
        let bs = s * 0.22;
        p.disc([q[0] - bs * 0.4, q[1] - bs * 0.7], bs * 0.55, 0.6, CHALK);
        p.disc([q[0] + bs * 0.4, q[1] - bs * 0.7], bs * 0.55, 0.6, CHALK);
        p.line([q[0] - bs, q[1]], [q[0] + bs, q[1]], bs * 0.55, 0.6, INK);
        p.line(
            [q[0] - bs * 0.2, q[1]],
            [q[0] + bs * 0.3, q[1]],
            bs * 0.4,
            0.6,
            TURMERIC,
        );
    }
}

/// A cut comb held up in two hands: the half-moon of wax with its honey, dripping, no bees.
pub fn held(p: &mut Painter, s: f32, c: [f32; 2], r: f32, t: f32) {
    // held up flat side down, as a slab of it is shown off, its curve to the sky
    let m = Moon {
        top: [c[0], c[1] + r * 0.45],
        r,
        d: -r * 0.9,
        seed: 0x51_7E,
    };
    wax(p, s, m, 1.0, false, 3, t);
}

/// A round clay pot of honey standing on `foot` (px), `h` tall, its mouth brimming and a drip down its
/// side; `grow` (0..1) as it is set down.
pub fn pot(p: &mut Painter, s: f32, foot: [f32; 2], h: f32, grow: f32) {
    let h = h * grow.clamp(0.0, 1.0);
    if h < 0.5 {
        return;
    }
    let body = [foot[0], foot[1] - h * 0.4];
    let mouth = [foot[0], foot[1] - h * 0.86];
    figure(p, s, |p, b| {
        b.disc(p, body, h * 0.4, POT);
        b.line(p, [mouth[0], mouth[1]], [mouth[0], body[1]], h * 0.17, POT);
        b.line(
            p,
            [mouth[0] - h * 0.2, mouth[1]],
            [mouth[0] + h * 0.2, mouth[1]],
            h * 0.08,
            HONEY,
        );
        b.line(
            p,
            [mouth[0] + h * 0.16, mouth[1]],
            [mouth[0] + h * 0.2, mouth[1] + h * 0.36],
            h * 0.05,
            HONEY,
        );
    });
    // the pot's painted band, as the potters' pots are ringed in white
    p.line(
        [body[0] - h * 0.3, body[1] - h * 0.12],
        [body[0] + h * 0.3, body[1] - h * 0.12],
        h * 0.035,
        0.6,
        CHALK,
    );
}
