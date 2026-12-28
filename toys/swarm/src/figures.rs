//! The figures' sheet, drawn anew for every drawing (twelve a second, each shot for two frames): the
//! swarm's mass of bees, the scouts dancing on it, flying out and back, crowding the boxes' fronts, the
//! head-butts, the piping, and at the end the swarm in the air pouring into its new home. Painted in the
//! same way as the ground (paraffin where a figure is light, ink over all), then double-exposed over it.

use crate::brush::{crayon, ink, Brush};
use crate::hive::{Hive, State, Swarm, CIRCUIT, QUORUM, SITES};
use crate::layout::Layout;
use std::f64::consts::{PI, TAU};

/// A circuit a finger danced: where, for which box, when.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub site: usize,
    pub at: [f64; 2],
    pub t0: f64,
}

/// A head-butt: where the dancer was, whose scout butted her, when.
#[derive(Clone, Copy, Debug)]
pub struct Butt {
    pub at: [f64; 2],
    pub site: usize,
    pub by: usize,
    pub t0: f64,
}

pub struct View<'a> {
    pub hive: &'a Hive,
    pub l: &'a Layout,
    pub t: f64,
    pub dances: &'a [Shown],
    pub butts: &'a [Butt],
    /// how much of the swarm hangs on the mount (0 gone, 1 all)
    pub form: f64,
    /// the swarm's flight, when it is in the air: its box (None for a split) and how long it has flown
    pub flying: Option<(Option<usize>, f64)>,
    /// a new swarm arriving: 0 just begun, 1 settled (None when it isn't)
    pub arriving: Option<f64>,
    pub drawing: i64,
}

fn rot(d: [f64; 2], a: f64) -> [f64; 2] {
    let (c, s) = (a.cos(), a.sin());
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}

fn add(p: [f64; 2], d: [f64; 2], k: f64) -> [f64; 2] {
    [p[0] + d[0] * k, p[1] + d[1] * k]
}

/// A bee seen in the mass: her body only, gold crayon in two bands with the ink between, the wings folded
/// under the next bee's.
pub fn body(b: &mut Brush, p: [f64; 2], dir: [f64; 2], s: f64) {
    b.crayon = crayon::AMBER;
    b.rub(add(p, dir, -s * 0.1), add(p, dir, -s * 0.2), s * 0.17, 0.85);
    b.rub(
        add(p, dir, -s * 0.32),
        add(p, dir, -s * 0.4),
        s * 0.14,
        0.85,
    );
    b.crayon = crayon::BROWN;
    b.rub_patch(add(p, dir, s * 0.08), s * 0.13, 0.7);
}

/// One bee, heading `dir`, `s` long: wings folded (`open` 0) to spread (1), or a blur in flight. Her
/// abdomen's gold bands are crayon and its dark bands the ink left between them; her paint dot (her box's
/// colour) on the thorax.
pub fn bee(
    b: &mut Brush,
    p: [f64; 2],
    dir: [f64; 2],
    s: f64,
    open: f64,
    fly: bool,
    dot: Option<usize>,
) {
    let side = [-dir[1], dir[0]];
    // the wings in paraffin: they stay the lightest thing on her
    b.crayon = crayon::PARAFFIN;
    if fly {
        for sgn in [-1.0, 1.0] {
            let w = add(add(p, side, sgn * s * 0.3), dir, s * 0.02);
            b.rub_patch(w, s * 0.2, 0.55);
        }
    } else {
        let spread = 0.35 + 0.9 * open;
        for sgn in [-1.0, 1.0] {
            let back = rot([-dir[0], -dir[1]], sgn * spread);
            let root = add(p, dir, s * 0.06);
            b.rub(root, add(root, back, s * 0.4), s * 0.1, 0.7);
        }
    }
    b.crayon = crayon::GOLD;
    b.rub(add(p, dir, -s * 0.1), add(p, dir, -s * 0.17), s * 0.19, 1.0);
    b.rub(
        add(p, dir, -s * 0.27),
        add(p, dir, -s * 0.31),
        s * 0.17,
        1.0,
    );
    b.rub(add(p, dir, -s * 0.41), add(p, dir, -s * 0.43), s * 0.1, 1.0);
    b.crayon = crayon::AMBER;
    b.rub_patch(add(p, dir, s * 0.08), s * 0.15, 1.0);
    b.crayon = crayon::BROWN;
    b.rub_patch(add(p, dir, s * 0.27), s * 0.09, 0.6);
    if let Some(site) = dot {
        b.crayon = ink::SITE[site % SITES];
        b.rub_patch(add(p, dir, s * 0.07), s * 0.1, 1.0);
    }
    let _ = side;
}

/// A loose crayon ring, as a hand circles something.
fn circle(b: &mut Brush, c: [f64; 2], r: f64, w: f64, col: [f32; 3], hard: f32, turn: f64) {
    b.crayon = col;
    let n = 12;
    for q in 0..n {
        if q == 5 {
            continue;
        }
        let a0 = q as f64 / n as f64 * TAU + turn;
        let a1 = a0 + TAU / n as f64 * 1.05;
        let r0 = r * (1.0 + 0.06 * (q as f64 * 1.7 + turn).sin());
        b.rub(
            add(c, [a0.cos(), a0.sin()], r0),
            add(c, [a1.cos(), a1.sin()], r0),
            w,
            hard,
        );
    }
}

pub fn paint(b: &mut Brush, v: &View) {
    cluster(b, v);
    if v.flying.is_none() {
        scouts(b, v);
        fingers(b, v);
    }
    if v.flying.is_some() {
        rising(b, v);
    }
    butts(b, v);
    if let Some((site, since)) = v.flying {
        cloud(b, v, site, since);
    }
    if let Some(k) = v.arriving {
        arriving(b, v, k);
    }
}

/// The mass of bees on the mount, seething; warming before liftoff, they shiver and it glows.
fn cluster(b: &mut Brush, v: &View) {
    let l = v.l;
    let f = v.form.clamp(0.0, 1.0);
    if f <= 0.01 {
        return;
    }
    let warm = match v.hive.swarm {
        Swarm::Warming { since, .. } => (since / crate::hive::WARM).clamp(0.0, 1.0),
        _ => 0.0,
    };
    let r = l.r * f.sqrt();
    let mass = [0.34 + 0.25 * warm as f32, 0.2 + 0.04 * warm as f32, 0.09];
    b.wash(l.c, r * 0.95, mass, 0.9);
    // the mass itself: the crayon's side rubbed round and round, amber over brown, densest in the middle
    for k in 0..3 {
        b.crayon = if k == 0 { crayon::BROWN } else { crayon::AMBER };
        let rr = r * (0.9 - 0.25 * k as f64);
        b.rub_patch(l.c, rr, 0.45 + 0.12 * k as f32 + 0.2 * warm as f32);
    }
    let n = (120.0 * f) as usize;
    let mut fix = crate::brush::Rng::new(77);
    let s = l.bee * 0.78;
    let shake = 0.6 + 2.2 * warm;
    for _ in 0..n {
        let a = fix.unit() * TAU;
        let rr = fix.unit().sqrt() * 0.92;
        let head = fix.unit() * TAU;
        let p = [
            l.c[0] + a.cos() * rr * r + b.rng.signed() * shake,
            l.c[1] + a.sin() * rr * r * 0.92 + b.rng.signed() * shake,
        ];
        let turn = head + b.rng.signed() * 0.25;
        if fix.unit() < 0.25 {
            let open = 0.1 + 0.2 * b.rng.unit();
            bee(b, p, [turn.cos(), turn.sin()], s, open, false, None);
        } else {
            body(b, p, [turn.cos(), turn.sin()], s);
        }
    }
    // the piping: scouts of the chosen box running zigzags over the cluster, pressing on bee after bee
    if let Swarm::Warming { site, split, .. } = v.hive.swarm {
        for (k, who) in [Some(site), split].into_iter().flatten().enumerate() {
            for j in 0..3 {
                let ph = v.t * 0.7 + j as f64 * 2.1 + k as f64;
                let p = [
                    l.c[0] + (ph * 1.3).sin() * r * 0.6,
                    l.c[1] + (ph * 0.9 + j as f64).cos() * r * 0.5,
                ];
                let dir = [(ph * 3.0).cos(), (ph * 3.0).sin()];
                bee(b, p, dir, l.bee * 1.05, 0.0, false, Some(who));
                if (v.drawing + j) % 3 == 0 {
                    for ring in 1..3 {
                        let rr = l.bee * 0.4 * ring as f64;
                        circle(b, p, rr, 0.7, crayon::PARAFFIN, 0.85, ph);
                    }
                }
            }
        }
    }
}

/// The scouts: dancing on the swarm, in the air, at the boxes.
fn scouts(b: &mut Brush, v: &View) {
    let l = v.l;
    // the bees round each dancer make room for her: dark crayon under them all first, so she shows on the
    // gold and no dancer's clearing covers another dancer
    b.crayon = [0.13, 0.08, 0.03];
    for (_, _, at) in v.hive.dancers() {
        b.rub_patch(l.on_swarm(at), l.bee * 0.75, 0.85);
    }
    let mut at_box = [0usize; SITES];
    for s in v.hive.scouts.iter() {
        let site = s.site as usize % SITES;
        match s.state {
            State::Out | State::Back => {
                let k = (1.0 - s.left / s.span.max(1e-3)).clamp(0.0, 1.0);
                let k = if s.state == State::Out { k } else { 1.0 - k };
                let (p, t) = l.flight(site, k, s.lane);
                let dir = if s.state == State::Out {
                    t
                } else {
                    [-t[0], -t[1]]
                };
                bee(b, p, dir, l.bee * 0.95, 1.0, true, Some(site));
            }
            State::At => {
                let j = at_box[site];
                at_box[site] += 1;
                let n = &l.nests[site];
                let (p, dir) = if j < QUORUM {
                    let col = (j % 5) as f64 - 2.0;
                    let row = (j / 5) as f64;
                    let x = col * n.w * 0.15 + (s.seed % 7) as f64 * 0.4;
                    let y = -n.h * 0.18 + row * n.h * 0.15;
                    let wob = ((s.seed % 13) as f64 - 6.0) * 0.08;
                    (n.at(x, y), rot(n.up, wob + PI * ((j % 2) as f64)))
                } else {
                    // more than the front holds: in the air round the box
                    let a = v.t * 1.3 + j as f64 * 0.9;
                    let o = n.w * (0.55 + 0.1 * ((j % 3) as f64));
                    let p = n.at(a.cos() * o, a.sin() * o * 0.6 - n.h * 0.1);
                    (p, [(-a).sin(), a.cos()])
                };
                bee(b, p, dir, l.bee * 0.8, 0.2, j >= QUORUM, Some(site));
            }
            State::Dance => dancer(b, v, s.at, site, s.circuits, s.left, l.bee),
            _ => {}
        }
    }
}

/// A scout dancing: the waggle run straight toward her box, shaking side to side, then the loop back,
/// round one side and then the other.
fn dancer(b: &mut Brush, v: &View, at: [f64; 2], site: usize, circuits: u8, left: f64, s: f64) {
    let l = v.l;
    let c = l.on_swarm(at);
    let dir = l.toward(site);
    let side = [-dir[1], dir[0]];
    let u = (1.0 - left / CIRCUIT).clamp(0.0, 1.0);
    let run = s * 1.5;
    let size = s * 1.3;
    // a ring of her box's colour round her, so the table sees whose dancer she is
    circle(b, c, s * 0.9, s * 0.07, ink::SITE[site % SITES], 0.8, at[0]);
    if u < 0.5 {
        let k = u / 0.5;
        let shake = if v.drawing % 2 == 0 { 1.0 } else { -1.0 } * s * 0.16;
        let p = add(add(c, dir, (k - 0.5) * run), side, shake);
        let wob = rot(dir, shake.signum() * 0.25);
        bee(b, p, wob, size, 0.15, false, Some(site));
        // the buzz of the run, in paraffin: short dashes either side of her
        b.crayon = crayon::PARAFFIN;
        for sgn in [-1.0, 1.0] {
            let q = add(p, side, sgn * s * 0.55);
            b.rub(add(q, dir, -s * 0.2), add(q, dir, s * 0.2), 0.7, 0.9);
        }
    } else {
        let k = (u - 0.5) / 0.5;
        let sgn = if circuits.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let a = PI * k;
        let o = [
            dir[0] * (0.5 * run * a.cos()) + side[0] * sgn * 0.45 * run * a.sin(),
            dir[1] * (0.5 * run * a.cos()) + side[1] * sgn * 0.45 * run * a.sin(),
        ];
        let p = add(c, o, 1.0);
        let head = rot(dir, PI - sgn * (a - PI * 0.5) * 0.9 - PI * 0.5 * sgn);
        bee(b, p, head, size, 0.1, false, Some(site));
    }
}

/// What the fingers danced: a big scout of the player's box waggling where they touched.
fn fingers(b: &mut Brush, v: &View) {
    let l = v.l;
    for d in v.dances {
        let age = v.t - d.t0;
        if !(0.0..0.7).contains(&age) {
            continue;
        }
        let dir = l.toward(d.site);
        let side = [-dir[1], dir[0]];
        let k = age / 0.7;
        let shake = if v.drawing % 2 == 0 { 1.0 } else { -1.0 } * l.bee * 0.2;
        let p = add(add(d.at, dir, (k - 0.5) * l.bee * 1.8), side, shake);
        b.crayon = [0.13, 0.08, 0.03];
        b.rub_patch(d.at, l.bee * 1.0, 0.9);
        circle(
            b,
            d.at,
            l.bee * (1.1 + 0.5 * k),
            l.bee * 0.1,
            ink::SITE[d.site % SITES],
            0.9,
            k * 3.0,
        );
        bee(
            b,
            p,
            rot(dir, shake.signum() * 0.25),
            l.bee * 1.35,
            0.2,
            false,
            Some(d.site),
        );
        // the dance's stir in the bees round her
        let rr = l.bee * (1.4 + 1.6 * k);
        b.crayon = crayon::PARAFFIN;
        for q in 0..10 {
            let a0 = q as f64 / 10.0 * TAU + k;
            b.rub(
                add(d.at, [a0.cos(), a0.sin()], rr),
                add(d.at, [a0.cos(), a0.sin()], rr + l.bee * 0.3),
                0.8,
                0.9 * (1.0 - k as f32),
            );
        }
    }
}

/// A finger while the swarm is in the air: its player's scout lifts off from under it to join the cloud.
fn rising(b: &mut Brush, v: &View) {
    let l = v.l;
    for d in v.dances {
        let age = v.t - d.t0;
        if !(0.0..0.7).contains(&age) {
            continue;
        }
        let k = age / 0.7;
        let to = [l.c[0] - d.at[0], l.c[1] - d.at[1]];
        let len = to[0].hypot(to[1]).max(1e-6);
        let dir = [to[0] / len, to[1] / len];
        let p = add(d.at, dir, k * l.bee * 2.5);
        circle(
            b,
            d.at,
            l.bee * (0.9 + 0.8 * k),
            l.bee * 0.1,
            ink::SITE[d.site % SITES],
            0.9 * (1.0 - k as f32 * 0.6),
            k * 3.0,
        );
        bee(b, p, dir, l.bee * 1.2, 1.0, true, Some(d.site));
    }
}

/// A head-butt: the rival scout lunges into the dancer, and the dancer's light goes out.
fn butts(b: &mut Brush, v: &View) {
    let l = v.l;
    for h in v.butts {
        let age = v.t - h.t0;
        if !(0.0..0.8).contains(&age) {
            continue;
        }
        let k = age / 0.8;
        let from = l.toward(h.by);
        let lunge = if k < 0.4 {
            1.0 - k / 0.4
        } else {
            (k - 0.4) * 0.6
        };
        let p = add(h.at, from, l.bee * (0.55 + 0.9 * lunge));
        bee(
            b,
            p,
            [-from[0], -from[1]],
            l.bee * 1.15,
            0.0,
            false,
            Some(h.by),
        );
        bee(
            b,
            add(h.at, from, -l.bee * 0.3 * k),
            rot(from, PI + k),
            l.bee * 1.0,
            0.0,
            false,
            Some(h.site),
        );
        if k < 0.6 {
            // the jolt: a little star of paraffin where they meet
            let m = add(h.at, from, l.bee * 0.3);
            b.crayon = crayon::PARAFFIN;
            for q in 0..6 {
                let a = q as f64 / 6.0 * TAU + 0.3;
                let d = [a.cos(), a.sin()];
                b.rub(
                    add(m, d, l.bee * 0.25),
                    add(m, d, l.bee * (0.55 + k)),
                    0.8,
                    0.95,
                );
            }
        }
    }
}

/// The swarm in the air: up off the mount, then to its box and in at the door; or, split between two,
/// milling over the mount, unable to go.
fn cloud(b: &mut Brush, v: &View, site: Option<usize>, since: f64) {
    let l = v.l;
    let n = 420;
    let up = (since / 1.4).clamp(0.0, 1.0);
    let (centre, spread, pour) = match site {
        Some(s) => {
            let go = ((since - 1.4) / 3.4).clamp(0.0, 1.0);
            let go = go * go * (3.0 - 2.0 * go);
            let door = l.nests[s].door;
            let c = [
                l.c[0] + (door[0] - l.c[0]) * go,
                l.c[1] + (door[1] - l.c[1]) * go,
            ];
            let pour = ((since - 4.4) / 2.2).clamp(0.0, 1.0);
            (c, l.r * (0.8 + 1.2 * up) * (1.0 - 0.85 * pour), pour)
        }
        None => {
            let sway = (since * 1.7).sin() * l.r * 0.5;
            let back = ((since - 3.5) / 1.5).clamp(0.0, 1.0);
            (
                [l.c[0] + sway, l.c[1] - sway * 0.5],
                l.r * (0.8 + 1.4 * up) * (1.0 - 0.6 * back),
                0.0,
            )
        }
    };
    let mut fix = crate::brush::Rng::new(4242);
    let left = (n as f64 * (1.0 - pour * pour)) as usize;
    for i in 0..left {
        let a = fix.unit() * TAU + v.t * (0.6 + fix.unit()) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let rr = (fix.unit() + fix.unit() + fix.unit()) / 3.0 * 1.6;
        let p = [
            centre[0] + a.cos() * rr * spread + b.rng.signed() * 1.5,
            centre[1] + a.sin() * rr * spread * 0.8 + b.rng.signed() * 1.5,
        ];
        let dir = [-a.sin(), a.cos()];
        bee(b, p, dir, l.bee * 0.6, 1.0, true, None);
    }
    if let Some(s) = site {
        // the last of them going in at the door
        if pour > 0.0 && pour < 1.0 {
            let door = l.nests[s].door;
            for i in 0..14 {
                let k = ((i as f64 / 14.0) + v.t * 1.5).fract();
                let a = i as f64 * 2.4;
                let p = [
                    door[0] + a.cos() * l.bee * 2.5 * (1.0 - k),
                    door[1] + a.sin() * l.bee * 2.5 * (1.0 - k),
                ];
                bee(b, p, [-a.cos(), -a.sin()], l.bee * 0.6, 1.0, true, None);
            }
        }
    }
}

/// A new swarm arriving on the mount: bees coming in from every side of the table to hang together.
fn arriving(b: &mut Brush, v: &View, k: f64) {
    let l = v.l;
    let mut fix = crate::brush::Rng::new(99);
    let far = l.size[0].max(l.size[1]) * 0.6;
    for _ in 0..90 {
        let a = fix.unit() * TAU;
        let late = fix.unit() * 0.5;
        let j = ((k - late) / 0.5).clamp(0.0, 1.0);
        if j >= 1.0 {
            continue;
        }
        let rr = l.r * 0.5 + (far - l.r * 0.5) * (1.0 - j);
        let p = [l.c[0] + a.cos() * rr, l.c[1] + a.sin() * rr];
        bee(b, p, [-a.cos(), -a.sin()], l.bee * 0.65, 1.0, true, None);
    }
}
