//! The cels of one drawing, laid over the board in their levels: the swifts on the rock behind the water,
//! the falling water, the spray and foam, the swifts on the wing, then the overlay. Every colour comes
//! from a numbered pot (`POTS`), as *Piconzé*'s colours were mapped to numbers; the figures are traced in
//! ink and painted flat, the water painted without a line, as effects were.
//!
//! The water is a cycle: six drawings that repeat, each strand's breaks moving one sixth of their
//! spacing down a drawing, as an effects animator's waterfall cycle does; how thick a strand is, and how
//! often it breaks, is the column's water now.

use crate::board::View;
use crate::falls::{col_x, Act, Falls, Swift, GAP, NC};
use crate::stand::{bar, ellipse, hash, Kind, Look, Stand};

/// The numbered pots: 1 ink, 2 swift's body, 3 swift's head, 4 water cream, 5 water tan, 6 water's
/// shadow, 7 white, 8 spray, 9 the brink's brown, 10 the cel's own tint, 11 the pale line.
pub const POTS: [[f32; 4]; 11] = [
    [0.09, 0.07, 0.06, 1.0],
    [0.27, 0.2, 0.16, 1.0],
    [0.55, 0.5, 0.45, 1.0],
    [0.94, 0.91, 0.83, 1.0],
    [0.8, 0.7, 0.55, 1.0],
    [0.62, 0.66, 0.68, 1.0],
    [1.0, 0.99, 0.96, 1.0],
    [0.97, 0.97, 0.95, 0.92],
    [0.56, 0.45, 0.3, 1.0],
    [0.55, 0.6, 0.62, 0.025],
    [0.78, 0.7, 0.55, 1.0],
];

fn pot(n: usize) -> [f32; 4] {
    POTS[(n.clamp(1, POTS.len())) - 1]
}

/// Drawings in the water's cycle.
pub const CYCLE: i64 = 6;

/// The size a swift is drawn at, in pixels, for its depth.
pub fn swift_len(v: &View, depth: f32) -> f32 {
    0.042 * v.s * depth
}

/// A swift on the wing (or diving, leaving, tumbling).
pub fn flying(st: &mut Stand, v: &View, s: &Swift) {
    let l = swift_len(v, s.depth);
    let p = v.px(s.p);
    let mut ang = s.v[1].atan2(s.v[0]);
    if !ang.is_finite() {
        ang = 0.0;
    }
    if s.act == Act::Tumble {
        ang += s.age * 14.0;
    }
    // four drawings of the wingbeat, the swift's quick flicker; a glide now and then
    let beat = ((s.wing * 4.0).floor() as i64).rem_euclid(4) as usize;
    let gliding = hash(s.seed, (s.wing * 0.5).floor()) < 0.3 && s.act == Act::Fly;
    let span = if gliding {
        1.0
    } else {
        [1.0, 0.62, 0.28, 0.66][beat]
    };
    let (sn, cs) = ang.sin_cos();
    let at = |x: f32, y: f32| [p[0] + (x * cs - y * sn) * l, p[1] + (x * sn + y * cs) * l];
    let mut parts: [Vec<[f32; 2]>; 4] = Default::default();
    for (n, side) in [1.0f32, -1.0].iter().enumerate() {
        let sp = span;
        let wing = [
            (0.06, 0.02),
            (0.08, 0.18 * sp),
            (0.02, 0.36 * sp),
            (-0.1, 0.5 * sp),
            (-0.24, 0.58 * sp),
            (-0.15, 0.44 * sp),
            (-0.09, 0.26 * sp),
            (-0.07, 0.03),
        ];
        parts[n] = wing.iter().map(|&(x, y)| at(x, y * side)).collect();
    }
    parts[2] = ellipse(at(0.0, 0.0), [0.21 * l, 0.075 * l], 14, ang);
    parts[3] = vec![
        at(-0.15, 0.05),
        at(-0.29, 0.06),
        at(-0.29, -0.06),
        at(-0.15, -0.05),
    ];
    let head = ellipse(at(0.17, 0.0), [0.07 * l, 0.06 * l], 10, ang);
    let ink = (0.055 * l).max(0.9 * v.k);
    for part in &parts {
        st.ink(part, ink, pot(1));
    }
    st.ink(&head, ink, pot(1));
    for part in &parts {
        st.fill(part, Look::paint(pot(2)));
    }
    st.fill(&head, Look::paint(pot(3)));
}

/// A swift clinging to the wet rock: upright, wings folded long past its tail.
pub fn clinging(st: &mut Stand, v: &View, s: &Swift) {
    let l = swift_len(v, s.depth);
    let p = v.px(s.p);
    let lean = (hash(s.seed, 3.0) - 0.5) * 0.4;
    let (sn, cs) = lean.sin_cos();
    let at = |x: f32, y: f32| {
        [
            p[0] + x * l * cs - y * l * sn,
            p[1] + x * l * sn + y * l * cs,
        ]
    };
    let body = ellipse(at(0.0, 0.0), [0.08 * l, 0.2 * l], 12, lean);
    let head = ellipse(at(0.0, -0.2), [0.065 * l, 0.06 * l], 10, lean);
    let wing_l = vec![
        at(-0.07, -0.12),
        at(-0.02, -0.14),
        at(0.05, 0.3),
        at(0.02, 0.36),
    ];
    let wing_r = vec![
        at(0.07, -0.12),
        at(0.02, -0.14),
        at(-0.05, 0.3),
        at(-0.02, 0.36),
    ];
    // on the dark wet rock the figure is traced in a pale line (a coloured line, as ink-and-paint did
    // for a dark figure on a dark ground)
    let ink = (0.07 * l).max(1.1 * v.k);
    for part in [&wing_l, &wing_r, &body, &head] {
        st.ink(part, ink, pot(11));
    }
    for part in [&body, &wing_l, &wing_r] {
        st.fill(part, Look::paint(pot(2)));
    }
    st.fill(&head, Look::paint(pot(3)));
}

/// A cel level's own faint tint over everything under it.
pub fn cel_tint(st: &mut Stand, v: &View) {
    let o = [[0.0, 0.0], [v.w, 0.0], [v.w, v.h], [0.0, v.h]];
    st.fill(&o, Look::paint(pot(10)));
}

/// The falling water, drawing `d` of its cycle.
pub fn water(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    let base = f.base * v.w;
    let cw = v.w / NC as f32;
    let phase = d.rem_euclid(CYCLE) as f32 / CYCLE as f32;
    for i in 0..NC {
        let q = f.q[i];
        if q < GAP * 0.5 {
            continue;
        }
        let fi = i as f32;
        let cx = col_x(i) * v.w;
        let lip = f.lip_at(col_x(i)) * v.w;
        let fall = base - lip;
        let c = (q / 1.1).clamp(0.0, 1.0);
        let flood = (q - 1.0).max(0.0);
        // heavy water is one sheet: its body painted whole, the strands over it
        if q > 0.95 {
            let body = bar(
                [cx, lip],
                [cx, base + 0.01 * v.s],
                cw * 1.2,
                cw * (1.3 + 0.3 * flood),
            );
            let mut col = pot(5);
            col[3] = ((q - 0.95) / 0.3).clamp(0.0, 1.0);
            st.fill(&body, Look::paint(col));
        }
        // the brink: the water's smooth brown back curving over the lip
        let brink = bar(
            [cx, lip - 0.012 * v.s],
            [cx, lip + 0.018 * v.s],
            cw * 1.25,
            cw * 1.3,
        );
        st.fill(&brink, Look::paint(pot(9)));
        for k in 0..3 {
            let fk = k as f32 + fi * 3.0;
            let x = cx + (hash(fk, 1.0) - 0.5) * cw * 1.1;
            let period = fall * (0.5 + 0.35 * hash(fk, 2.0));
            let length = period * (0.3 + 0.75 * c).min(1.02);
            let off = hash(fk, 3.0) * period;
            let colour = match (hash(fk, 4.0) * 4.0) as usize {
                0 => pot(5),
                1 => pot(7),
                _ => pot(4),
            };
            let sw = cw * (0.35 + 0.45 * hash(fk, 5.0)) * (0.6 + 0.6 * c) * (1.0 + 0.3 * flood);
            let mut y = lip - period + (off + phase * period) % period;
            while y < base {
                let (a, b) = (
                    y.max(lip + 0.004 * v.s),
                    (y + length).min(base + 0.01 * v.s),
                );
                if b - a > 2.0 * v.k {
                    let ends = [a <= lip + 0.005 * v.s, b >= base];
                    strand(
                        st,
                        v,
                        [x, a],
                        [x, b],
                        [lip, fall],
                        sw,
                        colour,
                        fk + y * 0.01,
                        ends,
                    );
                }
                y += period;
            }
        }
    }
}

/// One strand of falling water from `a` down to `b`, widening as it falls, its edges a little wavy.
#[allow(clippy::too_many_arguments)] // a strand's place, size and paint, all needed to lay it
fn strand(
    st: &mut Stand,
    v: &View,
    a: [f32; 2],
    b: [f32; 2],
    span: [f32; 2],
    w: f32,
    col: [f32; 4],
    seed: f32,
    square: [bool; 2],
) {
    let n = 6;
    let mut o = Vec::with_capacity(2 * n + 2);
    let len = (b[1] - a[1]).max(1e-3);
    let wid = |y: f32| {
        let t = ((y - span[0]) / span[1]).clamp(0.0, 1.2);
        // a falling drop of paint: pointed where it breaks off, full where it is whole
        let u = ((y - a[1]) / len).clamp(0.0, 1.0);
        let top = if square[0] {
            1.0
        } else {
            (u / 0.25).min(1.0).sqrt()
        };
        let bot = if square[1] {
            1.0
        } else {
            ((1.0 - u) / 0.35).min(1.0).sqrt()
        };
        w * (0.9 + 0.35 * t) * top.max(0.15) * bot.max(0.15)
    };
    let wave = |y: f32, k: f32| (y * 0.03 / v.k.max(0.5) + seed * 3.0 + k).sin() * 0.08 * w;
    for k in 0..=n {
        let y = a[1] + (b[1] - a[1]) * k as f32 / n as f32;
        o.push([a[0] - 0.5 * wid(y) + wave(y, 0.0), y]);
    }
    for k in (0..=n).rev() {
        let y = a[1] + (b[1] - a[1]) * k as f32 / n as f32;
        o.push([a[0] + 0.5 * wid(y) + wave(y, 1.7), y]);
    }
    st.fill(&o, Look::paint(col));
}

/// The spray boiling up where the water lands, and the foam on the pool, dry-brushed on a cel, in
/// drawing `d` (an eight-drawing cycle).
pub fn spray(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    let base = f.base * v.w;
    let ph = d.rem_euclid(8) as f32 / 8.0;
    // mist airbrushed over the foot of the falls, rising in billows where the water lands
    let veil = [
        [-8.0, base - 0.16 * v.s],
        [v.w + 8.0, base - 0.16 * v.s],
        [v.w + 8.0, base + 0.1 * v.s],
        [-8.0, base + 0.1 * v.s],
    ];
    let mut mist = pot(8);
    mist[3] = (0.75 + 0.15 * f.mean.min(2.0)).min(0.97);
    let wide = Look::of(
        Kind::Air,
        mist,
        99.0,
        [v.w * 0.85, 0.12 * v.s / (v.w * 0.85)],
    );
    st.fill_sheet(&veil, [v.w * 0.5, base - 0.02 * v.s], 0.0, wide);
    for b in 0..16 {
        let fb = b as f32;
        let x = (fb + 0.5) / 16.0;
        let q = f.water(x);
        if q < GAP {
            continue;
        }
        for layer in 0..4 {
            let fl = layer as f32;
            let t = (ph + fl / 4.0 + hash(fb, 1.0)) % 1.0;
            let r = v.s * (0.09 + 0.06 * q.min(2.0)) * (0.6 + 0.8 * t);
            let c = [
                x * v.w + (hash(fb, fl) - 0.5) * 0.05 * v.w,
                base - t * v.s * 0.22 * q.min(1.8),
            ];
            let o = [
                [c[0] - r, c[1] - r * 0.7],
                [c[0] + r, c[1] - r * 0.7],
                [c[0] + r, c[1] + r * 0.7],
                [c[0] - r, c[1] + r * 0.7],
            ];
            let mut spr = pot(8);
            spr[3] *= 1.0 - t * t;
            let air = Look::of(Kind::Air, spr, fb * 3.0 + fl, [r, 0.7]);
            st.fill_sheet(&o, c, 0.0, air);
        }
    }
    foam(st, v, base, ph);
    step_foam(st, v, f, base, ph);
}

/// Foam drifting off on the pool, in long wavering lines.
fn foam(st: &mut Stand, v: &View, base: f32, ph: f32) {
    for k in 0..10 {
        let fk = k as f32;
        let y = base + v.s * (0.035 + 0.032 * fk);
        let x0 = ((hash(fk, 4.0) + ph * 0.06 * (1.0 + fk * 0.1)) % 1.0) * v.w * 1.3 - 0.3 * v.w;
        let len = v.s * (0.25 + 0.15 * hash(fk, 5.0));
        let mut foam = pot(8);
        foam[3] = 0.8 - 0.05 * fk;
        let w0 = v.s * (0.008 - 0.0004 * fk);
        let mut prev = [x0, y];
        for j in 1..=8 {
            let t = j as f32 / 8.0;
            let p = [x0 + len * t, y + (t * 9.0 + fk).sin() * v.s * 0.006];
            let o = bar(
                prev,
                p,
                w0 * (1.0 - 0.6 * (t - 0.5).abs()),
                w0 * (1.0 - 0.6 * (t - 0.5).abs()),
            );
            st.fill_sheet(
                &o,
                prev,
                0.0,
                Look::of(Kind::Dry, foam, 40.0 + fk, [0.0, 0.0]),
            );
            prev = p;
        }
    }
}

/// The steps of the two-step cascades: the water breaking white on the ledge.
fn step_foam(st: &mut Stand, v: &View, f: &Falls, base: f32, ph: f32) {
    for (k, &(c, half, at)) in crate::board::STEPS.iter().enumerate() {
        let l = f.lip_at(c) * v.w;
        let y = l + (base - l) * at;
        let q = f.water(c);
        if q < GAP {
            continue;
        }
        for j in 0..7 {
            let fj = j as f32;
            let t = (ph + fj / 7.0 + 0.3 * hash(fj, 2.0)) % 1.0;
            let r = v.s * 0.07 * (0.7 + 0.6 * t) * q.clamp(0.6, 1.8);
            let cx = (c - half + 2.0 * half * (fj + 0.5) / 7.0) * v.w;
            let cy = y + v.s * 0.01 - t * v.s * 0.04;
            let o = [
                [cx - r * 1.6, cy - r],
                [cx + r * 1.6, cy - r],
                [cx + r * 1.6, cy + r],
                [cx - r * 1.6, cy + r],
            ];
            let mut spr = pot(8);
            spr[3] = 0.95 * (1.0 - t * t);
            st.fill_sheet(
                &o,
                [cx, cy],
                0.0,
                Look::of(Kind::Air, spr, 70.0 + fj + k as f32, [r * 1.6, 0.62]),
            );
        }
    }
}

/// Splashes where swifts went through: a burst of white, then drops flung off, for half a second.
pub fn splashes(st: &mut Stand, v: &View, f: &Falls) {
    for sp in &f.splashes {
        let p = v.px(sp.p);
        let frame = (sp.age / (2.0 / 24.0)).floor();
        let big = if sp.big { 1.4 } else { 1.0 };
        let r = v.s * 0.022 * big * (1.0 + 0.35 * frame);
        if frame < 3.0 {
            let mut o = ellipse(p, [r, r * 0.8], 16, 0.0);
            for (k, q) in o.iter_mut().enumerate() {
                // a burst: spikes of water thrown out between short lobes
                let j = if k % 2 == 0 {
                    1.1 + 0.5 * hash(k as f32, frame + sp.p[0] * 50.0)
                } else {
                    0.55
                };
                q[0] = p[0] + (q[0] - p[0]) * j;
                q[1] = p[1] + (q[1] - p[1]) * j;
            }
            let shade: Vec<[f32; 2]> = o
                .iter()
                .map(|q| [q[0] + r * 0.12, q[1] + r * 0.15])
                .collect();
            st.fill(&shade, Look::paint(pot(6)));
            st.fill(&o, Look::paint(pot(7)));
        }
        // drops flung out (downward and outward for a swift leaving)
        for k in 0..9 {
            let fk = k as f32;
            let a = std::f32::consts::TAU * (fk / 9.0 + 0.05 * hash(fk, sp.p[0]));
            let dist = r * (0.9 + 0.5 * frame) * (0.8 + 0.4 * hash(fk, 7.0));
            let fallen = if sp.out { 1.6 } else { 0.8 } * v.s * 0.01 * frame * frame;
            let c = [p[0] + a.cos() * dist, p[1] + a.sin() * dist * 0.8 + fallen];
            let dr = v.s * 0.006 * big * (1.0 - frame / 8.0).max(0.2);
            let tail = [c[0] - a.cos() * dr * 2.2, c[1] - a.sin() * dr * 2.2];
            let o = bar(tail, c, 0.2 * dr, 1.8 * dr);
            st.fill(&o, Look::paint(pot(7)));
        }
    }
}
