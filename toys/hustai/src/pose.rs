//! The animator's hand: for each drawing, every clay figure set in its pose (where it stands, its legs in
//! the stride, its neck down to graze or up to look, the stallion rearing) and written for the stage.
//! As a puppet is moved by hand between exposures, no pose is quite where the last one left it: a little
//! of each is off by the hand's error, and the clay itself (`v4.w`, the shape's error this exposure) is
//! never quite the shape it was.

use crate::herd::{dist, Herd, Horse, Kind, Rng};
use crate::wolves::{WState, Wolf};

/// The most figures on the set: the harem's ten and five wolves.
pub const MAX: usize = 16;
/// vec4s a figure.
pub const STRIDE: usize = 5;

#[derive(Clone, Copy, Default, Debug)]
pub struct Figure {
    pub v: [[f32; 4]; STRIDE],
}

/// Which leg comes down when in each gait (LF, RF, LH, RH, as parts of a stride).
const WALK: [f64; 4] = [0.25, 0.75, 0.0, 0.5];
const TROT: [f64; 4] = [0.0, 0.5, 0.5, 0.0];
const GALLOP: [f64; 4] = [0.62, 0.52, 0.12, 0.0];

/// The legs for a stride `phase` at `speed` (m/s): hip swing and knee bend for each.
fn legs(phase: f64, speed: f64, wolf: bool) -> ([f32; 4], [f32; 4]) {
    let (off, amp, bend) = if speed < 0.12 {
        (WALK, 0.0, 0.0)
    } else if speed < if wolf { 2.6 } else { 2.3 } {
        (WALK, 0.22 + 0.08 * speed, 0.45)
    } else if speed < if wolf { 6.5 } else { 5.2 } {
        (TROT, 0.38, 0.8)
    } else {
        (GALLOP, 0.62, 1.15)
    };
    let mut hip = [0.0f32; 4];
    let mut knee = [0.0f32; 4];
    for k in 0..4 {
        let a = (phase + off[k]) * std::f64::consts::TAU;
        hip[k] = (amp * a.sin()) as f32;
        // the leg folds as it swings forward
        knee[k] = (bend * a.cos().max(0.0)) as f32;
    }
    (hip, knee)
}

/// The angle from a figure's heading to a point, clamped to what a neck turns.
fn look(at: Option<[f64; 2]>, p: [f64; 2], head: f64) -> f32 {
    match at {
        Some(q) if dist(q, p) < 22.0 => {
            let a = (q[1] - p[1]).atan2(q[0] - p[0]) - head;
            let a =
                (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            a.clamp(-0.7, 0.7) as f32
        }
        _ => 0.0,
    }
}

fn horse(h: &Horse, herd: &Herd, hand: &mut Rng, t: f64) -> Figure {
    let (kind, scale) = match h.kind {
        Kind::Stallion => (0.0, 1.06),
        Kind::Mare => (1.0, 1.0),
        Kind::Foal => (2.0, 0.6),
    };
    let (mut hip, knee) = legs(h.phase, h.speed, false);
    let gallop = (h.speed / 8.0).min(1.0);
    let alert = herd.alarm.min(1.0);
    // head down in the grass, up and looking when alarmed, stretched out at the gallop
    let neck = 0.7 - 1.75 * h.graze + 0.15 * alert - 0.45 * gallop;
    let bob = if h.speed > 2.3 {
        0.05 * (h.phase * std::f64::consts::TAU * 2.0).sin().abs() * gallop.max(0.4)
    } else {
        0.0
    };
    let rear = if h.rear < 0.7 {
        (std::f64::consts::PI * h.rear / 0.7).sin() * 0.55
    } else {
        0.0
    };
    if rear > 0.0 {
        // forelegs up and folded as he rears
        hip[0] = -0.9 * rear as f32;
        hip[1] = -0.7 * rear as f32;
    }
    let err = |r: &mut Rng| (r.signed() * 0.025) as f32;
    let lk = look(herd.watching(h.p), h.p, h.head) * alert as f32;
    let tail = (t * 1.3 + h.seed as f64).sin() * 0.25 + 0.2 * gallop;
    Figure {
        v: [
            [h.p[0] as f32, bob as f32, h.p[1] as f32, h.head as f32],
            [kind, scale, neck as f32 + err(hand), h.seed as f32],
            [
                hip[0] + err(hand),
                hip[1] + err(hand),
                hip[2] + err(hand),
                hip[3] + err(hand),
            ],
            knee,
            [tail as f32, lk + err(hand), rear as f32, hand.unit() as f32],
        ],
    }
}

fn wolf(w: &Wolf, herd: &Herd, hand: &mut Rng) -> Figure {
    let (hip, knee) = legs(w.phase, w.speed, true);
    // low and stretched when it hunts, head up as it leaves
    let neck = match w.state {
        WState::Rush(_) | WState::Chase(_) | WState::Probe => -0.25,
        WState::Leave => 0.25,
        _ => 0.0,
    };
    let lk = look(Some(herd.c), w.p, w.head) * 0.6;
    let err = (hand.signed() * 0.03) as f32;
    let shape = hand.unit() as f32;
    Figure {
        v: [
            [w.p[0] as f32, 0.0, w.p[1] as f32, w.head as f32],
            [3.0, 1.35, neck as f32 + err, w.seed as f32],
            hip,
            knee,
            [(w.speed * 0.04).min(0.4) as f32, lk, 0.0, shape],
        ],
    }
}

/// Every figure on the set for drawing `d`: horses then wolves, those out of sight left off.
pub fn pose(herd: &Herd, d: i64, out: &mut Vec<Figure>) {
    out.clear();
    let mut hand = Rng::new(d as u64 ^ 0x5EED);
    for h in herd.horses.iter().filter(|h| h.here()) {
        if out.len() < MAX {
            out.push(horse(h, herd, &mut hand, herd.t));
        }
    }
    for w in herd.pack.wolves.iter().filter(|w| w.state != WState::Off) {
        if out.len() < MAX {
            out.push(wolf(w, herd, &mut hand));
        }
    }
}
