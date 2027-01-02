//! The toy's player, as a label's artist drew a figure for the key plate and the colour plates: one silhouette
//! with a black key line round it (every part's outline laid down first, so a part never cuts another), the
//! flat colours inside, then the brush's interior lines over them: folds of the kurta, the turban's winds,
//! the moustache's curl, a few hatched strokes on the shadow side. Tapered strokes (`Plates::cone`) are the
//! brush's swell and taper.
//!
//! He is an old club player of North Chennai, bust length, in a vermilion turban with its tail hanging, a
//! white kurta with a yellow shawl over one shoulder, a white handlebar moustache. His poses: at rest (arms folded,
//! waiting his turn), reaching (his turn: the right arm out toward the board, a finger flicking the striker),
//! cheering (the game won: both arms up, a marigold garland), bowed (the game lost).

use crate::plate::{Ink, On, Plates};
use std::f64::consts::PI;

const LINE: Ink = Ink::k(1.0);
/// Buff under yellow: a warm tan.
pub const SKIN: Ink = Ink::new(1.0, 0.0, 0.0, 0.0, 0.0).buff(1.0);
const KURTA: Ink = Ink::PAPER;
pub const TURBAN: Ink = Ink::new(0.0, 1.0, 0.0, 0.0, 0.0);
const SHAWL: Ink = Ink::new(1.0, 0.0, 0.0, 0.0, 0.0);
const MARIGOLD: Ink = Ink::new(1.0, 1.0, 0.0, 0.0, 0.0);
const STRIKER: Ink = Ink::new(0.0, 0.0, 0.0, 0.0, 0.0).buff(1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Rest,
    Reach,
    Cheer,
    Bowed,
}

/// A part of the silhouette: a tapered stroke from `a` (radius `ra`) to `b` (radius `rb`), in the figure's
/// units (its roundel's radius is 1, y up toward the board); `free` if it may break out of the roundel (an arm
/// reaching or raised).
#[derive(Clone, Copy)]
struct Part {
    a: (f64, f64),
    b: (f64, f64),
    ra: f64,
    rb: f64,
    ink: Ink,
    free: bool,
}

const fn part(a: (f64, f64), b: (f64, f64), ra: f64, rb: f64, ink: Ink) -> Part {
    Part {
        a,
        b,
        ra,
        rb,
        ink,
        free: false,
    }
}

/// The figure's parts in this pose, back to front, and how far its head is dipped.
fn parts(pose: Pose, out: &mut Vec<Part>) -> f64 {
    let dip = if pose == Pose::Bowed { -0.1 } else { 0.0 };
    // the turban's tail, hanging behind his shoulder
    out.push(part((0.2, 0.18 + dip), (0.34, -0.26), 0.07, 0.045, TURBAN));
    // the body: a kurta widening to the waist, its shoulders
    out.push(part((0.0, -0.32), (0.0, -0.9), 0.26, 0.46, KURTA));
    out.push(part((-0.32, -0.46), (0.32, -0.46), 0.15, 0.15, KURTA));
    // the shawl over his left shoulder, across to his right hip
    out.push(part((-0.32, -0.42), (0.3, -0.9), 0.1, 0.13, SHAWL));
    // the arms
    let (a1, a2) = arms(pose);
    let free = matches!(pose, Pose::Reach | Pose::Cheer);
    for (k, arm) in [a1, a2].into_iter().enumerate() {
        let f = free && (k == 1 || pose == Pose::Cheer);
        for p in [
            part(arm[0], arm[1], 0.11, 0.09, KURTA),
            part(arm[1], arm[2], 0.09, 0.07, KURTA),
            part(arm[2], arm[3], 0.065, 0.05, SKIN),
        ] {
            out.push(Part { free: f, ..p });
        }
    }
    // the neck, the ears and the head: a long face, its jaw narrower than its brow
    out.push(part((0.0, -0.36 + dip), (0.0, -0.22 + dip), 0.1, 0.1, SKIN));
    for s in [-1.0, 1.0] {
        out.push(part(
            (s * 0.22, -0.02 + dip),
            (s * 0.22, -0.02 + dip),
            0.055,
            0.055,
            SKIN,
        ));
    }
    out.push(part((0.0, -0.2 + dip), (0.0, 0.02 + dip), 0.15, 0.21, SKIN));
    // the turban: a full wound crown above the brow, and the band across it
    let tb = 0.18 + dip;
    out.push(part((-0.08, tb + 0.1), (0.1, tb + 0.12), 0.2, 0.19, TURBAN));
    out.push(part(
        (-0.26, tb - 0.02),
        (0.27, tb + 0.04),
        0.085,
        0.095,
        TURBAN,
    ));
    if pose == Pose::Reach {
        // the striker under his finger
        out.push(Part {
            free: true,
            ..part((0.84, 0.62), (0.84, 0.62), 0.1, 0.1, STRIKER)
        });
    }
    dip
}

/// An arm: shoulder, elbow, wrist, fingertips.
type Arm = [(f64, f64); 4];

/// Each arm in this pose.
fn arms(pose: Pose) -> (Arm, Arm) {
    match pose {
        Pose::Rest | Pose::Bowed => (
            [(-0.38, -0.48), (-0.44, -0.74), (0.06, -0.66), (0.22, -0.64)],
            [(0.38, -0.48), (0.44, -0.76), (-0.04, -0.74), (-0.2, -0.72)],
        ),
        Pose::Reach => (
            [(-0.38, -0.48), (-0.44, -0.74), (0.04, -0.68), (0.2, -0.66)],
            [(0.38, -0.46), (0.6, -0.2), (0.72, 0.3), (0.82, 0.52)],
        ),
        Pose::Cheer => (
            [(-0.38, -0.46), (-0.62, -0.16), (-0.7, 0.26), (-0.72, 0.44)],
            [(0.38, -0.46), (0.62, -0.16), (0.7, 0.26), (0.72, 0.44)],
        ),
    }
}

/// How much larger than his roundel's unit he is drawn, and how far down.
const ZOOM: f64 = 1.25;
const DROP: f64 = 0.08;

/// Draws him at the centre of his roundel, through `at0` (the roundel's frame, units of its radius `r0`, to the
/// screen), in `pose`, cut to the roundel `round` (its centre on the screen and radius) but for a reaching or
/// raised arm; `hush` (0..1) prints his colours out to paper and blue (the waiting player's label, quieter
/// than the mover's).
pub fn draw(
    pl: &mut Plates,
    at0: &dyn Fn(f64, f64) -> [f64; 2],
    r0: f64,
    round: ([f64; 2], f64),
    pose: Pose,
    hush: f32,
) {
    // the bust drawn large in its roundel, its waist under the strength ribbon
    let r = r0 * ZOOM;
    let at = |x: f64, y: f64| at0(x * ZOOM, y * ZOOM - DROP);
    let at: &dyn Fn(f64, f64) -> [f64; 2] = &at;
    let mut ps: Vec<Part> = Vec::with_capacity(24);
    let dip = parts(pose, &mut ps);
    let ln = (r * 0.04).max(0.9);
    let cut = |pl: &mut Plates, p: &Part| pl.clip((!p.free).then_some(round));
    // the key plate's outline of the whole figure, overprinting; then the colours inside it
    for p in &ps {
        cut(pl, p);
        pl.cone(
            at(p.a.0, p.a.1),
            at(p.b.0, p.b.1),
            p.ra * r + ln,
            p.rb * r + ln,
            On::Key,
            LINE,
        );
    }
    for p in &ps {
        cut(pl, p);
        pl.cone(
            at(p.a.0, p.a.1),
            at(p.b.0, p.b.1),
            p.ra * r,
            p.rb * r,
            On::All,
            quiet(p.ink, hush),
        );
    }
    pl.clip(Some(round));
    details(pl, at, r, ln, pose, dip, hush);
    pl.clip(None);
}

/// The brush's interior lines: the face, the moustache, the turban's winds, the kurta's placket and folds,
/// hatching on the side away from the light.
fn details(
    pl: &mut Plates,
    at: &dyn Fn(f64, f64) -> [f64; 2],
    r: f64,
    ln: f64,
    pose: Pose,
    dip: f64,
    hush: f32,
) {
    let key = |pl: &mut Plates, a: (f64, f64), b: (f64, f64), wa: f64, wb: f64| {
        pl.cone(
            at(a.0, a.1 + dip),
            at(b.0, b.1 + dip),
            wa * ln,
            wb * ln,
            On::Key,
            LINE,
        );
    };
    // the eyes (shut when bowed), the brows, the nose, the mouth
    for s in [-1.0, 1.0] {
        if pose == Pose::Bowed {
            key(pl, (s * 0.13, -0.02), (s * 0.05, -0.03), 0.7, 0.5);
        } else {
            pl.disc(at(s * 0.085, -0.005 + dip), ln * 0.85, On::Key, LINE);
        }
        key(pl, (s * 0.04, 0.055), (s * 0.15, 0.075), 0.6, 0.25);
        // the lines of age under each eye
        key(pl, (s * 0.06, -0.06), (s * 0.13, -0.05), 0.3, 0.2);
    }
    key(pl, (0.01, 0.03), (0.03, -0.08), 0.6, 0.6);
    key(pl, (0.03, -0.08), (-0.02, -0.09), 0.6, 0.4);
    key(pl, (-0.05, -0.19), (0.05, -0.19), 0.5, 0.5);
    // the moustache: white, curled up at its ends
    let tips = |s: f64| {
        [
            (s * 0.015, -0.115),
            (s * 0.11, -0.13),
            (s * 0.18, -0.1),
            (s * 0.2, -0.05),
        ]
    };
    for (grow, ink, on) in [(ln, LINE, On::Key), (0.0, Ink::PAPER, On::All)] {
        for s in [-1.0, 1.0] {
            let m = tips(s);
            let w = [0.035, 0.03, 0.02, 0.012];
            for k in 0..3 {
                let (a, b) = (m[k], m[k + 1]);
                pl.cone(
                    at(a.0, a.1 + dip),
                    at(b.0, b.1 + dip),
                    w[k] * r + grow,
                    w[k + 1] * r + grow,
                    on,
                    ink,
                );
            }
        }
    }
    // the turban's winds, across the crown and the band
    let tb = 0.18;
    for k in 0..4 {
        let y = tb + 0.02 + k as f64 * 0.07;
        let x0 = -0.24 + k as f64 * 0.03;
        key(
            pl,
            (x0, y - 0.05),
            (0.22 - k as f64 * 0.03, y + 0.04),
            0.25,
            0.6,
        );
    }
    // the kurta: its placket and buttons, folds, hatching on its shadow side
    let key0 = |pl: &mut Plates, a: (f64, f64), b: (f64, f64), wa: f64, wb: f64| {
        pl.cone(at(a.0, a.1), at(b.0, b.1), wa * ln, wb * ln, On::Key, LINE);
    };
    key0(pl, (0.0, -0.36), (0.0, -0.62), 0.6, 0.4);
    for k in 0..3 {
        pl.disc(at(0.0, -0.42 - k as f64 * 0.075), ln * 0.75, On::Key, LINE);
    }
    for k in 0..4 {
        let x = 0.22 + k as f64 * 0.05;
        key0(pl, (x, -0.7 - k as f64 * 0.02), (x + 0.04, -0.9), 0.2, 0.6);
    }
    // the shawl's fringed edge
    key0(pl, (-0.26, -0.34), (0.36, -0.82), 0.35, 0.35);
    if pose == Pose::Cheer {
        pl.clip(None);
        garland(pl, at, r, -0.4, 0.34, hush);
    }
}

/// A marigold garland round a neck: `y` its low point's height above the centre, `w` its half width.
pub fn garland(
    pl: &mut Plates,
    at: &dyn Fn(f64, f64) -> [f64; 2],
    r: f64,
    y: f64,
    w: f64,
    hush: f32,
) {
    let flowers: Vec<[f64; 2]> = (0..11)
        .map(|k| {
            let a = PI + k as f64 * PI / 10.0;
            at(a.cos() * w, y + 0.18 + a.sin() * 0.3)
        })
        .collect();
    for &f in &flowers {
        pl.disc(f, r * 0.075, On::Key, LINE);
    }
    for &f in &flowers {
        pl.disc(f, r * 0.06, On::All, quiet(MARIGOLD, hush));
        pl.disc(f, r * 0.018, On::Key, LINE);
    }
}

/// An ink printed quieter: its warm inks taken out toward paper, the blue and black kept.
pub fn quiet(i: Ink, hush: f32) -> Ink {
    if hush <= 0.0 {
        return i;
    }
    let k = 1.0 - hush.clamp(0.0, 1.0);
    Ink {
        y: i.y * k,
        r: i.r * k,
        p: i.p * k,
        f: i.f * k,
        ..i
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pose_is_one_figure_of_tapered_strokes() {
        for pose in [Pose::Rest, Pose::Reach, Pose::Cheer, Pose::Bowed] {
            let mut v = Vec::new();
            parts(pose, &mut v);
            assert!(v.len() > 12 && v.len() < 24, "{pose:?}");
            for p in v {
                // inside the medallion, more or less (a reaching hand may break its rim)
                for (x, y) in [p.a, p.b] {
                    assert!(p.free || x.hypot(y) < 1.0, "{pose:?} {x} {y}");
                }
            }
        }
    }

    #[test]
    fn a_hushed_ink_keeps_its_blue_and_black() {
        let i = quiet(Ink::new(1.0, 1.0, 0.5, 0.5, 1.0).buff(1.0), 1.0);
        assert_eq!((i.y, i.r, i.p, i.f), (0.0, 0.0, 0.0, 0.0));
        assert_eq!((i.b, i.k), (0.5, 0.5));
    }
}
