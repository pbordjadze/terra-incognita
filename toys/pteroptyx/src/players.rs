//! The players' fireflies on the cel: yours and each friend's, each in a colour of its own by seat, the
//! same on every phone (seat 0 amber, seat 1 blue, …), so you can always tell whose is whose. A tap flies
//! the firefly to the tree in a short arc, leaving a painted trail, and its flash is a burst of its own
//! colour, a ring spreading as far as the fireflies that see it, and a haze of the colour over the tree it
//! nudged. A friend coming flies in from the river's edge; one going rises off into the dark.

use crate::cel::Drawing;
use crate::river::{FLASH_S, PLAYER_SEE};
use toy_kit::paint::Painter;

/// The players' colours, by seat (painted as the cel's other lights are: a dab and a soft ring).
pub const TINTS: [[f32; 3]; 8] = [
    [1.0, 0.6, 0.24],
    [0.38, 0.72, 1.0],
    [1.0, 0.45, 0.66],
    [0.72, 0.56, 1.0],
    [1.0, 0.86, 0.36],
    [0.4, 1.0, 0.86],
    [1.0, 0.76, 0.76],
    [0.86, 0.86, 0.56],
];

pub fn tint(seat: u8) -> [f32; 3] {
    TINTS[seat as usize % TINTS.len()]
}

/// A tap's flight (s), how long its trail stays, its flash's burst, and the haze over the tree it nudged.
const FLY_S: f32 = 0.2;
const TRAIL_S: f32 = 0.9;
const BURST_S: f32 = 0.55;
const HAZE_S: f32 = 1.8;
/// A friend's flight in (s) and off.
pub const COME_S: f32 = 1.8;
pub const GO_S: f32 = 2.6;

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A point `u` of the way along a firefly's arc from `a` to `b` (world units): it rises a little as it goes.
fn arc(a: [f32; 2], b: [f32; 2], u: f32) -> [f32; 2] {
    let d = (b[0] - a[0]).hypot(b[1] - a[1]);
    let lift = (u * std::f32::consts::PI).sin() * 0.12 * d.min(1.0);
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u - lift]
}

/// One player's firefly as drawn now.
pub struct Flier {
    /// Its arc (world), how far along it the firefly is (0..1), how much of the arc behind it still shows
    /// as a trail (0..1 of the way), and the trail's strength.
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub along: f32,
    pub tail: f32,
    pub trail: f32,
    /// Where it last flashed and how long ago (s).
    pub flash: [f32; 2],
    pub lit: f32,
    pub tint: [f32; 3],
    /// How much of it shows (coming, going), and its seat (for its hover).
    pub fade: f32,
    pub seat: u8,
}

impl Flier {
    /// A firefly that flew `from` → `to` `flew` seconds ago, tapped `lit` seconds ago: it flashes as it
    /// arrives, a flight after the tap (so a friend's phone, hearing of the tap a moment late, shows the
    /// flash when the tapper's does).
    pub fn tapped(from: [f32; 2], to: [f32; 2], flew: f32, lit: f32, seat: u8) -> Flier {
        let lit = if flew <= lit { lit - FLY_S } else { lit };
        Flier {
            from,
            to,
            along: (flew / FLY_S).min(1.0),
            tail: 1.0,
            trail: (1.0 - flew / TRAIL_S).clamp(0.0, 1.0),
            flash: to,
            lit,
            tint: tint(seat),
            fade: 1.0,
            seat,
        }
    }

    /// A friend flying in from `edge` to `to`, `here` seconds after it came.
    pub fn coming(edge: [f32; 2], to: [f32; 2], here: f32, seat: u8) -> Flier {
        let u = here / COME_S;
        Flier {
            from: edge,
            to,
            along: ease(u),
            tail: 0.45,
            trail: (1.6 - u).clamp(0.0, 1.0),
            flash: to,
            lit: 9.0,
            tint: tint(seat),
            fade: (here / 0.3).clamp(0.0, 1.0),
            seat,
        }
    }

    /// A friend rising off from `at`, `gone` seconds after it went.
    pub fn going(at: [f32; 2], gone: f32, seat: u8) -> Flier {
        let u = gone / GO_S;
        let off = if seat.is_multiple_of(2) { -0.55 } else { 0.55 };
        Flier {
            from: at,
            to: [at[0] + off, -0.75],
            along: ease(u),
            tail: 0.4,
            trail: 1.0,
            flash: at,
            lit: 9.0,
            tint: tint(seat),
            fade: (1.0 - u).clamp(0.0, 1.0),
            seat,
        }
    }
}

impl Drawing<'_> {
    pub(crate) fn flier(&self, pt: &mut Painter, f: &Flier) {
        let v = self.view;
        let k = v.ppp;
        let c = f.tint;
        let a = |alpha: f32| [c[0], c[1], c[2], alpha * f.fade];
        // the trail: dabs of its colour along the arc behind it, the newest brightest
        if f.trail > 0.01 && f.along > 0.0 {
            let start = (f.along - f.tail).max(0.0);
            for i in 0..=14 {
                let w = i as f32 / 14.0;
                let q = v.px(arc(f.from, f.to, start + (f.along - start) * w));
                let j = self.j(31_000 + f.seat as u64 * 40 + i);
                let q = [q[0] + j[0], q[1] + j[1]];
                pt.glow(q, q, (0.7 + 1.1 * w) * k, 1.4 * k, a(0.5 * w * f.trail));
            }
        }
        // the firefly itself, hovering: a dab of its colour in a halo, so you can always find it
        let t = self.d as f32 / 24.0;
        let s = f.seat as f32;
        let bob = if f.along >= 1.0 && self.boil {
            [
                (t * 2.1 + s).sin() * 1.6 * k,
                (t * 1.7 + s * 2.0).cos() * 1.3 * k,
            ]
        } else {
            [0.0, 0.0]
        };
        let q = v.px(arc(f.from, f.to, f.along));
        let q = [q[0] + bob[0], q[1] + bob[1]];
        pt.glow(q, q, 6.0 * k, 6.0 * k, a(0.16));
        pt.ring(q, 6.0 * k, 0.9 * k, 0.8 * k, a(0.7));
        pt.disc(q, 1.7 * k, 0.8 * k, a(1.0));
        if (0.0..BURST_S).contains(&f.lit) {
            self.burst(pt, f);
        }
    }

    /// A player's flash: a burst of its colour, and a ring spreading as far as the fireflies that see it.
    fn burst(&self, pt: &mut Painter, f: &Flier) {
        let v = self.view;
        let k = v.ppp;
        let c = f.tint;
        let u = f.lit / BURST_S;
        let b = (1.0 - u) * f.fade;
        let at = v.px(f.flash);
        let white = [
            0.5 + 0.5 * c[0],
            0.5 + 0.5 * c[1],
            0.5 + 0.5 * c[2],
            if f.lit < FLASH_S * 1.5 { b } else { 0.4 * b },
        ];
        pt.glow(
            at,
            at,
            (4.0 + 7.0 * u) * k,
            7.0 * k,
            [c[0], c[1], c[2], 0.6 * b],
        );
        pt.glow(at, at, 2.0 * k, 1.2 * k, white);
        let reach = 6.0 * k + ease(u * 1.4) * PLAYER_SEE * v.s;
        pt.glow_ring(at, reach, 1.4 * k, 2.4 * k, [c[0], c[1], c[2], 0.4 * b]);
        // its reflection, a long stroke of its colour in the water
        let m = v.mirror(at);
        pt.glow(
            [m[0], m[1] - 3.0 * k],
            [m[0], m[1] + 16.0 * k],
            1.4 * k,
            2.0 * k,
            [c[0], c[1], c[2], 0.35 * b],
        );
    }

    /// The haze of a player's colour over the tree it last nudged, fading (drawn under the fireflies).
    pub(crate) fn haze(&self, pt: &mut Painter, f: &Flier) {
        if !(0.0..HAZE_S).contains(&f.lit) {
            return;
        }
        let Some(i) = self.river.tree_near(f.flash) else {
            return;
        };
        let tree = &self.river.trees[i];
        let v = self.view;
        let q = v.px(tree.crown);
        let r = tree.reach[0] * v.s;
        let b = (1.0 - f.lit / HAZE_S).powi(2) * f.fade;
        let c = f.tint;
        pt.glow(q, q, r * 0.75, r * 0.5, [c[0], c[1], c[2], 0.1 * b]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arc_starts_and_ends_where_it_should() {
        let a = [0.1, 0.4];
        let b = [0.8, 0.3];
        assert_eq!(arc(a, b, 0.0), a);
        let e = arc(a, b, 1.0);
        assert!((e[0] - b[0]).abs() < 1e-6 && (e[1] - b[1]).abs() < 1e-6);
        assert!(arc(a, b, 0.5)[1] < 0.35, "it rises on the way");
    }

    #[test]
    fn every_seat_has_its_own_colour() {
        for a in 0..4u8 {
            for b in 0..4u8 {
                if a != b {
                    assert_ne!(tint(a), tint(b));
                }
            }
        }
    }
}
