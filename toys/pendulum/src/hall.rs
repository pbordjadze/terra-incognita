//! The hall under the dome, as the totalisation camera keeps it: lit only where a lamp was carried along it
//! during the exposure, so the Panthéon's floor and its piers are drawn by moving light, as the swing is.
//! The floor's marble rings and square, its compass rose, a tick for every hour of the Earth's turn at Paris
//! round the pegs, and the crossing's far piers and arches rising out of the frame. The sand of the stylus's
//! ridge, the stylus's line to every end of the round's swings (piling up into the rosette that becomes the
//! player's plate), the furrow it cuts in the sand where the bob went between pegs, and the pegs: lit where
//! they stand, shivering when the bob goes by, in shadow where they lie, and the sand a knock throws up.

use crate::scene::{gel, Cam, Look};
use crate::swing::{Pass, Swing, AMP, PEG_H, PEG_R, RING};
use std::f32::consts::{FRAC_PI_2, TAU};
use toy_kit::paint::Painter;

/// Stone in the gallery's lamps.
const STONE: [f32; 3] = [0.86, 0.76, 0.62];
/// The Earth's turn under the pendulum at Paris, an hour's worth (degrees).
const HOUR: f32 = 11.3;

fn turned(q: [f32; 2], rot: f32) -> [f32; 2] {
    let (sn, cs) = rot.sin_cos();
    [q[0] * cs - q[1] * sn, q[0] * sn + q[1] * cs]
}

/// A lamp carried along the points (the hall's frame, m): a line of light `wide` m across.
fn trail(p: &mut Painter, cam: &Cam, pts: &[[f32; 3]], wide: f32, c: [f32; 4], ppp: f32) {
    for w in pts.windows(2) {
        let (a, b) = (cam.project(w[0]), cam.project(w[1]));
        let r = (wide * cam.scale(w[0])).max(0.45 * ppp);
        p.glow(a, b, r, r * 1.6, c);
    }
}

/// A circle on the floor, the lamp's hand wavering a little round it.
fn circle(r: f32, rot: f32, wobble: f32, seed: f32) -> Vec<[f32; 3]> {
    (0..=72)
        .map(|k| {
            let a = k as f32 / 72.0 * TAU;
            let rr =
                r * (1.0 + wobble * ((7.0 * a + seed).sin() + 0.5 * (13.0 * a + 2.0 * seed).sin()));
            let q = turned([rr * a.cos(), rr * a.sin()], rot);
            [q[0], q[1], 0.0]
        })
        .collect()
}

fn on_floor(pts: &[[f32; 2]], rot: f32) -> Vec<[f32; 3]> {
    pts.iter()
        .map(|&q| {
            let w = turned(q, rot);
            [w[0], w[1], 0.0]
        })
        .collect()
}

pub fn floor(p: &mut Painter, s: &Swing, l: &Look, rot: f32, light: [f32; 3]) {
    let cam = l.cam;
    marble(p, l, rot);
    piers(p, l, rot);
    // the sand ridge the stylus scrapes at the end of each swing, each grain a glint of the raking light
    for &(q, k) in l.sand {
        let w = turned(q, rot);
        let at = cam.project([w[0], w[1], 0.0]);
        let r = (0.025 * cam.scale([w[0], w[1], 0.0])).max(0.6 * l.ppp);
        p.glow(at, at, r, r, [0.85, 0.74, 0.58, 0.05 + 0.26 * k]);
    }
    // the stylus's line to every end the bob reached this round: they pile up into the round's rosette
    for pass in &s.trace {
        let (sn, cs) = (pass.a + rot).sin_cos();
        let pts: Vec<[f32; 3]> = (0..=3)
            .map(|k| {
                let x = AMP * k as f32 / 3.0;
                [x * cs, x * sn, 0.0]
            })
            .collect();
        let k = if pass.hit { 0.22 } else { 0.1 };
        trail(p, cam, &pts, 0.02, gel(light, k), l.ppp);
        if !pass.hit {
            furrow(p, l, pass, rot, light);
        }
    }
}

/// Cold sand: a miss is lit a pale grey, in the shade between the pegs, never in a hit's warm burst.
const COLD: [f32; 3] = [0.78, 0.8, 0.86];

/// Where the bob went between pegs: the furrow its stylus cut in the sand ridge, a groove that catches the
/// light and runs on out through the ring of pegs (as a miss's notch cuts the plate's rim), and the sand it
/// flicked out over the ring, cold and low, fresh for a moment.
fn furrow(p: &mut Painter, l: &Look, pass: &Pass, rot: f32, light: [f32; 3]) {
    let cam = l.cam;
    let (sn, cs) = (pass.a + rot).sin_cos();
    let at = |r: f32, side: f32| [r * cs - side * sn, r * sn + side * cs, 0.0];
    // its two lips, thrown up either side of the groove
    for side in [-0.12f32, 0.12] {
        let pts = [
            at(AMP - 0.6, side * 0.4),
            at(AMP - 0.3, side),
            at(AMP + 0.1, side * 0.6),
        ];
        trail(p, cam, &pts, 0.025, gel(light, 0.22), l.ppp);
    }
    // the cut on out through the ring, kept for the round
    trail(
        p,
        cam,
        &[at(AMP - 0.5, 0.0), at(RING + 0.7, 0.0)],
        0.03,
        gel(COLD, 0.3),
        l.ppp,
    );
    let age = (l.t - pass.at) as f32;
    if !(0.0..0.8).contains(&age) {
        return;
    }
    let u = age / 0.8;
    let fade = (1.0 - u) * (1.0 - u);
    // the sand flicked on past the end, out between the pegs
    for j in 0..7 {
        let side = (j as f32 - 3.0) * 0.12;
        let reach = AMP + 0.2 + (0.4 + 0.15 * (j % 3) as f32) * (0.3 + 1.6 * u.sqrt());
        let pts = [at(AMP + 0.1, side * 0.5), at(reach, side)];
        trail(p, cam, &pts, 0.03, gel(COLD, 0.55 * fade), l.ppp);
    }
    // and the groove itself, bright while it's new
    trail(
        p,
        cam,
        &[at(AMP - 0.8, 0.0), at(AMP + 0.2, 0.0)],
        0.06,
        gel(COLD, 0.8 * fade),
        l.ppp,
    );
}

/// The touches' lights: a ring of lamplight opening where a finger came down, on the floor if it was over
/// it (and turning with the floor), else where it touched the glass.
pub fn taps(p: &mut Painter, s: &Swing, l: &Look, rot: f32) {
    for tap in l.taps {
        let age = (s.t - tap.at) as f32;
        if !(0.0..0.9).contains(&age) {
            continue;
        }
        let u = age / 0.9;
        let fade = (1.0 - u) * (1.0 - u);
        let c = [1.0, 0.93, 0.8, 0.75 * fade];
        match tap.q {
            Some(q) => {
                let w = turned(q, rot);
                let r = 0.25 + 1.1 * u.sqrt();
                let ring = circle(r, 0.0, 0.0, 0.0)
                    .into_iter()
                    .map(|v| [v[0] + w[0], v[1] + w[1], 0.0])
                    .collect::<Vec<_>>();
                trail(p, l.cam, &ring, 0.05, c, l.ppp);
                let at = l.cam.project([w[0], w[1], 0.0]);
                p.glow(
                    at,
                    at,
                    3.0 * l.ppp,
                    9.0 * l.ppp,
                    [c[0], c[1], c[2], c[3] * 0.6],
                );
            }
            None => {
                let r = (8.0 + 30.0 * u.sqrt()) * l.ppp;
                p.glow_ring(tap.s, r, 1.2 * l.ppp, 1.6 * l.ppp, c);
            }
        }
    }
}

/// The floor's marble (rings, the square they sit in), the hours round the pegs and the compass rose.
fn marble(p: &mut Painter, l: &Look, rot: f32) {
    let cam = l.cam;
    let dim = |k: f32| gel(STONE, k);
    for (i, &(r, k)) in [(1.9, 0.10), (7.2, 0.16), (8.5, 0.11), (9.1, 0.08)]
        .iter()
        .enumerate()
    {
        trail(
            p,
            cam,
            &circle(r, rot, 0.0015, i as f32 * 1.7),
            0.018,
            dim(k),
            l.ppp,
        );
    }
    let h = 10.4;
    let square = [[-h, -h], [h, -h], [h, h], [-h, h], [-h, -h]];
    trail(p, cam, &on_floor(&square, rot), 0.02, dim(0.09), l.ppp);
    // the square's corners joined to the outer ring, as the paving's lines run
    for c in [[-h, -h], [h, -h], [h, h], [-h, h]] {
        let d = (c[0] * c[0] + c[1] * c[1]).sqrt();
        let e = [c[0] / d * 9.1, c[1] / d * 9.1];
        trail(p, cam, &on_floor(&[e, c], rot), 0.018, dim(0.07), l.ppp);
    }
    // an hour of the Earth's turn at Paris, ticked round the ring from the north
    let mut a = 0.0f32;
    let mut n = 0;
    while a < 360.0 - 1.0 {
        let u = (90.0 - a).to_radians();
        let long = if n % 6 == 0 { 0.75 } else { 0.4 };
        let q = [
            [7.2 * u.cos(), 7.2 * u.sin()],
            [(7.2 + long) * u.cos(), (7.2 + long) * u.sin()],
        ];
        trail(p, cam, &on_floor(&q, rot), 0.03, dim(0.2), l.ppp);
        a += HOUR;
        n += 1;
    }
    // the compass rose under the swing, its north toward the far side of the hall
    let star: Vec<[f32; 2]> = (0..=16)
        .map(|k| {
            let a = FRAC_PI_2 - k as f32 * TAU / 16.0;
            let r = match k % 4 {
                0 => 1.7,
                2 => 0.95,
                _ => 0.32,
            };
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    trail(p, cam, &on_floor(&star, rot), 0.02, dim(0.22), l.ppp);
    // N, walked in light on the paving beyond the north tick
    let (x, y, s) = (0.0, 8.0, 0.5);
    let n = [
        [x - s * 0.5, y],
        [x - s * 0.5, y + s * 1.3],
        [x + s * 0.5, y],
        [x + s * 0.5, y + s * 1.3],
    ];
    trail(p, cam, &on_floor(&n, rot), 0.05, dim(0.3), l.ppp);
}

/// The colonnade round the crossing, its columns' edges catching the gallery's lamps and fading as they rise
/// out of the frame; only the far side of the hall is in the camera's view.
fn piers(p: &mut Painter, l: &Look, rot: f32) {
    let cam = l.cam;
    const R: f32 = 10.6;
    for k in 0..16 {
        let a = (k as f32 + 0.5) / 16.0 * TAU;
        let c = turned([R * a.cos(), R * a.sin()], rot);
        // seen only while it stands on the far side of the hall, coming into the light as it turns there
        let seen = ((c[1] - 1.5) / 4.0).clamp(0.0, 1.0);
        if seen <= 0.0 {
            continue;
        }
        let n = [c[0] / R, c[1] / R];
        let side = [-n[1], n[0]];
        for e in [-0.42f32, 0.0, 0.42] {
            let q = [c[0] + side[0] * e, c[1] + side[1] * e];
            let rim = if e == 0.0 { 0.55 } else { 1.0 };
            for h in 0..6 {
                let (z0, z1) = (h as f32 * 3.0, h as f32 * 3.0 + 3.0);
                let fade = (-(z0 / 8.0)).exp() * seen * rim;
                trail(
                    p,
                    cam,
                    &[[q[0], q[1], z0], [q[0], q[1], z1]],
                    0.03,
                    gel(STONE, 0.21 * fade),
                    l.ppp,
                );
            }
        }
        // the cornice from this column to the next, at the gallery's height
        let b = (k as f32 + 1.5) / 16.0 * TAU;
        let d = turned([R * b.cos(), R * b.sin()], rot);
        let seen_d = ((d[1] - 1.5) / 4.0).clamp(0.0, 1.0);
        for z in [6.4f32, 7.0] {
            let arc: Vec<[f32; 3]> = (0..=4)
                .map(|m| {
                    let u = m as f32 / 4.0;
                    let a = a + (b - a) * u;
                    let q = turned([R * a.cos(), R * a.sin()], rot);
                    [q[0], q[1], z]
                })
                .collect();
            trail(
                p,
                cam,
                &arc,
                0.035,
                gel(STONE, 0.13 * seen.min(seen_d)),
                l.ppp,
            );
        }
        // an arch from this column to the next over the cornice, and the gallery's rail above it
        let arch: Vec<[f32; 3]> = (0..=10)
            .map(|m| {
                let u = m as f32 / 10.0;
                let a = a + (b - a) * u;
                let q = turned([R * a.cos(), R * a.sin()], rot);
                [q[0], q[1], 7.0 + 2.1 * (u * std::f32::consts::PI).sin()]
            })
            .collect();
        trail(
            p,
            cam,
            &arch,
            0.035,
            gel(STONE, 0.16 * seen.min(seen_d)),
            l.ppp,
        );
        let rail: Vec<[f32; 3]> = arch.iter().map(|v| [v[0], v[1], 11.6]).collect();
        trail(
            p,
            cam,
            &rail,
            0.03,
            gel(STONE, 0.1 * seen.min(seen_d)),
            l.ppp,
        );
        // its base, a step of stone
        let b0 = [c[0] - side[0] * 0.6, c[1] - side[1] * 0.6, 0.35];
        let b1 = [c[0] + side[0] * 0.6, c[1] + side[1] * 0.6, 0.35];
        trail(p, cam, &[b0, b1], 0.04, gel(STONE, 0.2 * seen), l.ppp);
    }
}

pub fn pegs(p: &mut Painter, s: &Swing, l: &Look, rot: f32) {
    let cam = l.cam;
    for (i, peg) in s.pegs.iter().enumerate() {
        let base = turned([RING * peg.psi.cos(), RING * peg.psi.sin()], rot);
        // a standing peg rocks away from the ring's middle; a knocked one falls the way the bob was going
        let away = if peg.hit { peg.dir } else { peg.psi };
        let dir = turned([away.cos(), away.sin()], rot);
        if peg.hit {
            thrown(p, cam, l, base, dir, (l.t - peg.at) as f32, i);
        }
        // a peg falling through the exposure leaves its fall as a fan: a few of its places
        let (lo, hi, n) = if peg.fall > 0.0 && peg.fall < FRAC_PI_2 {
            let back = (peg.spin.abs() * 0.5).min(peg.fall);
            (peg.fall - back, peg.fall, 7)
        } else if !peg.hit && (0.0..0.7).contains(&(l.t - peg.shook)) {
            // the bob went by it, missing: it rocks on its foot and settles, left as a short fan
            let u = ((l.t - peg.shook) / 0.7) as f32;
            let rock = 0.2 * (1.0 - u) * (1.0 - u);
            (0.0, rock, 4)
        } else {
            (peg.fall.abs(), peg.fall.abs(), 1)
        };
        // standing, in the spot's full light; lying, down in the shadow of the ring
        // (a rising peg comes up out of the shadow into the light)
        let lit = if !peg.hit && peg.fall >= 0.0 {
            1.0
        } else {
            1.0 - 0.84 * (peg.fall.abs() / FRAC_PI_2).powi(2)
        };
        for k in 0..n {
            let f = if n == 1 {
                hi
            } else {
                lo + (hi - lo) * k as f32 / (n - 1) as f32
            };
            let top = [
                base[0] + dir[0] * PEG_H * f.sin(),
                base[1] + dir[1] * PEG_H * f.sin(),
                PEG_H * f.cos() + PEG_R * f.sin(),
            ];
            let foot = [base[0], base[1], PEG_R * f.sin()];
            let (a, b) = (cam.project(foot), cam.project(top));
            let w = PEG_R * cam.scale(foot) * 0.9;
            let k_light = lit / n as f32 * if n > 1 { 2.2 } else { 1.0 };
            p.glow(a, b, w, w * 0.5, [1.0, 0.86, 0.66, 0.7 * k_light]);
            // the spot's catch on its cap, only while it stands in it
            let cap = k_light * (1.0 - f / FRAC_PI_2).max(0.0);
            p.glow(b, b, w * 0.9, w * 1.2, [1.0, 0.96, 0.88, 0.7 * cap]);
        }
    }
}

/// The sand a knocked peg throws up, streaking through the exposure, and the ring of it settling.
fn thrown(p: &mut Painter, cam: &Cam, l: &Look, base: [f32; 2], dir: [f32; 2], age: f32, i: usize) {
    const LAST: f32 = 0.9;
    if !(0.0..LAST).contains(&age) {
        return;
    }
    let u = age / LAST;
    let fade = (1.0 - u) * (1.0 - u);
    let heading = dir[1].atan2(dir[0]);
    for j in 0..11 {
        let h = (((i * 31 + j * 17) % 23) as f32 / 23.0 - 0.5) * 0.5;
        let a = heading + (j as f32 - 5.0) * 0.2 + h;
        let reach = (0.6 + 0.8 * (((i + j * 7) % 5) as f32 / 5.0)) * (0.4 + 2.2 * u.sqrt());
        let (sn, cs) = a.sin_cos();
        let near = [
            base[0] + cs * reach * 0.45,
            base[1] + sn * reach * 0.45,
            0.06,
        ];
        let far = [
            base[0] + cs * reach,
            base[1] + sn * reach,
            0.06 + 0.4 * (1.0 - u) * u,
        ];
        trail(
            p,
            cam,
            &[near, far],
            0.045,
            [1.0, 0.9, 0.7, 0.9 * fade],
            l.ppp,
        );
    }
    let r = 0.3 + 2.0 * u.sqrt();
    let ring: Vec<[f32; 3]> = (0..=24)
        .map(|k| {
            let a = k as f32 / 24.0 * TAU;
            [base[0] + r * a.cos(), base[1] + r * a.sin(), 0.0]
        })
        .collect();
    trail(p, cam, &ring, 0.06, [1.0, 0.92, 0.75, 0.6 * fade], l.ppp);
}
