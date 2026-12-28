//! The water on the table: the pond as a sheet of glass with water on it, its surface's ripples bending
//! the lamp's light into a moving net; the ice as frosted glass slid in from the banks; the stream below
//! the dam; the beavers swimming, cut out of card and held just over the water.

use crate::beaver::{Doing, LODGE_Z};
use crate::fx::Fx;
use crate::go::{End, Go};
use crate::rng::Rng;
use crate::table::Table;

/// The pond's surface from the dam to its far bank, its edges, the net of light on it, the inflow.
pub fn pond(t: &mut Table, go: &Go, clock: f64) {
    let l = go.stream.level;
    if l < 0.03 {
        return;
    }
    let half = go.half();
    let far = go.far();
    let n = 9;
    let mut top = [[0.0f32; 2]; 9];
    let mut bottom = [[0.0f32; 2]; 9];
    for i in 0..n {
        let u = i as f64 / (n - 1) as f64 * 2.0 - 1.0;
        top[i] = t.at(u * go.half_at(far), l, far);
        bottom[i] = t.at(u * half, l, 0.0);
    }
    t.band(&top, &bottom, 1.0, 0.2, false);
    // the net of light: the surface's wavelets each bending the lamp's light into a short bright curve,
    // drifting with the current toward the dam
    net(t, go, l, (0.1, far), clock, 0.08, go.seed);
    // the stream coming in at the far end: churning brighter in a spate
    let spate = (go.stream.inflow / go.stream.base.max(1e-6) - 1.0).max(0.0) as f32;
    let m = t.v.m(far) as f32;
    let mut g = Rng::new((clock * 12.0) as u64);
    for _ in 0..(4.0 + 10.0 * spate.min(3.0)) as usize {
        let x = 0.35 * g.signed();
        let z = far - 0.6 * g.unit();
        let p = t.at(x, l, z);
        let len = m * (0.1 + 0.2 * g.unit() as f32) * (1.0 + spate);
        t.glow(
            p,
            [p[0] + len, p[1] + len * 0.1],
            0.8 * t.ppp,
            1.0,
            0.3 + 0.2 * spate.min(2.0),
        );
    }
}

/// The water's net of light between depths `zs` (m) at height `y`: short bright curves where the
/// wavelets gather the light, each drifting at `drift` m/s (negative: toward you) and turning as it goes.
fn net(t: &mut Table, go: &Go, y: f64, zs: (f64, f64), clock: f64, drift: f64, seed: u64) {
    let mut g = Rng::new(seed);
    let span = zs.1 - zs.0;
    for _ in 0..56 {
        let u0 = g.unit();
        let z = zs.0 + span * (u0 - drift * clock / span).rem_euclid(1.0);
        let half = if z >= 0.0 {
            go.half_at(z)
        } else {
            0.9 + 0.3 * (-z)
        };
        let x = half * 0.92 * g.signed();
        let ph = g.unit() * 6.3 + clock * (0.8 + g.unit());
        let len = 0.12 + 0.12 * g.unit();
        let ang = ph.sin() * 1.2;
        let mut prev = t.at(x, y, z);
        for s in 1..=3 {
            let v = s as f64 / 3.0;
            let a = ang + v * 1.4 * (ph * 0.7).cos();
            let p = t.at(
                x + len * v * a.cos(),
                y,
                (z + len * v * a.sin() * 0.6).max(zs.0),
            );
            t.glow(prev, p, 0.8 * t.ppp, 1.0, 0.22);
            prev = p;
        }
    }
}

/// The ice: frosted glass slid in from both banks over the pond, its edge feathered with crystals.
pub fn ice(t: &mut Table, go: &Go) {
    let ice = go.ice;
    if ice <= 0.001 || go.stream.level < 0.03 {
        return;
    }
    let l = go.stream.level;
    let half = go.half();
    let far = go.far();
    let mut g = Rng::new(go.seed ^ 0x1CE);
    let hf = go.half_at(far);
    for side in [-1.0, 1.0] {
        let n = 6;
        let mut top = [[0.0f32; 2]; 6];
        let mut bottom = [[0.0f32; 2]; 6];
        for i in 0..n {
            let u = i as f64 / (n - 1) as f64 * ice;
            top[i] = t.at(side * hf * (1.0 - u), l + 0.01, far);
            bottom[i] = t.at(side * half * (1.0 - u), l + 0.01, 0.0);
        }
        // frosted glass: it scatters the lamp's light, so it lies milky over the darker water
        t.band(&top, &bottom, 1.2, 0.1, false);
        t.band(&top, &bottom, 1.2, 0.3, true);
        // frost ferns grown across it, as crystals on frosted glass catch the lamp
        let ferns = (26.0 * ice).ceil() as usize;
        for _ in 0..ferns {
            let z = far * g.unit().powf(0.8);
            let u = g.unit() * ice;
            let x = side * go.half_at(z) * (1.0 - u);
            let a = t.at(x, l, z);
            let len = t.v.m(z) as f32 * (0.15 + 0.25 * g.unit() as f32);
            let ang = (g.signed() * 1.4) as f32;
            let d = [ang.cos() * len, ang.sin() * len * 0.35];
            let b = [a[0] + d[0], a[1] + d[1]];
            t.glow(a, b, 0.5 * t.ppp, 1.0, 0.5);
            for k in 1..4 {
                let v = k as f32 / 4.0;
                let p = [a[0] + d[0] * v, a[1] + d[1] * v];
                let q = [p[0] - d[1] * 0.4 + d[0] * 0.15, p[1] + d[0] * 0.14];
                t.glow(p, q, 0.45 * t.ppp, 1.0, 0.4);
            }
        }
        // the growing edge: needles of ice reaching out over the open water
        if ice < 0.999 {
            for k in 0..10 {
                let z = far * (k as f64 + g.unit()) / 10.0;
                let x = side * go.half_at(z) * (1.0 - ice);
                let a = t.at(x, l, z);
                let reach = t.v.m(z) as f32
                    * (0.04 + 0.2 * (g.unit() as f32).powi(2))
                    * (ice * 6.0).min(1.0) as f32;
                let ang = (g.signed() * 0.9) as f32;
                let b = [
                    a[0] - side as f32 * reach * ang.cos(),
                    a[1] + reach * ang.sin() * 0.4,
                ];
                t.glow(a, b, 0.6 * t.ppp, 1.0, 0.45);
                // a needle branches
                let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                t.glow(
                    mid,
                    [mid[0] - side as f32 * reach * 0.3, mid[1] - reach * 0.12],
                    0.5 * t.ppp,
                    1.0,
                    0.35,
                );
            }
            let a = t.at(side * half * (1.0 - ice), l, 0.0);
            let b = t.at(side * hf * (1.0 - ice), l, far);
            t.glow(a, b, 0.7 * t.ppp, 1.0, 0.25);
        }
    }
}

/// The stream below the dam, running out toward you, and its net of light running with it.
pub fn tail(t: &mut Table, go: &Go, clock: f64) {
    let y = go.stream.tail;
    let n = 6;
    let mut top = [[0.0f32; 2]; 6];
    let mut bottom = [[0.0f32; 2]; 6];
    let width = |z: f64| 0.9 + 0.3 * (-z).max(0.0);
    for i in 0..n {
        let u = i as f64 / (n - 1) as f64 * 2.0 - 1.0;
        top[i] = t.at(u * width(0.0), y, 0.0);
        bottom[i] = t.at(u * width(-1.8), y, -1.8);
    }
    t.band(&top, &bottom, 1.0, 0.16, false);
    let speed = 0.25 + 18.0 * go.stream.out.min(0.1);
    net(t, go, y, (-1.8, 0.0), clock, -speed, 77);
}

/// The beavers: a head and back above the water and a wake behind, or a soft shape under it; at the end of
/// a lost go, sitting on the lodge.
pub fn beavers(t: &mut Table, go: &Go, fx: &Fx, clock: f64) {
    let l = go.stream.level;
    let dry = matches!(go.end, Some((End::Froze | End::Broke | End::Passed, _)));
    for (i, b) in go.colony.b.iter().enumerate() {
        if on_dam(b).is_some() {
            continue;
        }
        let m = t.v.m(b.z) as f32;
        let sit = dry && matches!(b.doing, Doing::Still) && (b.z - LODGE_Z).abs() < 0.3;
        let y = if sit { 1.55 + 0.05 * i as f64 } else { l };
        let at = t.at(b.x * if sit { 0.8 } else { 1.0 }, y, b.z);
        let under = if sit { 0.0 } else { b.under as f32 };
        let dark = 0.95 * (1.0 - 0.72 * under);
        let lift = 3.0 + 6.0 * under;
        let dir = [b.heading.sin() as f32, -(b.heading.cos() as f32) * 0.35];
        let body = m * 0.46;
        let back = [at[0] - dir[0] * body, at[1] - dir[1] * body];
        let head = [at[0] + dir[0] * body * 0.8, at[1] + dir[1] * body * 0.8];
        if sit {
            // hunched on the dome, still
            t.blot([at[0], at[1] - m * 0.06], m * 0.17, 3.0, 0.96);
            t.blot([at[0] + m * 0.14, at[1] - m * 0.2], m * 0.09, 3.0, 0.96);
            continue;
        }
        // the flat tail trailing just under the surface, then the back, the head
        let tail = [back[0] - dir[0] * m * 0.3, back[1] - dir[1] * m * 0.3];
        t.shade(back, tail, m * 0.07, lift + 2.0, dark * 0.7);
        t.shade(back, at, m * 0.17, lift, dark);
        t.blot(head, m * 0.11, lift, dark);
        // the ears and nose just out of the water
        t.blot(
            [head[0] - m * 0.05, head[1] - m * 0.08],
            m * 0.028,
            lift,
            dark,
        );
        t.blot(
            [head[0] + m * 0.05, head[1] - m * 0.08],
            m * 0.028,
            lift,
            dark,
        );
        if b.carrying && under < 0.5 {
            let s = [head[0] - m * 0.42, head[1] + m * 0.02];
            let e = [head[0] + m * 0.42, head[1] - m * 0.05];
            crate::table::twig(t, s, e, m * 0.02, 3.0, 77 + i as u64);
        }
        // its wake: two lines of light opening behind it
        if under < 0.3 && b.since > 0.2 {
            for s in [-1.0f32, 1.0] {
                let n = [-dir[1], dir[0]];
                let w = [
                    back[0] - dir[0] * m * 0.6 + n[0] * s * m * 0.35,
                    back[1] - dir[1] * m * 0.6 + n[1] * s * m * 0.1,
                ];
                t.glow(head, w, 0.8 * t.ppp, 1.0, 0.45);
            }
        }
        // bubbles over a diver
        if under > 0.5 {
            let ph = (clock * 3.0 + i as f64).fract() as f32;
            t.glow_ring(
                at,
                m * 0.03 * (1.0 + ph * 2.0),
                0.7 * t.ppp,
                0.5 * (1.0 - ph),
            );
        }
    }
    for r in &fx.ripples {
        ring(t, r.x, l, r.z, r.age * 0.55, r.k * (1.0 - r.age / 2.4));
    }
}

/// The column a beaver is up on the dam at, if it is: working, or come close with its stick.
fn on_dam(b: &crate::beaver::Beaver) -> Option<usize> {
    match b.doing {
        Doing::Work { c, .. } => Some(c),
        Doing::Carry { c, .. } if b.z < 0.9 => Some(c),
        _ => None,
    }
}

/// The beavers up on the dam: a cut-out sitting on the crest, its flat tail down the face, its head and
/// the stick down toward the place it is working; patting, the head bobs.
pub fn climbers(t: &mut Table, go: &Go, clock: f64) {
    let s = &go.stream;
    for (i, b) in go.colony.b.iter().enumerate() {
        let Some(c) = on_dam(b) else { continue };
        let crest = s.crest(c);
        let row = match b.doing {
            Doing::Work { r, .. } | Doing::Carry { r, .. } => r,
            _ => 0,
        };
        let m = t.v.m(0.05) as f32;
        let k = crate::view::VEX as f32 * 0.7;
        let seat = t.at(b.x, crest, 0.08);
        let face = if b.x < s.x_mid(c) { 1.0f32 } else { -1.0 };
        let bob = if matches!(b.doing, Doing::Work { .. }) {
            ((clock * 7.0 + i as f64).sin() * 0.5 + 0.5) as f32
        } else {
            0.0
        };
        // the body hunched on the crest
        let back = [seat[0] - face * m * 0.12, seat[1] - m * 0.16 * k];
        let front = [seat[0] + face * m * 0.12, seat[1] - m * 0.1 * k];
        t.shade(back, front, m * 0.12 * k, 2.0, 0.97);
        // the head down toward its work, bobbing as it pats
        let head = [
            seat[0] + face * m * 0.3,
            seat[1] - m * (0.04 + 0.05 * bob) * k,
        ];
        t.shade(front, head, m * 0.07 * k, 2.0, 0.97);
        t.blot(
            [head[0] - face * m * 0.04, head[1] - m * 0.07 * k],
            m * 0.025,
            2.0,
            0.97,
        );
        // the tail, a paddle laid down the face
        let tail = [back[0] - face * m * 0.08, seat[1] + m * 0.22 * k];
        t.shade([back[0], seat[1]], tail, m * 0.06 * k, 2.0, 0.95);
        // what it carries, reaching down to the cell it works
        if b.carrying || matches!(b.doing, Doing::Work { .. }) {
            let to = t.at(s.x_mid(c), (row as f64 + 0.5) * crate::sim::ROW_H, -0.02);
            let reach = [
                head[0] + (to[0] - head[0]) * 0.35,
                head[1] + (to[1] - head[1]) * 0.35,
            ];
            crate::table::twig(t, head, reach, m * 0.016, 1.0, 300 + i as u64);
        }
    }
}

/// A ring on the water (a circle in the pond's plane, so an ellipse on the screen).
pub fn ring(t: &mut Table, x: f64, y: f64, z: f64, radius: f64, k: f64) {
    if k <= 0.0 || radius <= 0.0 {
        return;
    }
    let segs = 14;
    let mut prev = t.at(x + radius, y, z);
    for s in 1..=segs {
        let a = s as f64 / segs as f64 * std::f64::consts::TAU;
        let p = t.at(x + radius * a.cos(), y, (z + radius * a.sin()).max(0.02));
        t.glow(prev, p, 0.8 * t.ppp, 1.0, (0.55 * k) as f32);
        prev = p;
    }
}
