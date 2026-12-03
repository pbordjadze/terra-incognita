//! The people and the boats as the third camera sees them: each person a dark figure on the sand (painted over
//! the second camera's signal, the sand's) and a torch, a bright point in the third camera's own channel, with a
//! vidicon's bloom round it; in the water a torch's reflection, broken. Painted into the cameras' texture in its
//! pixels, after the scene.

use crate::tide::Tide;
use crate::view::{View, FOCAL};
use crate::walkers::{Doing, Walker, Walkers};
use toy_kit::paint::Painter;

/// A torch's height above the sand (m), held up, and lowered while its bearer digs.
const TORCH: f64 = 2.3;
const TORCH_DIG: f64 = 1.0;
/// The people are drawn larger than life (a figure a few lines tall on a 486-line camera is a speck), so
/// they read as people walking.
const LARGER: f64 = 2.2;
/// The camera on its monitor leaves a trail behind a moving light: how many echoes, how far apart (s).
const TRAIL: usize = 6;
const TRAIL_GAP: f64 = 0.11;

/// Paints the people and boats for a picture `cam` pixels big at time `t`.
pub fn paint(p: &mut Painter, people: &Walkers, tide: &Tide, view: &View, cam: [u32; 2], t: f64) {
    let level = tide.level();
    for wk in &people.w {
        figure(p, wk, level, view, cam, t);
    }
    paint_boats(p, people, view, cam, level);
}

/// One person: a dark figure with a head and striding legs, a torch held up, its trail, its reflection.
fn figure(p: &mut Painter, wk: &Walker, level: f64, view: &View, cam: [u32; 2], t: f64) {
    let (w, h) = (cam[0] as f64, cam[1] as f64);
    let px = |uv: [f64; 2]| [(uv[0] * w) as f32, (uv[1] * h) as f32];
    let feet = wk.at();
    let Some((q, z)) = view.project(feet) else {
        return;
    };
    if !(-0.05..=1.05).contains(&q[0]) || q[1] > 1.1 {
        return;
    }
    // pixels a metre at this distance, the figure's own scale with it
    let m = FOCAL * h / z;
    let s = LARGER;
    let depth = wk.depth(level);
    let stand = feet[2].max(level - 0.5);
    let digging = matches!(wk.doing, Doing::Digging(_));
    let vy = wk.velocity();
    let at = |dx: f64, up: f64| {
        view.project([feet[0] + dx * s, feet[1], stand + up * s])
            .map(|(a, _)| px(a))
    };
    let r = (0.16 * s * m).max(0.75) as f32;
    let ink = [0.0, 0.0, 0.0, 0.9];
    let (hip, shoulder, head) = if digging {
        (0.7, 1.0, 1.15)
    } else {
        (0.85, 1.4, 1.62)
    };
    if let (Some(a), Some(b), Some(c)) = (at(0.0, hip), at(0.0, shoulder), at(0.0, head)) {
        p.line(a, b, r * 1.2, r * 0.4, ink);
        p.disc(c, r * 1.1, r * 0.4, ink);
        // the legs: a stride while walking, apart while digging
        let swing = if vy != 0.0 {
            0.3 * (t * 7.0 + wk.seed as f64 * 1e-3).sin()
        } else {
            0.18
        };
        for side in [-1.0, 1.0] {
            let foot = at(swing * side, (stand.max(level) - stand) / s);
            if let Some(f) = foot {
                p.line(a, f, r * 0.8, r * 0.4, ink);
            }
        }
    }
    // the torch: a flame that flickers, a little bloom round it
    let seed = wk.seed as f64 * 1e-6;
    let flick = 0.75 + 0.25 * ((t * 13.0 + seed * 7.0).sin() * (t * 7.3 + seed).sin());
    let up = if digging { TORCH_DIG } else { TORCH };
    let Some(c) = at(0.3, up) else {
        return;
    };
    let fr = (0.3 * s * m).max(0.6) as f32;
    let v = (flick * (400.0 / z).clamp(0.15, 1.0)) as f32;
    p.glow(
        c,
        [c[0], c[1] - fr * 1.3],
        fr * 0.7,
        fr * 0.4,
        [0.0, 0.0, 1.0, 1.3 * v],
    );
    if z < 400.0 {
        let near = (200.0 / z).min(1.0) as f32;
        p.glow(c, c, fr * 2.2, fr * 2.0, [0.0, 0.0, 1.0, 0.25 * v * near]);
    }
    // the trail a moving light leaves on the camera's tube and round the loop: echoes back along its way
    if vy != 0.0 {
        for k in 1..=TRAIL {
            let y = feet[1] - vy * TRAIL_GAP * k as f64;
            let past = [crate::tide::centre(y) + wk.lat + 0.3 * s, y, stand + up * s];
            if let Some((q, _)) = view.project(past) {
                let fade = 0.55 * v / (1.0 + 0.6 * k as f32);
                p.glow(px(q), px(q), fr * 0.9, fr * 0.8, [0.0, 0.0, 1.0, fade]);
            }
        }
    }
    // in the water, its reflection, stretched down and broken by the ripples
    if depth > 0.02 || feet[2] < level + 0.3 {
        let mz = 2.0 * level - (stand + up * s);
        if let Some((rq, _)) = view.project([feet[0] + 0.3 * s, feet[1], mz]) {
            let wob = ((t * 5.0 + seed * 11.0).sin() * 0.4) as f32;
            let a = px(rq);
            let b = [a[0] + wob, a[1] + fr * 3.0];
            p.glow(a, b, fr * 0.6, fr * 0.6, [0.0, 0.0, 1.0, 0.4 * v]);
        }
    }
}

/// The boats that come for the stranded: a dark hull on the water and a lamp, with its reflection.
fn paint_boats(p: &mut Painter, people: &Walkers, view: &View, cam: [u32; 2], level: f64) {
    let (w, h) = (cam[0] as f64, cam[1] as f64);
    let px = |uv: [f64; 2]| [(uv[0] * w) as f32, (uv[1] * h) as f32];
    let ppm = |z: f64| FOCAL * h / z;
    for b in &people.boats {
        let hull = [b.x, b.y, level];
        let Some((q, z)) = view.project(hull) else {
            continue;
        };
        let m = ppm(z);
        let half = (9.0 * m) as f32;
        let a = px(q);
        p.line(
            [a[0] - half, a[1]],
            [a[0] + half, a[1]],
            (2.0 * m).max(1.0) as f32,
            0.5,
            [0.0, 0.0, 0.0, 0.9],
        );
        if let Some((l, _)) = view.project([b.x, b.y, level + 6.0]) {
            let r = (0.8 * m).max(1.2) as f32;
            p.glow(px(l), px(l), r, r, [0.0, 0.0, 1.0, 1.0]);
            p.glow(px(l), px(l), r * 4.0, r * 4.0, [0.0, 0.0, 1.0, 0.3]);
            if let Some((rq, _)) = view.project([b.x, b.y, level - 6.0]) {
                let c = px(rq);
                p.glow(c, [c[0], c[1] + r * 5.0], r, r, [0.0, 0.0, 1.0, 0.5]);
            }
        }
    }
}
