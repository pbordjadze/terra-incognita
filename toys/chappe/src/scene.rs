//! Where things stand on the cloth for one phone: the station before the reader's (towards Lille), the one
//! they copy, large on the near hill a little right of the middle; the reader's own machine high in the
//! corner over them, only glimpsed, its mast going down the frame's left edge (the manipulator at their hand
//! shows it whole); the station after (towards Paris) on the hill to the left, and the next ones beyond,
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
    [0.11, 0.085, 0.17 / BEAM],
    [0.6, 0.29, 0.36 / BEAM],
    [0.3, 0.47, 0.13 / BEAM],
    [0.955, 0.536, 0.06 / BEAM],
    [0.06, 0.542, 0.05 / BEAM],
];
/// The manipulator's slot, its pivot's height (a fraction of the screen's) and its scale (frame widths a
/// metre of the machine it models).
pub const HAND_SLOT: usize = 5;
pub const HAND_Y: f32 = 0.775;
pub const HAND_K: f32 = 0.42 / BEAM;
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

    /// The manipulator: the machine's model at the height of a hand, on the mast's foot in the room below,
    /// which the reader moves (and the machine above follows on its ropes). Slot 5.
    pub fn hand(&self, mine: usize) -> Seen {
        Seen {
            tower: mine,
            slot: HAND_SLOT,
            pivot: [self.x0 + 0.5 * self.fw, HAND_Y * self.h],
            scale: HAND_K * self.fw,
        }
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
/// right. The nearest piece within `slack` of it; else a wing if the finger is in its tip's reach (to turn it
/// round from anywhere), else the beam if it is within the beam's half length of the pivot.
pub fn piece_at(s: &Seen, ang: [f32; 3], p: [f32; 2], slack: f32) -> Option<usize> {
    let k = pieces(s, ang);
    let (dl, _) = to_segment(p, k.left, k.left_tip);
    let (dr, _) = to_segment(p, k.right, k.right_tip);
    let (db, ub) = to_segment(p, k.left, k.right);
    // the beam's own ends belong to the wings that turn there
    let db = if (0.12..0.88).contains(&ub) {
        db
    } else {
        f32::MAX
    };
    let mut best = (slack, None);
    for (d, i) in [(db, 0), (dl, 1), (dr, 2)] {
        if d < best.0 {
            best = (d, Some(i));
        }
    }
    if best.1.is_some() {
        return best.1;
    }
    let reach = WING * s.scale * 1.15;
    let (el, er) = (dist(p, k.left), dist(p, k.right));
    if el.min(er) < reach && dist(p, s.pivot) > BEAM * 0.3 * s.scale {
        return Some(if el < er { 1 } else { 2 });
    }
    (dist(p, s.pivot) < BEAM * 0.5 * s.scale).then_some(0)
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
