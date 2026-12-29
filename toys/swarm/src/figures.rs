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
    /// a player's finger gave it (not the bees themselves)
    pub by_finger: bool,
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
    /// a comb being filled now: its box, which of its three, and how far (0..1)
    pub filling: Option<(usize, usize, f64)>,
    /// the match's winner, shown big: its seat and how far it has grown (0..1)
    pub winner: Option<(usize, f64)>,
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
    if let Some((site, which, k)) = v.filling {
        filling(b, v, site, which, k);
    }
    if let Some((site, k)) = v.winner {
        winner(b, v, site, k);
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
    // the dances drawn whole: the fingers' first, then each bee's whose figure has room among them; the
    // rest dance without one, so the middle stays a few clear figures a finger can pick out
    let mut room = Room::default();
    for d in v.dances {
        if (0.0..0.9).contains(&(v.t - d.t0)) {
            room.take(d.at, l.bee * 2.6);
        }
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
                if j < QUORUM {
                    // standing on the board, one to a place, facing the box
                    let wob = ((s.seed % 13) as f64 - 6.0) * 0.06;
                    let p = n.slots[j];
                    bee(b, p, rot(n.up, wob), n.slot * 0.92, 0.25, false, Some(site));
                } else {
                    // more than the board holds: in the air round the box
                    let a = v.t * 1.3 + j as f64 * 0.9;
                    let o = n.w * (0.55 + 0.1 * ((j % 3) as f64));
                    let p = n.at(a.cos() * o, a.sin() * o * 0.6 + n.h * 0.1);
                    bee(
                        b,
                        p,
                        [(-a).sin(), a.cos()],
                        l.bee * 0.8,
                        0.2,
                        true,
                        Some(site),
                    );
                }
            }
            State::Dance => {
                let whole = room.take(l.on_swarm(s.at), l.bee * FIGURE);
                dancer(b, v, s.at, site, s.circuits, s.left, whole);
            }
            _ => {}
        }
    }
}

/// A bee's figure-eight's length, in bee lengths.
const FIGURE: f64 = 1.8;

/// The figures already drawn on the swarm this drawing, so another is drawn only where it has room.
#[derive(Default)]
struct Room {
    at: [[f64; 3]; 16],
    n: usize,
}

impl Room {
    /// Take room for a figure of length `len` at `c`, if no figure there already crowds it.
    fn take(&mut self, c: [f64; 2], len: f64) -> bool {
        let clear = self.at[..self.n]
            .iter()
            .all(|o| (c[0] - o[0]).hypot(c[1] - o[1]) > (len + o[2]) * 0.9);
        if clear && self.n < self.at.len() {
            self.at[self.n] = [c[0], c[1], len];
            self.n += 1;
            true
        } else {
            false
        }
    }
}

/// Where a dancer is `u` (0..1) through one circuit of her figure-eight: the waggle run straight toward
/// her box, then the loop back round side `sgn`, most of a circle beside the run, so the two loops make an
/// eight with the run across its waist. Her place and heading.
fn eight(c: [f64; 2], dir: [f64; 2], len: f64, u: f64, sgn: f64) -> ([f64; 2], [f64; 2]) {
    let side = [-dir[1] * sgn, dir[0] * sgn];
    let u = u.clamp(0.0, 1.0);
    if u < 0.45 {
        return (add(c, dir, (u / 0.45 - 0.5) * len), dir);
    }
    // the loop's middle beside the run, its circle through both ends of the run
    let (half, d) = (0.5 * len, 0.32 * len);
    let rr = half.hypot(d);
    let from = (-d).atan2(half);
    let span = TAU - 2.0 * half.atan2(d);
    let f = from + span * (u - 0.45) / 0.55;
    let mid = add(c, side, d);
    let at = add(add(mid, dir, rr * f.cos()), side, rr * f.sin());
    let t = [
        -dir[0] * f.sin() + side[0] * f.cos(),
        -dir[1] * f.sin() + side[1] * f.cos(),
    ];
    (at, t)
}

/// The figure-eight's trail in crayon: the run as a zigzag (the waggle), carried on past the loops as a
/// line with an arrow's head toward the box; the two loops either side. Dark crayon goes under it all so it
/// stands on the gold. `now`, for a dance going on, is how far she is through this circuit and on which
/// side she loops back: what she has run of it is pressed hard, the rest of the figure lighter, so the
/// drawing moves with her. `broken` 0 whole, 1 knocked apart (a head-butt).
#[allow(clippy::too_many_arguments)] // a figure's place, aim, size, colour, line, state and progress
fn trail(
    b: &mut Brush,
    c: [f64; 2],
    dir: [f64; 2],
    len: f64,
    col: [f32; 3],
    w: f64,
    broken: f64,
    now: Option<(f64, f64)>,
) {
    let side = [-dir[1], dir[0]];
    // (knocked apart, the crayon fades out with it, so a busy cluster's butts don't tangle)
    let hard = 0.95 * (1.0 - broken as f32 * 0.85);
    let scatter =
        |b: &mut Brush, p: [f64; 2]| add(p, [b.rng.signed(), b.rng.signed()], len * 0.35 * broken);
    // the bees make room along the figure: dark crayon under its lines
    if broken < 0.5 {
        b.crayon = [0.13, 0.08, 0.03];
        b.rub(
            add(c, dir, -0.55 * len),
            add(c, dir, 0.95 * len),
            w * 2.6,
            0.8,
        );
        for sgn in [-1.0, 1.0] {
            for q in 0..12 {
                let (p, _) = eight(c, dir, len, 0.45 + 0.55 * q as f64 / 12.0, sgn);
                let (e, _) = eight(c, dir, len, 0.45 + 0.55 * (q as f64 + 1.0) / 12.0, sgn);
                b.rub(p, e, w * 2.4, 0.75);
            }
        }
    }
    b.crayon = col;
    // how hard each piece is pressed: what she has run of this circuit hard, the rest lighter
    let (u, cur) = now.unwrap_or((1.0, 0.0));
    let press = |at: f64, sgn: f64| -> f32 {
        if now.is_none() || (at <= u && (at < 0.45 || sgn == cur)) {
            hard
        } else {
            hard * 0.4
        }
    };
    // the run
    let zig = 7;
    let mut last = add(c, dir, -0.5 * len);
    for i in 1..=zig {
        let k = i as f64 / zig as f64;
        let o = if i == zig {
            0.0
        } else if i % 2 == 0 {
            1.0
        } else {
            -1.0
        } * len
            * 0.1;
        let p = add(add(c, dir, (k - 0.5) * len), side, o);
        if broken < 0.5 || i % 2 == 0 {
            let (a, e) = (scatter(b, last), scatter(b, p));
            b.rub(a, e, w, press(k * 0.45, 0.0));
        }
        last = p;
    }
    // past the loops, the line on toward the box and its arrow's head
    if broken < 0.3 {
        let tip = add(c, dir, 0.95 * len);
        b.rub(add(c, dir, 0.5 * len), tip, w * 0.9, hard);
        for sgn in [-1.0, 1.0] {
            let back = add(add(tip, dir, -len * 0.22), side, sgn * len * 0.15);
            b.rub(tip, back, w * 0.9, hard);
        }
    }
    // the loops
    for sgn in [-1.0, 1.0] {
        for q in 0..14 {
            if q % 2 == 1 && broken > 0.0 {
                continue;
            }
            let (ua, ue) = (q as f64 / 14.0, (q as f64 + 0.8) / 14.0);
            let (p, _) = eight(c, dir, len, 0.45 + 0.55 * ua, sgn);
            let (e, _) = eight(c, dir, len, 0.45 + 0.55 * ue, sgn);
            let (p, e) = (scatter(b, p), scatter(b, e));
            b.rub(p, e, w * 0.85, press(0.45 + 0.55 * ua, sgn) * 0.95);
        }
    }
}

/// A scout dancing: her figure-eight drawn on the bees in her box's colour, aimed at her box, and she on it
/// (`whole` false: she dances without the figure drawn, where another's has the room).
fn dancer(
    b: &mut Brush,
    v: &View,
    at: [f64; 2],
    site: usize,
    circuits: u8,
    left: f64,
    whole: bool,
) {
    let l = v.l;
    let s = if whole { l.bee } else { l.bee * 0.75 };
    let c = l.on_swarm(at);
    let dir = l.toward(site);
    let side = [-dir[1], dir[0]];
    let u = (1.0 - left / CIRCUIT).clamp(0.0, 1.0);
    let len = s * FIGURE;
    let col = ink::SITE[site % SITES];
    let sgn = if circuits.is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    if whole {
        trail(b, c, dir, len, col, s * 0.1, 0.0, Some((u, sgn)));
    }
    let (p, head) = eight(c, dir, len, u, sgn);
    if u < 0.45 {
        // the waggle: her body thrown side to side as she runs
        let shake = if v.drawing % 2 == 0 { 1.0 } else { -1.0 } * s * 0.14;
        let p = add(p, side, shake);
        bee(
            b,
            p,
            rot(head, shake.signum() * 0.3),
            s * 1.25,
            0.15,
            false,
            Some(site),
        );
        b.crayon = crayon::PARAFFIN;
        for sg in [-1.0, 1.0] {
            let q = add(p, side, sg * s * 0.55);
            b.rub(add(q, dir, -s * 0.18), add(q, dir, s * 0.18), 0.7, 0.9);
        }
    } else {
        bee(b, p, head, s * 1.2, 0.1, false, Some(site));
    }
}

/// What the fingers danced: where the finger came down, a ring of its seat's colour, and a big scout of
/// that box running one figure-eight there, aimed at the box.
fn fingers(b: &mut Brush, v: &View) {
    let l = v.l;
    for d in v.dances {
        let age = v.t - d.t0;
        if !(0.0..0.9).contains(&age) {
            continue;
        }
        let k = age / 0.9;
        let dir = l.toward(d.site);
        let side = [-dir[1], dir[0]];
        let col = ink::SITE[d.site % SITES];
        let len = l.bee * 2.6;
        circle(
            b,
            d.at,
            l.bee * (1.5 + 0.4 * k),
            l.bee * 0.12,
            col,
            0.95,
            k * 3.0,
        );
        trail(b, d.at, dir, len, col, l.bee * 0.12, 0.0, None);
        let (p, head) = eight(
            d.at,
            dir,
            len,
            k,
            if d.t0.fract() < 0.5 { 1.0 } else { -1.0 },
        );
        let shake = if k < 0.45 {
            if v.drawing % 2 == 0 {
                1.0
            } else {
                -1.0
            }
        } else {
            0.0
        } * l.bee
            * 0.18;
        bee(
            b,
            add(p, side, shake),
            rot(head, shake.signum() * 0.3),
            l.bee * 1.4,
            0.2,
            false,
            Some(d.site),
        );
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
        // her dance knocked apart: the figure-eight's crayon scattered and fading (a finger's butt drawn
        // whole, the bees' own lighter)
        if h.by_finger {
            trail(
                b,
                h.at,
                l.toward(h.site),
                l.bee * FIGURE,
                ink::SITE[h.site % SITES],
                l.bee * 0.1,
                0.3 + 0.7 * k,
                None,
            );
        }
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

/// A comb filling beside the box the swarm moved into: gold rubbed into its cells from the bottom up, and a
/// ring of the box's colour going out from it once.
fn filling(b: &mut Brush, v: &View, site: usize, which: usize, k: f64) {
    let n = &v.l.nests[site % v.l.nests.len()];
    let Some(&c) = n.combs.get(which) else {
        return;
    };
    let col = ink::SITE[site % SITES];
    let turn = n.up[1].atan2(n.up[0]);
    let grow = 1.0 + 0.35 * (k * PI).sin();
    b.press = (k as f32 * 1.4).min(1.0);
    crate::ground::comb(b, c, n.comb * grow, turn, col, true);
    b.press = 1.0;
    if k < 0.8 {
        circle(
            b,
            c,
            n.comb * (1.3 + 2.5 * k),
            n.comb * 0.08,
            col,
            0.9 * (1.0 - k as f32),
            k,
        );
    }
    // the last bees in, onto it
    for i in 0..6 {
        let a = i as f64 * 1.05 + v.t * 2.0;
        let p = add(c, [a.cos(), a.sin()], n.comb * (1.4 - k));
        bee(b, p, [-a.cos(), -a.sin()], v.l.bee * 0.6, 1.0, true, None);
    }
}

/// The match won: the winner's three combs big in the middle of the table where the swarm hung, upright
/// for that player, in a ring of their colour, bees all over them.
fn winner(b: &mut Brush, v: &View, site: usize, k: f64) {
    let l = v.l;
    let n = &l.nests[site % l.nests.len()];
    let col = ink::SITE[site % SITES];
    let g = (k * k * (3.0 - 2.0 * k)).clamp(0.0, 1.0);
    let r = l.r * 0.42 * g;
    if r < 1.0 {
        return;
    }
    let turn = n.up[1].atan2(n.up[0]);
    b.wash(l.c, l.r * 1.6 * g, [0.05, 0.04, 0.02], 0.9);
    b.crayon = col;
    for ring in 0..3 {
        let rr = l.r * (1.25 + 0.1 * ring as f64) * g;
        circle(b, l.c, rr, l.bee * 0.16, col, 0.95, v.t * 0.3 + ring as f64);
    }
    for j in 0..3 {
        let x = (j as f64 - 1.0) * r * 2.25;
        let c = add(l.c, n.right, x);
        crate::ground::comb(b, c, r, turn, col, true);
    }
    // the colony on its new combs
    let mut fix = crate::brush::Rng::new(321);
    for i in 0..40 {
        let a = fix.unit() * TAU + v.t * 0.4 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let rr = l.r * (0.9 + 0.5 * fix.unit()) * g;
        let p = [l.c[0] + a.cos() * rr, l.c[1] + a.sin() * rr * 0.8];
        bee(
            b,
            p,
            [-a.sin(), a.cos()],
            l.bee * 0.7,
            1.0,
            i % 3 != 0,
            Some(site),
        );
    }
}
