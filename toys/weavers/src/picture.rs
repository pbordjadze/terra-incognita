//! What is drawn again for every exposure, over the inked tree and the thatch: the colony's weavers and
//! yours and your friends', the genet, the pygmy falcon, the marks a weaver leaves where it just did
//! something (a flick of its ink where its straw went in, a burst where it pecked, the little lines of
//! a call), and at night the chambers judged: warm ones washed with ember and full of sleeping heads,
//! cold ones rimmed with frost.

use crate::birds::Weaver;
use crate::day::{self, Phase};
use crate::game::Game;
use crate::ink::{self, pen, Pose, View, WHITE};
use crate::nest::{self, CHAMBERS};
use crate::night;
use toy_kit::paint::Painter;

/// The weavers' drawn size (body to bill, world units; larger than life, to be seen).
pub const BIRD: f64 = 0.045;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Flick,
    Burst,
    Call,
    /// where a weaver was sent: the animator's pencil marking the place first
    Aim,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: [f64; 2],
    pub owner: u8,
    pub t0: f64,
    pub kind: Kind,
}

/// How each chamber came out at night: when it was judged, and whether warm.
#[derive(Clone, Copy, Debug, Default)]
pub struct Judged {
    pub at: Option<f64>,
    pub warm: bool,
}

pub struct Scene<'a> {
    pub game: &'a Game,
    pub view: &'a View,
    /// the exposure's time (shot on twos: twelve drawings a second)
    pub t: f64,
    pub marks: &'a [Mark],
    pub judged: &'a [Judged; CHAMBERS],
    /// the night's count, once made: (warm, of, when)
    pub count: Option<(u32, u32, f64)>,
    /// the chamber opened this dawn, and when
    pub opened: Option<(usize, f64)>,
    /// the drawing's number, for the boil (0 when motion is reduced)
    pub boil: u32,
}

/// The sky's figures, drawn before the tree so it stands in front of them.
pub fn sky(p: &mut Painter, s: &Scene) {
    let d = s.game.d();
    let (day_l, _dusk, night) = day::light(d);
    if day_l > 0.05 && d < day::NIGHT {
        ink::sun(
            p,
            s.view,
            day::sun(d),
            day_l as f32,
            (s.t * 0.6).floor() * 0.07,
        );
    }
    ink::night_sky(p, s.view, night as f32, s.t);
}

/// Everything over the tree and the thatch.
pub fn over(p: &mut Painter, s: &Scene) {
    let d = s.game.d();
    let (_, _, night) = day::light(d);
    night::chambers(p, s, night);
    falcon(p, s, night);
    colony(p, s, d);
    genet(p, s);
    weaver(p, s, &s.game.me);
    for f in &s.game.friends {
        weaver(p, s, f);
    }
    marks(p, s);
    night::opening(p, s);
    night::moving_in(p, s);
    frost(p, s, night);
}

fn falcon(p: &mut Painter, s: &Scene, night: f64) {
    if night > 0.6 {
        return;
    }
    let d = nest::door(9);
    let bob = if (s.t * 0.5).fract() < 0.1 {
        0.002
    } else {
        0.0
    };
    let j = ink::jig(s.boil, 3.0, 3.0);
    ink::falcon(
        p,
        s.view,
        [
            d[0] + 0.03 + 0.0012 * j[0],
            d[1] - 0.03 + bob + 0.0012 * j[1],
        ],
        0.034,
        (1.0 - night / 0.6) as f32,
    );
}

fn colony(p: &mut Painter, s: &Scene, d: f64) {
    let g = s.game;
    let beat = (s.t * 12.0).floor() / 12.0;
    let taken: Vec<usize> = (0..CHAMBERS).filter(|&k| g.nest.taken(k)).collect();
    for b in 0..day::COLONY {
        let home = day::perch(b);
        let door = nest::door(taken.get(b % taken.len().max(1)).copied().unwrap_or(4));
        let (at, dir, carrying, flying, a) = if (day::DUSK..day::DUSK + 3.5).contains(&d) {
            let f = ((d - day::DUSK - 0.3 * (b % 4) as f64) / 2.2).clamp(0.0, 1.0);
            (
                day::arc(home, door, f, 0.03),
                (door[0] - home[0]).signum(),
                false,
                f > 0.0 && f < 1.0,
                (1.0 - day::smooth((f - 0.85) / 0.15)) as f32,
            )
        } else if d >= day::WAKE {
            // dawn: out of the doors one after another, up onto the branches
            let f = (d - day::WAKE - 0.22 * b as f64) / 1.4;
            if f <= 0.0 {
                continue;
            }
            let f = f.min(1.0);
            (
                day::arc(door, home, f, 0.08),
                (home[0] - door[0]).signum(),
                false,
                f < 1.0,
                day::smooth(f / 0.12) as f32,
            )
        } else if d >= day::DUSK + 3.5 {
            continue;
        } else {
            let fl = day::colony_bird(b, d, g.round, &g.nest.inside, g.on[1]);
            (fl.at, fl.dir, fl.carrying, fl.flying, 1.0)
        };
        if a <= 0.01 {
            continue;
        }
        let (at, dir, flying, carrying) = match mobbing(s, b) {
            Some((m, w, head)) => {
                scold(p, s, m, head, b);
                let at = [at[0] + (m[0] - at[0]) * w, at[1] + (m[1] - at[1]) * w];
                let dir = if w > 0.5 {
                    (head[0] - at[0]).signum()
                } else {
                    dir
                };
                (at, dir, true, carrying && w < 0.5)
            }
            None => (at, dir, flying, carrying),
        };
        let pose = Pose {
            at,
            dir,
            owner: 0,
            flying,
            beat: beat * 8.0 + b as f64 * 0.37,
            carry: if carrying { 1.0 } else { 0.0 },
            inked: a as f64,
            size: BIRD,
            fluffed: false,
            boil: s.boil.wrapping_add(b as u32 * 7919),
        };
        ink::weaver(p, s.view, &pose);
    }
}

/// The colony's birds that leave their errands to mob the genet once it is well up the trunk (the first
/// five), and chase it as it is driven off: where colony bird `b` flies, how far it has left its errand
/// (0..1), and the genet's head.
fn mobbing(s: &Scene, b: usize) -> Option<([f64; 2], f64, [f64; 2])> {
    const MOB: usize = 5;
    if b >= MOB {
        return None;
    }
    let sn = &s.game.genet;
    let head = sn.head()?;
    let w = match sn.phase {
        Phase::Climbing | Phase::AtDoor => {
            day::smooth((sn.s - day::MOB_FROM + 0.12 - 0.03 * b as f64) / 0.1)
        }
        Phase::Falling => 1.0 - day::smooth((sn.since - 0.8) / 1.0),
        _ => 0.0,
    };
    if w <= 0.01 {
        return None;
    }
    // round the genet's head in turns, darting in on alternate drawings
    let th = s.t * 2.6 + b as f64 * std::f64::consts::TAU / MOB as f64;
    let dart = if ((s.t * 6.0).floor() as usize + b).is_multiple_of(3) {
        0.5
    } else {
        1.0
    };
    let r = 0.075 * dart;
    Some((
        [head[0] + r * th.cos(), head[1] + 0.02 + 0.7 * r * th.sin()],
        w,
        head,
    ))
}

/// A mobbing weaver's scolding: short strokes of ink thrown from its bill toward the genet.
fn scold(p: &mut Painter, s: &Scene, at: [f64; 2], head: [f64; 2], b: usize) {
    if !((s.t * 12.0).floor() as usize + b).is_multiple_of(2) {
        return;
    }
    let d = [head[0] - at[0], head[1] - at[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let u = [d[0] / l, d[1] / l];
    for k in 0..3 {
        let spread = 0.45 * (k as f64 - 1.0);
        let (sn, cs) = spread.sin_cos();
        let r = [u[0] * cs - u[1] * sn, u[0] * sn + u[1] * cs];
        let a = [at[0] + r[0] * 0.022, at[1] + r[1] * 0.022];
        let e = [a[0] + r[0] * 0.016, a[1] + r[1] * 0.016];
        pen(p, s.view, &[a, e], 0.0022, ink::INKS[0], 0.9, 1.0);
    }
}

fn genet(p: &mut Painter, s: &Scene) {
    let sn = &s.game.genet;
    if !sn.about() {
        return;
    }
    let chamber = sn.chamber as usize;
    let reach = if sn.phase == Phase::AtDoor { 1.0 } else { 0.0 };
    match sn.phase {
        Phase::Falling => {
            // driven off: head first back down the trunk, and away over the sand
            let from = sn.s;
            let back = |u: f64| day::retreat_way(chamber, from, u);
            crate::genet::genet(
                p,
                s.view,
                &back,
                sn.since * day::RETREAT,
                (s.t, s.boil),
                0.0,
                1.0,
            );
        }
        _ => {
            let way = |u: f64| day::genet_way(chamber, u);
            crate::genet::genet(p, s.view, &way, sn.s, (s.t, s.boil), reach, 1.0);
        }
    }
}

fn weaver(p: &mut Painter, s: &Scene, w: &Weaver) {
    let v = s.view;
    let t = s.t;
    if w.asleep {
        return;
    }
    let since = t - w.came;
    let inked = (since / 0.8).clamp(0.0, 1.0);
    let flying = w.flying();
    let pose = Pose {
        at: w.at,
        dir: w.dir,
        owner: w.owner,
        flying,
        beat: (t * 12.0).floor() / 12.0 * 8.0 + w.owner as f64 * 0.21,
        carry: w.straw_left(s.game.now()),
        inked,
        size: BIRD * 1.3,
        fluffed: false,
        boil: s.boil.wrapping_add(w.owner as u32 * 104_729),
    };
    // the drawtoon's speed lines behind a weaver in flight
    if flying {
        let col = ink::ink(w.owner);
        for k in 0..3 {
            let y = w.at[1] - 0.008 + 0.008 * k as f64;
            let x0 = w.at[0] - w.dir * (0.035 + 0.004 * k as f64);
            pen(
                p,
                v,
                &[[x0, y], [x0 - w.dir * 0.03, y]],
                0.0016,
                col,
                0.6,
                1.0,
            );
        }
    }
    ink::weaver(p, v, &pose);
}

fn marks(p: &mut Painter, s: &Scene) {
    let v = s.view;
    for m in s.marks {
        let age = s.t - m.t0;
        if !(0.0..0.8).contains(&age) {
            continue;
        }
        let col = ink::ink(m.owner);
        let fade = (1.0 - age / 0.8) as f32;
        match m.kind {
            Kind::Flick => {
                let r0 = 0.014 + 0.03 * age;
                for k in 0..6 {
                    let th = k as f64 / 6.0 * std::f64::consts::TAU + 0.4;
                    let a = [m.at[0] + r0 * th.cos(), m.at[1] + r0 * th.sin()];
                    let b = [
                        m.at[0] + (r0 + 0.014) * th.cos(),
                        m.at[1] + (r0 + 0.014) * th.sin(),
                    ];
                    pen(p, v, &[a, b], 0.0026, col, 0.95 * fade, 1.0);
                }
            }
            Kind::Burst => {
                let r0 = 0.01 + 0.05 * age;
                for k in 0..9 {
                    let th = k as f64 / 9.0 * std::f64::consts::TAU;
                    let a = [m.at[0] + r0 * th.cos(), m.at[1] + r0 * th.sin()];
                    let b = [
                        m.at[0] + (r0 + 0.02) * th.cos(),
                        m.at[1] + (r0 + 0.02) * th.sin(),
                    ];
                    pen(p, v, &[a, b], 0.003, col, fade, 1.0);
                }
            }
            Kind::Aim => {
                // a pencil ring sketched round the place, and a tick of the weaver's ink in it
                let pts: Vec<[f64; 2]> = (0..=16)
                    .map(|i| {
                        let th = i as f64 / 16.0 * std::f64::consts::TAU + 0.5;
                        let r = 0.028 + 0.004 * (th * 3.0).sin();
                        [m.at[0] + r * th.cos(), m.at[1] + r * th.sin()]
                    })
                    .collect();
                pen(
                    p,
                    v,
                    &pts,
                    0.0026,
                    ink::PENCIL,
                    0.9 * fade,
                    (age / 0.2).min(1.0),
                );
                let tick = [
                    [m.at[0] - 0.008, m.at[1] + 0.002],
                    [m.at[0] - 0.002, m.at[1] - 0.006],
                    [m.at[0] + 0.012, m.at[1] + 0.01],
                ];
                pen(p, v, &tick, 0.0034, col, fade, 1.0);
            }
            Kind::Call => {
                for k in 0..3 {
                    let r = 0.02 + 0.012 * k as f64 + 0.03 * age;
                    let pts: Vec<[f64; 2]> = (0..7)
                        .map(|i| {
                            let th = -0.6 + 1.2 * i as f64 / 6.0;
                            [m.at[0] + r * th.cos(), m.at[1] + 0.01 + r * th.sin()]
                        })
                        .collect();
                    pen(p, v, &pts, 0.0022, col, 0.9 * fade, 1.0);
                }
            }
        }
    }
}

fn frost(p: &mut Painter, s: &Scene, night: f64) {
    if night < 0.4 {
        return;
    }
    let v = s.view;
    let cold = ((-s.game.air()) / 10.0).clamp(0.2, 1.0);
    let a = ((night - 0.4) / 0.6) as f32 * cold as f32;
    let reach = v.reach();
    for k in 0..90u32 {
        let x = (nest::unit(k * 5 + 11) - 0.5) * 2.0 * reach;
        let y = -0.01 - nest::unit(k * 5 + 12) * (-v.bottom()).min(0.45) * 0.9;
        let r = 0.004;
        pen(p, v, &[[x - r, y], [x + r, y]], 0.0012, WHITE, a, 1.0);
        pen(p, v, &[[x, y - r], [x, y + r]], 0.0012, WHITE, a, 1.0);
    }
}

/// The night's count held on the nest: when every bird is warm, the whole nest glows a little.
pub fn count(p: &mut Painter, s: &Scene) {
    let Some((warm, of, at)) = s.count else {
        return;
    };
    let age = s.t - at;
    if !(0.0..7.0).contains(&age) || warm < of || of == 0 {
        return;
    }
    let v = s.view;
    let a = (day::smooth(age / 0.8) * (1.0 - day::smooth((age - 5.5) / 1.5))) as f32;
    let c = v.px(nest::CENTRE);
    p.glow(
        c,
        c,
        (nest::RX * 0.85 * v.s) as f32,
        (0.06 * v.s) as f32,
        [1.0, 0.45, 0.1, 0.05 * a],
    );
}
