//! The sun at Abu Simbel and the temple's axis: where the rising sun stands on a given day and how far it has
//! climbed, and whether a point inside the rock sees it through every doorway between it and the façade.
//!
//! The temple is a run of rooms along one axis cut into the cliff (`ROOMS`, after the published plans; the
//! sizes are ours, rounded): the façade's doorway, the great hall of the Osiride pillars, a doorway, the
//! second hall, a doorway, the vestibule, the passage into the sanctuary, and the sanctuary itself, its back
//! wall 60 m in, where four gods sit on a bench: Ptah, Amun-Re, Ramesses deified and Re-Horakhty, left to
//! right as you look in. Sunlight is parallel; a point is lit if the line from it back toward the sun passes
//! inside every doorway on the way out. The sun is half a degree wide, so the edge of the light blurs by its
//! width times the distance back to the doorway that cuts it.
//!
//! Coordinates in metres: x across the axis (right as you look in, which is north), y up from the floor, z
//! along the axis into the rock, 0 at the façade's door.

use std::f64::consts::PI;

/// Abu Simbel's latitude (degrees north).
pub const LAT: f64 = 22.337;

/// Day of the year of the two festivals: 22 February and 22 October.
pub const FEB22: f64 = 52.0;
pub const OCT22: f64 = 294.0;

/// A room along the axis: from `z0` to `z1`, `hw` either side of the axis, `h` high.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub z0: f64,
    pub z1: f64,
    pub hw: f64,
    pub h: f64,
}

const fn room(z0: f64, z1: f64, hw: f64, h: f64) -> Room {
    Room { z0, z1, hw, h }
}

/// The rooms from the façade in (ours, rounded from the plans).
pub const ROOMS: [Room; 8] = [
    room(0.0, 6.0, 1.6, 6.2),   // the façade's doorway, cut through the rock
    room(6.0, 24.0, 8.2, 9.0),  // the great hall, eight Osiride pillars
    room(24.0, 27.0, 1.6, 4.4), // a doorway
    room(27.0, 38.0, 5.5, 3.6), // the second hall, four square pillars
    room(38.0, 41.0, 1.5, 3.3), // a doorway
    room(41.0, 45.0, 5.5, 2.9), // the vestibule
    room(45.0, 52.0, 1.4, 2.8), // the passage into the sanctuary
    room(52.0, 60.0, 2.1, 4.2), // the sanctuary
];

/// The back wall of the sanctuary.
pub const BACK: f64 = 60.0;

/// The four gods on their bench against the back wall: centre x, and their names' order.
pub const GODS: [f64; 4] = [-1.48, -0.5, 0.5, 1.48];
/// How wide a seated god is, and the height of his face (m).
pub const GOD_W: f64 = 0.86;
pub const FACE_Y: f64 = 1.97;

/// The sun's angular radius (radians): the blur of a shadow's edge, per metre behind its doorway.
const SUN_R: f64 = 0.0047;

/// The axis's bearing (degrees from north): the direction the façade looks, to the sunrise. Chosen (ours)
/// so that on 22 February the first sun falls on Amun and slides over Ramesses to Re-Horakhty as it climbs;
/// the tests hold the story to it.
pub const AXIS: f64 = 101.6;

/// The sun's declination on day `d` of the year (degrees; the plain cosine model, good to half a degree).
pub fn declination(d: f64) -> f64 {
    -23.44 * (2.0 * PI * (d + 10.0) / 365.0).cos()
}

/// The morning sun's bearing (degrees from north) when it stands `alt` degrees up on day `d`.
pub fn bearing(d: f64, alt: f64) -> f64 {
    let (p, de, a) = (
        LAT.to_radians(),
        declination(d).to_radians(),
        alt.to_radians(),
    );
    let c = (de.sin() - a.sin() * p.sin()) / (a.cos() * p.cos());
    c.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Which way the light runs inside: per metre along the axis, how far it moves across (+x) and down.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beam {
    /// across per metre in (tan of the sun's bearing off the axis)
    pub tx: f64,
    /// down per metre in
    pub ty: f64,
    /// how strong (0 before the sun is up, rising as its disc clears the hills)
    pub power: f64,
}

impl Beam {
    /// The light on day `d` with the sun `alt` degrees up, through a temple whose axis bears `axis`.
    pub fn new(d: f64, alt: f64, axis: f64) -> Beam {
        let off = (bearing(d, alt.max(0.0)) - axis).to_radians();
        // the sun's disc clears the hills across the lake over its first degree
        let power = ((alt + 0.25) / 0.9).clamp(0.0, 1.0);
        Beam {
            tx: off.tan(),
            ty: alt.max(0.05).to_radians().tan() / off.cos(),
            power: power * power * (3.0 - 2.0 * power),
        }
    }
}

/// A head (or a raised phone) in the light's way: a ball.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ball {
    pub c: [f64; 3],
    pub r: f64,
}

/// How lit point `p` is, 0..1: how far inside every doorway between it and the façade the line back to
/// the sun passes, blurred by the sun's width; then the balls in the way.
pub fn light(p: [f64; 3], b: &Beam, balls: &[Ball]) -> f64 {
    light_through(p, b, balls, true)
}

/// As `light`; with `inner` false only the façade's doorway stands in the way (the inner doorways no longer
/// frame the beam: a switch).
pub fn light_through(p: [f64; 3], b: &Beam, balls: &[Ball], inner: bool) -> f64 {
    if b.power <= 0.0 {
        return 0.0;
    }
    let mut lit = 1.0f64;
    // the doorway at each room's front: the narrower of the two rooms there
    for (i, r) in ROOMS.iter().enumerate() {
        let z = r.z0;
        let back = p[2] - z;
        if back <= 1e-6 || (!inner && i > 0) {
            break;
        }
        let (hw, h) = match i {
            0 => (r.hw, r.h),
            _ => (r.hw.min(ROOMS[i - 1].hw), r.h.min(ROOMS[i - 1].h)),
        };
        let x = p[0] - back * b.tx;
        let y = p[1] + back * b.ty;
        let blur = (back * SUN_R * 2.0).max(0.004);
        let m = (hw - x.abs()).min(h - y);
        lit = lit.min(((m / blur) + 0.5).clamp(0.0, 1.0));
        if lit <= 0.0 {
            return 0.0;
        }
    }
    if !balls.is_empty() {
        // the line from p back toward the sun
        let d = norm([-b.tx, b.ty, -1.0]);
        for ball in balls {
            let w = [ball.c[0] - p[0], ball.c[1] - p[1], ball.c[2] - p[2]];
            let along = w[0] * d[0] + w[1] * d[1] + w[2] * d[2];
            if along <= 0.0 {
                continue;
            }
            let q = [
                w[0] - along * d[0],
                w[1] - along * d[1],
                w[2] - along * d[2],
            ];
            let miss = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() - ball.r;
            let blur = (along * SUN_R * 2.0).max(0.004);
            lit = lit.min((miss / blur + 0.5).clamp(0.0, 1.0));
        }
    }
    lit * b.power
}

fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
    [v[0] / l, v[1] / l, v[2] / l]
}

/// The lit rectangle across the axis at depth `z` (the shaft's slice there): x from, x to, y top; or None.
pub fn slice(z: f64, b: &Beam, inner: bool) -> Option<[f64; 3]> {
    if b.power <= 0.0 {
        return None;
    }
    let (mut x0, mut x1, mut top) = (f64::MIN, f64::MAX, f64::MAX);
    for (i, r) in ROOMS.iter().enumerate() {
        let back = z - r.z0;
        if back <= 0.0 || (!inner && i > 0) {
            break;
        }
        let (hw, h) = match i {
            0 => (r.hw, r.h),
            _ => (r.hw.min(ROOMS[i - 1].hw), r.h.min(ROOMS[i - 1].h)),
        };
        x0 = x0.max(-hw + back * b.tx);
        x1 = x1.min(hw + back * b.tx);
        top = top.min(h - back * b.ty);
    }
    (x1 > x0 && top > 0.0).then_some([x0, x1, top])
}

/// How lit each god's face is now.
pub fn faces(b: &Beam, balls: &[Ball]) -> [f64; 4] {
    let mut out = [0.0; 4];
    for (o, x) in out.iter_mut().zip(GODS) {
        // the face and a little either side of it: a face half in the light is half lit
        let mut s = 0.0;
        for dx in [-0.12, 0.0, 0.12] {
            s += light([x + dx, FACE_Y, BACK], b, balls);
        }
        *o = s / 3.0;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The god each part of the climb lights most, on day `d`.
    fn story(d: f64) -> Vec<(f64, [f64; 4])> {
        (0..30)
            .map(|k| {
                let alt = 0.3 + k as f64 * 0.2;
                let b = Beam::new(d, alt, AXIS);
                let mut g = [0.0; 4];
                for (i, x) in GODS.iter().enumerate() {
                    for y in [0.6, 1.2, 1.9] {
                        g[i] += light([*x, y, BACK], &b, &[]) / 3.0;
                    }
                }
                (alt, g)
            })
            .collect()
    }

    #[test]
    fn festival_lights_three_never_ptah() {
        for d in [FEB22, OCT22] {
            let s = story(d);
            let most = |i: usize| s.iter().map(|(_, g)| g[i]).fold(0.0, f64::max);
            assert!(most(0) < 0.05, "Ptah lit on day {d}: {s:?}");
            for god in 1..4 {
                assert!(most(god) > 0.15, "god {god} never lit on day {d}: {s:?}");
            }
        }
    }

    #[test]
    fn three_weeks_off_misses() {
        for d in [FEB22 - 20.0, FEB22 + 20.0, OCT22 - 20.0, OCT22 + 20.0] {
            let s = story(d);
            let any = s
                .iter()
                .map(|(_, g)| g.iter().copied().fold(0.0, f64::max))
                .fold(0.0, f64::max);
            assert!(any < 0.1, "day {d} still lights the gods: {any}");
        }
    }

    #[test]
    fn light_runs_out_as_the_sun_climbs() {
        let b = Beam::new(FEB22, 8.0, AXIS);
        assert!(light([0.0, 1.0, BACK], &b, &[]) == 0.0);
        let b = Beam::new(FEB22, -2.0, AXIS);
        assert!(light([0.0, 1.0, 20.0], &b, &[]) == 0.0);
    }
}

#[cfg(test)]
mod tune {
    use super::*;
    #[test]
    #[ignore]
    fn print_story() {
        for axis in [100.4, 100.7, 101.0, 101.3, 101.6, 101.9] {
            for d in [FEB22, OCT22] {
                let mut line = format!("axis {axis} day {d}: ");
                for k in 0..16 {
                    let alt = 0.3 + k as f64 * 0.4;
                    let b = Beam::new(d, alt, axis);
                    let g: Vec<String> = GODS
                        .iter()
                        .map(|x| format!("{:.0}", 9.0 * light([*x, 1.9, BACK], &b, &[])))
                        .collect();
                    line += &format!("{} ", g.join(""));
                }
                println!("{line}");
            }
        }
    }
}
