//! The chambers in the picture, and the night's verdict on them: as the dark comes on every chamber's
//! mouth frosts over and its birds sit fluffed and grey; then, judged one by one, a chamber the thatch
//! keeps warm thaws into an ember glow with its sleepers' heads in their own ink, and a cold one stays
//! frosted and blue. After a night with every bird warm, a new chamber is drawn at dawn: pencilled,
//! inked, and a pair flies in. A chamber whose person went is the colony's: a pair of its birds flies in
//! with straw, the door glows as they settle, and at night it is judged and kept warm like the rest.

use crate::day;
use crate::game::Game;
use crate::ink::{self, pen, wash, Pose, EMBER, FROST, PENCIL};
use crate::nest::{self, CHAMBERS, PER_CHAMBER};
use crate::picture::{Scene, BIRD};
use toy_kit::paint::Painter;

/// How long a new chamber's drawing takes, from the pencil to its pair gone in (s).
pub const OPENING: f64 = 4.2;
/// The cold's own wash, a thin blue the colourists laid over the frost.
const COLD: [f32; 3] = [0.42, 0.58, 0.9];

pub fn chambers(p: &mut Painter, s: &Scene, night: f64) {
    let n = &s.game.nest;
    for k in 0..CHAMBERS {
        if !n.taken(k) {
            continue;
        }
        let door = nest::door(k);
        let drawing = s
            .opened
            .is_some_and(|(o, at)| o == k && s.t - at < OPENING * 0.5);
        if n.built(k) && !drawing {
            mouth(p, s, door);
        }
        if night <= 0.05 {
            continue;
        }
        // every chamber goes cold as the night comes on; judged warm (and still warm, so a rule switched
        // off at night shows at once), it thaws into the glow
        let warm = match s.judged[k].at {
            Some(at) if n.warm(k, s.game.air(), s.game.on[0]) => day::smooth((s.t - at) / 0.7),
            _ => 0.0,
        };
        let a = night as f32;
        if warm < 1.0 {
            cold(p, s, k, door, a * (1.0 - warm) as f32);
        }
        if warm > 0.0 {
            glow(p, s, k, door, a * warm as f32);
        }
    }
}

/// The mouth of a built chamber: a dark hole under the thatch, its spiky straws pointing down.
fn mouth(p: &mut Painter, s: &Scene, door: [f64; 2]) {
    let v = s.view;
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

fn cold(p: &mut Painter, s: &Scene, k: usize, door: [f64; 2], a: f32) {
    frost(p, s, k, door, a);
    // the pair and their young, fluffed against the cold and shivering, in grey
    for b in 0..PER_CHAMBER {
        let shiver = ink::jig(s.boil, b as f64, 9.0 + k as f64);
        let x = door[0] - 0.012 + 0.008 * b as f64 + 0.0015 * shiver[0];
        ink::sleeper(p, s.view, [x, door[1] - 0.004], BIRD * 0.55, 0, 0.6 * a);
    }
}

fn frost(p: &mut Painter, s: &Scene, k: usize, door: [f64; 2], a: f32) {
    let v = s.view;
    wash(p, v, [door[0], door[1] + 0.01], 0.05, COLD, 0.5 * a);
    // frost: six-armed crystals round the door, sketched again each drawing
    for j in 0..7 {
        let th = j as f64 / 7.0 * std::f64::consts::TAU + 0.3 + k as f64;
        let w = ink::jig(s.boil, j as f64, k as f64);
        let c = [
            door[0] + 0.026 * th.cos() + 0.002 * w[0],
            door[1] + 0.008 + 0.018 * th.sin() + 0.002 * w[1],
        ];
        for arm in 0..3 {
            let ph = arm as f64 * std::f64::consts::PI / 3.0 + 0.2 * j as f64;
            let r = 0.0065;
            pen(
                p,
                v,
                &[
                    [c[0] - r * ph.cos(), c[1] - r * ph.sin()],
                    [c[0] + r * ph.cos(), c[1] + r * ph.sin()],
                ],
                0.0017,
                FROST,
                0.95 * a,
                1.0,
            );
        }
    }
}

fn glow(p: &mut Painter, s: &Scene, k: usize, door: [f64; 2], a: f32) {
    let v = s.view;
    wash(p, v, [door[0], door[1] + 0.03], 0.058, EMBER, 0.55 * a);
    p.glow(
        v.px(door),
        v.px(door),
        (0.036 * v.s) as f32,
        (0.036 * v.s) as f32,
        [1.0, 0.45, 0.1, 0.55 * a],
    );
    for b in 0..PER_CHAMBER {
        let x = door[0] - 0.012 + 0.008 * b as f64;
        let y = door[1] - 0.004 + 0.004 * ((b % 2) as f64);
        ink::sleeper(p, v, [x, y], BIRD * 0.55, owner_of(s.game, k), a);
    }
}

/// The chamber's own weaver, when it is a person's: its ink in the door at night.
fn owner_of(g: &Game, k: usize) -> u8 {
    if g.my_chamber() == k {
        return g.me.owner;
    }
    g.friends
        .iter()
        .find(|f| f.going.is_none() && crate::birds::home_chamber(f.owner) == k)
        .map_or(0, |f| f.owner)
}

/// A new chamber drawn at dawn: its door pencilled round, inked over, the hole filled in, ink thrown
/// out from it in every friend's colour, and a new pair flying in from the branches.
pub fn opening(p: &mut Painter, s: &Scene) {
    let Some((k, at)) = s.opened else {
        return;
    };
    let age = s.t - at;
    if !(0.0..OPENING).contains(&age) {
        return;
    }
    let v = s.view;
    let door = nest::door(k);
    let ring: Vec<[f64; 2]> = (0..=24)
        .map(|i| {
            let th = i as f64 / 24.0 * std::f64::consts::TAU - 1.2;
            [door[0] + 0.03 * th.cos(), door[1] - 0.004 + 0.02 * th.sin()]
        })
        .collect();
    // the new pair's first warmth in it
    let lit = (day::smooth((age - 0.4) / 0.8) * (1.0 - day::smooth((age - 3.0) / 1.2))) as f32;
    wash(p, v, [door[0], door[1] + 0.01], 0.07, EMBER, 0.45 * lit);
    p.glow(
        v.px(door),
        v.px(door),
        (0.05 * v.s) as f32,
        (0.05 * v.s) as f32,
        [1.0, 0.55, 0.15, 0.5 * lit],
    );
    pen(p, v, &ring, 0.003, PENCIL, 0.9, age / 0.6);
    if age > 0.6 {
        pen(p, v, &ring, 0.0055, ink::INKS[0], 0.95, (age - 0.6) / 0.6);
    }
    if age > 1.2 && age < OPENING * 0.5 {
        let f = day::smooth((age - 1.2) / 0.5) as f32;
        p.disc(
            v.px([door[0], door[1] - 0.004]),
            (0.012 * v.s) as f32,
            (0.8 * v.ppp) as f32,
            [0.05, 0.04, 0.04, 0.9 * f],
        );
    }
    // ink thrown out round it, in the colony's black and each person's colour
    if (1.2..2.6).contains(&age) {
        let f = (age - 1.2) / 1.4;
        let mut owners = vec![0u8, s.game.me.owner];
        owners.extend(s.game.friends.iter().map(|w| w.owner));
        for k2 in 0..16 {
            let th = k2 as f64 / 16.0 * std::f64::consts::TAU + 0.2;
            let r0 = 0.04 + 0.1 * f;
            let a = [door[0] + r0 * th.cos(), door[1] + 0.7 * r0 * th.sin()];
            let b = [
                door[0] + (r0 + 0.035) * th.cos(),
                door[1] + 0.7 * (r0 + 0.035) * th.sin(),
            ];
            let col = ink::ink(owners[k2 % owners.len()]);
            pen(p, v, &[a, b], 0.0042, col, (1.0 - f) as f32, 1.0);
        }
    }
    pair(p, s, door, age);
}

/// How long after a friend went the colony's pair sets off for their chamber (s): once the friend's
/// weaver is over the crown and away.
const MOVE_IN: f64 = 2.4;

/// The colony moving into the chambers of friends gone: a pair from the crown down into the door,
/// carrying straw, and the door's first warmth as they settle.
pub fn moving_in(p: &mut Painter, s: &Scene) {
    for &(k, at) in &s.game.moved_in {
        let age = s.t - at - MOVE_IN;
        if !(0.0..3.4).contains(&age) {
            continue;
        }
        let v = s.view;
        let door = nest::door(k);
        let lit = (day::smooth((age - 1.6) / 0.6) * (1.0 - day::smooth((age - 2.6) / 0.8))) as f32;
        if lit > 0.0 {
            wash(p, v, [door[0], door[1] + 0.01], 0.06, EMBER, 0.4 * lit);
            p.glow(
                v.px(door),
                v.px(door),
                (0.042 * v.s) as f32,
                (0.042 * v.s) as f32,
                [1.0, 0.55, 0.15, 0.45 * lit],
            );
        }
        pair(p, s, door, age + 1.4);
    }
}

/// The new pair, from the crown down into their door.
fn pair(p: &mut Painter, s: &Scene, door: [f64; 2], age: f64) {
    for b in 0..2 {
        let f = (age - 1.4 - 0.35 * b as f64) / 1.6;
        if !(0.0..1.0).contains(&f) {
            continue;
        }
        let from = [door[0] + 0.25 - 0.5 * b as f64, 1.2];
        let to = [door[0] + 0.01 * b as f64, door[1] - 0.006];
        let pose = Pose {
            at: day::arc(from, to, f, 0.05),
            dir: (to[0] - from[0]).signum(),
            owner: 0,
            flying: f < 0.92,
            beat: s.t * 8.0 + b as f64 * 0.4,
            carry: 1.0,
            inked: 1.0,
            size: BIRD * 1.2,
            fluffed: false,
            boil: s.boil.wrapping_add(31 + b as u32),
        };
        ink::weaver(p, s.view, &pose);
    }
}
