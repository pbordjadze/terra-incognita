//! The cels of one drawing, laid over the board in their levels: the swifts on the rock behind the water,
//! the falling water, the spray and foam, the swifts on the wing, then the overlay. Every colour comes
//! from a numbered pot (`POTS`), as *Piconzé*'s colours were mapped to numbers; the figures are traced in
//! ink and painted flat, the water painted without a line, as effects were.
//!
//! The water is a cycle: six drawings that repeat, each strand's breaks moving one sixth of their
//! spacing down a drawing, as an effects animator's waterfall cycle does; how thick a strand is, and how
//! often it breaks, is the column's water now.

use crate::board::View;
use crate::falls::{col_x, near, Act, Falls, Swift, GAP, NC, THROUGH};
use crate::stand::{bar, ellipse, hash, Kind, Look, Stand};

/// The numbered pots: 1 ink, 2 swift's body, 3 swift's head, 4 water cream, 5 water tan, 6 water's
/// shadow, 7 white, 8 spray, 9 the brink's brown, 10 the cel's own tint, 11 the pale line, 12 the low
/// sun's gold, 13 the wet rock in a hole torn in the water.
pub const POTS: [[f32; 4]; 13] = [
    [0.09, 0.07, 0.06, 1.0],
    [0.27, 0.2, 0.16, 1.0],
    [0.55, 0.5, 0.45, 1.0],
    [0.96, 0.9, 0.76, 1.0],
    [0.84, 0.68, 0.46, 1.0],
    [0.6, 0.57, 0.52, 1.0],
    [1.0, 0.98, 0.92, 1.0],
    [0.99, 0.96, 0.9, 0.92],
    [0.52, 0.37, 0.2, 1.0],
    [0.55, 0.6, 0.62, 0.025],
    [0.78, 0.7, 0.55, 1.0],
    [1.0, 0.8, 0.45, 1.0],
    [0.15, 0.11, 0.08, 1.0],
];

fn pot(n: usize) -> [f32; 4] {
    POTS[(n.clamp(1, POTS.len())) - 1]
}

/// Drawings in the water's cycle.
pub const CYCLE: i64 = 6;

/// The size a swift is drawn at, in pixels, for its depth.
pub fn swift_len(v: &View, depth: f32) -> f32 {
    0.058 * v.s * depth
}

/// The size of a swift on the rock at `x`, by how near the falls are there.
pub fn rock_len(v: &View, x: f32) -> f32 {
    0.075 * v.s * (0.35 + 0.65 * near(x))
}

/// A swift going into the water, half swallowed by it, smaller as it goes.
pub fn entering(st: &mut Stand, v: &View, s: &Swift) {
    let mut t = *s;
    let gone = (s.age / THROUGH).clamp(0.0, 1.0);
    t.depth = rock_len(v, s.p[0]) / swift_len(v, 1.0) * (1.0 - 0.6 * gone);
    flying(st, v, &t);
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
    let l = rock_len(v, s.p[0]);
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

/// The falling water, drawing `d` of its cycle: each column's sheet, the strands over it, and the brink.
pub fn water(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    let cw = v.w / NC as f32;
    let phase = d.rem_euclid(CYCLE) as f32 / CYCLE as f32;
    for i in 0..NC {
        let q = f.q[i];
        if q < GAP * 0.5 {
            continue;
        }
        let x = col_x(i);
        let cx = x * v.w;
        let (lip, base) = (f.lip_at(x) * v.w, f.base_at(x) * v.w);
        let flood = (q - 1.3).max(0.0);
        // the sheet: as heavy as the water, gold where the brink catches the sun, whitening as it falls
        let a = ((q - 0.3) / 0.55).clamp(0.0, 1.0);
        if a > 0.0 {
            // its top and foot follow the brink's and the landing's slope, so the arms run smooth
            let (ha, hb) = (
                0.5 * cw * (1.3 + 0.8 * flood),
                0.5 * cw * (1.4 + 1.2 * flood),
            );
            let edge = |dx: f32, top: bool| {
                let xe = (cx + dx) / v.w;
                if top {
                    [cx + dx, f.lip_at(xe) * v.w]
                } else {
                    [cx + dx, f.base_at(xe) * v.w + 0.01 * v.s]
                }
            };
            let body = [
                edge(-ha, true),
                edge(ha, true),
                edge(hb, false),
                edge(-hb, false),
            ];
            let from = st.verts.len();
            st.fill(&body, Look::paint(pot(5)));
            let (mut top, mut low) = (pot(5), pot(4));
            top[3] = a;
            low[3] = a;
            st.blend_down(from, lip, top, lip + (base - lip) * 0.6, low);
        }
    }
    for i in 0..NC {
        strands(st, v, f, i, phase);
    }
    brink(st, v, f);
}

/// One column's strands, breaking as they fall, more and wider the heavier the water.
fn strands(st: &mut Stand, v: &View, f: &Falls, i: usize, phase: f32) {
    let q = f.q[i];
    if q < GAP * 0.5 {
        return;
    }
    let cw = v.w / NC as f32;
    let x0 = col_x(i);
    let (lip, base) = (f.lip_at(x0) * v.w, f.base_at(x0) * v.w);
    let fall = base - lip;
    let c = (q / 1.2).clamp(0.0, 1.0);
    let flood = (q - 1.3).max(0.0);
    let n = 3 + (flood * 3.0) as usize;
    for k in 0..n {
        let fk = k as f32 + i as f32 * 7.0;
        let x = x0 * v.w + (hash(fk, 1.0) - 0.5) * cw * (1.2 + flood);
        let period = fall * (0.45 + 0.4 * hash(fk, 2.0));
        let length = period * (0.35 + 0.8 * c).min(1.02);
        let off = hash(fk, 3.0) * period;
        let colour = match (hash(fk, 4.0) * 6.0) as usize {
            0 => pot(6),
            1 | 2 => pot(7),
            3 => pot(5),
            _ => pot(4),
        };
        let mut colour = colour;
        colour[3] = (0.2 + 0.8 * c * c).min(1.0);
        let sw = cw * (0.3 + 0.5 * hash(fk, 5.0)) * (0.5 + 0.7 * c) * (1.0 + 0.9 * flood);
        let mut y = lip - period + (off + phase * period) % period;
        while y < base {
            let (a, b) = (y.max(lip + 0.01 * v.s), (y + length).min(base + 0.01 * v.s));
            if b - a > 2.0 * v.k {
                let ends = [a <= lip + 0.011 * v.s, false];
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

/// The brink: over each run of water, the smooth back of the river curving over the lip, gold where the
/// low sun catches it, breaking white along its foot. Heavier water bulges further over.
fn brink(st: &mut Stand, v: &View, f: &Falls) {
    let mut i = 0;
    while i < NC {
        if f.q[i] < 0.3 {
            i += 1;
            continue;
        }
        let start = i;
        while i < NC && f.q[i] >= 0.3 {
            i += 1;
        }
        let xs: Vec<f32> = (start..=i).map(|k| k as f32 / NC as f32).collect();
        let at = |x: f32| {
            let q = f.q[(x * NC as f32).min(NC as f32 - 1.0) as usize];
            (f.lip_at(x) * v.w, near(x), q.min(2.6))
        };
        let mut back = Vec::with_capacity(xs.len() * 2);
        let mut gold = Vec::with_capacity(xs.len() * 2);
        let mut foot = Vec::with_capacity(xs.len() * 2);
        for &x in &xs {
            let (l, n, _) = at(x);
            back.push([x * v.w, l - 0.014 * v.s * n]);
            gold.push([x * v.w, l - 0.015 * v.s * n]);
        }
        for &x in xs.iter().rev() {
            let (l, n, q) = at(x);
            let curl = 0.022 + 0.014 * q + 0.006 * (x * 97.0).sin();
            back.push([x * v.w, l + curl * v.s * n]);
            gold.push([x * v.w, l - 0.007 * v.s * n]);
        }
        st.fill(&back, Look::paint(pot(9)));
        st.fill(&gold, Look::paint(pot(12)));
        // where it breaks: a white edge, ragged
        for &x in &xs {
            let (l, n, q) = at(x);
            let curl = 0.022 + 0.014 * q + 0.006 * (x * 97.0).sin();
            foot.push([x * v.w, l + (curl - 0.008) * v.s * n]);
        }
        for &x in xs.iter().rev() {
            let (l, n, q) = at(x);
            let curl = 0.022 + 0.014 * q + 0.006 * (x * 97.0).sin();
            let rag = 0.012 * hash(x * 300.0, 2.0);
            foot.push([x * v.w, l + (curl + rag) * v.s * n]);
        }
        st.fill(&foot, Look::paint(pot(7)));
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
        w * (0.9 + 0.5 * t) * top.max(0.15) * bot.max(0.15)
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

/// A billow of spray airbrushed on, with its rim lit gold on the side toward the low sun.
fn billow(st: &mut Stand, c: [f32; 2], r: f32, alpha: f32, seed: f32) {
    let sq = |c: [f32; 2], r: f32| {
        [
            [c[0] - r, c[1] - r * 0.75],
            [c[0] + r, c[1] - r * 0.75],
            [c[0] + r, c[1] + r * 0.75],
            [c[0] - r, c[1] + r * 0.75],
        ]
    };
    let rim_c = [c[0] + 0.22 * r, c[1] - 0.2 * r];
    let mut rim = pot(12);
    rim[3] = 0.55 * alpha;
    st.fill_sheet(
        &sq(rim_c, r * 1.08),
        rim_c,
        0.0,
        Look::of(Kind::Air, rim, seed + 0.5, [r * 1.08, 0.75]),
    );
    let mut white = pot(8);
    white[3] *= alpha;
    st.fill_sheet(
        &sq(c, r),
        c,
        0.0,
        Look::of(Kind::Air, white, seed, [r, 0.75]),
    );
}

/// A cloud of spray cut from white tissue, torn round (a ragged edge laid by hand here: the stand's
/// torn edge is too fine to lay this many each drawing), lumpy on top, with a gold-lit piece behind it on
/// the sun's side.
fn cloud(st: &mut Stand, c: [f32; 2], r: f32, alpha: f32, seed: f32) {
    let lumps = |c: [f32; 2], r: f32| -> Vec<[f32; 2]> {
        (0..40)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / 40.0;
                let up = (-a.sin()).max(0.0);
                let lump = 1.0 + 0.22 * up * (a * 3.0 + seed).sin().abs();
                let rag = 1.0 + 0.035 * (hash(seed, k as f32) - 0.5);
                let (rx, ry) = (r * lump * rag, r * 0.62 * lump * rag);
                [c[0] + a.cos() * rx, c[1] + a.sin() * ry]
            })
            .collect()
    };
    let mut rim = pot(12);
    rim[3] = 0.7 * alpha;
    let rc = [c[0] + 0.12 * r, c[1] - 0.1 * r];
    st.fill(&lumps(rc, r), Look::paint(rim));
    let mut white = pot(8);
    white[3] *= alpha;
    st.fill(&lumps(c, r), Look::paint(white));
}

/// The spray boiling up out of the throat where the water lands, rising higher where it is heavier,
/// and the foam on the river below, in drawing `d`.
pub fn spray(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    let ph = d.rem_euclid(8) as f32 / 8.0;
    let slow = d.rem_euclid(36) as f32 / 36.0;
    let pool = crate::board::pool_top(v, f);
    // the throat's great slow billows, filling it to the river
    for b in 0..20 {
        let fb = b as f32;
        let t = (slow + hash(fb, 9.0)) % 1.0;
        let x = 0.2 + 0.6 * (fb + 0.5 * hash(fb, 8.0)) / 20.0;
        let top = f.base_at(x) * v.w;
        let c = [
            x * v.w + (t - 0.5) * 0.06 * v.w,
            pool - (pool - top + 0.04 * v.s) * t,
        ];
        let r = v.s * (0.09 + 0.06 * hash(fb, 7.0)) * (0.8 + 0.5 * t);
        cloud(st, c, r, 0.88 * (1.0 - t * t * t), 200.0 + fb);
    }
    // where each stretch of water lands: billows rising from its foot, higher and wider when it floods
    for b in 0..32 {
        let fb = b as f32;
        let x = (fb + 0.5) / 32.0;
        let q = f.water(x);
        if q < GAP {
            continue;
        }
        let n = near(x);
        let base = f.base_at(x) * v.w;
        let flood = (q - 1.3).max(0.0);
        for layer in 0..4 {
            let fl = layer as f32;
            let t = (ph + fl / 4.0 + hash(fb, 1.0)) % 1.0;
            let r = v.s * (0.045 + 0.035 * q.min(2.6)) * (0.6 + 0.8 * t) * (0.5 + 0.6 * n);
            let rise = v.s * (0.08 + 0.06 * q.min(1.4) + 0.45 * flood) * n.sqrt();
            let c = [x * v.w + (hash(fb, fl) - 0.5) * 0.05 * v.w, base - t * rise];
            billow(st, c, r, 1.0 - t * t, fb * 3.0 + fl);
        }
    }
    plumes(st, v, f, ph);
    foam(st, v, pool, ph);
}

/// Where a held finger floods the falls, the spray climbs in a column far up the water.
fn plumes(st: &mut Stand, v: &View, f: &Falls, ph: f32) {
    for b in 0..24 {
        let fb = b as f32;
        let x = (fb + 0.5) / 24.0;
        let swell = f.swell[crate::falls::col_of(x)];
        if swell < 0.15 {
            continue;
        }
        let (lip, base) = (f.lip_at(x) * v.w, f.base_at(x) * v.w);
        let k = (swell / 1.2).min(1.0);
        for layer in 0..5 {
            let fl = layer as f32;
            let t = (ph * 0.5 + fl / 5.0 + hash(fb, 11.0)) % 1.0;
            let c = [
                x * v.w + (hash(fb, fl + 3.0) - 0.5) * 0.04 * v.w,
                base - t * (base - lip + 0.08 * v.s) * k,
            ];
            let r = v.s * (0.05 + 0.06 * k) * (0.7 + 0.6 * t);
            billow(st, c, r, k * (1.0 - t * t), 400.0 + fb * 5.0 + fl);
        }
    }
}

/// Foam drifting off on the river, in long wavering lines.
fn foam(st: &mut Stand, v: &View, top: f32, ph: f32) {
    for k in 0..10 {
        let fk = k as f32;
        let y = top + v.s * (0.035 + 0.03 * fk);
        let x0 = ((hash(fk, 4.0) + ph * 0.06 * (1.0 + fk * 0.1)) % 1.0) * v.w * 1.3 - 0.3 * v.w;
        let len = v.s * (0.25 + 0.15 * hash(fk, 5.0));
        let mut foam = pot(8);
        foam[3] = 0.8 - 0.05 * fk;
        let w0 = v.s * (0.008 - 0.0004 * fk);
        let mut prev = [x0, y];
        for j in 1..=8 {
            let t = j as f32 / 8.0;
            let p = [x0 + len * t, y + (t * 9.0 + fk).sin() * v.s * 0.006];
            let w = w0 * (1.0 - 0.6 * (t - 0.5).abs());
            let o = bar(prev, p, w, w);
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

/// Where a swift went through the water: a hole torn in the sheet to the dark rock behind, ringed with
/// broken water and closing over four drawings; drops flung off on arcs; a puff of spray.
pub fn splashes(st: &mut Stand, v: &View, f: &Falls) {
    for sp in &f.splashes {
        let p = v.px(sp.p);
        let l = rock_len(v, sp.p[0]) * if sp.big { 1.15 } else { 0.9 };
        let frame = (sp.age * 12.0).floor();
        let life = (sp.age / 0.75).clamp(0.0, 1.0);
        billow(
            st,
            [p[0], p[1] - 0.2 * l * life],
            l * (0.55 + 0.9 * life),
            0.9 * (1.0 - life),
            300.0 + sp.p[0] * 50.0,
        );
        if frame < 4.0 {
            let k = 1.0 - frame / 4.0;
            let mut ring = ellipse(p, [l * (0.2 + 0.5 * k), l * (0.3 + 0.7 * k)], 18, 0.0);
            for (j, q) in ring.iter_mut().enumerate() {
                let jag = 0.9 + 0.2 * hash(j as f32, frame + sp.p[0] * 50.0);
                q[0] = p[0] + (q[0] - p[0]) * jag;
                q[1] = p[1] + (q[1] - p[1]) * jag;
            }
            st.fill(&ring, Look::paint(pot(7)));
            let hole = ellipse(p, [l * 0.32 * k, l * 0.55 * k], 14, 0.0);
            if k > 0.2 {
                st.fill(&hole, Look::paint(pot(13)));
            }
        }
        drops(st, v, sp, p, l);
    }
}

/// The drops a swift throws off going through: out and falling, a streak each.
fn drops(st: &mut Stand, v: &View, sp: &crate::falls::Splash, p: [f32; 2], l: f32) {
    let g = 1.4 * v.s;
    for k in 0..12 {
        let fk = k as f32;
        // in: thrown up and out round the hole; out: thrown forward and down with the bird
        let a = if sp.out {
            std::f32::consts::FRAC_PI_2 + (fk / 11.0 - 0.5) * 2.4
        } else {
            -std::f32::consts::FRAC_PI_2 + (fk / 11.0 - 0.5) * 3.6
        } + 0.2 * (hash(fk, sp.p[0] * 40.0) - 0.5);
        let speed = l * (5.0 + 4.0 * hash(fk, 7.0));
        let t = sp.age;
        let vel = [a.cos() * speed, a.sin() * speed + g * t];
        let c = [
            p[0] + a.cos() * speed * t,
            p[1] + a.sin() * speed * t + 0.5 * g * t * t,
        ];
        let tail = [c[0] - vel[0] * 0.03, c[1] - vel[1] * 0.03];
        let dr = l * 0.09 * (1.0 - 0.6 * t / 0.75);
        let o = bar(tail, c, 0.25 * dr, 1.6 * dr);
        let col = if k % 4 == 0 { pot(12) } else { pot(7) };
        st.fill(&o, Look::paint(col));
    }
}
