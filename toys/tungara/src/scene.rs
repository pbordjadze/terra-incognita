//! One flash's picture: the puddle as the stroboscope lights it at one instant, drawn in centimetres seen
//! from a camera low at the water's edge (`View`), lit by the one lamp beside the lens, whose light falls
//! off with the square of the distance (`light`), so the far bank is dim and the forest behind it black.
//! The frogs, the females, the foam, the ripples, the bat and the rain are each laid down here as the
//! flash finds them; plate.rs adds the flashes together.

use crate::pond::{Phase, SLOTS};
use toy_kit::paint::Painter;

/// The camera's height over the water (cm).
pub const EYE: f64 = 5.0;
/// The lamp beside it (cm: left, up, behind the lens).
const LAMP: [f64; 3] = [-5.0, 9.0, -2.0];
/// The far bank's water edge (cm from the lens).
pub const BANK: f64 = 56.0;

/// Where each frog floats, by its place in this phone's view: across (a share of the half-width seen at
/// that depth) and how far (cm). The front one is yours.
pub const PLACES: [[f64; 2]; SLOTS] = [
    [0.0, 11.5],
    [-0.62, 18.0],
    [0.58, 21.5],
    [-0.2, 29.5],
    [0.42, 39.0],
];

#[derive(Clone, Copy)]
pub struct View {
    pub w: f64,
    pub h: f64,
    /// focal length (px) and the horizon's height on the picture (px)
    pub f: f64,
    pub hy: f64,
}

impl View {
    pub fn new(w: f64, h: f64) -> View {
        // a tall phone frames the depth of the puddle; a wide screen keeps the front frog's size
        let f = (1.05 * h).min(2.6 * w).max(1.0);
        View {
            w,
            h,
            f,
            hy: 0.23 * h,
        }
    }
    pub fn at(&self, x: f64, y: f64, z: f64) -> [f32; 2] {
        let z = z.max(1.0);
        [
            (self.w * 0.5 + self.f * x / z) as f32,
            (self.hy + self.f * (EYE - y) / z) as f32,
        ]
    }
    /// Pixels a centimetre at depth `z`.
    pub fn s(&self, z: f64) -> f64 {
        self.f / z.max(1.0)
    }
    /// The half-width seen at depth `z` (cm).
    pub fn half(&self, z: f64) -> f64 {
        self.w * 0.5 / self.f * z
    }
    /// The world point (cm) of a place in the view.
    pub fn place(&self, v: usize) -> [f64; 2] {
        let [u, z] = PLACES[v.min(SLOTS - 1)];
        [u * self.half(z) * 0.86, z]
    }
    /// Where a point on the picture (px) lies on the water (cm), if below the horizon.
    pub fn on_water(&self, px: [f64; 2]) -> Option<[f64; 2]> {
        let dy = px[1] - self.hy;
        if dy <= 1.0 {
            return None;
        }
        let z = self.f * EYE / dy;
        Some([(px[0] - self.w * 0.5) * z / self.f, z])
    }
}

/// The lamp's light at a point: one at the front frog, falling with the square of the distance.
pub fn light(x: f64, y: f64, z: f64) -> f64 {
    let d2 = (x - LAMP[0]).powi(2) + (y - LAMP[1]).powi(2) + (z - LAMP[2]).powi(2);
    (250.0 / d2.max(1.0)).min(1.25)
}

fn grey(v: f64) -> [f32; 4] {
    let v = v.clamp(0.0, 1.6) as f32;
    [v, v, v, 1.0]
}

/// A small hash for placing the same warts and pebbles every flash.
pub fn h1(n: u64) -> f64 {
    let mut x = n.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 32;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// The far bank at the edge of the lamp's reach: dark mud, a few fallen leaves and grass stems, and their
/// reflections in the still water before it.
pub fn bank(p: &mut Painter, v: &View) {
    // the mud, rising away from the water
    for i in 0..70u64 {
        let z = BANK + h1(i * 7 + 1) * 22.0;
        let x = (h1(i * 7 + 2) * 2.0 - 1.0) * v.half(z) * 1.1;
        let y = (z - BANK) * 0.22;
        let l = light(x, y, z);
        let s = v.s(z);
        p.disc(
            v.at(x, y, z),
            ((1.2 + h1(i * 7 + 3) * 1.6) * s) as f32,
            (0.9 * s) as f32 + 0.6,
            grey(0.16 * l),
        );
    }
    for i in 0..34u64 {
        let z = BANK + 0.5 + h1(i * 11 + 500) * 12.0;
        let x = (h1(i * 11 + 501) * 2.0 - 1.0) * v.half(z);
        let y = (z - BANK) * 0.22 + 0.1;
        let l = light(x, y, z);
        let s = v.s(z);
        let a = v.at(x, y, z);
        if i % 3 == 0 {
            // a grass stem
            let tall = (1.5 + h1(i * 11 + 502) * 4.0) * s;
            let lean = (h1(i * 11 + 503) - 0.5) * 0.5 * tall;
            p.line(
                a,
                [a[0] + lean as f32, a[1] - tall as f32],
                (0.03 * s) as f32 + 0.35,
                0.5,
                grey(0.5 * l),
            );
        } else {
            // a fallen leaf lying flat, its face to the lamp, its midrib dark
            let len = (0.8 + h1(i * 11 + 504) * 1.6) * s;
            let tilt = (h1(i * 11 + 505) - 0.5) * 0.9;
            let b = [
                a[0] + (len * tilt.cos()) as f32,
                a[1] + (len * tilt.sin() * 0.25) as f32,
            ];
            let g = 0.25 + 0.35 * h1(i * 11 + 506);
            p.line(
                a,
                b,
                (0.2 * s) as f32,
                (0.2 * s) as f32 + 0.6,
                grey(g * 0.7 * l),
            );
        }
    }
    // the water's edge: the bank in it, darker
    for i in 0..30u64 {
        let z = BANK - h1(i * 3 + 90) * 1.5;
        let x = (h1(i * 3 + 91) * 2.0 - 1.0) * v.half(z);
        let s = v.s(z);
        let a = v.at(x, -0.3 - h1(i * 3 + 92) * 0.8, z);
        let l = light(x, 0.0, z);
        let w = (0.7 * s) as f32;
        p.line(
            [a[0] - w, a[1]],
            [a[0] + w, a[1]],
            (0.06 * s) as f32 + 0.3,
            (0.2 * s) as f32 + 0.5,
            grey(0.06 * l),
        );
    }
}

/// A street lamp of the town far beyond the bank, too far for the flash to matter: its own small light,
/// steady on the open shutter, and its reflection broken into glints where the ripples rock the water.
pub fn town(p: &mut Painter, v: &View, now: f64) {
    let (x, y, z) = (0.55 * v.half(420.0), 38.0, 420.0);
    let q = v.at(x, y, z);
    let s = v.s(z) as f32;
    p.disc(q, 2.2 * s + 0.6, 1.2 * s + 0.6, grey(1.3));
    p.glow(q, q, 9.0 * s, 16.0 * s, [0.05, 0.05, 0.05, 0.0]);
    for k in 0..6u64 {
        let zz = 32.0 + k as f64 * 3.5;
        let xx = x * zz / z + (h1(k + 900) - 0.5) * 0.4 + 0.25 * (now * 3.0 + k as f64).sin();
        let a = v.at(xx, 0.0, zz);
        let ss = v.s(zz) as f32;
        let len = (0.05 + 0.16 * h1(k + 950)) as f32 * ss;
        let g = 0.1 + 0.2 * ((now * 5.0 + k as f64 * 2.1).sin() * 0.5 + 0.5);
        p.line(
            [a[0] - len, a[1]],
            [a[0] + len, a[1]],
            0.012 * ss + 0.35,
            0.04 * ss + 0.6,
            grey(g * 0.7),
        );
    }
}

/// Specks floating on the water (seeds, bits of leaf) where the light glances off them.
pub fn specks(p: &mut Painter, v: &View) {
    for i in 0..28u64 {
        let z = 9.0 + h1(i * 5 + 300) * (BANK - 10.0);
        let x = (h1(i * 5 + 301) * 2.0 - 1.0) * v.half(z);
        let a = v.at(x, 0.0, z);
        let s = v.s(z) as f32;
        let l = light(x, 0.0, z);
        let len = 0.04 + 0.08 * h1(i * 5 + 303) as f32;
        p.line(
            [a[0] - len * s, a[1]],
            [a[0] + len * s, a[1]],
            0.02 * s + 0.3,
            0.5,
            grey(0.45 * l * h1(i * 5 + 302)),
        );
    }
}

/// A ripple's ring on the water, its crest bright where it faces the lamp.
pub fn ring(p: &mut Painter, v: &View, c: [f64; 2], r: f64, amp: f64) {
    if amp < 0.02 || r <= 0.05 {
        return;
    }
    let z = c[1];
    let l = light(c[0], 0.0, z);
    let n = 34;
    let mut last: Option<[f32; 2]> = None;
    for k in 0..=n {
        let a = k as f64 / n as f64 * std::f64::consts::TAU;
        let (x, zz) = (c[0] + r * a.cos(), z + r * a.sin());
        let q = v.at(x, 0.0, zz);
        // the near half and the lamp's side catch more of the light
        let face = 0.45 + 0.35 * (-a.sin()).max(0.0) + 0.2 * (-a.cos()).max(0.0);
        if let Some(prev) = last {
            let w = (0.05 * v.s(zz)) as f32 + 0.35;
            p.line(prev, q, w, w * 0.8 + 0.5, grey(amp * face * 0.75 * l));
        }
        last = Some(q);
    }
}

/// A frog's back and head above the water, side on (cm, x toward the snout): how high it stands at each
/// point along, the eye's bulge included.
const PROFILE: [[f64; 2]; 12] = [
    [-0.95, 0.0],
    [-0.8, 0.17],
    [-0.5, 0.31],
    [-0.15, 0.4],
    [0.12, 0.39],
    [0.28, 0.43],
    [0.4, 0.53],
    [0.5, 0.47],
    [0.6, 0.33],
    [0.7, 0.2],
    [0.76, 0.08],
    [0.79, 0.0],
];

/// The profile's height at `x` (cm), smoothly between its points.
fn top(x: f64) -> f64 {
    for w in PROFILE.windows(2) {
        if x >= w[0][0] && x <= w[1][0] {
            let u = (x - w[0][0]) / (w[1][0] - w[0][0]);
            let e = u * u * (3.0 - 2.0 * u);
            return w[0][1] + (w[1][1] - w[0][1]) * e;
        }
    }
    0.0
}

/// A frog's body filled in as the flash lights it: dark low down, lit along the top, warts and the wet
/// skin's glints; `head` maps a point of the body to the picture (the head tipped up when calling).
fn body(p: &mut Painter, head: &dyn Fn(f64, f64) -> [f32; 2], s: f64, l: f64, seed: u64, big: f64) {
    let n = 30;
    let (x0, x1) = (PROFILE[0][0], PROFILE[PROFILE.len() - 1][0]);
    let dx = (x1 - x0) / n as f64;
    let w = (dx * 0.62 * big * s) as f32 + 0.3;
    for i in 0..=n {
        let x = x0 + i as f64 * dx;
        let t = top(x);
        if t <= 0.01 {
            continue;
        }
        p.line(
            head(x, 0.0),
            head(x, t * 0.55),
            w,
            w * 0.9 + 0.4,
            grey(0.12 * l),
        );
        p.line(
            head(x, t * 0.5),
            head(x, t * 0.86),
            w,
            w * 0.9 + 0.4,
            grey(0.22 * l),
        );
        p.line(
            head(x, t * 0.84),
            head(x, (t - 0.015).max(t * 0.84)),
            w,
            w * 0.9 + 0.4,
            grey(0.36 * l),
        );
    }
    // a pale ridge along the side, the dark band below it
    for i in 0..n {
        let x = x0 + 0.12 + i as f64 * dx * 0.85;
        let t = top(x);
        if t > 0.12 {
            p.disc(
                head(x, t * 0.62),
                (0.03 * big * s) as f32 + 0.3,
                (0.02 * s) as f32 + 0.3,
                grey(0.34 * l),
            );
        }
    }
    for k in 0..16u64 {
        let u = x0 + 0.1 + h1(seed * 31 + k) * 1.3;
        let t = top(u);
        let wv = h1(seed * 31 + k + 100);
        let dot = head(u, t * (0.55 + 0.4 * wv));
        let g = if k % 3 == 0 { 0.48 } else { 0.06 };
        p.disc(
            dot,
            ((0.02 + 0.025 * wv) * big * s) as f32 + 0.3,
            (0.012 * s) as f32 + 0.3,
            grey(g * l),
        );
    }
    for k in 0..12u64 {
        let u = x0 + 0.1 + h1(seed * 57 + k) * 1.4;
        let t = top(u);
        p.disc(
            head(u, t * 0.93),
            (0.012 * s) as f32 + 0.3,
            0.35,
            grey((1.0 + 0.6 * h1(seed * 57 + k + 9)) * l),
        );
    }
    // the eye, bulging on the head: a grey iris, the dark bar of the pupil, the flash's point
    let e = head(0.4, 0.43);
    p.disc(
        e,
        (0.115 * big * s) as f32,
        (0.015 * s) as f32 + 0.4,
        grey(0.1 * l),
    );
    p.disc(
        e,
        (0.09 * big * s) as f32,
        (0.02 * s) as f32 + 0.4,
        grey(0.42 * l),
    );
    let w = (0.065 * big * s) as f32;
    p.line(
        [e[0] - w, e[1]],
        [e[0] + w, e[1]],
        (0.028 * big * s) as f32 + 0.3,
        0.4,
        grey(0.02),
    );
    p.disc(
        [e[0] - (0.035 * s) as f32, e[1] - (0.045 * s) as f32],
        (0.02 * s) as f32 + 0.35,
        0.4,
        grey(1.7 * l),
    );
}

/// How a male is drawn at one flash: the vocal sac (0 slack to 1 full), his seed (warts, which way he
/// faces), how far he is lifted (on a female's back), the water's rocking about him, and the light of a
/// friend's own lamp on him (0 none, 1 full).
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub sac: f64,
    pub seed: u64,
    pub rise: f64,
    pub wave: f64,
    pub lit: f64,
}

/// A floating male, side on: his back and head above the water, the eye the flash shines in, the vocal
/// sac swelling under the chin as the head tips up; and all of it again upside down in the water, broken
/// by the ripples.
pub fn male(p: &mut Painter, v: &View, at: [f64; 2], pose: Pose) {
    let Pose {
        sac,
        seed,
        rise,
        wave,
        lit,
    } = pose;
    let [x, z] = at;
    let l = light(x, 1.0, z) + 0.32 * lit.clamp(0.0, 1.0);
    let s = v.s(z);
    let o = v.at(x, 0.0, z);
    let dir = if seed % 3 == 1 { -1.0 } else { 1.0 };
    let px = |dx: f64, dy: f64| {
        [
            o[0] + (dx * dir * s) as f32,
            o[1] - ((dy + rise) * s) as f32,
        ]
    };
    let sac = sac.clamp(0.0, 1.2);
    let r = 0.13 + 0.46 * sac;
    let sc = [0.5 + r * 0.55, r * 0.62 - 0.03];
    // the head tips up as the sac fills: a turn about the neck
    let tip = 0.28 * sac.min(1.0);
    let head = |dx: f64, dy: f64| {
        if dx < 0.1 {
            return px(dx, dy);
        }
        let k = ((dx - 0.1) / 0.3).min(1.0) * tip;
        let (u, w) = (dx - 0.1, dy);
        px(0.1 + u * k.cos() - w * k.sin(), u * k.sin() + w * k.cos())
    };
    reflection(p, &px, s, l, sac, r, sc, wave, seed);
    // the hind foot, a paler shape under the water
    p.line(
        px(-0.6, -0.04),
        px(-0.95, -0.1),
        (0.08 * s) as f32,
        (0.1 * s) as f32 + 0.5,
        grey(0.06 * l),
    );
    // the sac: thin skin blown up, dark inside where the flash goes through it, its edge catching the
    // light in a hard bright line (each flash lays that line down where the skin is then, so a call
    // stacks a row of outlines as the sac fills)
    let c = px(sc[0], sc[1]);
    let full = sac.min(1.0);
    p.disc(
        c,
        (r * s) as f32,
        (0.02 * s) as f32 + 0.5,
        grey((0.16 + 0.14 * full) * l),
    );
    if full > 0.05 {
        p.ring(
            c,
            (r * s) as f32,
            (0.035 * s) as f32 + 0.6,
            0.5,
            grey((0.45 + 0.75 * full) * l),
        );
        p.disc(
            px(sc[0] - 0.3 * r, sc[1] + 0.42 * r),
            (0.09 * r * s) as f32 + 0.35,
            0.4,
            grey(1.7 * l * full),
        );
    }
    body(p, &head, s, l, seed, 1.0);
    // the arm, down into the water
    p.line(
        head(0.36, 0.1),
        px(0.44, -0.04),
        (0.04 * s) as f32 + 0.3,
        0.5,
        grey(0.18 * l),
    );
}

/// A frog's reflection: strips of him mirrored under the water line, each shifted by the swell.
#[allow(clippy::too_many_arguments)] // (the frog's picture as male() has it)
fn reflection(
    p: &mut Painter,
    px: &dyn Fn(f64, f64) -> [f32; 2],
    s: f64,
    l: f64,
    sac: f64,
    r: f64,
    sc: [f64; 2],
    wave: f64,
    seed: u64,
) {
    let n = 22;
    let (x0, x1) = (PROFILE[0][0], PROFILE[PROFILE.len() - 1][0]);
    let dx = (x1 - x0) / n as f64;
    let w = (dx * 0.62 * s) as f32 + 0.3;
    for i in 0..=n {
        let x = x0 + i as f64 * dx;
        let t = top(x) * (0.75 + 0.12 * wave * (x * 9.0 + seed as f64).sin());
        if t > 0.01 {
            p.line(px(x, -0.01), px(x, -t), w, w + 0.5, grey(0.07 * l));
        }
    }
    let m = 10;
    let deep = sc[1] + r;
    let step = deep / m as f64;
    for k in 0..m {
        let d = (k as f64 + 0.5) * step;
        let q = (d - sc[1]) / r;
        if q.abs() < 1.0 {
            let shift = wave * 0.07 * (k as f64 * 1.3 + seed as f64).sin();
            let half = (1.0 - q * q).sqrt() * r;
            let g = (0.26 * sac + 0.05) * (1.0 - 0.5 * d / deep);
            p.line(
                px(sc[0] - half + shift, -d),
                px(sc[0] + half + shift, -d),
                (step * 0.5 * s) as f32,
                (step * 0.9 * s) as f32 + 0.6,
                grey(g * l),
            );
        }
    }
}

/// A female swimming in, side on (bigger, no sac), her hind legs mid-kick.
pub fn female(p: &mut Painter, v: &View, at: [f64; 2], kick: f64, seed: u64) {
    let [x, z] = at;
    let l = light(x, 1.0, z);
    let s = v.s(z);
    let o = v.at(x, 0.0, z);
    let dir = if seed.is_multiple_of(2) { -1.0 } else { 1.0 };
    let big = 1.18;
    let px = |dx: f64, dy: f64| {
        [
            o[0] + (dx * big * dir * s) as f32,
            o[1] - (dy * big * s) as f32,
        ]
    };
    let k = kick.sin();
    let knee = px(-1.05 - 0.2 * k, -0.02);
    p.line(
        px(-0.7, 0.05),
        knee,
        (0.1 * s) as f32,
        (0.08 * s) as f32 + 0.5,
        grey(0.1 * l),
    );
    p.line(
        knee,
        px(-1.25 - 0.45 * k.max(0.0), -0.1),
        (0.07 * s) as f32,
        (0.08 * s) as f32 + 0.5,
        grey(0.08 * l),
    );
    for i in 0..18 {
        let x = PROFILE[0][0] + i as f64 * 0.1;
        let t = top(x) * 0.7;
        if t > 0.01 {
            p.line(
                px(x, -0.01),
                px(x, -t),
                (0.07 * s) as f32,
                (0.1 * s) as f32 + 0.5,
                grey(0.06 * l),
            );
        }
    }
    body(p, &px, s, l, seed, big);
}

/// Foam: a dome of small bubbles, `grow` of the way whipped up (1 a finished nest).
pub fn foam(p: &mut Painter, v: &View, at: [f64; 2], grow: f64, seed: u64) {
    let grow = grow.clamp(0.0, 1.0);
    if grow <= 0.02 {
        return;
    }
    let [x, z] = at;
    let l = light(x, 1.0, z);
    let s = v.s(z);
    let o = v.at(x, 0.0, z);
    let size = 0.75 * grow.sqrt();
    let px = |dx: f64, dy: f64| [o[0] + (dx * s) as f32, o[1] - (dy * s) as f32];
    // the dome's shadowed body, then the bubbles on it, each a thin bright skin
    p.disc(
        px(0.0, size * 0.3),
        (size * 0.62 * s) as f32,
        (0.35 * size * s) as f32 + 0.6,
        grey(0.3 * l),
    );
    let n = (10.0 + 26.0 * grow) as u64;
    for k in 0..n {
        let a = h1(seed * 13 + k) * std::f64::consts::PI;
        let rr = h1(seed * 13 + k + 400).sqrt() * size;
        let b = px(rr * a.cos(), rr * a.sin() * 0.75);
        let br = (0.04 + 0.07 * h1(seed * 13 + k + 800)) * s;
        p.disc(b, br as f32, 0.6, grey(0.55 * l));
        p.ring(
            b,
            (br * 0.85) as f32,
            (br * 0.25) as f32 + 0.35,
            0.45,
            grey(0.95 * l),
        );
        p.disc(
            [b[0] - (br * 0.35) as f32, b[1] - (br * 0.35) as f32],
            (br * 0.2) as f32 + 0.3,
            0.45,
            grey(1.4 * l),
        );
    }
}

/// Where a nest lies about its maker: behind him, to one side and the other.
pub fn nest_at(c: [f64; 2], k: usize) -> [f64; 2] {
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    let row = (k / 2) as f64;
    [c[0] + side * (1.3 + 1.0 * row), c[1] + 3.4 + 1.4 * row]
}

/// The fringe-lipped bat: its body, the big ears, the wings at `flap` (radians) in the flash.
pub fn bat(p: &mut Painter, v: &View, at: [f64; 3], flap: f64, phase: Phase) {
    let [x, y, z] = at;
    // (beyond the flash's reach it is only just there: the edge of the light, a pale wing)
    let l = (light(x, y, z) * 1.6).clamp(0.45, 1.25);
    // (never drawn larger than a near frog: close to the lens it would fill the plate)
    let s = (v.s(z) * 0.5).min(v.s(16.0) * 0.3);
    let o = v.at(x, y, z);
    let px = |dx: f64, dy: f64| [o[0] + (dx * s) as f32, o[1] - (dy * s) as f32];
    let lift = flap.sin();
    let span = if phase == Phase::Stalk { 7.0 } else { 7.5 };
    // (the skin is opaque and of one tone, so its strokes fill it solid: a silhouette, not a fan)
    let skin = grey(0.4 * l);
    let bone = grey(0.5 * l);
    for side in [-1.0, 1.0] {
        let shoulder = [0.45 * side, 0.5];
        let wrist = [side * span * 0.42, 1.2 + lift * 3.0];
        // the fingers fan from the wrist; the skin between them is cut in scallops
        let fingers = [
            [side * span, lift * 3.6 + 0.4],
            [side * span * 0.82, lift * 1.6 - 1.6],
            [side * span * 0.58, lift * 0.6 - 2.4],
        ];
        let hip = [0.35 * side, -0.9];
        let mut edge = vec![fingers[0]];
        for w in fingers.windows(2) {
            let m = [(w[0][0] + w[1][0]) * 0.5, (w[0][1] + w[1][1]) * 0.5];
            edge.push([m[0] * 0.92 + wrist[0] * 0.08, m[1] * 0.92 + wrist[1] * 0.08]);
            edge.push(w[1]);
        }
        edge.push([
            (fingers[2][0] + hip[0]) * 0.5,
            (fingers[2][1] + hip[1]) * 0.5 + 0.5,
        ]);
        edge.push(hip);
        // the membrane, filled as a fan of soft strokes from the arm to its edge
        let n = 22;
        for i in 0..=n {
            let u = i as f64 / n as f64 * (edge.len() - 1) as f64;
            let k = (u as usize).min(edge.len() - 2);
            let f = u - k as f64;
            let e = [
                edge[k][0] + (edge[k + 1][0] - edge[k][0]) * f,
                edge[k][1] + (edge[k + 1][1] - edge[k][1]) * f,
            ];
            let g = i as f64 / n as f64;
            let root = [
                wrist[0] + (shoulder[0] - wrist[0]) * g,
                wrist[1] + (shoulder[1] - wrist[1]) * g,
            ];
            p.line(
                px(root[0], root[1]),
                px(e[0], e[1]),
                (0.42 * s) as f32 + 0.5,
                0.6,
                skin,
            );
        }
        p.line(
            px(shoulder[0], shoulder[1]),
            px(wrist[0], wrist[1]),
            (0.12 * s) as f32 + 0.4,
            0.6,
            bone,
        );
        for f in fingers {
            p.line(
                px(wrist[0], wrist[1]),
                px(f[0], f[1]),
                (0.05 * s) as f32 + 0.3,
                0.6,
                bone,
            );
        }
        // the ears, short and pointed, leaning out
        p.line(
            px(0.18 * side, 1.4),
            px(0.42 * side, 1.8),
            (0.12 * s) as f32 + 0.3,
            0.6,
            grey(0.55 * l),
        );
    }
    p.line(
        px(0.0, 0.5),
        px(0.0, -0.7),
        (0.42 * s) as f32,
        (0.25 * s) as f32 + 0.6,
        grey(0.5 * l),
    );
    p.disc(px(0.0, 1.05), (0.4 * s) as f32, 0.6, grey(0.55 * l));
    for side in [-1.0, 1.0] {
        p.disc(
            px(0.15 * side, 1.12),
            (0.06 * s) as f32 + 0.4,
            0.4,
            grey(1.2 * l),
        );
    }
}

/// A raindrop, frozen by the flash: a bright bead.
pub fn drop(p: &mut Painter, v: &View, at: [f64; 3]) {
    let [x, y, z] = at;
    let s = v.s(z) as f32;
    let q = v.at(x, y, z);
    p.disc(
        q,
        0.06 * s + 0.5,
        0.05 * s + 0.6,
        grey(1.1 * light(x, y, z)),
    );
}

/// Where the bat is (cm) for its phase and age, closing on the frog at `prey`: circling beyond the bank,
/// drifting in to hang just above the picture over its frog, then the strike, straight down with its
/// wings raised in about seven flashes, each finding it lower by about its own height (speeds drawn); and
/// up and away as fast.
pub fn bat_at(phase: Phase, age: f64, prey: [f64; 2], from: [f64; 3]) -> [f64; 3] {
    let stalk = crate::pond::STALK;
    // (just above the picture's top edge at that depth)
    let hang = [prey[0] + 1.0, 7.5 + 0.22 * (prey[1] + 3.0), prey[1] + 3.0];
    match phase {
        Phase::Circle => {
            let a = age * 2.4 + 0.8;
            [
                26.0 * a.cos(),
                13.0 + 2.0 * (age * 3.1).sin(),
                76.0 + 14.0 * a.sin(),
            ]
        }
        Phase::Stalk if age < stalk - DIVE => {
            let u = (age / (stalk - DIVE)).clamp(0.0, 1.0);
            let e = u * u * (3.0 - 2.0 * u);
            [
                from[0] + (hang[0] - from[0]) * e,
                from[1] + (hang[1] - from[1]) * e,
                from[2] + (hang[2] - from[2]) * e,
            ]
        }
        Phase::Stalk => {
            let u = ((age - (stalk - DIVE)) / DIVE).clamp(0.0, 1.0);
            let e = 0.5 * u + 0.5 * u * u;
            let to = [prey[0], 1.2, prey[1] + 1.0];
            [
                hang[0] + (to[0] - hang[0]) * e,
                hang[1] + (to[1] - hang[1]) * e,
                hang[2] + (to[2] - hang[2]) * e,
            ]
        }
        Phase::Leave => {
            let a = age.min(crate::pond::LEAVE);
            [prey[0] + 12.0 * a, 1.5 + 40.0 * a, prey[1] + 1.0 + 25.0 * a]
        }
    }
}

/// The strike's length (s): the last of the stalk.
pub const DIVE: f64 = 0.46;
