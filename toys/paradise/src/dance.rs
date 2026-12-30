//! How the male holds himself in each figure of his display, read from where he is in it (`pose`). The
//! figures are the Australian Museum's account (Frith & Frith 1981) and Scholes's "ballerina dance";
//! the angles, rates and sizes are ours, tuned to read on a phone.

use crate::court::{Act, Leaf, Male, MalePose, Phase};
use std::f32::consts::{PI, TAU};

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Off display he stands side on, a crow-sized black bird in profile, his bill toward the court's middle.
fn profile(m: &Male) -> f32 {
    if m.x > 0.0 {
        -1.15
    } else {
        1.15
    }
}

pub fn pose(m: &Male, now: f32, _leaves: &[Leaf]) -> MalePose {
    let mut p = MalePose {
        pos: [m.x, 0.0, m.z],
        yaw: m.yaw,
        crouch: 0.15,
        lean: 0.25,
        skirt: 0.0,
        wires: 0.08,
        waggle: 0.0,
        crest: 0.0,
        flick: 0.0,
        peck: 0.0,
        carry: false,
        step: 0.0,
        sway: 0.0,
    };
    let t = m.t;
    match m.act {
        Act::Idle => {
            // pottering: now and then the bill goes down to the earth
            let k = (t % 1.6) / 1.6;
            p.peck = if k > 0.7 {
                (((k - 0.7) / 0.3) * PI).sin()
            } else {
                0.0
            };
            p.lean = 0.35;
            p.waggle = (now * 0.9).sin() * 0.15;
            p.yaw = m.yaw + profile(m);
        }
        Act::Clear { step, .. } => {
            p.lean = 0.5;
            p.crouch = 0.25;
            match step {
                0 => {}
                1 => p.peck = ease(t / 0.3),
                _ => {
                    p.carry = true;
                    // the head comes up and flicks the leaf away
                    p.peck = 1.0 - ease(t / 0.3);
                    p.waggle = (t / 0.3 * PI).sin() * 0.6;
                }
            }
        }
        Act::Display(ph) => figure(&mut p, ph, t, m, now),
    }
    p
}

fn figure(p: &mut MalePose, ph: Phase, t: f32, m: &Male, now: f32) {
    match ph {
        Phase::Sleek => {
            // upright, plumage sleeked: tall and thin
            p.crouch = -0.25;
            p.lean = -0.25;
            p.wires = 0.2;
            p.yaw = m.yaw + profile(m);
        }
        Phase::Bow => {
            let k = ease(t / 0.5);
            p.lean = -0.25 + 0.95 * k;
            p.crest = k;
            p.wires = 0.2 + 0.8 * k;
            p.peck = 0.35 * k;
            p.yaw = m.yaw + profile(m);
        }
        Phase::Raise => {
            let k = ease(t / 0.6);
            p.skirt = k;
            p.flick = (k * PI).sin();
            p.crouch = -0.35 * (k * PI).sin();
            p.lean = 0.7 - 0.6 * k;
            p.wires = 1.0;
            p.crest = 1.0 - k;
            // and he swings round from the side to face the branch
            p.yaw = m.yaw + profile(m) * (1.0 - k);
        }
        Phase::Ballet => {
            p.skirt = 1.0;
            p.wires = 1.0;
            p.lean = -0.15;
            // the head waggles side to side, fast, the wires whirling with it
            p.waggle = (now * TAU * 3.2).sin() * 0.45;
            // a bob with every step
            p.crouch = -0.2 + 0.07 * (t * TAU / 0.35).sin().abs();
            // and the body turns with each swing across, flashing the shield
            p.yaw = m.yaw + 0.55 * (t * TAU / 1.4).cos();
            p.step = t * TAU / 0.35;
            p.sway = -(t * TAU / 1.4).sin();
        }
        Phase::Bounce => {
            p.skirt = 1.0;
            p.wires = 1.0;
            p.lean = 0.05;
            p.crouch = 0.45 + 0.4 * (t * TAU * 2.1).sin();
            p.step = t * TAU * 2.1;
            p.waggle = (now * TAU * 1.1).sin() * 0.12;
        }
        Phase::Lunge => {
            // sleeked again, head forward and level, across the court
            let k = ease(t / 0.25);
            p.skirt = 1.0 - k;
            p.lean = 0.8 * k;
            p.crouch = 0.15;
            p.wires = 0.12;
            p.peck = 0.0;
            let dir = if m.x > 0.0 { -1.0 } else { 1.0 };
            p.yaw = dir * 1.3;
        }
        Phase::Rest => {
            let k = ease(t / 0.4);
            p.skirt = (1.0 - k) * 0.2;
            p.lean = 0.3;
            p.wires = 0.1;
            p.yaw = m.yaw + profile(m) * k;
        }
    }
}
