//! The water on the table: the pond as a sheet of glass with water on it, its surface's ripples bending
//! the lamp's light into a moving net; the ice as frosted glass slid in from the banks; the stream below
//! the dam; the beavers swimming, cut out of card and held just over the water.

use crate::beaver::{Doing, LODGE_Z};
use crate::fx::Fx;
use crate::go::{End, Go};
use crate::rng::Rng;
use crate::table::Table;

/// The pond's surface from the dam to its far bank, its edges, the net of light on it, the inflow. The
/// water lies on the glass a little darker than the paper, so the ice, which is brighter, can be told
/// from it, and the net of light on it moves.
pub fn pond(t: &mut Table, go: &Go, clock: f64) {
    let l = go.stream.level;
    if l < 0.03 {
        return;
    }
    let far = go.far();
    // the open water between the ice's two edges, laid row by row so its edges can be uneven
    slices(t, go, |t, sl| {
        let l = ice_edge(go, -1.0, sl.z);
        let r = ice_edge(go, 1.0, sl.z);
        if l + r > 0.005 {
            let a = t.at(-l, sl.y, sl.z);
            let b = t.at(r, sl.y, sl.z);
            t.fill(a, b, sl.row, 1.0, tone(0.46, sl.thin) * sl.fade);
        }
    });
    // the net of light: the surface's wavelets each bending the lamp's light into a short bright curve,
    // drifting with the current toward the dam
    net(t, go, None, (0.1, far), clock, 0.08, go.seed);
    // the stream coming in at the far end: churning brighter in a spate
    let spate = (go.stream.inflow / go.stream.base.max(1e-6) - 1.0).max(0.0) as f32;
    let m = t.v.m(far) as f32;
    let mut g = Rng::new((clock * 12.0) as u64);
    for _ in 0..(4.0 + 10.0 * spate.min(3.0)) as usize {
        let x = 0.35 * g.signed();
        let z = far - 0.6 * g.unit();
        let p = t.at(x, go.surf(z), z);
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

/// One row of the pond's surface as laid: its depth (m), its height as drawn (m), its height on the
/// screen (px), how much it fades out toward the far shallows, and its share of a 4-point row (so that a
/// tone laid in thinner rows comes out the same).
#[derive(Clone, Copy)]
struct Slice {
    z: f64,
    y: f64,
    row: f32,
    fade: f32,
    thin: f32,
}

/// The darkness of one row laid `thin` of a 4-point row tall, so the rows together lay `dark`.
fn tone(dark: f32, thin: f32) -> f32 {
    1.0 - (1.0 - dark.clamp(0.0, 0.999)).powf(thin)
}

/// Lays the pond's surface row by row up the screen, from the dam to its far shallows, each row at one
/// depth (so straight on the screen), thin enough that an uneven edge shows no steps.
fn slices(t: &mut Table, go: &Go, mut f: impl FnMut(&mut Table, Slice)) {
    let far = go.far();
    const N: usize = 96;
    let mut ys = [0.0f32; N + 1];
    for (i, y) in ys.iter_mut().enumerate() {
        let z = far * i as f64 / N as f64;
        *y = t.at(0.0, go.surf(z), z)[1];
    }
    let (near, back) = (ys[0], ys[N]);
    let tall = near - back;
    if tall <= 1.0 {
        return;
    }
    let step = 2.5 * t.ppp;
    let rows = (tall / step).ceil() as usize;
    let row = tall / rows as f32;
    // what lies lower on the screen than the dam's crest is behind the dam, hidden by it
    let dam = behind_dam(t, go);
    let mut i = 0;
    for j in 0..rows {
        let want = near - (j as f32 + 0.5) * row;
        if want > dam {
            continue;
        }
        while i + 1 < N && ys[i + 1] > want {
            i += 1;
        }
        let span = (ys[i] - ys[i + 1]).max(1e-3);
        let u = ((ys[i] - want) / span).clamp(0.0, 1.0) as f64;
        let z = far * (i as f64 + u) / N as f64;
        // the far end shoals out into the reeds' shadow, not a cut edge
        let fade = ((far - z) / (0.16 * far)).clamp(0.0, 1.0) as f32;
        let fade = fade * fade * (3.0 - 2.0 * fade);
        f(
            t,
            Slice {
                z,
                y: go.surf(z),
                row,
                fade,
                thin: row / (4.0 * t.ppp),
            },
        );
    }
}

/// How far in from a bank the ice has reached on side `side` (±1) at depth `z`, as its share of the
/// pond's half width: uneven, since the sheet grows faster in the lee of the reeds and along the shallows,
/// but nowhere at the start and everywhere at the close.
fn ice_reach(go: &Go, side: f64, z: f64) -> f64 {
    let i = go.ice;
    if i <= 0.0 || i >= 1.0 {
        return i.clamp(0.0, 1.0);
    }
    let s = (go.seed % 997) as f64 * 0.37 + if side > 0.0 { 0.0 } else { 11.0 };
    let j = 0.6 * (z * 1.7 + s).sin()
        + 0.3 * (z * 4.1 + 1.7 * s).sin()
        + 0.1 * (z * 9.3 + 0.3 * s).sin();
    let a = 0.22 * (4.0 * i * (1.0 - i)).min(1.0);
    (i + a * j).clamp(0.0, 1.0)
}

/// The ice's edge at depth `z` on side `side`: its distance from the pond's middle (m).
fn ice_edge(go: &Go, side: f64, z: f64) -> f64 {
    go.half_at(z) * (1.0 - ice_reach(go, side, z))
}

/// The water's net of light between depths `zs` (m) at height `y`: short bright curves where the
/// wavelets gather the light, each drifting at `drift` m/s (negative: toward you) and turning as it goes;
/// at height `y`, or on the pond's surface (None). Where the ice has come in, none.
fn net(t: &mut Table, go: &Go, y: Option<f64>, zs: (f64, f64), clock: f64, drift: f64, seed: u64) {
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
        if y.is_none() && x.abs() > ice_edge(go, x.signum(), z) {
            continue;
        }
        let y = y.unwrap_or_else(|| go.surf(z));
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

/// The ice: frosted glass slid in from both banks over the pond. It is grey on the paper, a little
/// lighter than the open water and darker than the bare paper: frost scatters as much of the lamp's
/// light as it lets through. Mottled where it is thicker, fern frost grown across it, glints of
/// crystals, and its edge uneven and feathered with needles reaching out over the open water.
pub fn ice(t: &mut Table, go: &Go) {
    let ice = go.ice;
    if ice <= 0.001 || go.stream.level < 0.03 {
        return;
    }
    slices(t, go, |t, sl| {
        for side in [-1.0, 1.0] {
            let (h, e) = (go.half_at(sl.z), ice_edge(go, side, sl.z));
            if h - e < 0.005 {
                continue;
            }
            let a = t.at(side * h, sl.y, sl.z);
            let b = t.at(side * e, sl.y, sl.z);
            t.fill(a, b, sl.row, 1.2, tone(0.12, sl.thin) * sl.fade);
            // the frost scatters a little of the lamp's light back up through the paper
            t.p.glow(
                a,
                b,
                sl.row * 0.25,
                sl.row * 0.8,
                [1.0, 1.0, 1.0, 0.09 * sl.thin * sl.fade],
            );
        }
    });
    let mut g = Rng::new(go.seed ^ 0x1CE);
    for side in [-1.0, 1.0] {
        frost(t, go, side, &mut g);
        if ice < 0.999 {
            feather(t, go, side, &mut g);
        }
    }
}

/// The screen's height (px) of the dam's highest crest: what of the ice lies lower on the screen is behind
/// the dam, so its marks are not laid there (the dam's sticks would show them through).
fn behind_dam(t: &Table, go: &Go) -> f32 {
    let s = &go.stream;
    let top = (0..s.cols).map(|c| s.crest(c)).fold(0.0, f64::max);
    t.at(0.0, top, 0.0)[1]
}

/// How the pond fades out into its far shallows at depth `z` (1: not at all).
fn shoal(far: f64, z: f64) -> f32 {
    ((far - z) / (0.16 * far)).clamp(0.0, 1.0) as f32
}

/// The frost's own marks on one sheet, each fixed where it grew: drawn once the sheet has reached it.
fn frost(t: &mut Table, go: &Go, side: f64, g: &mut Rng) {
    let far = go.far();
    let fade = |z: f64| shoal(far, z);
    let dam = behind_dam(t, go);
    for k in 0..120 {
        let z = far * g.unit().powf(0.8);
        let v = g.unit();
        let (len_u, ang_u, kind) = (g.unit() as f32, g.signed() as f32, k % 3);
        if v > ice_reach(go, side, z) {
            continue;
        }
        let x = side * go.half_at(z) * (1.0 - v);
        let a = t.at(x, go.surf(z), z);
        let m = t.v.m(z) as f32;
        let f = fade(z);
        if a[1] > dam {
            continue;
        }
        match kind {
            // thicker patches: a little darker, flat in the pond's plane
            0 => {
                let r = m * (0.12 + 0.3 * len_u);
                t.shade([a[0] - r, a[1]], [a[0] + r, a[1]], r * 0.3, 1.6, 0.1 * f);
            }
            // fern frost: a stem and its fronds, fine dark hairlines
            1 => {
                let len = m * (0.12 + 0.22 * len_u);
                let ang = ang_u * 1.4;
                let d = [ang.cos() * len, ang.sin() * len * 0.35];
                t.shade(a, [a[0] + d[0], a[1] + d[1]], 0.45 * t.ppp, 0.6, 0.38 * f);
                for s in 1..4 {
                    let u = s as f32 / 4.0;
                    let p = [a[0] + d[0] * u, a[1] + d[1] * u];
                    for w in [-1.0f32, 1.0] {
                        let q = [
                            p[0] + d[0] * 0.25 - w * d[1] * 0.5,
                            p[1] + d[1] * 0.25 + w * d[0] * 0.12,
                        ];
                        t.shade(p, q, 0.35 * t.ppp, 0.6, 0.28 * f);
                    }
                }
            }
            // a crystal catching the lamp: a glint, never white
            _ => t.glow(a, a, (0.6 + len_u) * t.ppp, 0.5, 0.3 * f),
        }
    }
}

/// One sheet's edge: uneven, dark where the glass's edge bends the light away, and feathered with
/// needles of ice reaching out over the open water.
fn feather(t: &mut Table, go: &Go, side: f64, g: &mut Rng) {
    let (far, ice) = (go.far(), go.ice);
    let fade = |z: f64| shoal(far, z);
    let dam = behind_dam(t, go);
    // the edge: uneven, a dark line where the sheet's edge bends the light away
    let n = 48;
    let edge = |t: &Table, k: usize| {
        let z = far * k as f64 / n as f64;
        (t.at(side * ice_edge(go, side, z), go.surf(z), z), fade(z))
    };
    let mut prev = edge(t, 0);
    for k in 1..=n {
        let p = edge(t, k);
        if p.0[1] < dam {
            t.shade(prev.0, p.0, 0.9 * t.ppp, 0.4, 0.55 * p.1);
        }
        prev = p;
    }
    // and feathered: needles of ice reaching out over the open water, each branching as frost does
    let grow = (ice * 6.0).min(1.0) as f32;
    for _ in 0..40 {
        let z = far * g.unit();
        let (r_u, ang_u) = (g.unit() as f32, g.signed() as f32);
        let a = t.at(side * ice_edge(go, side, z), go.surf(z), z);
        let f = fade(z);
        if a[1] > dam {
            continue;
        }
        let reach = t.v.m(z) as f32 * (0.05 + 0.22 * r_u * r_u) * grow;
        let ang = ang_u * 0.9;
        let d = [-(side as f32) * reach * ang.cos(), reach * ang.sin() * 0.4];
        t.shade(a, [a[0] + d[0], a[1] + d[1]], 0.5 * t.ppp, 0.5, 0.5 * f);
        for s in 1..3 {
            let u = s as f32 / 3.0;
            let p = [a[0] + d[0] * u, a[1] + d[1] * u];
            for w in [-1.0f32, 1.0] {
                let q = [
                    p[0] + d[0] * 0.3 - w * d[1] * 0.9,
                    p[1] + d[1] * 0.3 + w * d[0] * 0.25,
                ];
                t.shade(p, q, 0.4 * t.ppp, 0.5, 0.4 * f);
            }
        }
    }
}

/// The ice shut over a dry door: the seam where the two sheets met flashing white, then cracks running
/// out from it as the sheet settles.
pub fn seam(t: &mut Table, go: &Go) {
    let Some((End::Froze, at)) = go.end else {
        return;
    };
    let since = (go.t - at) as f32;
    let far = go.far();
    let k = 0.35 + 1.2 * (1.0 - since / 1.2).max(0.0);
    let zs = [0.0, LODGE_Z.min(far) * 0.5, LODGE_Z.min(far), far];
    for w in zs.windows(2) {
        let a = t.at(0.0, go.surf(w[0]), w[0]);
        let b = t.at(0.0, go.surf(w[1]), w[1]);
        t.glow(a, b, 1.6 * t.ppp, 0.6, k);
    }
    let mut g = Rng::new(go.seed ^ 0xC2AC);
    let grow = (since / 1.5).min(1.0);
    for _ in 0..12 {
        let z = far * g.unit();
        let mut p = t.at(0.0, go.surf(z), z);
        let m = t.v.m(z) as f32;
        let mut ang = (g.signed() * 0.5) as f32
            + if g.unit() < 0.5 {
                0.0
            } else {
                std::f32::consts::PI
            };
        for _ in 0..4 {
            let len = m * 0.25 * grow;
            let q = [p[0] + ang.cos() * len, p[1] + ang.sin() * len * 0.3];
            t.shade(p, q, 0.6 * t.ppp, 0.4, 0.6);
            p = q;
            ang += (g.signed() * 0.6) as f32;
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
    net(t, go, Some(y), (-1.8, 0.0), clock, -speed, 77);
}

/// The beavers: a head and back above the water and a wake behind, or a soft shape under it; at the end of
/// a lost go, sitting on the lodge.
pub fn beavers(t: &mut Table, go: &Go, fx: &Fx, clock: f64) {
    let dry = matches!(go.end, Some((End::Froze | End::Broke | End::Passed, _)));
    for (i, b) in go.colony.b.iter().enumerate() {
        if on_dam(b).is_some() {
            continue;
        }
        // cut out a little larger than life, so they can be followed at a phone's size
        let m = t.v.m(b.z) as f32 * 1.5;
        let sit = dry && matches!(b.doing, Doing::Still) && (b.z - LODGE_Z).abs() < 0.3;
        let y = if sit {
            Go::lifted(1.14 + 0.03 * i as f64, b.z)
        } else {
            go.surf(b.z)
        };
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
        ring(
            t,
            r.x,
            go.surf(r.z),
            r.z,
            r.age * 0.55,
            r.k * (1.0 - r.age / 2.4),
        );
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
        // (kept on its own side of the dam: on the pond, or on the stream below)
        let zz = z + radius * a.sin();
        let zz = if z >= 0.0 {
            zz.max(0.02)
        } else {
            zz.min(-0.02)
        };
        let p = t.at(x + radius * a.cos(), y, zz);
        t.glow(prev, p, 0.8 * t.ppp, 1.0, (0.55 * k) as f32);
        prev = p;
    }
}
