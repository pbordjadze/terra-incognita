//! What is drawn again for every exposure, over the inked tree and the thatch: the colony's weavers and
//! yours and your friends', the snake, the pygmy falcon, the marks a weaver leaves where it just did
//! something (a flick of its ink where its straw went in, a burst where it pecked, the little lines of
//! a call), and at night the chambers judged: warm ones washed with ember and full of sleeping heads,
//! cold ones rimmed with frost.

use crate::birds::Weaver;
use crate::day::{self, Phase};
use crate::game::Game;
use crate::ink::{self, pen, wash, Pose, View, EMBER, FROST, WHITE};
use crate::nest::{self, CHAMBERS, PER_CHAMBER};
use toy_kit::paint::Painter;

/// The weavers' drawn size (body to bill, world units; larger than life, to be seen).
pub const BIRD: f64 = 0.045;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Flick,
    Burst,
    Call,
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
    chambers(p, s, night);
    falcon(p, s, night);
    colony(p, s, d);
    snake(p, s);
    weaver(p, s, &s.game.me);
    for f in &s.game.friends {
        weaver(p, s, f);
    }
    marks(p, s);
    frost(p, s, night);
}

fn chambers(p: &mut Painter, s: &Scene, night: f64) {
    let v = s.view;
    let n = &s.game.nest;
    for k in 0..CHAMBERS {
        if !n.taken(k) {
            continue;
        }
        let door = nest::door(k);
        // the mouth of a built chamber: a dark hole under the thatch, its spiky straws pointing down
        if n.built(k) {
            p.disc(
                v.px([door[0], door[1] - 0.004]),
                (0.011 * v.s) as f32,
                (0.8 * v.ppp) as f32,
                [0.05, 0.04, 0.04, 0.9],
            );
            if s.game.on[2] {
                for j in 0..5 {
                    let x = door[0] - 0.014 + 0.007 * j as f64;
                    pen(
                        p,
                        v,
                        &[
                            [x, door[1] + 0.004],
                            [x + 0.002 * (j as f64 - 2.0), door[1] - 0.02],
                        ],
                        0.0016,
                        ink::INKS[0],
                        0.85,
                        1.0,
                    );
                }
            }
        }
        let jd = s.judged[k];
        let Some(at) = jd.at else {
            continue;
        };
        let age = (s.t - at).max(0.0);
        let grow = (age / 0.4).min(1.0) * night as f64;
        if grow <= 0.0 {
            continue;
        }
        let a = grow as f32;
        // judged once, then live: a rule switched off at night shows at once
        if n.warm(k, s.game.air(), s.game.on[0]) {
            wash(
                p,
                v,
                [door[0], door[1] + 0.03],
                0.05 * (0.6 + 0.4 * grow),
                EMBER,
                0.5 * a,
            );
            p.glow(
                v.px(door),
                v.px(door),
                (0.03 * v.s) as f32,
                (0.03 * v.s) as f32,
                [1.0, 0.45, 0.1, 0.5 * a],
            );
            for b in 0..PER_CHAMBER {
                let x = door[0] - 0.012 + 0.008 * b as f64;
                let y = door[1] - 0.004 + 0.004 * ((b % 2) as f64);
                ink::sleeper(p, v, [x, y], BIRD * 0.55, owner_of(s.game, k), a);
            }
        } else {
            // frost: white crystals about a cold door
            for j in 0..8 {
                let th = j as f64 / 8.0 * std::f64::consts::TAU + 0.3;
                let c = [door[0] + 0.018 * th.cos(), door[1] + 0.01 * th.sin()];
                let e = [c[0] + 0.007 * th.cos(), c[1] + 0.007 * th.sin()];
                pen(p, v, &[c, e], 0.0016, FROST, 0.9 * a, 1.0);
            }
            for b in 0..PER_CHAMBER {
                let x = door[0] - 0.012 + 0.008 * b as f64;
                ink::sleeper(p, v, [x, door[1] - 0.004], BIRD * 0.5, 0, 0.45 * a);
            }
        }
    }
}

/// The chamber's own weaver, when it is a person's: its ink in the door at night.
fn owner_of(g: &Game, k: usize) -> u8 {
    if crate::birds::home_chamber(g.me.owner) == k {
        return g.me.owner;
    }
    g.friends
        .iter()
        .find(|f| f.going.is_none() && crate::birds::home_chamber(f.owner) == k)
        .map_or(0, |f| f.owner)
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
    ink::falcon(
        p,
        s.view,
        [d[0] + 0.03, d[1] - 0.03 + bob],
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
        let (at, dir, carrying, flying, a) = if d >= day::DUSK && d < day::DUSK + 3.5 {
            let f = ((d - day::DUSK - 0.3 * (b % 4) as f64) / 2.2).clamp(0.0, 1.0);
            (
                day::arc(home, door, f, 0.03),
                (door[0] - home[0]).signum(),
                false,
                f > 0.0 && f < 1.0,
                (1.0 - day::smooth((f - 0.85) / 0.15)) as f32,
            )
        } else if d < 1.5 {
            let f = (d / 1.5).clamp(0.0, 1.0);
            (
                day::arc(door, home, f, 0.03),
                (home[0] - door[0]).signum(),
                false,
                f < 1.0,
                day::smooth(f / 0.15) as f32,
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
        let pose = Pose {
            at,
            dir,
            owner: 0,
            flying,
            beat: beat * 8.0 + b as f64 * 0.37,
            carrying,
            inked: a as f64,
            size: BIRD,
            fluffed: false,
        };
        ink::weaver(p, s.view, &pose);
    }
}

fn snake(p: &mut Painter, s: &Scene) {
    let sn = &s.game.snake;
    if !sn.about() {
        return;
    }
    let chamber = sn.chamber as usize;
    let hood = if sn.phase == Phase::AtDoor { 1.0 } else { 0.0 };
    match sn.phase {
        Phase::Falling => {
            // off the branch, down to the grass
            let f = (sn.since / 1.4).clamp(0.0, 1.0);
            let drop = |u: f64| {
                let q = day::snake_way(chamber, u);
                [q[0] + 0.05 * f, q[1] * (1.0 - f * f)]
            };
            ink::snake(p, s.view, &drop, sn.s, s.t, 0.0, (1.0 - 0.3 * f) as f32);
        }
        _ => {
            let way = |u: f64| day::snake_way(chamber, u);
            ink::snake(p, s.view, &way, sn.s, s.t, hood, 1.0);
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
        carrying: w.carrying,
        inked,
        size: BIRD * 1.08,
        fluffed: false,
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
        (nest::RX * 1.1 * v.s) as f32,
        (0.1 * v.s) as f32,
        [1.0, 0.45, 0.1, 0.22 * a],
    );
}
