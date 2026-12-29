//! The fringe-lipped bat as the flashes find it: its silhouette (`bat`) and where it is (`bat_at`), circling
//! beyond the bank, hanging over its frog, the strike straight down and the getaway.

use crate::pond::Phase;
use crate::scene::{grey, light, View};
use toy_kit::paint::Painter;

/// The fringe-lipped bat: its body, the big ears, the wings at `flap` (radians) in the flash.
pub fn bat(p: &mut Painter, v: &View, at: [f64; 3], flap: f64, phase: Phase) {
    let [x, y, z] = at;
    // (beyond the flash's reach it is only just there: the edge of the light, a pale wing)
    let l = (light(x, y, z) * 1.6).clamp(0.45, 1.25);
    // (never drawn larger than a near frog: close to the lens it would fill the plate; and small
    // enough that each flash of the strike finds it clear of the one before, the dark between)
    let fall = (HANG + 0.22 * z - 1.2) * v.s(z) / (DIVE * crate::plate::FLASH_HZ);
    let s = (v.s(z) * 0.3).min(v.s(16.0) * 0.18).min(0.75 * fall / 7.0);
    let o = v.at(x, y, z);
    let px = |dx: f64, dy: f64| [o[0] + (dx * s) as f32, o[1] - (dy * s) as f32];
    let lift = flap.sin();
    let span = if phase == Phase::Stalk { 7.0 } else { 7.5 };
    // (the skin is opaque and of one tone, so its strokes fill it solid: a silhouette, not a fan)
    let skin = grey(0.5 * l);
    let bone = grey(0.62 * l);
    for side in [-1.0, 1.0] {
        let shoulder = [0.45 * side, 0.5];
        let wrist = [side * span * 0.42, 1.2 + lift * 3.0];
        // the fingers fan from the wrist; the skin between them is cut in scallops
        let fingers = [
            [side * span, lift * 3.6 + 0.4],
            [side * span * 0.82, lift * 1.6 - 1.6],
            [side * span * 0.58, lift * 0.6 - 2.4],
        ];
        let hip = [0.35 * side, -0.9];
        let mut edge = vec![fingers[0]];
        for w in fingers.windows(2) {
            let m = [(w[0][0] + w[1][0]) * 0.5, (w[0][1] + w[1][1]) * 0.5];
            edge.push([m[0] * 0.92 + wrist[0] * 0.08, m[1] * 0.92 + wrist[1] * 0.08]);
            edge.push(w[1]);
        }
        edge.push([
            (fingers[2][0] + hip[0]) * 0.5,
            (fingers[2][1] + hip[1]) * 0.5 + 0.5,
        ]);
        edge.push(hip);
        // the membrane, filled as a fan of soft strokes from the arm to its edge
        let n = 22;
        for i in 0..=n {
            let u = i as f64 / n as f64 * (edge.len() - 1) as f64;
            let k = (u as usize).min(edge.len() - 2);
            let f = u - k as f64;
            let e = [
                edge[k][0] + (edge[k + 1][0] - edge[k][0]) * f,
                edge[k][1] + (edge[k + 1][1] - edge[k][1]) * f,
            ];
            let g = i as f64 / n as f64;
            let root = [
                wrist[0] + (shoulder[0] - wrist[0]) * g,
                wrist[1] + (shoulder[1] - wrist[1]) * g,
            ];
            p.line(
                px(root[0], root[1]),
                px(e[0], e[1]),
                (0.42 * s) as f32 + 0.5,
                0.6,
                skin,
            );
        }
        p.line(
            px(shoulder[0], shoulder[1]),
            px(wrist[0], wrist[1]),
            (0.12 * s) as f32 + 0.4,
            0.6,
            bone,
        );
        for f in fingers {
            p.line(
                px(wrist[0], wrist[1]),
                px(f[0], f[1]),
                (0.05 * s) as f32 + 0.3,
                0.6,
                bone,
            );
        }
        // the ears, short and pointed, leaning out
        p.line(
            px(0.18 * side, 1.4),
            px(0.42 * side, 1.8),
            (0.12 * s) as f32 + 0.3,
            0.6,
            grey(0.55 * l),
        );
    }
    p.line(
        px(0.0, 0.5),
        px(0.0, -0.7),
        (0.42 * s) as f32,
        (0.25 * s) as f32 + 0.6,
        grey(0.5 * l),
    );
    p.disc(px(0.0, 1.05), (0.4 * s) as f32, 0.6, grey(0.55 * l));
    for side in [-1.0, 1.0] {
        p.disc(
            px(0.15 * side, 1.12),
            (0.06 * s) as f32 + 0.4,
            0.4,
            grey(1.2 * l),
        );
    }
}

/// Where the bat is (cm) for its phase and age, closing on the frog at `prey`: circling beyond the bank,
/// drifting in to hang just above the picture over its frog, then the strike, straight down with its
/// wings raised in about seven flashes, each finding it lower by about its own height (speeds drawn); and
/// up and away as fast.
pub fn bat_at(phase: Phase, age: f64, prey: [f64; 2], from: [f64; 3]) -> [f64; 3] {
    let stalk = crate::pond::STALK;
    // (just above the picture's top edge at that depth, straight over the frog: the strike is a column)
    let z = prey[1] + 1.0;
    let hang = [prey[0], HANG + 0.22 * z, z];
    let to = [prey[0], 1.2, z];
    match phase {
        Phase::Circle => {
            let a = age * 2.4 + 0.8;
            [
                26.0 * a.cos(),
                13.0 + 2.0 * (age * 3.1).sin(),
                76.0 + 14.0 * a.sin(),
            ]
        }
        Phase::Stalk if age < stalk - DIVE => {
            let u = (age / (stalk - DIVE)).clamp(0.0, 1.0);
            let e = u * u * (3.0 - 2.0 * u);
            [
                from[0] + (hang[0] - from[0]) * e,
                from[1] + (hang[1] - from[1]) * e,
                from[2] + (hang[2] - from[2]) * e,
            ]
        }
        Phase::Stalk => {
            // (at one speed: the flashes find it evenly spaced down the column)
            let u = ((age - (stalk - DIVE)) / DIVE).clamp(0.0, 1.0);
            [hang[0], hang[1] + (to[1] - hang[1]) * u, z]
        }
        // (`from`: where it was drawn when it turned to go, the strike's foot after a strike)
        Phase::Leave if age < HOLD => from,
        Phase::Leave => {
            // (up and away in two or three flashes, each far from the last)
            let a = (age - HOLD).min(crate::pond::LEAVE);
            [
                from[0] + 40.0 * (a + 0.06),
                from[1] + 110.0 * (a + 0.06),
                from[2] + 70.0 * (a + 0.06),
            ]
        }
    }
}

/// How long the bat holds at the bottom of its strike, wings up, over the frog (s): the last image, built
/// up by several flashes, the brightest.
pub const HOLD: f64 = 0.2;

/// How high the strike starts (cm, over the picture's top edge at the frog's depth: this plus 0.22 cm
/// a centimetre of depth).
const HANG: f64 = 7.0;

/// The strike's length (s): the last of the stalk.
pub const DIVE: f64 = 0.46;
