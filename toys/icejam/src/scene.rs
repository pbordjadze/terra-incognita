//! What is laid on the stand for one drawing, from the bottom up: the card of the land, the bank's slope
//! cut in bands, the river's sheet (slid down under the camera as the current runs), the island and its
//! shoal, the flood, the floes and their pressure ridges, then what stands up off the map (`town.rs`).

use crate::go::{Go, Ground, MARK_S};
use crate::ice::FLOW;
use crate::stand::{bar, blob, hash, Dye, Ink, Look, Stand};
use crate::town::{standing, star, water_look};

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
    pub(crate) a: Vec<[f32; 2]>,
    pub(crate) b: Vec<[f32; 2]>,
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
    marks(stand, go, v, s);
    stand.layer();
    standing(stand, go, v, s);
    stand.layer();
}

pub fn rect(a: [f32; 2], b: [f32; 2]) -> [[f32; 2]; 4] {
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
    sheets(stand, go, v, s);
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
        let tone = if band % 2 == 0 { 0.6 } else { 0.82 };
        let ink = if band % 2 == 0 { Ink::Hatch } else { Ink::None };
        stand.ribbon(
            &s.a,
            &s.b,
            [0.0, 0.0],
            Look::new(tone, ink, Dye::Bank, 4.0 + band as f32),
            0.25,
        );
    }
    // the bank darkened where the water has stood this spring: the wet mark above the water's edge
    let wet = go.mark + 0.04;
    edges(
        go,
        v,
        &mut s.a,
        &mut s.b,
        |y| r.left_at(y) - r.up_bank(go.level_at(y).max(wet * smooth_at(go, y))),
        |y| r.left_at(y) + 0.004,
    );
    stand.ribbon(
        &s.a,
        &s.b,
        [0.0, 0.0],
        Look::new(0.3, Ink::Hatch, Dye::Bank, 8.0).wet(1.0).flat(),
        0.0,
    );
}

/// How much of the reach's level stands at `y` (0 below the narrows, 1 behind the jam).
fn smooth_at(go: &Go, y: f32) -> f32 {
    let t = ((go.river.narrows + 0.08 - y) / 0.3).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The terrace cut from several big sheets laid across one another on the diagonal, each its own paper
/// (ochre, sand, a hatched brown), their edges and shadows showing: the ground of a constructivist page.
fn sheets(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let r = &go.river;
    let h = r.size[1];
    let mut y = -0.15;
    let mut k = 0;
    while y < h + 0.1 && k < 8 {
        let tall = 0.24 + 0.2 * hash(r.seed as f32, k as f32);
        let lean = 0.1 + 0.12 * hash(r.seed as f32 + 3.0, k as f32);
        let edge = |y: f32| r.crest_at(y.clamp(0.0, h)) - 0.04;
        s.a.clear();
        s.a.extend([
            [-0.12, y + lean],
            [edge(y), y],
            [edge(y + tall), y + tall],
            [-0.12, y + tall + lean],
        ]);
        let pts: Vec<[f32; 2]> = s.a.iter().map(|p| v.px(*p)).collect();
        let (tone, ink, dye) = match k % 3 {
            0 => (0.9, Ink::None, Dye::Sand),
            1 => (0.8, Ink::Hatch, Dye::Earth),
            _ => (0.86, Ink::Dots, Dye::Earth),
        };
        let look = Look::new(tone, ink, dye, 90.0 + k as f32 + r.seed as f32 * 0.01);
        stand.piece(&pts, pts[0], 0.0, look, 0.5);
        y += tall * (0.75 + 0.35 * hash(r.seed as f32 + 7.0, k as f32));
        k += 1;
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
        |y| r.left_at(y) - r.up_bank(go.level_at(y)),
        |y| r.right_at(y) + go.level_at(y) * r.slope_right,
    );
    // the painted sheet slides down under the camera with the current (a pan of the stand's background)
    let run = (t * FLOW * 0.8 * go.surge.min(2.5) * v.u) % (900.0 * v.ppp);
    stand.ribbon(&s.a, &s.b, [0.0, -run], water_look(9.0), 0.0);
    // the water's edge as it climbs the bank: a broken line of white foam and slush
    let edge = |y: f32| r.left_at(y) - r.up_bank(go.level_at(y));
    edges(
        go,
        v,
        &mut s.a,
        &mut s.b,
        |y| edge(y) - 0.005,
        |y| edge(y) + 0.009,
    );
    if go.flood_r <= 0.0 {
        let foam = Look::new(0.95, Ink::Ripple, Dye::Ice, 10.0).flat();
        stand.ribbon(&s.a, &s.b, [0.0, -run], foam, 0.0);
    }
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

/// The flood: the river's own water spreading over the terrace from where it topped the crest.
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
    stand.piece(&s.a, v.px(b), 0.4, water_look(21.0).flat(), 0.0);
}

fn floes(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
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
        // every floe the same white paper (the dark lines, not its colour, show which carries the jam); a
        // floe left in the streets a little dirtier, white on the flood's dark water
        let tone = if f.stranded { 0.86 } else { 0.95 };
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

/// The force chains as pressure ridges: where two floes (or a floe and the shore) press hard, a dark line
/// of crushed ice runs between them, centre to centre, as the bright fringes run through a loaded disc of
/// photoelastic plastic; where a chain meets the shore the ice piles up in black and white rubble. The
/// lines meet in the floe that holds the jam.
fn ridges(stand: &mut Stand, go: &Go, v: View) {
    // only the contacts carrying a good share of the strongest: the chains, not every touch in the pile
    let floor = go.line_floor();
    let most = go
        .ice
        .contacts
        .iter()
        .map(|c| c.force)
        .fold(floor, f32::max);
    for c in &go.ice.contacts {
        if c.force < floor {
            continue;
        }
        let Some(a) = go.ice.floes.get(c.a) else {
            continue;
        };
        let k = (c.force / most.max(1.0)).clamp(0.0, 1.0);
        let other = c.b.and_then(|b| go.ice.floes.get(b));
        let seed = a.seed + other.map_or(0.0, |b| b.seed);
        let to = other.map_or(c.at, |b| b.p);
        let line = bar(v.px(a.p), v.px(to), (1.8 + 4.2 * k) * v.ppp);
        let look = Look::new(0.07, Ink::None, Dye::None, seed).flat();
        stand.piece(&line, v.px(a.p), 0.0, look, 0.4);
        let chips = if other.is_some() {
            2
        } else {
            5 + (k * 4.0) as usize
        };
        rubble(stand, v, c, k, seed, chips);
    }
}

/// Chips of crushed ice piled along a contact, black and white.
fn rubble(stand: &mut Stand, v: View, c: &crate::ice::Contact, k: f32, seed: f32, chips: usize) {
    let at = v.px(c.at);
    let t = [-c.n[1], c.n[0]];
    let half = (6.0 + 10.0 * k) * v.ppp;
    for j in 0..chips {
        let u = -1.0 + 2.0 * (j as f32 + 0.5) / chips as f32;
        let off = (hash(seed, j as f32 + 7.0) - 0.5) * (2.0 + 3.0 * k) * v.ppp;
        let p = [
            at[0] + t[0] * half * u + c.n[0] * off,
            at[1] + t[1] * half * u + c.n[1] * off,
        ];
        let size = (2.6 + 3.6 * k) * v.ppp * (0.7 + 0.6 * hash(seed, j as f32));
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
            Look::new(tone, Ink::None, Dye::None, seed + j as f32).flat(),
            0.7,
        );
    }
}

/// Each touch's mark, cut at once: on the water a broken ring of foam spreading ("not there"), on the
/// ice a bright ring snapping tight round the floe ("this one"), on the land a puff of dust.
fn marks(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    for (k, (p, age, on)) in go.marks.iter().enumerate() {
        let c = v.px(*p);
        let u = (age / MARK_S).clamp(0.0, 1.0);
        let seed = 200.0 + k as f32 + p[0] * 31.0;
        let (r, w, n, tone) = match on {
            Ground::Water => ((0.02 + 0.1 * u.sqrt()) * v.u, 4.5 * (1.0 - u), 16, 0.97),
            Ground::Ice => {
                let f = go.ice.at(*p, 0.01).map_or(0.03, |i| go.ice.floes[i].r);
                (
                    (f + 0.012 + 0.04 * (1.0 - u).powi(2)) * v.u,
                    4.5 * (1.0 - u),
                    18,
                    0.98,
                )
            }
            Ground::Land => ((0.015 + 0.06 * u.sqrt()) * v.u, 5.0 * (1.0 - u), 10, 0.12),
        };
        if w * v.ppp < 0.4 * v.ppp {
            continue;
        }
        // under the ring, what the finger stirred: a splash of paler water, or a puff of dust
        let fade = (1.0 - u).powi(2);
        let (puff, puff_look) = match on {
            Ground::Water => (
                (0.03 + 0.05 * u.sqrt()) * v.u * fade.sqrt(),
                Look::new(0.62, Ink::Ripple, Dye::River, seed)
                    .wet(1.0)
                    .flat(),
            ),
            Ground::Land => (
                (0.03 + 0.05 * u.sqrt()) * v.u * fade.sqrt(),
                Look::new(0.55, Ink::Dots, Dye::Earth, seed),
            ),
            Ground::Ice => (0.0, Look::new(0.98, Ink::None, Dye::Ice, seed).flat()),
        };
        if puff > 2.0 * v.ppp {
            blob(c, puff, 14, seed, seed, 0.6, &mut s.a);
            stand.piece(&s.a, c, 0.0, puff_look, 0.6);
        }
        for j in 0..n {
            // a dash of the ring, every other gap a little wider (torn bits of foam or dust)
            let a0 = std::f32::consts::TAU * (j as f32 + 0.15 * hash(seed, j as f32)) / n as f32;
            let a1 =
                a0 + std::f32::consts::TAU / n as f32 * (0.55 + 0.2 * hash(seed + 1.0, j as f32));
            let rr = r * (0.92 + 0.16 * hash(seed + 2.0, j as f32));
            let q0 = [c[0] + a0.cos() * rr, c[1] + a0.sin() * rr];
            let q1 = [c[0] + a1.cos() * rr, c[1] + a1.sin() * rr];
            let dye = if matches!(on, Ground::Land) {
                Dye::Earth
            } else {
                Dye::Ice
            };
            stand.piece(
                &bar(q0, q1, w * v.ppp),
                q0,
                0.0,
                Look::new(tone, Ink::None, dye, seed + j as f32).flat(),
                1.2,
            );
        }
    }
}
