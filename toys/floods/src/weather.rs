//! The rain, scratched into the film: *La Mort de Gandji* ends in frames scratched through the emulsion,
//! pale lines flickering over the dark, and the rain here is scratched so, new lines every frame. A near
//! storm's cloud is a grey wash with pen scribbled round it, its rain runs all the way down to the near
//! bank, and its runoff (red, the laterite) runs down the bank into the river. A far storm is small, on
//! the horizon upstream.

use crate::pen::{Pen, BLACK};
use crate::river::{River, Storm};
use crate::scene::Layout;

const SCRATCH: [f32; 3] = [0.93, 0.94, 0.86];
const CLOUD: [f32; 3] = [0.30, 0.30, 0.34];
const RUNOFF: [f32; 3] = [0.66, 0.24, 0.10];

pub fn storms(pen: &mut Pen, at: &Layout, river: &River) {
    for s in &river.storms {
        let r = s.rain(river.t);
        if r <= 0.01 {
            continue;
        }
        if s.near {
            near(pen, at, s, r, (river.t - s.t0) as f32, river.on[1]);
        } else {
            far(pen, at, s, r);
        }
    }
}

/// A storm cloud: gouache laid on opaque (its lobes run together as one cut shape), pen round its top
/// and along its ragged base, and the pen's hatching thick under it where it is darkest. It swells in
/// as the rain builds, rather than fading in.
fn cloud(pen: &mut Pen, at: &Layout, c: [f32; 2], wide: f32, tall: f32, r: f32) {
    let k = at.k;
    let g = 0.55 + 0.45 * r.min(1.0);
    let (wide, tall) = (wide * g, tall * g);
    let lobe = |j: usize| {
        let t = j as f32 / 8.0 - 0.5;
        (
            t * wide,
            (1.0 - 4.0 * t * t) * -tall * 0.3,
            tall * (0.55 - 0.3 * t.abs()),
        )
    };
    for j in 0..9 {
        let (bx, by, br) = lobe(j);
        pen.blot([c[0] + bx, c[1] + by], br, CLOUD, 1.0);
    }
    let top = |x: f32| {
        let mut top = f32::MAX;
        for j in 0..9 {
            let (bx, by, br) = lobe(j);
            let d = x - bx;
            if d.abs() < br {
                top = top.min(by - (br * br - d * d).sqrt());
            }
        }
        top
    };
    let bottom = |x: f32| {
        let mut b = f32::MIN;
        for j in 0..9 {
            let (bx, by, br) = lobe(j);
            let d = x - bx;
            if d.abs() < br {
                b = b.max(by + (br * br - d * d).sqrt());
            }
        }
        b
    };
    let half = wide * 0.5 + tall * 0.4;
    let mut pts = [[0.0f32; 2]; 16];
    let mut base = [[0.0f32; 2]; 16];
    for (i, (q, b)) in pts.iter_mut().zip(base.iter_mut()).enumerate() {
        let x = (i as f32 / 15.0 - 0.5) * 2.0 * half * 0.97;
        *q = [c[0] + x, c[1] + top(x)];
        *b = [c[0] + x, c[1] + bottom(x)];
    }
    pen.line(&pts, 0.6 * k, BLACK);
    pen.line(&base, 0.5 * k, BLACK);
    // hatching under the cloud: slanted strokes rising from the base, crossed where it is darkest
    let n = (wide / (3.2 * k)) as usize;
    for i in 0..n {
        let x = (i as f32 + 0.5) / n as f32 * 2.0 * half - half;
        let (t, b) = (top(x), bottom(x));
        if t >= b {
            continue;
        }
        let h = (b - t) * (0.45 + 0.2 * pen.rng.uniform());
        pen.stroke(
            [c[0] + x, c[1] + b - 1.0 * k],
            [c[0] + x + h * 0.35, c[1] + b - h],
            0.32 * k,
            BLACK,
        );
        if i % 2 == 0 {
            let h = h * 0.55;
            pen.stroke(
                [c[0] + x, c[1] + b - 1.0 * k],
                [c[0] + x - h * 0.4, c[1] + b - h],
                0.28 * k,
                BLACK,
            );
        }
    }
}

fn near(pen: &mut Pen, at: &Layout, s: &Storm, r: f32, since: f32, runs_off: bool) {
    let k = at.k;
    let u = at.unit() / 390.0;
    let cx = s.x * at.w;
    let half = at.w * 0.2;
    cloud(pen, at, [cx, at.far_top * 0.3], half * 2.2, 70.0 * u, r);
    // lightning in the first moment: a jagged scratch, white
    if (0.06..0.22).contains(&since) {
        let mut q = [cx + pen.rng.signed() * half * 0.4, at.far_top * 0.35];
        let mut pts = [[0.0f32; 2]; 8];
        for p in pts.iter_mut() {
            *p = q;
            q = [q[0] + pen.rng.signed() * 18.0 * u, q[1] + at.far_top * 0.11];
        }
        pen.line(&pts, 1.1 * k, [1.0, 1.0, 0.92]);
    }
    // the rain: scratches slanting down to the near bank, new ones every frame
    let ground = (at.near_shore + (at.h - at.near_shore) * 0.85).min(at.h);
    let n = (70.0 * r) as usize;
    for _ in 0..n {
        let x = cx + pen.rng.signed() * half;
        let y0 = at.far_top * 0.3 + pen.rng.uniform() * (ground - at.far_top * 0.3);
        let len = (30.0 + 50.0 * pen.rng.uniform()) * u;
        let y1 = (y0 + len).min(ground);
        pen.stroke([x, y0], [x - (y1 - y0) * 0.18, y1], 0.42 * k, SCRATCH);
    }
    // where it hits the water, rings
    for _ in 0..(14.0 * r) as usize {
        let x = (cx + pen.rng.signed() * half) / at.w;
        let v = 0.15 + 0.85 * pen.rng.uniform();
        let p = at.on_river(x, v);
        let rr = (2.0 + 4.0 * pen.rng.uniform()) * u * at.scale(v);
        pen.ring(p, rr, 0.35 * k, SCRATCH, 0.8);
    }
    // the runoff: red rivulets running down the bank into the river, longer as the rain goes on
    let grow = ((since - 0.15) / 0.6).clamp(0.0, 1.0);
    if !runs_off {
        // the ground drinks it: dark patches where it soaks in
        for i in 0..6 {
            let seed = s.x * 1000.0 + i as f32 * 23.1;
            let x = cx + ((seed.sin() * 43758.5).fract() - 0.5) * half * 1.5;
            let y = at.near_shore
                + (at.h - at.near_shore)
                    * (0.15 + 0.7 * ((seed * 1.3).cos() * 9431.1).fract().abs());
            pen.blot(
                [x, y],
                (10.0 + 14.0 * grow) * u,
                [0.42, 0.30, 0.18],
                0.45 * grow,
            );
        }
        return;
    }
    if grow > 0.0 && s.hard > 0.0 {
        runoff(pen, at, s, grow, half);
    }
}

/// The runoff: red rivulets gathering on the bank and running down it into the river at two mouths,
/// wider as they go, each mouth fanning out into the water. Drawn with a steadier pen than the rain so
/// they read as water running, not as cracks.
fn runoff(pen: &mut Pen, at: &Layout, s: &Storm, grow: f32, half: f32) {
    let k = at.k;
    let u = at.unit() / 390.0;
    let cx = s.x * at.w;
    let wobble = pen.wobble;
    pen.wobble = 0.3 * k;
    let to = at.near_shore - 1.0 * k;
    let mouths = [cx - half * 0.25, cx + half * 0.3];
    for i in 0..5 {
        let seed = s.x * 1000.0 + i as f32 * 17.3;
        let x0 = cx + ((seed.sin() * 43758.5).fract() - 0.5) * half * 0.9;
        let from = at.near_shore
            + (at.h - at.near_shore) * (0.3 + 0.3 * ((seed * 1.7).cos() * 9431.1).fract().abs());
        let m = mouths[i % 2];
        // a quadratic path: down the slope first, then swinging round to its mouth
        let ctrl = [x0 + (m - x0) * 0.15, from + (to - from) * 0.7];
        let mut prev = [x0, from];
        let steps = 10;
        for j in 1..=steps {
            let t = j as f32 / steps as f32 * grow;
            let a = 1.0 - t;
            let q = [
                a * a * x0 + 2.0 * a * t * ctrl[0] + t * t * m,
                a * a * from + 2.0 * a * t * ctrl[1] + t * t * to,
            ];
            let q = [q[0] + (q[1] / (37.0 * u) + seed).sin() * 1.6 * u, q[1]];
            pen.stroke(prev, q, (0.7 + 1.3 * t) * k, RUNOFF);
            prev = q;
        }
    }
    if grow > 0.8 {
        // where they meet the river, the red water fans out into it
        for m in mouths {
            for f in 0..4 {
                let a = -1.2 + f as f32 * 0.8;
                let l = (10.0 + 6.0 * pen.rng.uniform()) * u;
                pen.stroke([m, to], [m + a * l, to - l * 0.45], 0.7 * k, RUNOFF);
            }
        }
    }
    pen.wobble = wobble;
}

fn far(pen: &mut Pen, at: &Layout, s: &Storm, r: f32) {
    let k = at.k;
    let u = at.unit() / 390.0;
    let cx = s.x * at.w;
    let cy = at.far_top - 40.0 * u;
    cloud(pen, at, [cx, cy], 90.0 * u, 26.0 * u, r);
    for _ in 0..(26.0 * r) as usize {
        let x = cx + pen.rng.signed() * 40.0 * u;
        let y0 = cy + pen.rng.uniform() * 20.0 * u;
        let y1 = (y0 + (8.0 + 14.0 * pen.rng.uniform()) * u).min(at.far_top);
        pen.stroke([x, y0], [x - 2.0 * u, y1], 0.35 * k, SCRATCH);
    }
}

/// While the dark water is on its way, the upstream edge of the river darkens in pen hatching, thicker as
/// it comes: something is coming down the river.
pub fn coming(pen: &mut Pen, at: &Layout, river: &River) {
    let c = river.coming();
    if c <= 0.0 {
        return;
    }
    let k = at.k;
    let n = (4.0 + 22.0 * c * c) as usize;
    let reach = 0.02 + 0.07 * c;
    for _ in 0..n {
        let v = pen.rng.uniform();
        let x = pen.rng.uniform() * reach;
        let p = at.on_river(x, v);
        let l = 9.0 * at.unit() / 390.0 * at.scale(v);
        pen.stroke(
            [p[0] - l, p[1]],
            [p[0] + l, p[1] - 0.5 * l],
            (0.5 + 0.5 * c) * k,
            [0.06, 0.08, 0.10],
        );
    }
}

/// The first moments after the toy opens: a gust comes down the river from upstream, its cat's-paws
/// roughening the water in short dark strokes as it passes, and lifts dust off the near bank.
pub fn gust(pen: &mut Pen, at: &Layout, t: f64) {
    let t = t as f32;
    if t > 2.8 {
        return;
    }
    let k = at.k;
    let u = at.unit() / 390.0;
    let front = -0.1 + t * 0.5;
    for i in 0..34 {
        let fi = i as f32;
        let v = 0.08 + 0.88 * (fi * 0.618).fract();
        let x = front - (fi * 0.377).fract() * 0.3;
        if !(0.0..1.0).contains(&x) {
            continue;
        }
        let p = at.on_river(x, v);
        let sc = at.scale(v);
        let l = (5.0 + 6.0 * (fi * 0.83).fract()) * u * sc;
        pen.stroke(
            [p[0] - l, p[1]],
            [p[0] + l, p[1] - 0.3 * l],
            (0.35 + 0.35 * sc) * k,
            [0.18, 0.25, 0.23],
        );
    }
    for i in 0..10 {
        let fi = i as f32;
        let x = (front - (fi * 0.29).fract() * 0.25) * at.w;
        let y = at.near_shore + (at.h - at.near_shore) * (0.15 + 0.6 * (fi * 0.71).fract());
        let l = (14.0 + 10.0 * (fi * 0.37).fract()) * u;
        pen.stroke(
            [x - l, y],
            [x + l, y - 3.0 * u],
            0.6 * k,
            [0.95, 0.85, 0.66],
        );
    }
}
