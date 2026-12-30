//! Where things stand on the glass (points): the flume pivoting on its middle stand, the guests seated
//! behind it, the tub at its foot, each player's tray at a guest's feet. One stage a phone's shape wide, centred, so a
//! wide window keeps the same picture with more gorge either side.

use crate::flume::{self, AT, GUESTS, PLAYERS};

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub size: [f64; 2],
}

impl View {
    /// The stage's left edge and width (points).
    pub fn stage(&self) -> (f64, f64) {
        let w = self.size[0].max(1.0);
        let h = self.size[1].max(1.0);
        let sw = w.min(h * 0.56).max(1.0);
        ((w - sw) * 0.5, sw)
    }

    pub fn h(&self) -> f64 {
        self.size[1].max(1.0)
    }

    /// The flume's pivot and half length.
    fn pivot(&self) -> ([f64; 2], f64) {
        let (x0, sw) = self.stage();
        ([x0 + sw * 0.52, self.h() * 0.63], sw * 0.47)
    }

    /// The flume's angle on the glass (radians) for a slope (degrees): drawn steeper than it is, so a
    /// degree shows.
    pub fn angle(slope: f64) -> f64 {
        let s = if slope.is_finite() {
            slope
        } else {
            flume::HELD
        };
        (6.0 + 1.85 * s.clamp(0.0, 20.0)).to_radians()
    }

    /// A point along the flume (s 0 at the top .. 1 at the foot) at a slope.
    pub fn at(&self, s: f64, slope: f64) -> [f64; 2] {
        let (p, half) = self.pivot();
        let a = View::angle(slope);
        let d = (s - 0.5) * 2.0 * half;
        [p[0] + d * a.cos(), p[1] + d * a.sin()]
    }

    /// The flume's direction on the glass (unit) and its normal pointing up.
    pub fn along(slope: f64) -> ([f64; 2], [f64; 2]) {
        let a = View::angle(slope);
        ([a.cos(), a.sin()], [a.sin(), -a.cos()])
    }

    /// Where a guest sits: their hips, behind the flume as it was held.
    pub fn seat(&self, g: usize) -> [f64; 2] {
        let p = self.at(AT[g.min(GUESTS - 1)], flume::HELD);
        let (_, sw) = self.stage();
        [p[0] - sw * 0.02, p[1] - sw * 0.15]
    }

    /// The tub at the foot: its rim's centre and half width.
    pub fn tub(&self) -> ([f64; 2], f64) {
        let (x0, sw) = self.stage();
        let low = self.at(1.0, flume::STEEP)[1];
        ([x0 + sw * 0.9, low + sw * 0.075], sw * 0.075)
    }

    /// A player's place: their tray on the terrace's boards at the feet of the guest of their number,
    /// just in front of the flume (the tray's centre and its half width), set a little in and out of line,
    /// as trays put down by hand are.
    pub fn tray(&self, player: usize) -> ([f64; 2], f64) {
        let (_, sw) = self.stage();
        let i = player.min(PLAYERS - 1);
        let x = self.seat(i.min(GUESTS - 1))[0] + sw * 0.01;
        let y = self.h() * if i.is_multiple_of(2) { 0.806 } else { 0.818 };
        ([x, y], sw * 0.075)
    }

    /// Where a finished round's tray is shown, counted: on the boards in front, below the flume, clear
    /// of the guests.
    pub fn centre(&self) -> ([f64; 2], f64) {
        let (x0, sw) = self.stage();
        ([x0 + sw * 0.5, self.h() * 0.905], sw * 0.17)
    }

    /// A finger's height as a control (-1 flattest .. 1 steepest), from where it went down.
    pub fn drag(&self, from_y: f64, y: f64, from_u: f64) -> f64 {
        let span = self.h() * 0.18;
        (from_u + (y - from_y) / span.max(1.0)).clamp(-1.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steeper_lies_steeper_and_nothing_is_nan_on_a_zero_view() {
        let v = View {
            size: [390.0, 844.0],
        };
        let flat = v.at(1.0, flume::FLAT)[1] - v.at(0.0, flume::FLAT)[1];
        let steep = v.at(1.0, flume::STEEP)[1] - v.at(0.0, flume::STEEP)[1];
        assert!(steep > flat * 2.0);
        let z = View { size: [0.0, 0.0] };
        assert!(z.at(0.3, 5.0).iter().all(|x| x.is_finite()));
        assert!(z.drag(0.0, 10.0, 0.0).is_finite());
    }
}
