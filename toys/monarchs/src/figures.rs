//! The monarchs in pencil, drawn anew at each drawing. One hung closed shows the underside of its folded
//! wings, dusty grey-brown to ochre, its lower edge dark where it lies over the one beneath: a cluster is
//! drawn bottom up, so each overlaps the next like shingles. One basking opens into two orange wings, from
//! ochre to red-orange, their black edges. One flying is its two wings whose spread follows its beat; a few
//! near the eye are drawn large, with the black veins, the black border and its white dots. Also drawn
//! here: the light in the beam's air, and the cloud crossing the sky.

use crate::grove::{Grove, FAR, H, W};
use crate::mark::{vary, Mark, Pencil};
use crate::rng::hash;
use crate::sky::{Sky, BEAM, DIR};
use crate::swarm::{Monarch, State, Swarm};

const UNDER: Pencil = Pencil::new([0.50, 0.45, 0.40], [0.80, 0.64, 0.42], 0.9, 0.35);
const UNDER_OCHRE: Pencil = Pencil::new([0.58, 0.47, 0.34], [0.88, 0.62, 0.30], 0.9, 0.35);
const SHINGLE: Pencil = Pencil::new([0.24, 0.21, 0.20], [0.34, 0.24, 0.16], 0.9, 0.35);
const COSTA: Pencil = Pencil::new([0.70, 0.66, 0.60], [0.98, 0.86, 0.62], 0.7, 0.35);
/// The orange of the wings, as one pencil and the next differ: ochre, orange, red-orange.
const ORANGES: [Pencil; 3] = [
    Pencil::new([0.72, 0.50, 0.16], [0.96, 0.70, 0.22], 0.95, 0.3),
    Pencil::new([0.78, 0.40, 0.10], [1.0, 0.56, 0.12], 0.95, 0.3),
    Pencil::new([0.70, 0.27, 0.10], [0.92, 0.38, 0.12], 0.95, 0.3),
];
const EDGE: Pencil = Pencil::new([0.12, 0.09, 0.08], [0.16, 0.10, 0.06], 0.9, 0.3);
const VEIN: Pencil = Pencil::new([0.10, 0.08, 0.07], [0.14, 0.09, 0.06], 0.75, 0.2);
const DOT: Pencil = Pencil::new([0.94, 0.93, 0.88], [1.0, 0.99, 0.94], 1.0, 0.2);
const HAZE: Pencil = Pencil::new([1.0, 0.95, 0.80], [1.0, 0.90, 0.62], 0.35, 6.0);
const CLOUD: Pencil = Pencil::new([0.80, 0.83, 0.88], [0.96, 0.96, 0.95], 0.55, 3.0);

/// How many times larger a monarch near the eye is drawn, and one in how many of the flying is near.
const NEAR_SCALE: f32 = 4.0;
const NEAR_ONE_IN: u32 = 150;

/// The marks of a drawing on each cel, and the flying ones.
#[derive(Default)]
pub struct Figures {
    pub cels: [Vec<Mark>; 3],
    pub haze: Vec<Mark>,
    pub flying: Vec<Mark>,
    order: Vec<u32>,
}

fn put(v: &mut Vec<Mark>, pen: &Pencil, p: [f32; 2], a: f32, size: [f32; 2], seed: u32) {
    put_on(v, pen, p, a, size, seed, None);
}

/// A mark, on a bough's place if `on` (it sways with the bough).
fn put_on(
    v: &mut Vec<Mark>,
    pen: &Pencil,
    p: [f32; 2],
    a: f32,
    size: [f32; 2],
    seed: u32,
    on: Option<(usize, f32)>,
) {
    let mut pen = *pen;
    pen.shade = vary(pen.shade, seed, 0.05);
    pen.lit = vary(pen.lit, seed ^ 5, 0.04);
    v.push(pen.mark(p, a, size[0], size[1], seed, on));
}

fn orange(s: u32) -> &'static Pencil {
    &ORANGES[(hash(s ^ 0x0A) % 3) as usize]
}

impl Figures {
    /// The still and crawling monarchs (each cel), the beam's haze and the cloud: a drawing.
    pub fn scene(&mut self, swarm: &Swarm, sky: &Sky, g: &Grove, drawing: u32) {
        for c in &mut self.cels {
            c.clear();
        }
        self.haze.clear();
        // bottom up, so each hung one lies over the one below it
        self.order.clear();
        self.order.extend(0..swarm.m.len() as u32);
        self.order.sort_unstable_by(|&a, &b| {
            let (a, b) = (&swarm.m[a as usize], &swarm.m[b as usize]);
            b.p[1].total_cmp(&a.p[1])
        });
        for &i in &self.order {
            let m = &swarm.m[i as usize];
            let v = &mut self.cels[Swarm::cel(m) as usize];
            let on = match (m.state, m.slot) {
                (State::Hang | State::Bask, Some(s)) => {
                    let b = s.bough as usize;
                    Some((b, -g.boughs[b].s_of(s.col as usize).max(0.01)))
                }
                _ => None,
            };
            match m.state {
                State::Hang | State::Climb | State::Ground | State::Walk => closed(v, m, on),
                State::Bask | State::Drink => open(v, m.p, m.z, m.seed, on),
                _ => {}
            }
        }
        self.cloud(sky, drawing);
        self.haze(sky, drawing);
    }

    fn cloud(&mut self, sky: &Sky, drawing: u32) {
        if sky.cover < 0.02 && (sky.cloud_x < -150.0 || sky.cloud_x > W + 150.0) {
            return;
        }
        let v = &mut self.cels[FAR as usize];
        for k in 0..900u32 {
            let h = hash(k ^ 0xC10D);
            let u = (h & 0xffff) as f32 / 65535.0 - 0.5;
            let r = ((h >> 16) & 0xff) as f32 / 255.0;
            let x = sky.cloud_x + u * 330.0;
            let y = 70.0 + (r - 0.5) * 120.0 * (1.0 - 4.0 * u * u).max(0.1);
            put(v, &CLOUD, [x, y], -0.15, [8.0, 1.6], hash(k ^ drawing));
        }
    }

    /// Motes in the air of the beam: pale strokes along it, fainter as the cloud covers it.
    fn haze(&mut self, sky: &Sky, drawing: u32) {
        let n = (500.0 * sky.sun().powi(2)) as u32;
        let a = DIR[1].atan2(DIR[0]);
        for k in 0..n {
            let h = hash(k.wrapping_mul(747_796_405) ^ (drawing / 3));
            let t = (h & 0xffff) as f32 / 65535.0;
            let u = ((h >> 16) & 0xffff) as f32 / 65535.0 - 0.5;
            let y = t * (H - 120.0);
            let o = u * BEAM * 1.4;
            let p = [sky.gap + y * DIR[0] / DIR[1] + DIR[1] * o, y - DIR[0] * o];
            put(&mut self.haze, &HAZE, p, a, [9.0, 1.2], hash(k ^ drawing));
        }
    }

    /// The flying ones: a drawing of their own, twice as often (Back drew fast movement on ones).
    pub fn flying(&mut self, swarm: &Swarm) {
        self.flying.clear();
        for m in &swarm.m {
            if !matches!(
                m.state,
                State::Fly | State::Settle | State::Glide | State::ToWater
            ) {
                continue;
            }
            if hash(m.seed ^ 0x4EA2).is_multiple_of(NEAR_ONE_IN) {
                near(&mut self.flying, m);
            } else {
                wings(&mut self.flying, m.p, m.z, m.head, m.phase, m.seed);
            }
        }
    }
}

/// One hung closed: the underside of its folded wings, a pale light along the top edge now and then, and
/// the dark of its lower edge where it lies over the one beneath.
fn closed(v: &mut Vec<Mark>, m: &Monarch, on: Option<(usize, f32)>) {
    let (z, s) = (m.z, m.seed);
    let tilt = ((s & 0xff) as f32 / 255.0 - 0.5) * 0.8;
    let a = if m.state == State::Hang {
        std::f32::consts::FRAC_PI_2 + tilt
    } else {
        m.head
    };
    let pen = if s.is_multiple_of(3) {
        &UNDER_OCHRE
    } else {
        &UNDER
    };
    let (sa, ca) = a.sin_cos();
    put_on(v, pen, m.p, a, [1.8 * z, 1.1 * z], s, on);
    // the lower edge, across the hang
    let q = [m.p[0] + ca * 1.5 * z, m.p[1] + sa * 1.5 * z];
    let across = a - std::f32::consts::FRAC_PI_2 + tilt * 0.6;
    put_on(v, &SHINGLE, q, across, [1.0 * z, 0.3 * z], s ^ 9, on);
    if s.is_multiple_of(2) {
        let t = [m.p[0] - ca * 1.3 * z, m.p[1] - sa * 1.3 * z];
        put_on(v, &COSTA, t, across, [0.8 * z, 0.25 * z], s ^ 0x31, on);
    }
}

/// One basking: wings spread to the sun, orange, the forewings' black tips.
fn open(v: &mut Vec<Mark>, p: [f32; 2], z: f32, s: u32, on: Option<(usize, f32)>) {
    let tilt = ((s >> 3) & 255) as f32 / 255.0 - 0.5;
    let pen = orange(s);
    for side in [-1.0f32, 1.0] {
        let a = side * (0.35 + 0.3 * tilt)
            + if side < 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            };
        let (sa, ca) = a.sin_cos();
        let c = [p[0] + ca * 1.4 * z, p[1] + sa * 1.4 * z];
        put_on(v, pen, c, a, [1.6 * z, 1.2 * z], s ^ side.to_bits(), on);
        if s.is_multiple_of(3) {
            let e = [p[0] + ca * 2.8 * z, p[1] + sa * 2.8 * z - 0.4 * z];
            let seed = s ^ 0x33 ^ side.to_bits();
            put_on(v, &EDGE, e, a + 1.4, [0.7 * z, 0.25 * z], seed, on);
        }
    }
}

/// The directions of a flying one's wings: for each side, its forewing's and hindwing's, unit.
fn wing_dirs(head: f32) -> [[f32; 2]; 4] {
    let side = [-head.sin(), head.cos()];
    let fwd = [head.cos(), head.sin()];
    let mut out = [[0.0; 2]; 4];
    let mut i = 0;
    for k in [-1.0f32, 1.0] {
        for lean in [0.5f32, -0.6] {
            let d = [side[0] * k + fwd[0] * lean, side[1] * k + fwd[1] * lean];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            out[i] = [d[0] / l, d[1] / l];
            i += 1;
        }
    }
    out
}

/// One flying, far: on each side a forewing and a hindwing about its body, their spread its beat; the
/// forewing's tip dark.
fn wings(v: &mut Vec<Mark>, p: [f32; 2], z: f32, head: f32, phase: f32, s: u32) {
    let open = 0.2 + 0.8 * phase.sin().abs();
    let span = 3.4 * z * open + 0.6 * z;
    let pen = orange(s);
    for (i, d) in wing_dirs(head).into_iter().enumerate() {
        let fore = i % 2 == 0;
        let (len, w) = if fore { (0.55, 1.3) } else { (0.42, 1.15) };
        let a = d[1].atan2(d[0]);
        let c = [p[0] + d[0] * span * len, p[1] + d[1] * span * len];
        let seed = s ^ (i as u32) << 7;
        put(
            v,
            pen,
            c,
            a,
            [span * len, w * z * (0.55 + 0.45 * open)],
            seed,
        );
        if fore && z > 0.7 {
            let e = [p[0] + d[0] * span * 1.0, p[1] + d[1] * span * 1.0];
            put(v, &EDGE, e, a + 1.5, [0.55 * z, 0.3 * z], seed ^ 0x77);
        }
    }
}

/// One flying near the eye, drawn large: each wing a broad orange shape with a black vein down it, its
/// outer edge a black border with white dots in it; the black body.
fn near(v: &mut Vec<Mark>, m: &Monarch) {
    let z = m.z * NEAR_SCALE;
    let (p, s) = (m.p, m.seed);
    let open = 0.3 + 0.7 * m.phase.sin().abs();
    let span = 2.6 * z * open + 0.6 * z;
    let pen = orange(s);
    let inner = orange(s ^ 0x77);
    for (i, d) in wing_dirs(m.head).into_iter().enumerate() {
        let fore = i % 2 == 0;
        let (len, round) = if fore { (0.55, 0.62) } else { (0.42, 0.85) };
        let a = d[1].atan2(d[0]);
        let n = [-d[1], d[0]];
        let half = span * len;
        let wid = half * round;
        let at = |u: f32, o: f32| [p[0] + d[0] * u + n[0] * o, p[1] + d[1] * u + n[1] * o];
        let seed = s ^ (i as u32) << 9;
        put(v, pen, at(half, 0.0), a, [half, wid], seed);
        put(
            v,
            inner,
            at(half * 0.9, 0.0),
            a,
            [half * 0.6, wid * 0.55],
            seed ^ 3,
        );
        put(
            v,
            &VEIN,
            at(half * 0.95, 0.0),
            a,
            [half * 0.8, 0.07 * z],
            seed ^ 0x21,
        );
        // the border following the round of the outer edge, and its white dots
        for (k, o) in [-1.0f32, 1.0].into_iter().enumerate() {
            let q = at(half * 1.76, o * wid * 0.3);
            let b = a + o * 1.15;
            put(
                v,
                &EDGE,
                q,
                b,
                [wid * 0.34, 0.12 * wid],
                seed ^ 0x41 ^ k as u32,
            );
            let q = at(half * 1.6, o * wid * 0.22);
            put(v, &DOT, q, a, [0.08 * z, 0.07 * z], seed ^ 0x50 ^ k as u32);
        }
    }
    put(v, &EDGE, p, m.head, [1.1 * z, 0.22 * z], s ^ 0x99);
}
