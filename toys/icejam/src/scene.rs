//! What is laid on the stand for one drawing, from the bottom up: the card of the land, the bank's slope
//! cut in bands, the river's sheet (slid down under the camera as the current runs), the island and its
//! shoal, the flood's silver, the floes and the rubble of their pressure ridges, then what stands up off
//! the map in elevation as in a picture book: the larches, the stakes, the houses, the sappers' charges
//! and the steamer.

use crate::go::{Go, Phase, CHARGES};
use crate::ice::FLOW;
use crate::stand::{bar, blob, hash, Dye, Ink, Look, Stand};

/// A force on a contact (in floes' pushes) from which a pressure ridge shows.
pub const RIDGE: f32 = 5.0;

/// World to pixels.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Pixels a world unit, and a point.
    pub u: f32,
    pub ppp: f32,
}

impl View {
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] * self.u, p[1] * self.u]
    }
}

/// The scene's outlines, reused drawing to drawing.
#[derive(Default)]
pub struct Scratch {
    a: Vec<[f32; 2]>,
    b: Vec<[f32; 2]>,
}

pub fn lay(stand: &mut Stand, go: &Go, v: View, t: f32, s: &mut Scratch) {
    stand.clear();
    land(stand, go, v, s);
    stand.layer();
    water(stand, go, v, t, s);
    stand.layer();
    islands(stand, go, v, s);
    flood(stand, go, v, s);
    stand.layer();
    floes(stand, go, v, s);
    stand.layer();
    ridges(stand, go, v);
    stand.layer();
    standing(stand, go, v, s);
    stand.layer();
    charges(stand, go, v, s);
    stand.layer();
}

fn rect(a: [f32; 2], b: [f32; 2]) -> [[f32; 2]; 4] {
    [[a[0], a[1]], [b[0], a[1]], [b[0], b[1]], [a[0], b[1]]]
}

/// The rows to outline a long shape with: every few of the river's.
fn rows(go: &Go) -> impl Iterator<Item = f32> + '_ {
    let h = go.river.size[1];
    (0..=60).map(move |i| -0.05 + (h + 0.1) * i as f32 / 60.0)
}

fn land(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let r = &go.river;
    let [w, h] = r.size;
    // the whole card: the right bank's taiga, then the left bank's terrace laid over it
    let card = rect(v.px([-0.1, -0.1]), v.px([w + 0.1, h + 0.1]));
    stand.piece(
        &card,
        [0.0, 0.0],
        0.0,
        Look::new(0.62, Ink::Dots, Dye::Taiga, 1.0),
        0.0,
    );
    edges(
        go,
        v,
        &mut s.a,
        &mut s.b,
        |y| -0.1 - y * 0.0,
        |y| r.crest_at(y),
    );
    stand.ribbon(
        &s.a,
        &s.b,
        [0.0, 0.0],
        Look::new(0.84, Ink::None, Dye::Earth, 2.0),
        0.4,
    );
    // the street along the crest: a strip of gravel
    edges(
        go,
        v,
        &mut s.a,
        &mut s.b,
        |y| r.crest_at(y) - 0.035,
        |y| r.crest_at(y) - 0.005,
    );
    stand.ribbon(
        &s.a,
        &s.b,
        [0.0, 0.0],
        Look::new(0.9, Ink::Dots, Dye::Sand, 3.0),
        0.0,
    );
    for (k, p) in r.plots.iter().enumerate() {
        let plot = rect(v.px(p[0]), v.px(p[1]));
        stand.piece(
            &plot,
            v.px(p[0]),
            0.0,
            Look::new(0.5, Ink::Hatch, Dye::Earth, 70.0 + k as f32),
            0.0,
        );
    }
    stand.layer();
    // the bank's slope from the crest down to the water, in four bands: how far up the water stands
    for band in 0..4 {
        let (a, b) = (band as f32 / 4.0, (band + 1) as f32 / 4.0);
        edges(
            go,
            v,
            &mut s.a,
            &mut s.b,
            |y| r.left_at(y) - r.slope * b,
            |y| r.left_at(y) - r.slope * a + 0.004,
        );
        let tone = if band % 2 == 0 { 0.66 } else { 0.76 };
        let ink = if band % 2 == 0 { Ink::Hatch } else { Ink::None };
        stand.ribbon(
            &s.a,
            &s.b,
            [0.0, 0.0],
            Look::new(tone, ink, Dye::Bank, 4.0 + band as f32),
            0.25,
        );
    }
}

/// The two edges of a long strip down the screen, row by row (pixels).
fn edges(
    go: &Go,
    v: View,
    a: &mut Vec<[f32; 2]>,
    b: &mut Vec<[f32; 2]>,
    left: impl Fn(f32) -> f32,
    right: impl Fn(f32) -> f32,
) {
    a.clear();
    b.clear();
    for y in rows(go) {
        a.push(v.px([left(y), y]));
        b.push(v.px([right(y), y]));
    }
}

/// The river's sheet at the water's level now: wider where the jam holds the water up the bank.
fn water(stand: &mut Stand, go: &Go, v: View, t: f32, s: &mut Scratch) {
    let r = &go.river;
    edges(
        go,
        v,
        &mut s.a,
        &mut s.b,
        |y| r.left_at(y) - go.level_at(y) * r.slope,
        |y| r.right_at(y) + go.level_at(y) * r.slope_right,
    );
    // the painted sheet slides down under the camera with the current (a pan of the stand's background)
    let run = (t * FLOW * 0.8 * go.surge.min(2.5) * v.u) % (900.0 * v.ppp);
    let look = Look::new(0.42, Ink::Ripple, Dye::River, 9.0).wet(1.0);
    stand.ribbon(&s.a, &s.b, [0.0, -run], look, 0.0);
}

fn islands(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let r = &go.river;
    // the shoal between the island and the right bank: sand just above the water
    let isle = &r.islands[0];
    let (y0, y1) = (isle.c[1] - 0.06, isle.c[1] + 0.3);
    s.a.clear();
    let n = 16;
    for i in 0..=n {
        let y = y0 + (y1 - y0) * i as f32 / n as f32;
        s.a.push(v.px([r.right_at(y) - 0.004, y]));
    }
    for i in (0..=n).rev() {
        let y = y0 + (y1 - y0) * i as f32 / n as f32;
        s.a.push(v.px([r.right_at(y) + 0.06, y]));
    }
    stand.piece(
        &s.a,
        [0.0, 0.0],
        0.0,
        Look::new(0.86, Ink::Dots, Dye::Sand, 11.0),
        0.2,
    );
    for (k, isle) in r.islands.iter().enumerate() {
        s.a.clear();
        s.a.extend(isle.outline.iter().map(|p| v.px(*p)));
        let o = v.px(isle.c);
        // its beach of sand, then its wooded top
        stand.piece(
            &s.a,
            o,
            0.0,
            Look::new(0.88, Ink::Dots, Dye::Sand, 12.0 + k as f32),
            0.5,
        );
        let n = s.a.len().max(1) as f32;
        let m =
            s.a.iter()
                .fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
        let inner: Vec<[f32; 2]> =
            s.a.iter()
                .map(|p| [m[0] + (p[0] - m[0]) * 0.7, m[1] + (p[1] - m[1]) * 0.82])
                .collect();
        stand.piece(
            &inner,
            o,
            0.0,
            Look::new(0.46, Ink::Dots, Dye::Taiga, 14.0 + k as f32),
            0.2,
        );
    }
}

/// The flood: silver spreading over the terrace from where the water topped the crest.
fn flood(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    if go.flood_r <= 0.0 {
        return;
    }
    let r = &go.river;
    let b = r.breach;
    s.a.clear();
    let n = 36;
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let (sa, ca) = a.sin_cos();
        // out along the ray until the flood's reach or the terrace's edge
        let mut d = 0.0;
        let reach = go.flood_r * (1.0 + 0.25 * (hash(a, 7.0) - 0.5));
        while d < reach {
            let p = [b[0] + ca * (d + 0.01), b[1] + sa * (d + 0.01) * 1.3];
            if !r.on_terrace(p) && p[0] < r.crest_at(p[1]) - 0.2 {
                break;
            }
            if p[0] > r.left_at(p[1]) {
                break;
            }
            d += 0.01;
        }
        s.a.push(v.px([b[0] + ca * d, b[1] + sa * d * 1.3]));
    }
    let look = Look::new(0.8, Ink::Ripple, Dye::Ice, 21.0).wet(1.0);
    stand.piece(&s.a, v.px(b), 0.4, look, 0.0);
}

fn floes(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let most = go
        .ice
        .floes
        .iter()
        .map(|f| f.shown_load)
        .fold(20.0, f32::max);
    for f in &go.ice.floes {
        let c = v.px(f.p);
        let rp = f.r * v.u;
        let n = (8.0 + rp / (4.0 * v.ppp)).clamp(8.0, 24.0) as usize;
        let lift = 0.6 + 0.9 * f.thick;
        // a thick floe's edge shows below its top: a second, darker sheet under it
        if f.thick > 0.25 {
            let drop = [0.0, (0.6 + 1.6 * f.thick) * v.ppp];
            blob(
                [c[0] + drop[0], c[1] + drop[1]],
                rp,
                n,
                f.turn,
                f.seed,
                0.32,
                &mut s.a,
            );
            stand.piece(
                &s.a,
                c,
                f.turn,
                Look::new(0.62, Ink::None, Dye::Ice, f.seed + 0.5),
                lift,
            );
        }
        blob(c, rp, n, f.turn, f.seed, 0.32, &mut s.a);
        // a floe under load greys, as a loaded disc of photoelastic plastic lights up: the chain shows
        let share = (f.shown_load / most).clamp(0.0, 1.0);
        // a floe left in the street is dirty grey against the silver of the flood round it
        let tone = if f.stranded {
            0.58
        } else {
            0.96 - 0.34 * share * share
        };
        stand.piece(
            &s.a,
            c,
            f.turn,
            Look::new(tone, Ink::Crust, Dye::Ice, f.seed),
            lift,
        );
    }
    // the blasts: black smoke and flying shards of ice
    for (p, age, r) in &go.blasts {
        let c = v.px(*p);
        let grow = (age / 0.25).min(1.0);
        let fade = (1.0 - (age - 0.6).max(0.0) / 1.6).max(0.0);
        let size = (r * 1.4 + 0.025) * v.u * grow * fade;
        if size > v.ppp {
            star(c, size, 9, *age, &mut s.a);
            stand.piece(
                &s.a,
                c,
                0.0,
                Look::new(0.3, Ink::Hatch, Dye::Smoke, 30.0 + p[0]),
                1.5,
            );
        }
        if *age < 0.9 {
            for k in 0..7 {
                let a = k as f32 * 0.9 + p[0] * 13.0;
                let d = (r + 0.02) * v.u * (0.6 + 2.2 * age);
                let q = [c[0] + a.cos() * d, c[1] + a.sin() * d];
                let k2 = (2.5 + 2.0 * hash(a, 1.0)) * v.ppp;
                let shard = [
                    [q[0], q[1] - k2],
                    [q[0] + k2 * 0.7, q[1]],
                    [q[0], q[1] + k2 * 0.6],
                    [q[0] - k2 * 0.8, q[1]],
                ];
                stand.piece(&shard, q, 0.0, Look::new(0.97, Ink::None, Dye::Ice, a), 1.8);
            }
        }
    }
}

fn star(c: [f32; 2], r: f32, n: usize, seed: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    for i in 0..(2 * n) {
        let a = std::f32::consts::PI * i as f32 / n as f32 + seed * 0.7;
        let k = if i % 2 == 0 {
            1.0
        } else {
            0.55 + 0.15 * hash(seed, i as f32)
        };
        out.push([c[0] + r * k * a.cos(), c[1] + r * k * a.sin()]);
    }
}

/// Pressure ridges: where two floes (or a floe and the bank) press hard, the ice crushes into rubble along
/// the line between them, black and white chips piled on the print. The jam's force chains show as a line
/// of them.
fn ridges(stand: &mut Stand, go: &Go, v: View) {
    // only the contacts carrying a good share of the strongest: the chains, not every touch in the pile
    let most = go.ice.contacts.iter().map(|c| c.force).fold(0.0, f32::max);
    let floor = RIDGE.max(0.3 * most);
    for c in &go.ice.contacts {
        if c.force < floor {
            continue;
        }
        let Some(a) = go.ice.floes.get(c.a) else {
            continue;
        };
        let k = ((c.force - RIDGE) / 45.0).clamp(0.0, 1.0);
        let at = v.px(c.at);
        let t = [-c.n[1], c.n[0]];
        let half = (6.0 + 10.0 * k) * v.ppp;
        let seed = a.seed
            + c.b
                .and_then(|b| go.ice.floes.get(b))
                .map_or(0.0, |b| b.seed);
        // chips along the contact, the bigger the push the more and the bigger
        let chips = 3 + (k * 5.0) as usize;
        for j in 0..chips {
            let u = -1.0 + 2.0 * (j as f32 + 0.5) / chips as f32;
            let off = (hash(seed, j as f32 + 7.0) - 0.5) * (2.0 + 3.0 * k) * v.ppp;
            let p = [
                at[0] + t[0] * half * u + c.n[0] * off,
                at[1] + t[1] * half * u + c.n[1] * off,
            ];
            let size = (2.4 + 3.2 * k) * v.ppp * (0.7 + 0.6 * hash(seed, j as f32));
            let turn = hash(seed, j as f32 + 3.0) * std::f32::consts::TAU;
            let chip: [[f32; 2]; 4] = std::array::from_fn(|q| {
                let a = turn
                    + q as f32 * std::f32::consts::FRAC_PI_2
                    + 0.4 * hash(seed, (j * 4 + q) as f32);
                let rr = size * (0.7 + 0.5 * hash(seed + 1.0, (j * 4 + q) as f32));
                [p[0] + a.cos() * rr, p[1] + a.sin() * rr]
            });
            let tone = if j % 3 == 1 { 0.92 } else { 0.08 };
            stand.piece(
                &chip,
                p,
                turn,
                Look::new(tone, Ink::None, Dye::None, seed + j as f32),
                0.7,
            );
        }
    }
}

/// What stands up off the map, in elevation, nearest the bottom of the screen laid last.
fn standing(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let r = &go.river;
    let (mut ti, mut hi) = (0, 0);
    let flooded = |p: [f32; 2]| {
        go.flood_r > 0.0 && {
            let b = r.breach;
            let d = (p[0] - b[0]).hypot((p[1] - b[1]) / 1.3);
            d < go.flood_r * 0.92 && r.on_terrace(p)
        }
    };
    // the stakes on the slope, then trees and houses merged in order down the screen
    for (k, st) in r.stakes.iter().enumerate() {
        stake(stand, go, v, *st, k);
    }
    while ti < r.trees.len() || hi < r.houses.len() {
        let tree_next =
            hi >= r.houses.len() || (ti < r.trees.len() && r.trees[ti].at[1] < r.houses[hi].at[1]);
        if tree_next {
            let tr = r.trees[ti];
            ti += 1;
            larch(stand, v, tr.at, tr.h, tr.seed, s);
            if flooded(tr.at) {
                wet_foot(stand, v, tr.at, 0.012, 0.006, tr.seed);
            }
        } else {
            let ho = r.houses[hi];
            hi += 1;
            house(stand, v, &ho, s);
            if flooded(ho.at) {
                wet_foot(stand, v, ho.at, ho.w * 0.62, ho.h * 0.35, ho.seed);
            }
        }
    }
    for isle in &r.islands {
        for k in 0..3 {
            let p = [
                isle.c[0] + (k as f32 - 1.0) * 0.022,
                isle.c[1] + 0.02 + 0.03 * k as f32,
            ];
            larch(stand, v, p, 0.05, isle.seed * 10.0 + k as f32, s);
        }
    }
    if let Phase::Clear { .. } = go.phase {
        steamer(stand, go, v, s);
    }
}

fn larch(stand: &mut Stand, v: View, at: [f32; 2], h: f32, seed: f32, s: &mut Scratch) {
    let foot = v.px(at);
    let hp = h * v.u;
    let wp = hp * 0.34;
    // the trunk, then three tiers of needles, each a cut triangle
    let trunk = bar(foot, [foot[0], foot[1] - hp], 1.6 * v.ppp);
    stand.piece(
        &trunk,
        foot,
        0.0,
        Look::new(0.22, Ink::None, Dye::Wood, seed),
        0.6,
    );
    for k in 0..3 {
        let top = foot[1] - hp * (1.0 - 0.22 * k as f32);
        let base = foot[1] - hp * (0.45 - 0.17 * k as f32);
        let half = wp * (0.5 + 0.25 * k as f32) * (0.85 + 0.3 * hash(seed, k as f32));
        s.a.clear();
        s.a.extend([
            [foot[0], top],
            [foot[0] + half, base],
            [foot[0] - half, base],
        ]);
        stand.piece(
            &s.a,
            [foot[0], top],
            0.0,
            Look::new(0.34, Ink::Needles, Dye::Larch, seed + k as f32),
            0.6,
        );
    }
}

fn house(stand: &mut Stand, v: View, ho: &crate::river::House, s: &mut Scratch) {
    let foot = v.px(ho.at);
    let (w, h) = (ho.w * v.u, ho.h * v.u);
    let x0 = foot[0] - w * 0.5;
    let wall = rect([x0, foot[1] - h], [x0 + w, foot[1]]);
    stand.piece(
        &wall,
        [x0, foot[1]],
        0.0,
        Look::new(0.58, Ink::Planks, Dye::Wood, ho.seed),
        0.8,
    );
    s.a.clear();
    let eave = w * 0.08;
    match ho.roof {
        0 => s.a.extend([
            [x0 - eave, foot[1] - h],
            [x0 + w * 0.5, foot[1] - h - w * 0.42],
            [x0 + w + eave, foot[1] - h],
        ]),
        1 => s.a.extend([
            [x0 - eave, foot[1] - h],
            [x0 + w * 0.2, foot[1] - h - w * 0.3],
            [x0 + w * 0.8, foot[1] - h - w * 0.3],
            [x0 + w + eave, foot[1] - h],
        ]),
        _ => s.a.extend([
            [x0 - eave, foot[1] - h],
            [x0 + w * 0.35, foot[1] - h - w * 0.36],
            [x0 + w + eave, foot[1] - h],
        ]),
    }
    let dye = if hash(ho.seed, 3.0) < 0.5 {
        Dye::Red
    } else {
        Dye::Larch
    };
    stand.piece(
        &s.a,
        [x0, foot[1] - h],
        0.0,
        Look::new(0.48, Ink::Hatch, dye, ho.seed + 1.0),
        0.8,
    );
    // two windows, white card with a dark frame behind
    for k in 0..2 {
        let cx = x0 + w * (0.3 + 0.4 * k as f32);
        let cy = foot[1] - h * 0.55;
        let q = w * 0.11;
        let frame = rect([cx - q * 1.3, cy - q * 1.5], [cx + q * 1.3, cy + q * 1.5]);
        stand.piece(
            &frame,
            [cx, cy],
            0.0,
            Look::new(0.18, Ink::None, Dye::Red, ho.seed + 2.0 + k as f32),
            0.0,
        );
        let pane = rect([cx - q, cy - q * 1.2], [cx + q, cy + q * 1.2]);
        stand.piece(
            &pane,
            [cx, cy],
            0.0,
            Look::new(0.95, Ink::None, Dye::None, ho.seed + 4.0),
            0.0,
        );
    }
}

/// Floodwater round the foot of something standing in it: a silver band over its lowest part.
fn wet_foot(stand: &mut Stand, v: View, at: [f32; 2], half: f32, depth: f32, seed: f32) {
    let c = v.px(at);
    let (hw, d) = (half * v.u, depth * v.u);
    let band = [
        [c[0] - hw, c[1] - d],
        [c[0] - hw * 0.3, c[1] - d * 1.1],
        [c[0] + hw * 0.4, c[1] - d * 0.92],
        [c[0] + hw, c[1] - d],
        [c[0] + hw * 1.05, c[1] + 2.0 * v.ppp],
        [c[0] - hw * 1.05, c[1] + 2.0 * v.ppp],
    ];
    stand.piece(
        &band,
        c,
        0.0,
        Look::new(0.66, Ink::Ripple, Dye::Ice, seed + 9.0).wet(1.0),
        0.0,
    );
}

/// A gauge stake on the slope, painted in bands, the water standing up it as the level rises.
fn stake(stand: &mut Stand, go: &Go, v: View, st: [f32; 2], k: usize) {
    let r = &go.river;
    let (y, up) = (st[0], st[1]);
    let foot = [r.left_at(y) - r.slope * up, y];
    let f = v.px(foot);
    let hp = 0.075 * v.u;
    let w = 2.4 * v.ppp;
    stand.piece(
        &bar(f, [f[0], f[1] - hp], w),
        f,
        0.0,
        Look::new(0.93, Ink::None, Dye::None, 40.0 + k as f32),
        0.7,
    );
    for b in 0..4 {
        let (a0, a1) = (0.12 + 0.22 * b as f32, 0.23 + 0.22 * b as f32);
        let p0 = [f[0], f[1] - hp * a0];
        let p1 = [f[0], f[1] - hp * a1];
        stand.piece(
            &bar(p0, p1, w),
            f,
            0.0,
            Look::new(0.16, Ink::None, Dye::Red, 44.0 + b as f32),
            0.0,
        );
    }
    // the water round it, as deep on it as the level stands above its foot
    let depth = (go.level_at(y) - up).max(0.0);
    if depth > 0.0 {
        let d = (depth / (1.0 - up).max(0.2)).min(1.0) * hp * 0.9;
        let band = rect([f[0] - w * 2.2, f[1] - d], [f[0] + w * 2.2, f[1] + w]);
        stand.piece(
            &band,
            f,
            0.0,
            Look::new(0.45, Ink::Ripple, Dye::River, 48.0).wet(1.0),
            0.0,
        );
    }
}

/// The sappers' charges by the bank below the village, and those in the air.
fn charges(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let d = v.px(go.river.depot);
    let plank = rect(
        [d[0] - 9.0 * v.ppp, d[1] - 1.5 * v.ppp],
        [d[0] + 9.0 * v.ppp, d[1] + 2.5 * v.ppp],
    );
    stand.piece(
        &plank,
        d,
        0.0,
        Look::new(0.4, Ink::Planks, Dye::Wood, 50.0),
        0.5,
    );
    let left = go.charges + go.throws.len() as u32;
    for k in 0..CHARGES.min(left).min(go.charges) {
        let x = d[0] + (k as f32 - 1.0) * 5.5 * v.ppp;
        let cyl = rect(
            [x - 2.2 * v.ppp, d[1] - 9.0 * v.ppp],
            [x + 2.2 * v.ppp, d[1] - 1.0 * v.ppp],
        );
        stand.piece(
            &cyl,
            [x, d[1]],
            0.0,
            Look::new(0.5, Ink::None, Dye::Red, 51.0 + k as f32),
            0.8,
        );
        let fuse = bar(
            [x, d[1] - 9.0 * v.ppp],
            [x + 1.5 * v.ppp, d[1] - 12.0 * v.ppp],
            0.8 * v.ppp,
        );
        stand.piece(
            &fuse,
            [x, d[1]],
            0.0,
            Look::new(0.12, Ink::None, Dye::None, 55.0),
            0.0,
        );
    }
    for th in &go.throws {
        let (p, up) = go.throw_at(th);
        let c = v.px(p);
        let lift = 1.0 + 6.0 * up;
        let r = (3.0 + 1.5 * up) * v.ppp;
        let spin = th.t * 14.0;
        let a = [c[0] + spin.cos() * r, c[1] + spin.sin() * r];
        let b = [c[0] - spin.cos() * r, c[1] - spin.sin() * r];
        stand.piece(
            &bar(a, b, 4.2 * v.ppp),
            c,
            spin,
            Look::new(0.5, Ink::None, Dye::Red, 56.0),
            lift,
        );
        // the fuse's sparks
        star([b[0], b[1]], 2.6 * v.ppp, 5, th.t * 20.0, &mut s.a);
        stand.piece(
            &s.a,
            b,
            0.0,
            Look::new(0.98, Ink::None, Dye::None, 57.0),
            lift,
        );
    }
}

/// The first steamer of the season, out from the village once the river is clear.
fn steamer(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let r = &go.river;
    let y = r.village[1] - 0.1 + go.steamer;
    if y > r.size[1] + 0.1 {
        return;
    }
    let x = r.left_at(y) + 0.09;
    let c = v.px([x, y]);
    let (l, w) = (0.11 * v.u, 0.035 * v.u);
    s.a.clear();
    s.a.extend([
        [c[0] - w * 0.5, c[1] - l * 0.4],
        [c[0], c[1] - l * 0.55],
        [c[0] + w * 0.5, c[1] - l * 0.4],
        [c[0] + w * 0.5, c[1] + l * 0.45],
        [c[0] - w * 0.5, c[1] + l * 0.45],
    ]);
    stand.piece(
        &s.a,
        c,
        0.0,
        Look::new(0.92, Ink::None, Dye::None, 60.0),
        1.0,
    );
    let house = rect(
        [c[0] - w * 0.3, c[1] - l * 0.15],
        [c[0] + w * 0.3, c[1] + l * 0.3],
    );
    stand.piece(
        &house,
        c,
        0.0,
        Look::new(0.55, Ink::Planks, Dye::Wood, 61.0),
        1.2,
    );
    let funnel = rect(
        [c[0] - w * 0.12, c[1] - l * 0.05],
        [c[0] + w * 0.12, c[1] + l * 0.08],
    );
    stand.piece(
        &funnel,
        c,
        0.0,
        Look::new(0.2, Ink::None, Dye::Red, 62.0),
        1.6,
    );
    for k in 0..4 {
        let age = k as f32 * 0.6 + (go.steamer * 30.0) % 0.6;
        let p = [
            c[0] + age * 2.0 * v.ppp,
            c[1] - l * 0.1 - age * 14.0 * v.ppp,
        ];
        blob(
            p,
            (3.0 + 3.5 * age) * v.ppp,
            10,
            age,
            63.0 + k as f32,
            0.4,
            &mut s.a,
        );
        stand.piece(
            &s.a,
            p,
            0.0,
            Look::new(0.3, Ink::None, Dye::Smoke, 63.0 + k as f32),
            1.4,
        );
    }
}
