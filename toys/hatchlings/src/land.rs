//! The landward half of the beach, seen when the camera turns round at the water's edge: the dune's face
//! rising to a crest that wanders along the beach, a thicket of sea grape on it, a few palms over it, and
//! behind them the village (`village.rs`). Flattened, the dune and its trees sink into the beach together
//! and the sky comes down to a low line of land.

use crate::beach::{hash, house_x, Camera, DUNE_RUN, DUNE_Y, WINDOW_EVERY, WINDOW_Y};
use crate::scene::{mix, shade, Pen, LAVENDER, MIDNIGHT, MOSS, NIGHT, NIGHT3, PLUM};
use crate::village;
use std::f32::consts::{FRAC_PI_2, TAU};

/// How the land stands in this drawing: `dune` 1 standing, 0 flattened; `windows` 0 dark, 1 lit.
#[derive(Clone, Copy, Debug)]
pub struct Land {
    pub dune: f32,
    pub windows: f32,
}

impl Land {
    /// The dune's sand at its crest (m) at `x` along the beach: a low berm when flattened.
    fn crest(&self, x: f32) -> f32 {
        let wander = 1.0 + 0.18 * (x * 0.55).sin() + 0.08 * (x * 1.7 + 1.0).sin();
        0.25 + 1.35 * self.dune * wander
    }
    /// The ground's height at `x`, `y` (m): rising up the dune's face, level past its crest.
    pub fn height(&self, x: f32, y: f32) -> f32 {
        let k = ((DUNE_Y - y) / DUNE_RUN).clamp(0.0, 1.0);
        self.crest(x) * k * k * (3.0 - 2.0 * k)
    }
}

/// The whole landward horizon, far to near, painted over the sand's far rows.
pub fn paint(pen: &mut Pen, cam: &Camera, land: &Land) {
    if cam.face > 0.0 {
        return;
    }
    village::houses(pen, cam, land);
    flats(pen, cam, land);
    palms(pen, cam, land);
    thicket(pen, cam, land);
    face(pen, cam, land);
    village::spill(pen, cam, land);
}

/// The view's reach along the beach at a distance (m either side of the camera).
pub fn reach(cam: &Camera, y: f32) -> f32 {
    let depth = ((y - cam.y) * cam.face).max(0.5);
    cam.w * 0.5 / cam.f * depth * 1.15 + 0.5
}

/// The level land past the crest, between the dune and the houses: dark, in a few rows.
fn flats(pen: &mut Pen, cam: &Camera, land: &Land) {
    let (y0, y1) = (WINDOW_Y + 0.6, DUNE_Y - DUNE_RUN);
    for r in 0..6 {
        let y = y0 + (y1 - y0) * (r as f32 + 0.5) / 6.0;
        let half = reach(cam, y);
        let dx = 0.6;
        for i in 0..(2.0 * half / dx).ceil() as i32 {
            let key = 60_000.0 + r as f32 * 101.0 + i as f32;
            let x = cam.x - half + (i as f32 + 0.5 * hash(key, 1.0)) * dx;
            let a = cam.project([x - dx * 0.8, y, land.height(x - dx * 0.8, y)]);
            let c = cam.project([x + dx * 0.8, y, land.height(x + dx * 0.8, y)]);
            if let (Some((a, d)), Some((c, _))) = (a, c) {
                let w = 0.5 * (y1 - y0).abs() / 6.0 * cam.scale(d) * 0.4 / pen.ppp;
                let col = shade(mix(NIGHT3, PLUM, 0.25 + 0.2 * hash(key, 2.0)), 0.7);
                pen.line(a, c, w.max(1.5), col, 0.97, 0.3, key);
            }
        }
    }
}

/// The dune's face, from its crest down to its foot: strokes laid down the slope as a hand would sweep
/// sand, lit by the crescent behind us where the slope is steepest, a pale rim along the crest, and the
/// creepers' runners down it.
fn face(pen: &mut Pen, cam: &Camera, land: &Land) {
    let crest = DUNE_Y - DUNE_RUN;
    let half = reach(cam, crest);
    let ground = |x: f32, y: f32| cam.project([x, y, land.height(x, y)]);
    let rows = 9;
    for r in 0..rows {
        let k0 = r as f32 / rows as f32;
        let k1 = (r as f32 + 1.0) / rows as f32;
        let (ya, yb) = (crest + k0 * DUNE_RUN, crest + k1 * DUNE_RUN);
        let kk = (k0 + k1) * 0.5;
        // the slope's steepness, 0 at crest and foot: the moon falls on it most there
        let steep = 6.0 * kk * (1.0 - kk) * land.dune.max(0.15);
        let dx = 0.22;
        for i in 0..(2.0 * half / dx).ceil() as i32 {
            let key = 66_000.0 + r as f32 * 211.0 + i as f32;
            let x = cam.x - half + (i as f32 + hash(key, 1.0)) * dx;
            let lean = (hash(key, 2.0) - 0.5) * 0.12;
            let (Some((a, d)), Some((c, _))) = (ground(x, ya - 0.08), ground(x + lean, yb + 0.08))
            else {
                continue;
            };
            let tint = hash(key, 3.0);
            let col = mix(
                shade(mix(NIGHT3, PLUM, 0.22 + 0.2 * tint), 0.6 + 0.25 * steep),
                mix(LAVENDER, MIDNIGHT, 0.4 * hash(key, 4.0)),
                0.04 + 0.06 * steep,
            );
            let b = [
                (a[0] + c[0]) * 0.5 + pen.j(key, 5.0) * 3.0 * pen.ppp,
                (a[1] + c[1]) * 0.5,
            ];
            let w = dx * cam.scale(d) * 0.75 / pen.ppp;
            pen.lay(a, b, c, w.max(1.0), col, 0.97, 0.4, key);
        }
    }
    // the crest's rim, catching the moon
    let dx = 0.3;
    for i in 0..(2.0 * half / dx).ceil() as i32 {
        let key = 67_000.0 + i as f32;
        let x = cam.x - half + (i as f32 + 0.3 * hash(key, 1.0)) * dx;
        if let (Some((a, d)), Some((c, _))) =
            (ground(x, crest + 0.05), ground(x + dx * 1.1, crest + 0.05))
        {
            let col = mix(shade(LAVENDER, 0.65), PLUM, 0.3);
            pen.line(
                a,
                c,
                (0.035 * cam.scale(d) / pen.ppp).max(0.8),
                col,
                0.6 * land.dune,
                0.5,
                key,
            );
        }
    }
    runners(pen, cam, land);
}

/// The creepers' runners down the dune's face (beach morning glory), two-lobed leaves along them.
fn runners(pen: &mut Pen, cam: &Camera, land: &Land) {
    if land.dune < 0.3 {
        return;
    }
    let crest = DUNE_Y - DUNE_RUN;
    let half = reach(cam, crest);
    let cell = 0.9;
    for i in ((cam.x - half) / cell).floor() as i32..((cam.x + half) / cell).ceil() as i32 {
        let key = 68_000.0 + i as f32 * 7.0;
        if hash(key, 1.0) < 0.35 {
            continue;
        }
        let x = (i as f32 + hash(key, 2.0)) * cell;
        let drift = (hash(key, 3.0) - 0.5) * 0.8;
        let at = |t: f32| {
            let gx = x + drift * t + 0.08 * (t * 9.0).sin();
            let gy = crest + 0.3 + t * (DUNE_RUN + 0.4);
            cam.project([gx, gy, land.height(gx, gy) + 0.01])
        };
        let leaves = 5 + (hash(key, 4.0) * 4.0) as usize;
        let mut prev = at(0.0).map(|p| p.0);
        for l in 1..=leaves {
            let t = l as f32 / leaves as f32;
            let Some((p, d)) = at(t) else { continue };
            let m = cam.scale(d);
            if let Some(q) = prev {
                pen.line(
                    q,
                    p,
                    (0.008 * m / pen.ppp).max(0.6),
                    shade(PLUM, 0.55),
                    0.85,
                    0.3,
                    key + l as f32,
                );
            }
            prev = Some(p);
            let lk = key + 20.0 + l as f32;
            let leaf = 0.06 * m;
            let ang = -FRAC_PI_2 + if l % 2 == 0 { 0.8 } else { -0.8 } + pen.j(lk, 1.0) * 0.2;
            let col = mix(shade(MOSS, 0.55), shade(PLUM, 0.7), 0.4 * hash(lk, 2.0));
            for s in [-1.0f32, 1.0] {
                let a = ang + s * 0.4;
                let tip = [p[0] + a.cos() * leaf, p[1] + a.sin() * leaf * 0.6];
                pen.line(p, tip, leaf * 0.3 / pen.ppp, col, 0.95, 0.1, lk + s);
            }
        }
    }
}

/// A few coconut palms over the thicket: a curved, tapering trunk and a head of drooping fronds, all
/// sinking with the dune.
fn palms(pen: &mut Pen, cam: &Camera, land: &Land) {
    if land.dune < 0.05 {
        return;
    }
    let y = DUNE_Y - DUNE_RUN - 0.9;
    let half = reach(cam, y);
    let cell = 2.6;
    for i in ((cam.x - half) / cell).floor() as i32..=((cam.x + half) / cell).ceil() as i32 {
        let key = 62_000.0 + i as f32 * 5.0;
        if hash(key, 1.0) < 0.5 {
            continue;
        }
        let x = (i as f32 + hash(key, 2.0)) * cell;
        // not in front of a house's windows
        let k = ((x - 1.3) / WINDOW_EVERY).round() as i32;
        if (x - house_x(k)).abs() < 1.3 {
            continue;
        }
        let base = land.height(x, y) - 0.3;
        let tall = (3.6 + 1.4 * hash(key, 3.0)) * land.dune;
        let lean = (hash(key, 4.0) - 0.5) * 1.4 * land.dune;
        let p = |f: f32| {
            cam.project([x + lean * f * f, y, base + tall * f])
                .map(|q| q.0)
        };
        let Some(top) = p(1.0) else { continue };
        let depth = cam.project([x, y, base]).map_or(8.0, |q| q.1);
        let m = cam.scale(depth);
        let col = mix(NIGHT, PLUM, 0.1);
        // the trunk in three strokes, thinner as it rises
        for s in 0..3 {
            let (f0, f1) = (s as f32 / 3.0, (s as f32 + 1.0) / 3.0);
            if let (Some(a), Some(b), Some(c)) = (p(f0), p((f0 + f1) * 0.5), p(f1)) {
                let w = (0.13 - 0.03 * s as f32) * m / pen.ppp;
                pen.lay(a, b, c, w.max(0.9), col, 0.97, 0.25, key + s as f32);
            }
        }
        // the fronds: arcs out from the crown and down, their tips catching the moon
        for f in 0..9 {
            let fk = key + 10.0 + f as f32;
            let ang = f as f32 / 9.0 * TAU + pen.j(fk, 1.0) * 0.1;
            let len = (1.4 + 0.5 * hash(fk, 2.0)) * m * land.dune;
            let (dx, up) = (ang.cos(), ang.sin());
            let mid = [
                top[0] + dx * len * 0.55,
                top[1] - len * (0.2 + 0.25 * up.max(0.0)),
            ];
            let tip = [top[0] + dx * len, top[1] + len * (0.35 - 0.3 * up)];
            let w = (0.09 * m / pen.ppp).max(0.9);
            pen.lay(top, mid, tip, w, col, 0.96, 0.55, fk);
            pen.lay(
                mid,
                [(mid[0] + tip[0]) * 0.5, (mid[1] + tip[1]) * 0.5 - w],
                tip,
                w * 0.5,
                shade(LAVENDER, 0.42),
                0.5,
                0.6,
                fk + 0.5,
            );
        }
    }
}

/// The thicket of sea grape along the crest: round dark leaves, layered, ragged against the sky, thin where
/// the paths come down to the beach in front of the houses.
fn thicket(pen: &mut Pen, cam: &Camera, land: &Land) {
    let tall = 1.4 * land.dune;
    if tall < 0.03 {
        return;
    }
    let crest = DUNE_Y - DUNE_RUN;
    for layer in 0..4 {
        let y = crest - 1.4 + layer as f32 * 0.4;
        let half = reach(cam, y);
        let Some((_, depth)) = cam.project([cam.x, y, land.height(cam.x, y)]) else {
            continue;
        };
        let m = cam.scale(depth);
        let leaf = 0.2;
        let count = (2.0 * half / (leaf * 0.6)).ceil() as i32;
        for i in 0..count {
            let key = 63_000.0 + layer as f32 * 997.0 + i as f32;
            let x = cam.x - half + (i as f32 + hash(key, 1.0)) * leaf * 0.6;
            let base = land.height(x, y);
            let lump = 0.55 + 0.45 * (x * 0.9 + layer as f32).sin() * (x * 2.3).cos();
            let k = ((x - 1.3) / WINDOW_EVERY).round() as i32;
            let path = ((x - house_x(k)).abs() / 1.5).clamp(0.0, 1.0);
            let lump = lump * (0.02 + 0.98 * path * path);
            let top = base + tall * lump * (0.8 + 0.3 * hash(key, 2.0));
            let col = mix(
                mix(NIGHT, PLUM, 0.1 + 0.05 * layer as f32),
                shade(MOSS, 0.25),
                0.25 * hash(key, 3.0),
            );
            let rows = ((top - base) / 0.22).ceil().max(1.0) as i32;
            for r in 0..rows {
                let z = base + (r as f32 + 0.5) * (top - base) / rows as f32;
                let Some((c, _)) = cam.project([x + pen.j(key, r as f32) * 0.03, y, z]) else {
                    continue;
                };
                let rr = leaf * 0.55 * m;
                let ang = pen.j(key, 9.0 + r as f32) * 0.8;
                pen.dab(
                    c,
                    rr * 1.4 / pen.ppp,
                    ang,
                    rr * 0.7 / pen.ppp,
                    col,
                    0.96,
                    key + r as f32 * 0.1,
                );
            }
            // the moon behind us lights the leaves' tops a little, the windows behind them their rims
            if let Some((c, _)) = cam.project([x, y, top]) {
                let rim = mix(
                    shade(LAVENDER, 0.45),
                    mix(crate::scene::ROSE, village::WARM, 0.5),
                    land.windows,
                );
                let a = (0.15 + 0.35 * land.windows) * hash(key, 4.0);
                let ang = pen.j(key, 20.0) * 0.6;
                pen.dab(
                    c,
                    leaf * 0.9 * m / pen.ppp,
                    ang,
                    leaf * 0.18 * m / pen.ppp,
                    rim,
                    a,
                    key + 0.77,
                );
            }
        }
    }
}
