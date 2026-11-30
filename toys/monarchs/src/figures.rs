//! The monarchs in pencil, drawn anew at each drawing: one hung closed is one tawny mark (the underside of
//! its wings), many of them a beard under the bough; one basking opens into two orange marks with their
//! black edges; one flying is two wings whose spread follows its beat, and its body. Also drawn here: the
//! light in the beam's air, and the cloud crossing the sky.

use crate::grove::{FAR, H, W};
use crate::mark::{vary, Mark, Pencil};
use crate::rng::hash;
use crate::sky::{Sky, BEAM, DIR};
use crate::swarm::{State, Swarm};

const CLOSED: Pencil = Pencil::new([0.62, 0.47, 0.34], [0.90, 0.64, 0.32], 0.9, 0.35);
const CLOSED_DARK: Pencil = Pencil::new([0.36, 0.27, 0.20], [0.52, 0.34, 0.18], 0.85, 0.35);
const OPEN: Pencil = Pencil::new([0.80, 0.40, 0.10], [1.0, 0.56, 0.10], 0.95, 0.3);
const EDGE: Pencil = Pencil::new([0.12, 0.09, 0.08], [0.16, 0.10, 0.06], 0.9, 0.3);
const WING: Pencil = Pencil::new([0.74, 0.38, 0.12], [1.0, 0.58, 0.14], 1.0, 0.25);
const HAZE: Pencil = Pencil::new([1.0, 0.97, 0.86], [1.0, 0.96, 0.80], 0.22, 6.0);
const CLOUD: Pencil = Pencil::new([0.84, 0.86, 0.88], [0.96, 0.96, 0.95], 0.55, 3.0);

/// The marks of a drawing on each cel, and the flying ones.
#[derive(Default)]
pub struct Figures {
    pub cels: [Vec<Mark>; 3],
    pub haze: Vec<Mark>,
    pub flying: Vec<Mark>,
}

fn put(v: &mut Vec<Mark>, pen: &Pencil, p: [f32; 2], a: f32, len: f32, w: f32, seed: u32) {
    let mut pen = *pen;
    pen.shade = vary(pen.shade, seed, 0.05);
    v.push(pen.mark(p, a, len, w, seed, None));
}

impl Figures {
    /// The still and crawling monarchs (each cel), the beam's haze and the cloud: a drawing.
    pub fn scene(&mut self, swarm: &Swarm, sky: &Sky, drawing: u32) {
        for c in &mut self.cels {
            c.clear();
        }
        self.haze.clear();
        for m in &swarm.m {
            let z = m.z;
            let v = &mut self.cels[Swarm::cel(m) as usize];
            let s = m.seed;
            match m.state {
                State::Hang | State::Climb | State::Ground | State::Walk => {
                    let a = std::f32::consts::FRAC_PI_2 + ((s & 0xff) as f32 / 255.0 - 0.5) * 0.7;
                    let along = if m.state == State::Hang { a } else { m.head };
                    put(v, &CLOSED, m.p, along, 1.7 * z, 1.5 * z, s);
                    if s % 3 == 0 {
                        let q = [m.p[0] + 0.6 * z, m.p[1] + 0.4 * z];
                        put(v, &CLOSED_DARK, q, along, 1.3 * z, 0.4 * z, s ^ 9);
                    }
                }
                State::Bask | State::Drink => open(v, m.p, z, s),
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
            put(v, &CLOUD, [x, y], -0.15, 8.0, 1.6, hash(k ^ drawing));
        }
    }

    /// The light in the air of the beam: pale strokes along it, fainter as the cloud covers it.
    fn haze(&mut self, sky: &Sky, drawing: u32) {
        let n = (700.0 * sky.sun().powi(2)) as u32;
        let a = DIR[1].atan2(DIR[0]);
        for k in 0..n {
            let h = hash(k.wrapping_mul(747_796_405) ^ (drawing / 3));
            let t = (h & 0xffff) as f32 / 65535.0;
            let u = ((h >> 16) & 0xffff) as f32 / 65535.0 - 0.5;
            let y = t * (H - 120.0);
            let o = u * BEAM * 1.6;
            let p = [sky.gap + y * DIR[0] / DIR[1] + DIR[1] * o, y - DIR[0] * o];
            put(&mut self.haze, &HAZE, p, a, 14.0, 2.4, hash(k ^ drawing));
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
            wings(&mut self.flying, m.p, m.z, m.head, m.phase, m.seed);
        }
    }
}

/// One basking: wings spread to the sun, orange, the forewings' black tips.
fn open(v: &mut Vec<Mark>, p: [f32; 2], z: f32, s: u32) {
    let tilt = ((s >> 3) & 255) as f32 / 255.0 - 0.5;
    for side in [-1.0f32, 1.0] {
        let a = side * (0.35 + 0.3 * tilt)
            + if side < 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            };
        let (sa, ca) = a.sin_cos();
        let c = [p[0] + ca * 1.4 * z, p[1] + sa * 1.4 * z];
        put(v, &OPEN, c, a, 1.6 * z, 1.25 * z, s ^ side.to_bits());
        if s.is_multiple_of(2) {
            let e = [p[0] + ca * 2.7 * z, p[1] + sa * 2.7 * z - 0.6 * z];
            put(v, &EDGE, e, a, 0.6 * z, 0.4 * z, s ^ 0x33 ^ side.to_bits());
        }
    }
}

/// One flying: on each side a forewing and a hindwing about its body, their spread its beat, seen from
/// wherever it flies; the forewing's leading edge dark.
fn wings(v: &mut Vec<Mark>, p: [f32; 2], z: f32, head: f32, phase: f32, s: u32) {
    let open = 0.2 + 0.8 * phase.sin().abs();
    let side = [-head.sin(), head.cos()];
    let fwd = [head.cos(), head.sin()];
    let span = 3.4 * z * open + 0.6 * z;
    for k in [-1.0f32, 1.0] {
        for (lean, len, w, fore) in [(0.5f32, 0.55f32, 1.3f32, true), (-0.6, 0.42, 1.15, false)] {
            let d = [side[0] * k + fwd[0] * lean, side[1] * k + fwd[1] * lean];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let d = [d[0] / l, d[1] / l];
            let a = d[1].atan2(d[0]);
            let c = [p[0] + d[0] * span * len, p[1] + d[1] * span * len];
            let seed = s ^ k.to_bits() ^ (fore as u32) << 7;
            put(
                v,
                &WING,
                c,
                a,
                span * len,
                w * z * (0.55 + 0.45 * open),
                seed,
            );
            if fore {
                let e = [c[0] + fwd[0] * 0.7 * z, c[1] + fwd[1] * 0.7 * z];
                put(v, &EDGE, e, a, span * len * 0.9, 0.28 * z, seed ^ 0x77);
            }
        }
    }
    put(v, &EDGE, p, head, 1.3 * z, 0.32 * z, s ^ 0x99);
}
