//! Where things are: the beach at Keta seen from up the sand, looking out to sea. A point on the sea or the
//! sand is metres across (x, right positive) and out (z: 0 the water's edge, out to sea positive, up the
//! beach negative), seen in perspective from a few metres behind the front haulers, as a poster painter
//! would lay it out: the horizon high, the sand deep, the haulers big in front.

use crate::game::{self, Phase};

/// The horizon and the water's edge, as fractions of the height.
pub const HORIZON: f32 = 0.27;
pub const SHORE: f32 = 0.47;
/// How far behind the water's edge the eye stands (m).
const EYE: f32 = 14.0;
/// The haulers in a line, front to back.
pub const LINE: usize = 7;
/// Where each line's rope comes out of the sea (m across).
pub const ROPE_X: f32 = 1.1;
/// How far out the net is set (m): its bag, and its wings' ends.
const SET_OUT: f32 = 115.0;
const WINGS_OUT: f32 = 62.0;

#[derive(Clone, Copy, Debug)]
pub struct Lay {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
}

impl Lay {
    /// The perspective's scale at `z` (1 at the water's edge).
    pub fn s(&self, z: f32) -> f32 {
        EYE / (z + EYE).max(1.5)
    }

    /// Pixels a metre at `z`.
    pub fn m(&self, z: f32) -> f32 {
        self.s(z) * self.w / 20.0
    }

    /// The screen point of a place on the sea or sand (m).
    pub fn at(&self, x: f32, z: f32) -> [f32; 2] {
        let s = self.s(z);
        [
            self.w * 0.5 + x * s * self.w / 20.0,
            self.h * (HORIZON + (SHORE - HORIZON) * s),
        ]
    }

    /// A place `up` metres above the sand at (x, z).
    pub fn up(&self, x: f32, z: f32, up: f32) -> [f32; 2] {
        let p = self.at(x, z);
        [p[0], p[1] - up * self.m(z)]
    }

    /// Where hauler `i` of a line (0 left, 1 right) stands (m).
    pub fn hauler(&self, line: usize, i: usize) -> (f32, f32) {
        let side = if line == 0 { -1.0 } else { 1.0 };
        let t = i as f32 / (LINE - 1) as f32;
        (side * (2.55 - 1.45 * t), -9.5 + 7.9 * t)
    }

    /// The caller, between the lines.
    pub fn caller(&self) -> (f32, f32) {
        (0.0, -4.2)
    }

    /// Basin `k` of the twelve, at the front between the lines (m).
    pub fn basin(&self, k: usize) -> (f32, f32) {
        // a loose heap of three rows, as they are set down
        let row = k / 4;
        let col = (k % 4) as f32;
        let j = crate::game::hash(k as u32, 3, 77) - 0.5;
        let z = -7.6 - row as f32 * 0.7 + j * 0.25;
        (
            -1.0 + col * 0.66 + if row % 2 == 1 { 0.3 } else { 0.0 } + j * 0.15,
            z,
        )
    }

    /// The pulling hand of a seat's hauler, in points, for the plans and the demo.
    pub fn seat_hands(&self, seat: u8) -> [f32; 2] {
        let (line, place) = game::place_of(seat);
        let (x, z) = self.hauler(line, place);
        self.up(x, z, 1.1)
    }
}

/// The net in the water: its two wings' ends and its bag (m), from how far each wing is in.
#[derive(Clone, Copy, Debug)]
pub struct Net {
    pub ends: [[f32; 2]; 2],
    pub bag: [f32; 2],
    /// how much of the float line is laid (the canoe still setting it: 0..1)
    pub laid: f32,
}

impl Net {
    pub fn of(ph: Phase, c: f64, p: [f32; 2], lay_skew: f32) -> Net {
        match ph {
            Phase::Set => {
                let u = (c / game::SET).clamp(0.0, 1.0) as f32;
                Net {
                    ends: [end(0, 0.0), end(1, 0.0)],
                    bag: [0.0, SET_OUT],
                    laid: u,
                }
            }
            Phase::Haul => {
                let mean = (p[0] + p[1]) * 0.5;
                let out = SET_OUT * (1.0 - mean).powf(1.15) + 3.0 * (1.0 - mean);
                Net {
                    ends: [end(0, p[0]), end(1, p[1])],
                    bag: [(p[1] - p[0]) * 38.0 * lay_skew, out.max(0.0)],
                    laid: 1.0,
                }
            }
            Phase::Beach => {
                let u = (c / game::BEACH).clamp(0.0, 1.0) as f32;
                let e = u * u * (3.0 - 2.0 * u);
                Net {
                    ends: [end(0, 1.0), end(1, 1.0)],
                    bag: [0.0, 1.0 - e * 3.2],
                    laid: 1.0,
                }
            }
            Phase::Catch => Net {
                ends: [end(0, 1.0), end(1, 1.0)],
                bag: [0.0, -2.2],
                laid: 1.0,
            },
        }
    }

    /// A point of the float line, u from the left wing's end (0) to the right's (1), through the bag.
    pub fn float(&self, u: f32) -> [f32; 2] {
        let [l, r] = self.ends;
        let c = [
            2.0 * self.bag[0] - (l[0] + r[0]) * 0.5,
            2.0 * self.bag[1] - (l[1] + r[1]) * 0.5,
        ];
        let a = (1.0 - u) * (1.0 - u);
        let b = 2.0 * u * (1.0 - u);
        let d = u * u;
        [
            a * l[0] + b * c[0] + d * r[0],
            a * l[1] + b * c[1] + d * r[1],
        ]
    }
}

/// A wing's end (m) when it is `p` of the way in.
fn end(line: usize, p: f32) -> [f32; 2] {
    let side = if line == 0 { -1.0 } else { 1.0 };
    let q = 1.0 - p.clamp(0.0, 1.0);
    [side * (ROPE_X + 0.6 + 26.0 * q), WINGS_OUT * q * q.sqrt()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_front_haulers_are_on_the_glass_and_bigger_than_the_back() {
        let l = Lay {
            w: 1179.0,
            h: 2556.0,
            ppp: 3.0,
        };
        for line in 0..2 {
            let (x, z) = l.hauler(line, 0);
            let p = l.at(x, z);
            assert!(p[0] > 0.05 * l.w && p[0] < 0.95 * l.w, "{p:?}");
            assert!(p[1] < 0.95 * l.h && p[1] > 0.6 * l.h, "{p:?}");
            let (_, zb) = l.hauler(line, LINE - 1);
            assert!(l.m(z) > l.m(zb) * 1.5);
        }
        let n = Net::of(Phase::Haul, 30.0, [0.5, 0.5], 1.0);
        assert!(n.float(0.5)[1] > n.float(0.0)[1]);
    }
}
