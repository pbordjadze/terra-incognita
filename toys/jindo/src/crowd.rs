//! The people and the boats as the third camera sees them: each person a dark figure on the sand (painted over
//! the second camera's signal, the sand's) and a torch, a bright point in the third camera's own channel, with a
//! vidicon's bloom round it; in the water a torch's reflection, broken. Painted into the cameras' texture in its
//! pixels, after the scene.

use crate::tide::Tide;
use crate::view::{View, FOCAL};
use crate::walkers::{Doing, Walkers};
use toy_kit::paint::Painter;

/// A torch's height above the sand (m), held up, and lowered while its bearer digs.
const TORCH: f64 = 2.3;
const TORCH_DIG: f64 = 1.0;

/// Paints the people and boats for a picture `cam` pixels big at time `t`.
pub fn paint(p: &mut Painter, people: &Walkers, tide: &Tide, view: &View, cam: [u32; 2], t: f64) {
    let (w, h) = (cam[0] as f64, cam[1] as f64);
    let px = |uv: [f64; 2]| [(uv[0] * w) as f32, (uv[1] * h) as f32];
    // pixels a metre at a distance
    let ppm = |z: f64| FOCAL * h / z;
    let level = tide.level();
    for wk in &people.w {
        let feet = wk.at();
        let Some((q, z)) = view.project(feet) else {
            continue;
        };
        if !(-0.05..=1.05).contains(&q[0]) || q[1] > 1.1 {
            continue;
        }
        let m = ppm(z);
        let depth = wk.depth(level);
        let stand = feet[2].max(level - 0.5);
        let digging = matches!(wk.doing, Doing::Digging(_));
        let tall = if digging { 1.0 } else { 1.7 };
        let top = view
            .project([feet[0], feet[1], stand + tall])
            .map(|(a, _)| a);
        let base = view
            .project([feet[0], feet[1], stand.max(level)])
            .map(|(a, _)| a);
        if let (Some(a), Some(b)) = (base, top) {
            let r = (0.18 * m).max(0.45) as f32;
            p.line(px(a), px(b), r, r * 0.6, [0.0, 0.0, 0.0, 0.85]);
        }
        // the torch: a flame that flickers, and the vidicon's bloom round it
        let seed = wk.seed as f64 * 1e-6;
        let flick = 0.75 + 0.25 * ((t * 13.0 + seed * 7.0).sin() * (t * 7.3 + seed).sin());
        let up = if digging { TORCH_DIG } else { TORCH };
        let Some((f, _)) = view.project([feet[0] + 0.3, feet[1], stand + up]) else {
            continue;
        };
        let r = (0.45 * m).max(1.0) as f32;
        // far torches crowd into one pixel: each the dimmer
        let v = (flick * (500.0 / z).clamp(0.22, 1.0)) as f32;
        // the flame: a tongue standing up off the torch, bright enough to swamp the tube (alpha past one)
        let c = px(f);
        p.glow(
            c,
            [c[0], c[1] - r * 1.2],
            r,
            r * 0.5,
            [0.0, 0.0, 1.0, 2.2 * v],
        );
        if z < 900.0 {
            let near = (300.0 / z).min(1.0) as f32;
            p.glow(c, c, r * 3.0, r * 2.6, [0.0, 0.0, 1.0, 0.4 * v * near]);
            p.glow(c, c, r * 7.0, r * 6.5, [0.0, 0.0, 1.0, 0.25 * v * near]);
        }
        // the vidicon's lag: a moving light leaves a fading smear where it was a moment ago
        let vy = wk.velocity();
        if vy != 0.0 {
            for k in 1..=3 {
                let back = vy * 0.05 * k as f64;
                let y = feet[1] - back;
                let past = [crate::tide::centre(y) + wk.lat + 0.3, y, stand + up];
                if let Some((q, _)) = view.project(past) {
                    p.glow(
                        px(q),
                        px(q),
                        r,
                        r * 0.8,
                        [0.0, 0.0, 1.0, v * 0.5 / k as f32],
                    );
                }
            }
        }
        // in the water, its reflection, stretched down and broken by the ripples
        if depth > 0.02 || feet[2] < level + 0.3 {
            let mz = 2.0 * level - (stand + up);
            if let Some((rq, _)) = view.project([feet[0] + 0.3, feet[1], mz]) {
                let wob = ((t * 5.0 + seed * 11.0).sin() * 0.4) as f32;
                let a = px(rq);
                let b = [a[0] + wob, a[1] + r * 3.0];
                p.glow(a, b, r * 0.8, r * 0.8, [0.0, 0.0, 1.0, 0.45 * v]);
            }
        }
    }
    paint_boats(p, people, view, cam, level);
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
        let half = (4.0 * m) as f32;
        let a = px(q);
        p.line(
            [a[0] - half, a[1]],
            [a[0] + half, a[1]],
            (0.9 * m).max(0.6) as f32,
            0.5,
            [0.0, 0.0, 0.0, 0.9],
        );
        if let Some((l, _)) = view.project([b.x, b.y, level + 3.5]) {
            let r = (0.4 * m).max(0.8) as f32;
            p.glow(px(l), px(l), r, r, [0.0, 0.0, 1.0, 1.0]);
            p.glow(px(l), px(l), r * 4.0, r * 4.0, [0.0, 0.0, 1.0, 0.3]);
            if let Some((rq, _)) = view.project([b.x, b.y, level - 3.5]) {
                let c = px(rq);
                p.glow(c, [c[0], c[1] + r * 5.0], r, r, [0.0, 0.0, 1.0, 0.5]);
            }
        }
    }
}
