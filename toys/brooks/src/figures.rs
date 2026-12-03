//! The figures, pressed into the clay fresh every frame where they now are (the scene having been laid
//! back over where they were, not quite all the way: Gratz's ghost of the frame before). Bears in brown
//! clay, their fur in presses that run down and out from the spine; sockeye in spawning colour, the body
//! scarlet and the head olive green; the spray thrown up white. Each frame's presses fall a little
//! differently (the `seed`), as no two frames pushed by hand are the same.

use crate::board::{CHURN, LIP};
use crate::canvas::{Canvas, Dab};
use crate::falls::{Bear, Doing, Falls, Fish, Flight, Where};
use std::f32::consts::{FRAC_PI_2, PI};

const DARK: [f32; 3] = [0.20, 0.12, 0.07];
const FUR: [f32; 3] = [0.38, 0.24, 0.13];
const MUZZLE: [f32; 3] = [0.62, 0.48, 0.32];
const NOSE: [f32; 3] = [0.05, 0.04, 0.04];
const MAW: [f32; 3] = [0.46, 0.12, 0.10];
const WET: [f32; 3] = [0.15, 0.10, 0.07];
const SCARLET: [f32; 3] = [0.80, 0.12, 0.09];
const CRIMSON: [f32; 3] = [0.52, 0.07, 0.07];
const OLIVE: [f32; 3] = [0.22, 0.30, 0.14];
const JAW: [f32; 3] = [0.86, 0.82, 0.70];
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

fn pool_bear(c: &mut Canvas, b: &Bear, open: f32, seed: f32) {
    let s = b.size;
    let w = CHURN - 6.0;
    // only the shoulders and head above the churn, the fur slicked dark with water; ducking, it sinks
    // and its head goes under
    let duck = (b.dip / 26.0).clamp(0.0, 1.0);
    fur(
        c,
        [b.x, w - 6.0 * s + duck * 6.0],
        [24.0 * s, 11.0 * s],
        WET,
        seed,
    );
    // its head, unless it is under
    if duck < 0.5 {
        let at = [b.x + b.look, CHURN - 27.0 * s + b.dip];
        head(c, at, s, open, true, seed + 7.0);
    }
    // the water round it, pressed back over its waist; as it goes under, a boil of white water heaps up
    // where its head went
    for k in 0..9 {
        let a = k as f32 / 8.0 * 2.0 - 1.0;
        let col = if k % 2 == 0 {
            crate::board::FOAM
        } else {
            crate::board::SHADOW
        };
        press(
            c,
            [b.x + a * 28.0 * s, w + 1.0],
            [7.0, 2.5],
            0.0,
            col,
            seed + k as f32,
        );
    }
    if duck > 0.4 {
        // broken white water where its head went under
        for k in 0..3 {
            let a = k as f32 - 1.0;
            let at = [b.x + b.look + a * 9.0 * s, w - (1.0 - a.abs()) * 2.0 * s];
            let col = if k == 1 {
                crate::board::WHITE
            } else {
                crate::board::FOAM
            };
            c.dab(&Dab::new(at, [9.0 * s, 3.2 * s], a * 0.2, col).seed(seed + k as f32));
        }
    }
}

fn bear(c: &mut Canvas, b: &Bear, seed: f32) {
    let open = match b.doing {
        Doing::Waiting => 0.25,
        Doing::Snap(s, _) => (1.0 - (s / 0.18 - 1.0).abs()).max(0.2),
        Doing::Holding(_) => 0.8,
        Doing::Eating(s) => 0.4 + 0.4 * (s * 7.0).sin().abs(),
        Doing::Dunking(_) => 0.0,
    };
    match b.place {
        Where::Lip => lip_bear(c, b, open, seed),
        Where::Pool => pool_bear(c, b, open, seed),
    }
}

/// A sockeye in spawning colour, along its heading `angle` (head first), `len` cells long.
fn fish(c: &mut Canvas, at: [f32; 2], angle: f32, len: f32, fade: f32, seed: f32) {
    let (s, co) = angle.sin_cos();
    let along = |t: f32| [at[0] + co * t * len * 0.5, at[1] + s * t * len * 0.5];
    let cover = fade.clamp(0.0, 1.0);
    // the tail's fork, the body in three presses (the spawning male's humped back above it), the olive
    // head with its pale hooked jaw and dark eye
    let tail = along(-1.0);
    let up = [s, -co];
    let hump = [up[0] * len * 0.05, up[1] * len * 0.05];
    c.dab(
        &Dab::new(tail, [len * 0.08, len * 0.18], angle + PI * 0.5, CRIMSON)
            .cover(cover)
            .seed(seed),
    );
    for (t, w, col) in [
        (-0.6, 0.09, CRIMSON),
        (-0.2, 0.17, SCARLET),
        (0.22, 0.18, SCARLET),
    ] {
        c.dab(
            &Dab::new(along(t), [len * 0.28, len * w], angle, col)
                .cover(cover)
                .seed(seed + t),
        );
    }
    let back = along(-0.05);
    let back = [back[0] + hump[0], back[1] + hump[1]];
    c.dab(
        &Dab::new(back, [len * 0.34, len * 0.06], angle, CRIMSON)
            .cover(cover * 0.8)
            .seed(seed + 2.0),
    );
    c.dab(
        &Dab::new(along(0.62), [len * 0.13, len * 0.11], angle, OLIVE)
            .cover(cover)
            .seed(seed + 3.0),
    );
    c.dab(
        &Dab::new(along(0.82), [len * 0.09, len * 0.06], angle + 0.3, JAW)
            .cover(cover)
            .seed(seed + 4.0),
    );
    c.dab(
        &Dab::new(
            along(0.66),
            [len * 0.03, len * 0.03],
            0.0,
            [0.03, 0.03, 0.02],
        )
        .cover(cover)
        .seed(seed),
    );
}

fn salmon(c: &mut Canvas, f: &Fish, t: f32, seed: f32) {
    let len = 27.0 * f.size;
    match f.flight {
        Flight::Air => {
            // bent along its flight, flexing as it beats its tail in the air
            let a = f.v[1].atan2(f.v[0] + 1e-3);
            let flex = 0.25 * (t * 24.0 + seed).sin();
            fish(c, f.at, a + flex, len, 1.0, seed);
        }
        Flight::Over(s) => {
            // over the lip and swimming on upstream, sinking out of sight
            let k = 1.0 - s / 1.4;
            fish(
                c,
                f.at,
                -FRAC_PI_2 + 0.3 * (t * 14.0).sin(),
                len * (0.6 + 0.4 * k),
                k * 0.8,
                seed,
            );
        }
        Flight::Held => {
            fish(c, f.at, 0.15 * (t * 18.0 + seed).sin(), len, 1.0, seed);
        }
        Flight::Gone => {}
    }
}

/// Presses this frame's figures into the clay: the waiting fish and the bears, then the fish in the air
/// and the spray (two halves, so a frame's work can be spread).
pub fn press_all(c: &mut Canvas, falls: &Falls, frame: i64) {
    press_back(c, falls, frame);
    press_front(c, falls, frame);
}

/// The fish waiting in the pool and the bears.
pub fn press_back(c: &mut Canvas, falls: &Falls, frame: i64) {
    let seed = (frame % 97) as f32 * 0.37;
    let t = falls.t;
    // sockeye waiting in the pool, dim shapes under the water, nosing up toward the falls
    for k in 0..9 {
        let kf = k as f32;
        let x = (kf * 61.3 + 9.0 * (t * 0.4 + kf).sin()) % 228.0 + 6.0;
        let y = CHURN + 26.0 + ((kf * 37.0 - t * (5.0 + kf % 3.0)).rem_euclid(110.0));
        let a = -FRAC_PI_2 + 0.5 * (kf * 1.7).sin() + 0.25 * (t * 1.3 + kf * 2.0).sin();
        let (sn, cs) = a.sin_cos();
        let dim = [0.40, 0.17, 0.15];
        c.dab(
            &Dab::new([x, y], [10.0, 5.5], a, dim)
                .cover(0.75)
                .thick(0.7)
                .seed(seed + kf),
        );
        c.dab(
            &Dab::new([x - cs * 11.0, y - sn * 11.0], [2.4, 4.0], a, dim)
                .cover(0.75)
                .thick(0.7)
                .seed(kf),
        );
    }
    // the bears first: a fish in the air passes in front of them
    for b in &falls.bears {
        if b.x > -50.0 && b.x < 290.0 {
            bear(c, b, seed);
        }
    }
}

/// The fish in the air and in the jaws, and the spray.
pub fn press_front(c: &mut Canvas, falls: &Falls, frame: i64) {
    let seed = (frame % 97) as f32 * 0.37;
    let t = falls.t;
    for (k, f) in falls.fish.iter().enumerate() {
        salmon(c, f, t, seed + k as f32);
    }
    for d in &falls.drops {
        let r = 1.2 + d.life * 2.5;
        c.dab(
            &Dab::new(d.at, [r, r], 0.0, SPRAY)
                .cover(0.9)
                .thick(1.2)
                .seed(seed),
        );
    }
}
