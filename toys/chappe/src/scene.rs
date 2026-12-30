//! Where things stand on the cloth for one phone: the reader at the foot of their own station's mast, on
//! its roof, the beam and wings over them against the sky; the station before theirs (towards Lille) on the
//! hill to the right, the station after (towards Paris) on the hill to the left, and the next ones beyond,
//! small on the skyline. Distances are a Diorama's, not the land's: the stations stood 10 to 15 km apart.
//!
//! The picture is laid out in a portrait frame (`frame`), centred in a wider window, the land and sky going on
//! beyond it at the sides.

use crate::line::TOWERS;
use crate::sig::{BEAM, WING};
use std::f32::consts::PI;

/// The stations seen: the reader's own (0), the ones before it (-1, -2: to the right) and after (+1, +2).
pub const SLOTS: [i32; 5] = [0, -1, 1, -2, 2];
/// Where each slot's pivot (the beam's middle) is, as fractions of the frame's width and the screen's
/// height, and how many frame widths a metre is there.
const AT: [[f32; 3]; 5] = [
    [0.5, 0.235, 0.52 / BEAM],
    [0.79, 0.44, 0.2 / BEAM],
    [0.2, 0.465, 0.165 / BEAM],
    [0.955, 0.536, 0.06 / BEAM],
    [0.045, 0.542, 0.05 / BEAM],
];
/// The skyline (a fraction of the height).
pub const HORIZON: f32 = 0.585;
/// A station's mast above its roof and its body (metres).
pub const MAST: f32 = 4.0;
pub const BODY_W: f32 = 3.2;
pub const BODY_H: f32 = 5.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    /// The portrait frame: its left edge and width (px).
    pub x0: f32,
    pub fw: f32,
}

/// One station on screen: which, its pivot (px) and scale (px a metre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub tower: usize,
    pub slot: usize,
    pub pivot: [f32; 2],
    pub scale: f32,
}

impl Layout {
    pub fn of(w: f32, h: f32) -> Layout {
        let fw = w.min(h * 0.5).max(1.0);
        Layout {
            w,
            h,
            x0: (w - fw) * 0.5,
            fw,
        }
    }

    /// The stations this phone sees, around its own (`mine`), each where it stands.
    pub fn seen(&self, mine: usize) -> Vec<Seen> {
        let mut out = Vec::with_capacity(SLOTS.len());
        for (slot, rel) in SLOTS.iter().enumerate() {
            let t = mine as i32 + rel;
            if t < 0 || t >= TOWERS as i32 {
                continue;
            }
            let [fx, fy, k] = AT[slot];
            out.push(Seen {
                tower: t as usize,
                slot,
                pivot: [self.x0 + fx * self.fw, fy * self.h],
                scale: k * self.fw,
            });
        }
        out
    }

    /// Where a slot would be, whether or not a station stands in it (the painting lays every hill).
    pub fn slot(&self, slot: usize) -> ([f32; 2], f32) {
        let [fx, fy, k] = AT[slot];
        ([self.x0 + fx * self.fw, fy * self.h], k * self.fw)
    }
}

/// The three pieces on screen: the beam's two ends and each wing's tip (px), from the pieces' angles
/// (the beam's from the horizontal; each wing's from the beam's outward line, mirrored left and right).
pub fn pieces(s: &Seen, ang: [f32; 3]) -> Pieces {
    let [a, wl, wr] = ang;
    let half = BEAM * 0.5 * s.scale;
    let dir = [a.cos(), -a.sin()];
    let left = [s.pivot[0] - dir[0] * half, s.pivot[1] - dir[1] * half];
    let right = [s.pivot[0] + dir[0] * half, s.pivot[1] + dir[1] * half];
    let al = a + PI - wl;
    let ar = a + wr;
    let len = WING * s.scale;
    Pieces {
        left,
        right,
        left_tip: [left[0] + al.cos() * len, left[1] - al.sin() * len],
        right_tip: [right[0] + ar.cos() * len, right[1] - ar.sin() * len],
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pieces {
    pub left: [f32; 2],
    pub right: [f32; 2],
    pub left_tip: [f32; 2],
    pub right_tip: [f32; 2],
}

/// The distance from `p` to the segment `a`–`b`, and how far along it the nearest point is (0 to 1).
pub fn to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> (f32, f32) {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let ap = [p[0] - a[0], p[1] - a[1]];
    let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-6);
    let u = ((ap[0] * ab[0] + ap[1] * ab[1]) / l2).clamp(0.0, 1.0);
    let d = [ap[0] - ab[0] * u, ap[1] - ab[1] * u];
    ((d[0] * d[0] + d[1] * d[1]).sqrt(), u)
}

/// Which piece of the reader's station a finger at `p` takes, if any: 0 the beam, 1 the left wing, 2 the
/// right. A wing is taken anywhere near it or near its tip's circle; the beam near its middle.
pub fn piece_at(s: &Seen, ang: [f32; 3], p: [f32; 2], slack: f32) -> Option<usize> {
    let k = pieces(s, ang);
    let (dl, _) = to_segment(p, k.left, k.left_tip);
    let (dr, _) = to_segment(p, k.right, k.right_tip);
    let (db, ub) = to_segment(p, k.left, k.right);
    let wing_reach = WING * s.scale;
    let near_l = dl.min(dist(p, k.left) - wing_reach * 0.6).max(0.0);
    let near_r = dr.min(dist(p, k.right) - wing_reach * 0.6).max(0.0);
    let mut best = (slack, None);
    for (d, i) in [(near_l, 1), (near_r, 2)] {
        if d < best.0 {
            best = (d, Some(i));
        }
    }
    if best.1.is_none() && db < slack && (0.15..0.85).contains(&ub) {
        return Some(0);
    }
    if best.1.is_none() && dist(p, s.pivot) < BEAM * 0.5 * s.scale {
        return Some(0);
    }
    best.1
}

pub fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// The angle of the point `p` seen from `o`, counter-clockwise from the right (screen y is down).
pub fn angle(o: [f32; 2], p: [f32; 2]) -> f32 {
    (-(p[1] - o[1])).atan2(p[0] - o[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sig::{wing_angle, Arms};

    #[test]
    fn a_tap_on_a_wing_takes_that_wing() {
        let l = Layout::of(390.0, 844.0);
        let s = l.seen(3)[0];
        let ang = Arms::salute().angles();
        let k = pieces(&s, ang);
        let mid = |a: [f32; 2], b: [f32; 2]| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        assert_eq!(piece_at(&s, ang, mid(k.left, k.left_tip), 30.0), Some(1));
        assert_eq!(piece_at(&s, ang, mid(k.right, k.right_tip), 30.0), Some(2));
        assert_eq!(piece_at(&s, ang, s.pivot, 30.0), Some(0));
        // the salute's wings stand up from the beam's ends
        assert!(k.left_tip[1] < k.left[1] && k.right_tip[1] < k.right[1]);
        assert!((wing_angle(2) - PI / 2.0).abs() < 1e-6);
    }

    #[test]
    fn the_stations_beside_are_on_their_sides() {
        let l = Layout::of(390.0, 844.0);
        let seen = l.seen(3);
        let up = seen.iter().find(|s| s.tower == 2).unwrap();
        let down = seen.iter().find(|s| s.tower == 4).unwrap();
        assert!(up.pivot[0] > 195.0 && down.pivot[0] < 195.0);
        assert_eq!(l.seen(0).len(), 3);
    }
}
