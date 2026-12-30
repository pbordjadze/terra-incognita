//! What hangs in the air of the set, all moved between exposures: the dust the wind carries up the gorge
//! (teased cotton wool pulled out into streaks along the wind, on fine wires), the puff a finger raises where
//! it comes down, the sun (a painted paper disc the animator slides along the sky board a little each
//! drawing: the day's clock, since the wind up the gorge builds as the sun warms the slopes) and the
//! clouds (cotton wool on wires, drawn along faster as the wind builds).

use crate::bridge::{add, norm, scale, sub, SPAN};
use crate::clay::{Blob, Cam, Mat};
use crate::go::{Go, FRONT};
use crate::set::{ground, lip, river_x, Rng};

/// How long the sun takes over the board: the go's wind has built to its strongest by then (go.rs).
pub const DAY: f64 = 89.0;

/// A wisp of dust: a few streaks of teased cotton side by side, of different lengths.
fn wisp(out: &mut Vec<Blob>, head: [f64; 3], long: f64, thick: f64, c: [f32; 3], seed: f32) {
    for k in 0..3 {
        let f = k as f64;
        let h = [
            head[0] + 0.3 * thick * (seed as f64 * 1.3 + f).sin(),
            head[1] + thick * (f - 1.0) * 1.1,
            head[2] + thick * 2.0 * (seed as f64 + f * 2.1).sin().abs(),
        ];
        let l = long * (0.6 + 0.4 * ((seed as f64 + f * 1.7).sin() * 0.5 + 0.5));
        streak(
            out,
            h,
            l,
            thick * (0.7 - 0.15 * (f - 1.0).abs()),
            c,
            seed + f as f32 * 11.0,
        );
    }
}

/// A streak of dust: teased cotton drawn out along the wind, thick at its head and thinning to its tail,
/// from `head` back along +z (the wind carries it toward -z, down the screen's right to left).
fn streak(out: &mut Vec<Blob>, head: [f64; 3], long: f64, thick: f64, c: [f32; 3], seed: f32) {
    const PARTS: usize = 4;
    let mut p = head;
    for k in 0..PARTS {
        let f0 = k as f64 / PARTS as f64;
        let f1 = (k + 1) as f64 / PARTS as f64;
        let q = [
            head[0] + 0.05 * (seed as f64 + k as f64).sin(),
            head[1] + 0.12 * f1 * (seed as f64 * 0.7).cos(),
            head[2] + long * f1,
        ];
        // thin at both ends, fullest a third of the way back, and lumpy along it as teased cotton is
        let body = |f: f64| (std::f64::consts::PI * f.powf(0.7)).sin().max(0.12);
        let lump = |f: f64| 0.75 + 0.5 * (f * 11.0 + seed as f64).sin().abs();
        let r0 = thick * body(f0) * lump(f0);
        let r1 = thick * body(f1) * lump(f1);
        out.push(Blob::new(p, r0, q, r1, c, Mat::Cotton, seed + k as f32).moved());
        p = q;
    }
}

/// The dust in the gorge: a few streaks always carried along it by the wind that never stops, and with each
/// gust a cloud of them on its front, seen coming up the gorge from the right before the front reaches the
/// bridge, longer and thicker the stronger the gust, thinning once it has passed.
pub fn dust(out: &mut Vec<Blob>, go: &Go, t: f64, drawing: i64) {
    if go.over.is_some() {
        return;
    }
    let mut wob = Rng::new(drawing as u64 ^ 0xd057);
    let tan = |r: &mut Rng| {
        let v = 0.94 + 0.06 * r.unit() as f32;
        [0.9 * v, 0.8 * v, 0.64 * v]
    };
    // the steady wind's few, always passing
    let mut r = Rng::new(0xd1);
    let base = 1.6 + 0.6 * go.building(t);
    for n in 0..10 {
        let x = 4.0 + r.unit() * 22.0;
        let y = -10.0 + r.unit() * 11.0;
        let z = 26.0 - (t * base + r.unit() * 52.0) % 52.0;
        let c = tan(&mut r);
        let p = [x + 0.06 * wob.signed(), y + 0.06 * wob.signed(), z];
        wisp(out, p, 2.4 + 1.5 * r.unit(), 0.16, c, 90.0 + n as f32);
    }
    for (n, g) in go.gusts.iter().enumerate() {
        let lead = g.at - t;
        if !(-4.0..7.0).contains(&lead) {
            continue;
        }
        let a = (g.peak * go.building(g.at) / 14.0).clamp(0.4, 1.0);
        let fade = if lead < 0.0 { 1.0 + lead / 4.0 } else { 1.0 };
        let front = FRONT * lead;
        let mut r = Rng::new(0xd0 + n as u64 * 977);
        for k in 0..24 {
            let x = 3.0 + r.unit() * 32.0;
            let y = if x > SPAN + 1.0 {
                0.3 + r.unit() * 2.5
            } else {
                -13.0 + r.unit() * 15.0
            };
            let z = front + r.unit() * 6.0;
            let thick = (0.16 + 0.12 * r.unit()) * a * fade;
            let long = (2.4 + 3.0 * r.unit()) * a;
            let c = tan(&mut r);
            let p = [
                x + 0.1 * wob.signed(),
                y + 0.1 * wob.signed() + 0.4 * (z * 0.7).sin(),
                z,
            ];
            wisp(out, p, long, thick, c, n as f32 * 3.0 + k as f32);
        }
    }
}

/// Where a ray from the lens first meets the set's ground (m along it), if within reach.
pub fn hit(cam: &Cam, px: [f64; 2]) -> Option<[f64; 3]> {
    let d = cam.ray(px);
    let mut s = 0.5;
    while s < 120.0 {
        let p = add(cam.eye, scale(d, s));
        let g = ground((p[0] - river_x(p[2])).abs(), lip(p[2]), p[2]);
        if p[1] < g {
            return Some(p);
        }
        s += 0.08 + s * 0.02;
    }
    None
}

/// A finger's touch on the set.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    /// where (world) and how big a tuft is there (m), and when it came (the toy's clock, s)
    pub at: [f64; 3],
    pub size: f64,
    pub t0: f64,
}

/// How long a puff hangs before it has blown away (s).
pub const PUFF_S: f64 = 1.3;

impl Puff {
    /// A puff where the finger came down at `px` (film px), about `pt` points across on the screen.
    pub fn at(cam: &Cam, px: [f64; 2], ppp: f64, pt: f64, t0: f64) -> Puff {
        // raised from the ground under the finger, or, where the finger is over the gorge or the bridge, in
        // the air before it (no further than the bridge's near half, so nothing hides it)
        let ray = cam.ray(px);
        let far = hit(cam, px).map_or(9.0, |p| norm(sub(p, cam.eye)).min(9.0));
        let at = add(cam.eye, scale(ray, far * 0.94));
        let (_, z) = cam.px(at);
        let size = pt * 0.5 * ppp / cam.focal * z;
        Puff { at, size, t0 }
    }
}

/// The puffs of dust fingers have raised, blowing apart along the wind: a burst of teased cotton and a few
/// specks of mica that catch the lamp for the first moments.
pub fn puffs(out: &mut Vec<Blob>, puffs: &[Puff], cam: &Cam, t: f64) {
    for (n, p) in puffs.iter().enumerate() {
        let age = t - p.t0;
        if !(0.0..PUFF_S).contains(&age) {
            continue;
        }
        let k = age / PUFF_S;
        let mut r = Rng::new(0x9f + n as u64 * 31 + (p.t0 * 100.0) as u64);
        let c = [0.97, 0.92, 0.8];
        for i in 0..8 {
            let a = i as f64 / 8.0 * std::f64::consts::TAU + r.signed() * 0.3;
            let dir = add(
                scale(cam.right, a.cos()),
                scale(cam.up, a.sin() * 0.8 + 0.25),
            );
            let from = add(p.at, scale(dir, p.size * (0.15 + 0.9 * k.sqrt())));
            let to = add(from, scale(dir, p.size * (0.5 + 0.5 * k)));
            let rad = p.size * (0.3 - 0.22 * k) * (0.8 + 0.4 * r.unit());
            out.push(
                Blob::new(
                    from,
                    rad,
                    to,
                    rad * 0.35,
                    c,
                    Mat::Cotton,
                    n as f32 * 9.0 + i as f32,
                )
                .moved(),
            );
        }
        if age < 0.35 {
            for i in 0..6 {
                let a = r.unit() * std::f64::consts::TAU;
                let d = p.size * (0.2 + 1.1 * age / 0.35) * (0.6 + 0.6 * r.unit());
                let off = add(scale(cam.right, a.cos() * d), scale(cam.up, a.sin() * d));
                out.push(
                    Blob::ball(
                        add(p.at, off),
                        p.size * 0.09,
                        [1.0, 0.95, 0.78],
                        Mat::Cellophane,
                        i as f32,
                    )
                    .moved(),
                );
            }
        }
    }
}

/// A point at `fx`, `fy` of the screen (fractions) at depth `z` (m) from the lens.
fn on_board(cam: &Cam, fx: f64, fy: f64, z: f64) -> [f64; 3] {
    let d = cam.ray([cam.size[0] * fx, cam.size[1] * fy]);
    let k = z / crate::clay::dot(d, cam.fwd).max(0.1);
    add(cam.eye, scale(d, k))
}

/// The sun: a paper disc painted gold, slid along the sky board from the morning's left toward the
/// afternoon's right through a go, so where it is tells how far the day (and the wind with it) has come.
pub fn sun(out: &mut Vec<Blob>, cam: &Cam, t: f64) {
    let k = (t / DAY).clamp(0.0, 1.0);
    let fx = 0.12 + 0.76 * k;
    let fy = 0.115 - 0.065 * (std::f64::consts::PI * k).sin();
    let z = 360.0;
    let at = on_board(cam, fx, fy, z);
    let r = cam.size[0] * 0.042 / cam.focal * z;
    out.push(Blob::ball(at, r, [0.99, 0.84, 0.42], Mat::Paper, 5.0).moved());
    // its rays, cut from the same paper and pinned round it
    for i in 0..12 {
        let a = i as f64 / 12.0 * std::f64::consts::TAU;
        let dir = add(scale(cam.right, a.cos()), scale(cam.up, a.sin()));
        let p = add(at, scale(dir, r * 1.2));
        let q = add(at, scale(dir, r * if i % 2 == 0 { 1.7 } else { 1.5 }));
        out.push(
            Blob::new(
                p,
                r * 0.13,
                q,
                r * 0.04,
                [0.99, 0.8, 0.36],
                Mat::Paper,
                6.0 + i as f32,
            )
            .moved(),
        );
    }
}

/// The cotton-wool clouds hung on wires before the sky board, drawn along the gorge by `drift` metres
/// (the wind's), coming round again once they are past the board's edge.
pub fn clouds(out: &mut Vec<Blob>, clouds: &[Blob], drift: f64) {
    const SPANZ: f64 = 420.0;
    for c in clouds {
        let mut b = *c;
        let mid = (b.a[2] as f64 + 170.0 - drift).rem_euclid(SPANZ) - 170.0;
        let dz = (mid - b.a[2] as f64) as f32;
        b.a[2] += dz;
        b.b[2] += dz;
        out.push(b.moved());
    }
}
