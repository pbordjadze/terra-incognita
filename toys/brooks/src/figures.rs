//! The figures, pressed into the clay fresh every frame where they now are (the scene having been laid
//! back over where they were, not quite all the way: Gratz's ghost of the frame before). Bears in brown
//! clay, their fur in presses that run down and out from the spine; sockeye in spawning colour, the body
//! scarlet and the head olive green; the spray thrown up white. Each frame's presses fall a little
//! differently (the `seed`), as no two frames pushed by hand are the same.

use crate::board::{CHURN, LIP};
use crate::canvas::{Canvas, Dab};
use crate::falls::{Bear, Doing, Falls, Fish, Flight, Where, CHEWS, FALL_G, OVER, RISE_G};
use crate::sockeye::{sockeye, Pose};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const DARK: [f32; 3] = [0.20, 0.12, 0.07];
const FUR: [f32; 3] = [0.38, 0.24, 0.13];
const MUZZLE: [f32; 3] = [0.62, 0.48, 0.32];
const NOSE: [f32; 3] = [0.05, 0.04, 0.04];
const MAW: [f32; 3] = [0.46, 0.12, 0.10];
const WET: [f32; 3] = [0.15, 0.10, 0.07];
const SPRAY: [f32; 3] = [0.96, 0.97, 0.95];

fn press(c: &mut Canvas, at: [f32; 2], r: [f32; 2], angle: f32, col: [f32; 3], seed: f32) {
    c.dab(&Dab::new(at, r, angle, col).seed(seed));
}

/// Fur: a few presses over an area, each running down and away from the middle.
fn fur(c: &mut Canvas, at: [f32; 2], r: [f32; 2], col: [f32; 3], seed: f32) {
    press(c, at, [r[1], r[0]], FRAC_PI_2, col, seed);
    for k in 0..5 {
        let a = k as f32 / 4.0 * 2.0 - 1.0;
        let p = [
            at[0] + a * r[0] * 0.65,
            at[1] + (1.0 - a.abs()) * r[1] * 0.2,
        ];
        let tone = 0.92 + 0.16 * ((seed + k as f32) * 1.7).sin().abs();
        press(
            c,
            p,
            [r[1] * 0.55, r[0] * 0.18 + 1.0],
            FRAC_PI_2 + a * 0.6,
            [col[0] * tone, col[1] * tone, col[2] * tone],
            seed + k as f32,
        );
    }
}

/// A bear's head seen from the front: a broad skull, small ears set wide, the long muzzle coming at you,
/// paler, the big nose at its end and the mouth under it.
fn head(c: &mut Canvas, at: [f32; 2], s: f32, open: f32, wet: bool, seed: f32) {
    let body = if wet { WET } else { FUR };
    for side in [-1.0f32, 1.0] {
        let ear = [at[0] + side * 10.0 * s, at[1] - 8.0 * s];
        press(c, ear, [3.0 * s, 2.8 * s], 0.0, DARK, seed + side);
    }
    fur(c, at, [12.0 * s, 10.0 * s], body, seed);
    if open > 0.05 {
        let m = [at[0], at[1] + 12.0 * s];
        press(
            c,
            m,
            [3.6 * s, 1.2 * s + 2.4 * s * open],
            0.0,
            MAW,
            seed + 6.0,
        );
    }
    press(
        c,
        [at[0], at[1] + 5.5 * s],
        [7.5 * s, 5.0 * s],
        FRAC_PI_2,
        MUZZLE,
        seed + 3.0,
    );
    for side in [-1.0f32, 1.0] {
        let eye = [at[0] + side * 4.8 * s, at[1] - 3.0 * s];
        press(c, eye, [1.0 * s, 0.9 * s], 0.0, NOSE, seed);
    }
    press(
        c,
        [at[0], at[1] + 9.0 * s],
        [3.2 * s, 2.2 * s],
        0.0,
        NOSE,
        seed + 5.0,
    );
}

fn lip_bear(c: &mut Canvas, b: &Bear, open: f32, seed: f32) {
    let s = b.size;
    let x = b.x;
    let walk = b.stride.sin();
    // side on, facing left along the lip toward where the fish come: haunches, the long back rising to
    // the shoulders' hump, four legs planted on the rock, the head lowered over the edge
    for (k, lx) in [(0, 30.0), (1, 18.0), (2, 2.0), (3, -8.0)] {
        let lift = if k % 2 == 0 {
            walk.max(0.0)
        } else {
            (-walk).max(0.0)
        } * 3.0
            * s;
        let near = k % 2 == 1;
        let col = if near { FUR } else { DARK };
        press(
            c,
            [x + lx * s, LIP - 8.0 * s - lift],
            [9.0 * s, 4.2 * s],
            FRAC_PI_2,
            col,
            seed + k as f32,
        );
        press(
            c,
            [x + lx * s - 1.5 * s, LIP - lift],
            [4.5 * s, 2.2 * s],
            0.0,
            WET,
            seed + k as f32 * 2.0,
        );
    }
    fur(
        c,
        [x + 26.0 * s, LIP - 22.0 * s],
        [13.0 * s, 12.0 * s],
        FUR,
        seed,
    );
    fur(
        c,
        [x + 12.0 * s, LIP - 22.0 * s],
        [20.0 * s, 11.0 * s],
        FUR,
        seed + 1.0,
    );
    fur(
        c,
        [x + 2.0 * s, LIP - 26.0 * s],
        [13.0 * s, 11.0 * s],
        FUR,
        seed + 2.0,
    );
    press(
        c,
        [x + 4.0 * s, LIP - 32.0 * s],
        [12.0 * s, 2.2 * s],
        -0.15,
        [0.46, 0.31, 0.17],
        seed + 1.5,
    );
    press(
        c,
        [x + 14.0 * s, LIP - 14.0 * s],
        [16.0 * s, 3.0 * s],
        0.05,
        DARK,
        seed + 2.5,
    );
    profile_head(c, b, open, seed);
}

/// The lip bear's head in profile: skull, the long muzzle reaching left and down, ear, eye, nose, the jaw.
fn profile_head(c: &mut Canvas, b: &Bear, open: f32, seed: f32) {
    let s = b.size;
    let x = b.x;
    let h = [x - 12.0 * s + b.look * 0.5, LIP - 20.0 * s + b.dip];
    // the neck, thick, from the hump down to the head wherever it reaches
    for k in 1..4 {
        let f = k as f32 / 4.0;
        let p = [
            x + (h[0] - x) * f,
            LIP - 26.0 * s + (h[1] - LIP + 26.0 * s) * f,
        ];
        press(c, p, [9.0 * s, 8.0 * s], 0.0, FUR, seed + 8.0 + f);
    }
    press(
        c,
        [h[0] + 2.0 * s, h[1] - 7.0 * s],
        [3.2 * s, 3.2 * s],
        0.0,
        DARK,
        seed + 9.0,
    );
    fur(c, h, [9.0 * s, 8.0 * s], FUR, seed + 7.0);
    // the snout, tapering from the skull, its tip paler, the nose at the end; open, the dark of the mouth
    // and the lower jaw hanging under it
    let m = [h[0] - 8.0 * s + b.look * 0.5, h[1] + 3.0 * s];
    if open > 0.05 {
        press(
            c,
            [m[0] - 1.0 * s, m[1] + 3.5 * s],
            [6.5 * s, 1.0 * s + 2.2 * s * open],
            0.3,
            MAW,
            seed + 6.0,
        );
        press(
            c,
            [m[0] + 1.0 * s, m[1] + 4.5 * s + 2.4 * s * open],
            [5.5 * s, 1.8 * s],
            0.3,
            FUR,
            seed + 6.5,
        );
    }
    press(c, m, [8.0 * s, 4.2 * s], 0.3, FUR, seed + 3.0);
    press(
        c,
        [m[0] - 4.5 * s, m[1] + 1.6 * s],
        [3.5 * s, 2.6 * s],
        0.3,
        MUZZLE,
        seed + 3.5,
    );
    press(
        c,
        [m[0] - 7.5 * s, m[1] + 2.4 * s],
        [1.8 * s, 1.6 * s],
        0.0,
        NOSE,
        seed + 5.0,
    );
    press(
        c,
        [h[0] - 3.0 * s, h[1] - 2.0 * s],
        [1.2 * s, 1.0 * s],
        0.0,
        NOSE,
        seed,
    );
}

fn pool_bear(c: &mut Canvas, b: &Bear, open: f32, t: f32, seed: f32) {
    let s = b.size;
    let w = CHURN - 6.0;
    // sitting chest-deep facing the falls and us: the back's hump, the two shoulders, the forepaws
    // braced at the waterline, the fur slicked dark; ducking, the whole bear goes under fast, and
    // where it went the water boils white until it comes up
    let duck = (b.dip / 26.0).clamp(0.0, 1.0);
    let sink = duck * 18.0 * s;
    if duck < 0.6 {
        fur(
            c,
            [b.x + b.look * 0.3, w - 14.0 * s + sink],
            [17.0 * s, 9.0 * s],
            WET,
            seed,
        );
        for side in [-1.0f32, 1.0] {
            fur(
                c,
                [b.x + side * 14.0 * s, w - 6.0 * s + sink],
                [10.0 * s, 8.0 * s],
                WET,
                seed + 3.0 + side,
            );
        }
    }
    if duck < 0.3 {
        for side in [-1.0f32, 1.0] {
            press(
                c,
                [b.x + side * 9.0 * s + b.look * 0.5, w - 1.0],
                [4.6 * s, 2.6 * s],
                0.0,
                DARK,
                seed + 5.0 + side,
            );
        }
    }
    // its head, low on the shoulders, unless it is going under
    if duck < 0.45 {
        let at = [b.x + b.look, w - 16.0 * s + b.dip];
        head(c, at, s, open, true, seed + 7.0);
    }
    // the water closing over its waist: dark folds, not a ring
    for k in 0..5 {
        let a = k as f32 / 4.0 * 2.0 - 1.0;
        let at = [b.x + a * 24.0 * s, w + 2.0 + (k % 2) as f32];
        c.dab(
            &Dab::new(at, [8.0, 2.2], 0.0, crate::board::SHADOW)
                .cover(0.55)
                .seed(seed + k as f32),
        );
    }
    if let Doing::Dunking(d) = b.doing {
        // the boil: rising as it goes under, held while it is down, bursting as it comes up
        let k = (d / 0.2).clamp(0.0, 1.0) * (1.0 + 0.5 * ((d - 0.95) / 0.2).clamp(0.0, 1.0));
        boil(c, [b.x + b.look * 0.5, w], s, k, t, seed);
    }
}

/// Water boiling white over a body under it: presses of foam turning over each other, heaped in the
/// middle, with the dark of the pool opening between them.
fn boil(c: &mut Canvas, at: [f32; 2], s: f32, k: f32, t: f32, seed: f32) {
    use crate::board::{FOAM, GLINT, POOLC, SHADOW, WHITE};
    let r = 22.0 * s * (0.55 + 0.3 * k);
    // the heaped water's shadowed foot, spread out over the pool
    c.dab(
        &Dab::new(
            [at[0], at[1] + 2.0],
            [r * 1.05, r * 0.3],
            0.0,
            [0.30, 0.42, 0.48],
        )
        .cover((0.8 * k).min(0.85))
        .seed(seed + 30.0),
    );
    for j in 0..16 {
        let jf = j as f32;
        let a = jf * 2.4 + t * (4.0 + jf * 0.3);
        let rr = r * ((jf + 0.5) / 16.0).sqrt();
        let heap = (1.0 - rr / r) * 7.0 * k;
        let p = [at[0] + a.cos() * rr, at[1] + a.sin() * rr * 0.38 - heap];
        let col = if rr > r * 0.75 {
            SHADOW
        } else {
            [WHITE, FOAM, WHITE][j % 3]
        };
        let size = 0.75 + 0.35 * (t * 9.0 + jf * 1.3).sin();
        c.dab(
            &Dab::new(p, [r * 0.22 * size, r * 0.14 * size], a * 0.35, col)
                .cover((0.9 * k).min(0.95))
                .thick(1.4 + 0.8 * k)
                .seed(seed + jf),
        );
    }
    // the pool showing dark where the boil breaks open, and its glints
    for j in 0..3 {
        let a = j as f32 * 2.1 + t * 6.0;
        let p = [at[0] + a.cos() * r * 0.55, at[1] + a.sin() * r * 0.2];
        c.dab(
            &Dab::new(p, [r * 0.12, r * 0.05], 0.0, POOLC)
                .cover(0.7 * k.min(1.0))
                .seed(seed + 20.0 + j as f32),
        );
        c.dab(
            &Dab::new([p[0] + 3.0, p[1] - 2.0], [r * 0.08, 1.0], 0.0, GLINT)
                .cover(0.6 * k.min(1.0))
                .seed(seed + 24.0 + j as f32),
        );
    }
}

fn bear(c: &mut Canvas, b: &Bear, t: f32, seed: f32) {
    let open = match b.doing {
        Doing::Waiting => 0.2,
        Doing::Snap(s, _) => (1.0 - (s / 0.15 - 1.0).abs()).max(0.3),
        Doing::Holding(_) => 0.85,
        // three chews, the jaw working; then shut to swallow
        Doing::Eating(s) if s < CHEWS => 0.1 + 0.8 * (s * PI / (CHEWS / 3.0)).sin().abs(),
        Doing::Eating(_) => 0.0,
        Doing::Dunking(_) => 0.0,
    };
    match b.place {
        Where::Lip => lip_bear(c, b, open, seed),
        Where::Pool => pool_bear(c, b, open, t, seed),
    }
}

/// A sockeye as it is now: bent along its arc in the air, swimming on over the lip, or thrashing held.
fn salmon(c: &mut Canvas, f: &Fish, t: f32, seed: f32) {
    let len = 34.0 * f.size;
    let beat = |rate: f32, k: f32| k * (t * rate + seed).sin();
    let pose = match f.flight {
        Flight::Air => {
            // climbing, head up into the falling sheet, leaning a little the way it drifts; past the top
            // it keels over sideways as it drops back, never head first (u: its speed down, -1 climbing
            // hard, 0 at the top, +1 falling)
            let side = if f.v[0] < 0.0 { -1.0 } else { 1.0 };
            let u = f.v[1] / 150.0;
            let lean = (0.3 + 0.6 * (u + 1.0)).clamp(0.3, 1.45);
            // the arc's own curve shown harder than the path's, as a leaping fish bends
            let v2 = f.v[0] * f.v[0] + f.v[1] * f.v[1];
            let g = if f.v[1] < 0.0 { RISE_G } else { FALL_G };
            let turn = (f.v[0].abs() * g / (v2 * v2.sqrt()).max(1.0)) * len * 3.0;
            Pose {
                at: f.at,
                heading: -FRAC_PI_2 + side * lean,
                bend: turn.clamp(0.0, 0.6) + 0.12,
                beat: beat(24.0, if u < 0.0 { 0.3 } else { 0.12 }),
                len,
                fade: 1.0,
                belly: side,
                murk: 0.0,
            }
        }
        Flight::Over(s) => {
            // over the lip and swimming on upstream, going down into the slack water and away
            let k = 1.0 - s / OVER;
            Pose {
                at: f.at,
                heading: -FRAC_PI_2 + 0.2 * (t * 7.0 + seed).sin(),
                bend: 0.0,
                beat: beat(14.0, 0.35),
                len: len * (0.55 + 0.35 * k),
                fade: (k * 1.6).min(1.0),
                belly: 1.0,
                murk: (1.0 - k) * 0.6 + 0.05,
            }
        }
        Flight::Held => Pose {
            // crosswise in the jaws, bending and beating as it fights
            at: f.at,
            heading: PI + 0.2 * (t * 9.0 + seed).sin(),
            bend: beat(11.0, 0.5),
            beat: beat(19.0, 0.4),
            len,
            fade: 1.0,
            belly: -1.0,
            murk: 0.0,
        },
        Flight::Gone => return,
    };
    sockeye(c, &pose, seed);
}

/// What the hand remembers of the frame before: where each bear's head and body were.
#[derive(Default)]
pub struct Hand {
    was: Option<[[f32; 2]; 4]>,
}

/// Where a bear's head is pressed.
pub fn head_at(b: &Bear) -> [f32; 2] {
    let s = b.size;
    match b.place {
        Where::Lip => [b.x - 12.0 * s + b.look * 0.5, LIP - 20.0 * s + b.dip],
        Where::Pool => [b.x + b.look, CHURN - 6.0 - 16.0 * s + b.dip],
    }
}

fn body_at(b: &Bear) -> [f32; 2] {
    let s = b.size;
    match b.place {
        Where::Lip => [b.x + 12.0 * s, LIP - 22.0 * s],
        Where::Pool => [b.x, CHURN - 6.0 - 12.0 * s],
    }
}

/// The clay re-modelled as the bears move: before they are pressed again where they now are, the hand
/// drags the last frame's fur after a head that turns or dips and a body that walks, in strokes along
/// the move.
pub fn remodel(c: &mut Canvas, falls: &Falls, hand: &mut Hand) {
    let [a, b] = &falls.bears;
    let now = [head_at(a), body_at(a), head_at(b), body_at(b)];
    if let Some(was) = hand.was {
        for k in 0..4 {
            let (p, q) = (was[k], now[k]);
            let d = (q[0] - p[0]).hypot(q[1] - p[1]);
            if !(1.0..80.0).contains(&d) {
                continue;
            }
            let s = falls.bears[k / 2].size;
            let r = if k % 2 == 0 { 7.0 } else { 11.0 } * s;
            let n = [-(q[1] - p[1]) / d, (q[0] - p[0]) / d];
            // past where it now is: the clay is pushed on ahead of the move
            let on = [q[0] + (q[0] - p[0]) * 0.4, q[1] + (q[1] - p[1]) * 0.4];
            for o in [-0.55f32, 0.0, 0.55] {
                let off = [n[0] * o * r, n[1] * o * r];
                c.smear(
                    [p[0] + off[0], p[1] + off[1]],
                    [on[0] + off[0], on[1] + off[1]],
                    r * 0.35,
                    0.7,
                );
            }
        }
    }
    hand.was = Some(now);
}

/// Where a body hit the water, the clay pushed out from it in strokes all round.
fn push(c: &mut Canvas, at: [f32; 2], seed: f32) {
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + seed;
        let (sn, cs) = a.sin_cos();
        let reach = 11.0 + 4.0 * (seed * 3.0 + k as f32).sin();
        c.smear(
            [at[0] + cs * 2.0, at[1] + sn * 1.2],
            [at[0] + cs * reach, at[1] + sn * reach * 0.55],
            2.6,
            0.75,
        );
    }
}

/// Presses this frame's figures into the clay: the waiting fish and the bears, then the fish in the air
/// and the spray (two halves, so a frame's work can be spread).
pub fn press_all(c: &mut Canvas, falls: &Falls, hand: &mut Hand, frame: i64) {
    remodel(c, falls, hand);
    press_back(c, falls, frame);
    press_front(c, falls, &falls.pushes, frame);
}

/// Sockeye holding in the pool under the water, nosing up toward the falls against the current: each
/// swims, its tail working, slips back a little and drives up again, now and then darting across.
fn waiting(c: &mut Canvas, t: f32, seed: f32) {
    for k in 0..9 {
        let kf = k as f32;
        let home = [(kf * 61.3) % 228.0 + 6.0, CHURN + 40.0 + (kf * 37.0) % 96.0];
        // holding station: a slow surge up and slip back, and a dart now and then
        let surge = (t * (0.5 + 0.07 * kf) + kf * 1.9).sin();
        let d = (t * 0.23 + kf * 0.77).fract();
        let dart = if d > 0.86 {
            ((d - 0.86) / 0.14 * PI).sin()
        } else {
            0.0
        };
        let drift = 14.0 * (t * 0.13 + kf * 2.3).sin();
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let at = [
            home[0] + drift + side * 16.0 * dart,
            home[1] - 7.0 * surge - 10.0 * dart,
        ];
        let lean = 0.6 * (kf * 1.7).sin() + 0.15 * (t * 0.9 + kf).sin() + side * 0.8 * dart;
        // deeper toward us, dimmer
        let deep = ((at[1] - CHURN) / 140.0).clamp(0.0, 1.0);
        sockeye(
            c,
            &Pose {
                at,
                heading: -FRAC_PI_2 + lean,
                bend: 0.25 * (t * 2.1 + kf).sin() + side * 0.4 * dart,
                beat: 0.3 * (t * (8.0 + 6.0 * dart + kf % 3.0) + kf).sin(),
                len: 25.0 + 3.0 * (kf * 2.1).sin(),
                fade: 0.8,
                belly: side,
                murk: 0.7 + 0.15 * deep,
            },
            seed + kf * 3.1,
        );
    }
}

/// The fish waiting in the pool, those that cleared, and the bears.
pub fn press_back(c: &mut Canvas, falls: &Falls, frame: i64) {
    let seed = (frame % 97) as f32 * 0.37;
    let t = falls.t;
    waiting(c, t, seed);
    // fish that cleared, swimming on into the slack water behind the lip bear's legs
    for (k, f) in falls.fish.iter().enumerate() {
        if matches!(f.flight, Flight::Over(_)) {
            salmon(c, f, t, seed + k as f32);
        }
    }
    // the bears first: a fish in the air passes in front of them
    for b in &falls.bears {
        if b.x > -50.0 && b.x < 290.0 {
            bear(c, b, t, seed);
        }
    }
}

/// Where bodies hit the water, the fish in the air and in the jaws, and the spray.
pub fn press_front(c: &mut Canvas, falls: &Falls, pushes: &[[f32; 2]], frame: i64) {
    let seed = (frame % 97) as f32 * 0.37;
    let t = falls.t;
    for &at in pushes {
        push(c, at, seed);
    }
    for (k, f) in falls.fish.iter().enumerate() {
        if matches!(f.flight, Flight::Over(_)) {
            continue;
        }
        // the water's clay dragged up after a fish in the air, then the fish pressed at its head
        if f.flight == Flight::Air {
            let back = [f.at[0] - f.v[0] / 12.0, f.at[1] - f.v[1] / 12.0];
            c.smear(back, f.at, 2.5 * f.size, 0.55);
        }
        salmon(c, f, t, seed + k as f32);
    }
    for d in &falls.drops {
        // each drop drawn out along its flight
        let r = 1.2 + d.life * 2.5;
        let speed = d.v[0].hypot(d.v[1]);
        c.dab(
            &Dab::new(
                d.at,
                [r + speed * 0.025, r * 0.75],
                d.v[1].atan2(d.v[0]),
                SPRAY,
            )
            .cover(0.9)
            .thick(1.2)
            .seed(seed),
        );
    }
}
