//! The cels of one drawing, laid over the board in their levels: the swifts on the rock behind the water,
//! the falling water, the spray and foam, the swifts on the wing, then the overlay. Every colour comes
//! from a numbered pot (`POTS`), as *Piconzé*'s colours were mapped to numbers; the figures are traced in
//! ink and painted flat, the water painted without a line, as effects were.
//!
//! The water is a cycle: six drawings that repeat, each strand's breaks moving one sixth of their
//! spacing down a drawing, as an effects animator's waterfall cycle does; how thick a strand is, and how
//! often it breaks, is the column's water now.

use crate::board::View;
use crate::falls::{col_x, near, Act, Falls, Splash, Swift, GAP, NC, THROUGH};
use crate::stand::{bar, ellipse, hash, Look, Stand};

/// The numbered pots: 1 ink, 2 swift's body, 3 swift's head, 4 water cream, 5 water tan, 6 water's
/// shadow, 7 white, 8 spray, 9 the brink's brown, 10 the cel's own tint, 11 the pale line, 12 the low
/// sun's gold, 13 the wet rock in a hole torn in the water.
pub const POTS: [[f32; 4]; 13] = [
    [0.09, 0.07, 0.06, 1.0],
    [0.27, 0.2, 0.16, 1.0],
    [0.3, 0.23, 0.19, 1.0],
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

pub fn pot(n: usize) -> [f32; 4] {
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
    let ink = (0.035 * l).max(0.8 * v.k);
    for part in [&wing_l, &wing_r, &body, &head] {
        st.ink(part, ink, [0.6, 0.5, 0.38, 1.0]);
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
    flood(st, v, f);
    for i in 0..NC {
        strands(st, v, f, i, phase);
    }
    brink(st, v, f);
}

/// Where a held finger pours more water: a broad white sheet over the ordinary water, wider and
/// brighter the more there is, spilling over the thin places and the islands.
fn flood(st: &mut Stand, v: &View, f: &Falls) {
    let cw = v.w / NC as f32;
    for i in 0..NC {
        let k = (f.swell[i] / 1.1).min(1.0);
        if k < 0.04 {
            continue;
        }
        let cx = col_x(i) * v.w;
        let (ha, hb) = (0.5 * cw * (1.2 + 1.0 * k), 0.5 * cw * (1.5 + 1.8 * k));
        let edge = |dx: f32, top: bool| {
            let xe = (cx + dx) / v.w;
            if top {
                [cx + dx, f.lip_at(xe) * v.w]
            } else {
                [cx + dx, f.base_at(xe) * v.w + 0.02 * v.s]
            }
        };
        let body = [
            edge(-ha, true),
            edge(ha, true),
            edge(hb, false),
            edge(-hb, false),
        ];
        let (lip, base) = (f.lip_at(col_x(i)) * v.w, f.base_at(col_x(i)) * v.w);
        let from = st.verts.len();
        st.fill(&body, Look::paint(pot(7)));
        let mut top = pot(12);
        top[3] = 0.85 * k;
        let mut low = pot(7);
        low[3] = 0.9 * k;
        st.blend_down(from, lip, top, lip + (base - lip) * 0.3, low);
    }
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
        // a flood falls white
        let colour = if hash(fk, 6.0) < (f.swell[i] / 1.1).min(0.85) {
            pot(7)
        } else {
            colour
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
            let c = (x * NC as f32).min(NC as f32 - 1.0) as usize;
            // a flood heaves the brink up and over
            (
                f.lip_at(x) * v.w,
                near(x),
                f.q[c].min(2.6) + 1.2 * f.swell[c],
            )
        };
        let mut back = Vec::with_capacity(xs.len() * 2);
        let mut gold = Vec::with_capacity(xs.len() * 2);
        let mut foot = Vec::with_capacity(xs.len() * 2);
        for &x in &xs {
            let (l, n, q) = at(x);
            let heave = 0.014 + 0.012 * (q - 1.4).max(0.0);
            back.push([x * v.w, l - heave * v.s * n]);
            gold.push([x * v.w, l - (heave + 0.001) * v.s * n]);
        }
        for &x in xs.iter().rev() {
            let (l, n, q) = at(x);
            let curl = 0.022 + 0.014 * q + 0.006 * (x * 97.0).sin();
            back.push([x * v.w, l + curl * v.s * n]);
            gold.push([x * v.w, l - (0.007 - 0.004 * (q - 1.4).max(0.0)) * v.s * n]);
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

/// Drawings a tear in the water stays open.
const TEAR: f32 = 18.0;

/// How open the tear a swift made is, 1 as it goes through to 0 healed, drawing by drawing.
fn tear_open(sp: &Splash) -> f32 {
    let frame = (sp.age * 12.0).floor();
    (1.0 - frame / TEAR).max(0.0)
}

/// The tear's outline: a long slit along the fall from just above where the swift went through, carried
/// down by the water as it heals, narrowing shut over the swift inside; never below where the water lands.
fn tear(v: &View, f: &Falls, sp: &Splash, open: f32) -> Vec<[f32; 2]> {
    let p = v.px(sp.p);
    let l = rock_len(v, sp.p[0]) * if sp.big { 1.2 } else { 0.95 };
    let heal = 1.0 - open;
    let hw = l * 0.22 * open.sqrt();
    let top = p[1] - l * (0.6 - 0.3 * heal);
    let bot = (p[1] + l * (1.5 + 1.6 * heal)).min(f.base_at(sp.p[0]) * v.w);
    let bot = bot.max(top + l);
    let seed = sp.p[0] * 50.0 + sp.p[1] * 13.0;
    let n = 12;
    let mut o = Vec::with_capacity(2 * n + 2);
    for side in [1.0f32, -1.0] {
        for k in 0..=n {
            let k = if side > 0.0 { k } else { n - k };
            let u = k as f32 / n as f32;
            let y = top + (bot - top) * u;
            // widest round the swift, a narrow ragged slit below where the water pulled apart
            let at_bird = (p[1] - y) / l;
            let swell = (std::f32::consts::PI * u).sin().max(0.0).powf(0.35)
                * (0.7 + 0.3 * (-at_bird * at_bird * 3.0).exp());
            let rag = 0.8 + 0.35 * hash(seed + side, k as f32);
            o.push([p[0] + side * hw * swell * rag, y]);
        }
    }
    o
}

/// Where a swift went through the water: the sheet torn open in a long slit to the wet rock behind,
/// lit gold down its middle, and the swift inside it, clinging, plain until the water closes over it.
/// Laid under the swift going in; its broken lips (`lips`) go over it.
pub fn tears(st: &mut Stand, v: &View, f: &Falls) {
    for sp in &f.splashes {
        let open = tear_open(sp);
        if open <= 0.0 {
            continue;
        }
        let o = tear(v, f, sp, open);
        st.fill(&o, Look::paint(pot(13)));
        let p = v.px(sp.p);
        let l = rock_len(v, sp.p[0]);
        // the wet rock catching the light down the slit's middle
        let last = o.len() - 1;
        let inner: Vec<[f32; 2]> = o
            .iter()
            .enumerate()
            .map(|(j, q)| {
                let mid = 0.5 * (q[0] + o[last - j][0]);
                [mid + (q[0] - mid) * 0.55, q[1]]
            })
            .collect();
        st.fill(&inner, Look::paint([0.56, 0.41, 0.25, 1.0]));
        let mut wet = pot(12);
        wet[3] = 0.5 * open;
        let glint = bar(
            [p[0] + 0.1 * l * open, p[1] - 0.3 * l],
            [p[0] + 0.04 * l * open, p[1] + 1.2 * l],
            0.04 * l * open,
            0.015 * l,
        );
        st.fill(&glint, Look::paint(wet));
        if sp.bird && sp.age >= THROUGH {
            let s = Swift {
                p: sp.p,
                v: [0.0, 0.0],
                act: Act::Cling,
                age: 0.0,
                slot: None,
                wing: 0.0,
                seed: sp.p[0] * 90.0,
                depth: 1.0,
                stay: 0.0,
                own: [0.0, 0.0],
                own_t: 0.0,
            };
            clinging(st, v, &s);
        }
    }
}

/// The tear's lips: the water's broken edges down each side, over the swift going in, a few strands
/// pouring back in from the top as it heals, and the drops thrown off.
pub fn lips(st: &mut Stand, v: &View, f: &Falls) {
    for sp in &f.splashes {
        let p = v.px(sp.p);
        let l = rock_len(v, sp.p[0]) * if sp.big { 1.2 } else { 0.95 };
        let open = tear_open(sp);
        if open > 0.0 {
            let o = tear(v, f, sp, open);
            let n = o.len() / 2;
            for (half, side) in [(&o[..n], 1.0f32), (&o[n..], -1.0)] {
                for (j, w) in half.windows(2).enumerate() {
                    // broken: here and there the edge is just the torn water itself
                    if hash(j as f32 + 3.0, sp.p[0] * 70.0 + side) < 0.3 {
                        continue;
                    }
                    let out = 0.05 * l * (0.5 + 0.9 * hash(j as f32, sp.p[0] * 70.0 + side));
                    let lip = [
                        w[0],
                        w[1],
                        [w[1][0] + side * out, w[1][1]],
                        [w[0][0] + side * out, w[0][1]],
                    ];
                    let c = if j % 3 == 0 { pot(5) } else { pot(4) };
                    st.fill(&lip, Look::paint(c));
                }
            }
            // the water above pouring back in: strands down into the tear, longer as it heals
            let top = o[0][1];
            for k in 0..3 {
                let fk = k as f32;
                let x = p[0] + (fk - 1.0) * 0.1 * l * open;
                let len = l * (0.25 + 0.6 * (1.0 - open)) * (0.7 + 0.3 * hash(fk, sp.p[0]));
                let o = bar([x, top - 0.05 * l], [x, top + len], 0.07 * l, 0.03 * l);
                let mut c = pot(4);
                c[3] = 0.9;
                st.fill(&o, Look::paint(c));
            }
        }
        drops(st, v, sp, p, l);
    }
}

/// The drops a swift throws off going through: out and falling, a streak each, the water's own cream.
fn drops(st: &mut Stand, v: &View, sp: &Splash, p: [f32; 2], l: f32) {
    let g = 1.4 * v.s;
    if sp.age >= 0.75 {
        return;
    }
    for k in 0..10 {
        let fk = k as f32;
        // in: thrown up and out round the tear; out: thrown forward and down with the bird
        let a = if sp.out {
            std::f32::consts::FRAC_PI_2 + (fk / 9.0 - 0.5) * 2.4
        } else {
            -std::f32::consts::FRAC_PI_2 + (fk / 9.0 - 0.5) * 3.2
        } + 0.2 * (hash(fk, sp.p[0] * 40.0) - 0.5);
        let speed = l * (3.5 + 3.0 * hash(fk, 7.0));
        let t = sp.age;
        let vel = [a.cos() * speed, a.sin() * speed + g * t];
        let c = [
            p[0] + a.cos() * speed * t,
            p[1] + a.sin() * speed * t + 0.5 * g * t * t,
        ];
        let tail = [c[0] - vel[0] * 0.015, c[1] - vel[1] * 0.015];
        let dr = l * 0.08 * (1.0 - 0.7 * t / 0.75);
        let o = bar(tail, c, 0.25 * dr, 1.5 * dr);
        let mut col = if k % 4 == 0 { pot(12) } else { pot(4) };
        col[3] = 1.0 - 0.6 * (t / 0.75).min(1.0);
        st.fill(&o, Look::paint(col));
    }
}
