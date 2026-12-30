//! A frame of the film: every puppet posed from the world as it is shown (`room::ease`), their breath in the
//! cold, the snow kicked up by a charge or a balked wolf, and the pool of coloured light the studio's follow
//! spot throws round a player's ox when it acts, in that player's yarn.

use crate::felt::{Part, SHADOW};
use crate::herd::{ox_at, slot_angle, turn, CalfState, Charge, Kind, Phase, World, N};
use crate::puppet::{ox, wolf, Maker, OxPose, WolfPose, YARN};
use crate::room::Room;
use crate::wolves::{shown, State};

/// Something that happened, shown for a moment where it happened.
#[derive(Clone, Copy, Debug)]
pub struct Fx {
    pub at: [f64; 2],
    /// When it was seen (the toy's clock).
    pub t0: f64,
    pub kind: Kind,
    /// The player whose doing it was (their seat), if anyone's.
    pub seat: Option<usize>,
}

/// How long an effect lasts (s).
pub const FX_FOR: f64 = 1.4;

fn hash(k: f64) -> f64 {
    ((k * 12.9898).sin() * 43758.5453).fract().abs()
}

/// The world as the film shows it this frame. `t` is the toy's clock (for effects), `w.t` the world's.
pub fn build(m: &mut Maker, w: &World, room: &Room, fx: &[Fx], t: f64) {
    for k in 0..N {
        ox_of(m, w, room, k);
    }
    for (i, c) in w.calves.iter().enumerate() {
        if c.state == CalfState::Gone {
            continue;
        }
        let bolting = c.state == CalfState::Bolting;
        let moving = crate::herd::dist(c.at, c.to) > 0.1;
        ox(
            m,
            &OxPose {
                at: c.at,
                body: c.face,
                head: c.face + 0.3 * (w.t * 0.7 + i as f64).sin(),
                graze: if bolting {
                    0.0
                } else {
                    0.3 + 0.3 * (w.t * 0.4 + i as f64 * 2.0).sin().max(0.0)
                },
                hook: 0.0,
                lean: if bolting { 1.0 } else { 0.0 },
                gait: (w.t * if bolting { 3.0 } else { 1.4 } + i as f64 * 0.3).fract(),
                stride: if bolting {
                    1.4
                } else if moving {
                    0.5
                } else {
                    0.0
                },
                collar: None,
                size: 0.52,
                seed: 20.0 + i as f32,
                t: w.t,
            },
        );
    }
    for (i, f) in w.pack.w.iter().enumerate() {
        if !shown(f) {
            continue;
        }
        let stalk = match f.state {
            State::Stare => 1.0,
            State::Run => 0.6,
            State::Leave | State::Fled => 0.0,
            _ => 0.25 * (1.0 - w.nerve / crate::herd::NERVE).clamp(0.0, 1.0),
        };
        wolf(
            m,
            &WolfPose {
                at: f.at,
                head: f.head,
                speed: f.speed,
                gait: f.gait,
                stalk,
                tumble: f.tumble,
                seed: 40.0 + i as f32,
            },
        );
    }
    breath(m, w);
    effects(m, fx, t);
}

fn ox_of(m: &mut Maker, w: &World, room: &Room, k: usize) {
    let o = &w.oxen[k];
    let out = slot_angle(k);
    let at = ox_at(k, o);
    let charging = !o.home();
    let body = if charging && o.charge != Charge::Back {
        o.dir
    } else if charging {
        // backing to its place, still facing out
        o.dir
    } else {
        out + 0.45 * turn(out, o.face)
    };
    let lean = match o.charge {
        Charge::Out => 1.0,
        Charge::Linger => 0.4,
        Charge::Back => 0.25,
        Charge::Home => 0.0,
    };
    let stride = match o.charge {
        Charge::Out => 1.6,
        Charge::Back | Charge::Linger => 0.7,
        Charge::Home => {
            (o.cover.abs() * 0.0 + (o.stray[0].abs() + o.stray[1].abs()) * 0.08).min(0.4)
        }
    };
    let collar = room.holder(k, w.t).map(|s| (YARN[s], room.collar(s, w.t)));
    // the herd celebrates: heads up, a toss of the horns
    let won = w.phase == Phase::Won && w.pt > 1.0;
    let hook = if won {
        o.hook.max(0.5 * (w.pt * 2.0 + k as f64).sin().max(0.0))
    } else {
        o.hook
    };
    ox(
        m,
        &OxPose {
            at,
            body,
            head: o.face,
            graze: o.graze,
            hook,
            lean,
            gait: (w.t * if charging { 2.6 } else { 1.2 } + k as f64 * 0.37).fract(),
            stride,
            collar,
            size: 1.0,
            seed: k as f32,
            t: w.t,
        },
    );
    if charging && o.charge == Charge::Out {
        // the snow thrown up behind the hooves
        for j in 0..3 {
            let a = ((w.t * 3.0 + j as f64 / 3.0) % 1.0).abs();
            let back = [
                at[0] - o.dir.cos() * (0.6 + a * 0.8),
                at[1] - o.dir.sin() * (0.6 + a * 0.8),
            ];
            m.puff(
                [back[0], 0.15 + a * 0.4, back[1]],
                0.16 + a * 0.3,
                (0.55 * (1.0 - a)) as f32,
                j as f32,
                0.0,
            );
        }
    }
}

/// Breath in the cold: each ox, every few seconds, a cloud from its muzzle; at the payoff all of them.
fn breath(m: &mut Maker, w: &World) {
    // the pack gone, the bulls bellow together: one great breath each, all at once, three times
    let bellow = w.phase == Phase::Won && (0.3..4.2).contains(&w.pt);
    for k in 0..N {
        let o = &w.oxen[k];
        let (ph, life, big) = if bellow {
            (
                ((w.pt - 0.3 - 0.09 * k as f64) / 1.3).rem_euclid(1.0),
                0.8,
                2.0,
            )
        } else {
            let ph = (w.t / (2.6 + hash(k as f64) * 1.4) + hash(k as f64 + 0.5)).fract();
            (ph, 0.45, 1.0)
        };
        if ph > life {
            continue;
        }
        let u = ph / life;
        let at = ox_at(k, o);
        let f = o.face;
        let up = 0.62 - 0.5 * o.graze + if bellow { 0.25 * u } else { 0.0 };
        let c = [
            at[0] + f.cos() * (1.75 + 0.4 * u * big),
            up + 0.35 * u * big,
            at[1] + f.sin() * (1.75 + 0.4 * u * big),
        ];
        m.puff(
            c,
            (0.07 + 0.24 * u) * big,
            (0.45 * (1.0 - u) * (u / 0.25).min(1.0)) as f32,
            k as f32 * 0.7,
            -0.05,
        );
    }
}

fn effects(m: &mut Maker, fx: &[Fx], t: f64) {
    for (i, f) in fx.iter().enumerate() {
        let age = t - f.t0;
        if !(0.0..FX_FOR).contains(&age) {
            continue;
        }
        let u = age / FX_FOR;
        let (n, big) = match f.kind {
            Kind::Hit => (10, 1.4),
            Kind::Balk => (7, 1.0),
            Kind::Breach => (6, 0.9),
            Kind::Charge => (4, 0.7),
            _ => (0, 0.0),
        };
        for j in 0..n {
            let a = std::f64::consts::TAU * (j as f64 / n as f64 + hash(i as f64 + j as f64) * 0.3);
            let r = big * (0.3 + 1.1 * (1.0 - (1.0 - u) * (1.0 - u)));
            let c = [
                f.at[0] + a.cos() * r * 0.8,
                0.1 + big * 0.9 * u * (1.0 - u) * 2.0 + 0.1 * hash(j as f64),
                f.at[1] + a.sin() * r * 0.8,
            ];
            let alpha = (0.75 * (1.0 - u) * (1.0 - u) * (u / 0.12).min(1.0)) as f32;
            m.puff(c, big * (0.12 + 0.25 * u), alpha, (i * 7 + j) as f32, 0.0);
        }
        if let Some(s) = f.seat {
            // the follow spot: a pool of that player's colour on the snow round where it happened
            let a = (0.42 * (1.0 - u).powf(1.5)) as f32;
            pool(m, f.at, 1.3 + 0.5 * u, YARN[s % YARN.len()], a);
        }
    }
}

fn pool(m: &mut Maker, at: [f64; 2], r: f64, col: [f32; 3], alpha: f32) {
    let axes = [[r, 0.0, 0.0], [0.0, 0.0, r], [0.0, 0.001, 0.0]];
    if let Some(e) = m.view.ellipse([at[0], 0.0, at[1]], &axes) {
        m.parts.under(Part {
            a: [e.c[0] as f32, e.c[1] as f32],
            b: [0.0, 0.0],
            r: [e.r[0] as f32, e.r[1] as f32],
            rk: [e.rot as f32, SHADOW],
            col: [col[0] * 1.2, col[1] * 1.2, col[2] * 1.2, alpha],
            p: [0.0; 4],
        });
    }
}
