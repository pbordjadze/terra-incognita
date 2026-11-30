//! The monarchs in pencil, drawn anew at each drawing. One hung closed shows the underside of its folded
//! wings, dusty grey-brown to ochre, its lower edge dark where it lies over the one beneath: a cluster is
//! drawn bottom up, so each overlaps the next like shingles. One basking opens into two orange wings, from
//! ochre to red-orange, their black edges. The flying are drawn in `wings.rs`, a few near the eye large.
//! Also drawn here: the light in the beam's air, and the clouds crossing the sky.

use crate::grove::{Grove, H, W};
use crate::mark::{vary, Mark, Pencil};
use crate::rng::hash;
use crate::sky::{Sky, BEAM, DIR};
use crate::swarm::{Monarch, State, Swarm};

const UNDER: Pencil = Pencil::new([0.52, 0.44, 0.36], [0.80, 0.62, 0.40], 0.92, 0.35);
const UNDER_OCHRE: Pencil = Pencil::new([0.60, 0.47, 0.33], [0.88, 0.62, 0.30], 0.92, 0.35);
const SHINGLE: Pencil = Pencil::new([0.24, 0.21, 0.20], [0.34, 0.24, 0.16], 0.9, 0.35);
const COSTA: Pencil = Pencil::new([0.70, 0.66, 0.60], [0.98, 0.86, 0.62], 0.7, 0.35);
/// The orange of the wings, as one pencil and the next differ: ochre, orange, red-orange.
const ORANGES: [Pencil; 3] = [
    Pencil::new([0.72, 0.50, 0.16], [0.96, 0.70, 0.22], 0.95, 0.3),
    Pencil::new([0.78, 0.40, 0.10], [1.0, 0.56, 0.12], 0.95, 0.3),
    Pencil::new([0.70, 0.27, 0.10], [0.92, 0.38, 0.12], 0.95, 0.3),
];
const EDGE: Pencil = Pencil::new([0.12, 0.09, 0.08], [0.16, 0.10, 0.06], 0.9, 0.3);
const HAZE: Pencil = Pencil::new([1.0, 0.95, 0.80], [1.0, 0.90, 0.62], 0.35, 6.0);
const CLOUD: Pencil = Pencil::new([0.80, 0.83, 0.88], [0.92, 0.92, 0.92], 0.6, 3.0);
const CLOUD_BELOW: Pencil = Pencil::new([0.56, 0.61, 0.70], [0.66, 0.68, 0.72], 0.7, 3.0);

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

pub(crate) fn put(v: &mut Vec<Mark>, pen: &Pencil, p: [f32; 2], a: f32, size: [f32; 2], seed: u32) {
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

pub(crate) fn orange(s: u32) -> &'static Pencil {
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

    /// The clouds over the canopy, at the frame's top, moving with their shadows: grey scribbles, their
    /// undersides darker.
    fn cloud(&mut self, sky: &Sky, drawing: u32) {
        for (j, [x0, hw]) in sky.clouds().into_iter().enumerate() {
            let hw = hw + 60.0;
            if hw <= 60.0 || x0 + hw < -40.0 || x0 - hw > W + 40.0 {
                continue;
            }
            let n = (hw * 9.0) as u32;
            for k in 0..n {
                let h = hash(k ^ 0xC10D ^ (j as u32) << 20);
                let u = (h & 0xffff) as f32 / 65535.0 * 2.0 - 1.0;
                let r = ((h >> 16) & 0xff) as f32 / 255.0;
                let x = x0 + u * hw;
                let tall = 70.0 * (1.0 - u * u).sqrt() + 10.0;
                let y = 95.0 - r * tall;
                let pen = if r < 0.3 { &CLOUD_BELOW } else { &CLOUD };
                put(
                    &mut self.haze,
                    pen,
                    [x, y],
                    -0.2,
                    [7.0, 1.4],
                    hash(k ^ drawing),
                );
            }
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
                crate::wings::near(&mut self.flying, m, NEAR_SCALE);
            } else {
                crate::wings::far(&mut self.flying, m);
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

/// One basking: wings opened to the sun where it hangs (the cluster keeps its shape), orange, the
/// forewings' black tips.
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
        let c = [p[0] + ca * 1.0 * z, p[1] + sa * 1.0 * z];
        put_on(v, pen, c, a, [1.25 * z, 1.1 * z], s ^ side.to_bits(), on);
        if s.is_multiple_of(3) {
            let e = [p[0] + ca * 2.0 * z, p[1] + sa * 2.0 * z - 0.3 * z];
            let seed = s ^ 0x33 ^ side.to_bits();
            put_on(v, &EDGE, e, a + 1.4, [0.7 * z, 0.25 * z], seed, on);
        }
    }
}
