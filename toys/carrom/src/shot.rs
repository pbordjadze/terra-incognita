//! A stroke as a small value: where the striker sits along its player's base line, which way it is flicked,
//! and how hard. It is what a game remembers (a game is its list of shots, replayed exactly) and what a
//! friend's phone will be sent (`to_line`, `from_line`). Each number is whole (tenths of a millimetre,
//! hundredths of a degree, thousandths of full power), so a shot is the same shot everywhere.

use crate::board::{Board, STRIKER, STRIKER_R, STRIKER_U_MAX, STRIKER_V};
use crate::trig::sin_cos;

/// The striker's speed at full power (m/s): a hard break.
pub const VMAX: f64 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    /// Along the base line from its middle, to the player's right (0.1 mm).
    pub u: i32,
    /// From straight ahead (toward the far side), clockwise as the player sees it (0.01°), -18000..=18000.
    pub angle: i32,
    /// Thousandths of full power, 1..=1000.
    pub power: i32,
}

const U_MAX: i32 = (STRIKER_U_MAX * 10_000.0) as i32;

impl Shot {
    /// The nearest whole shot to these (m, radians, 0..1).
    pub fn new(u: f64, angle: f64, power: f64) -> Shot {
        let fin = |x: f64| if x.is_finite() { x } else { 0.0 };
        let mut a = fin(angle).to_degrees();
        a -= 360.0 * (a / 360.0).round();
        Shot {
            u: ((fin(u) * 10_000.0).round() as i32).clamp(-U_MAX, U_MAX),
            angle: ((a * 100.0).round() as i32).clamp(-18_000, 18_000),
            power: ((fin(power) * 1000.0).round() as i32).clamp(1, 1000),
        }
    }

    pub fn u_m(&self) -> f64 {
        self.u as f64 / 10_000.0
    }

    pub fn angle_rad(&self) -> f64 {
        (self.angle as f64 / 100.0).to_radians()
    }

    pub fn power_f(&self) -> f64 {
        self.power as f64 / 1000.0
    }

    /// "c <u> <angle> <power>".
    pub fn to_line(&self) -> String {
        format!("c {} {} {}", self.u, self.angle, self.power)
    }

    /// A shot from its line, or None for junk or numbers out of range. Whether it can be played from a
    /// position is `playable`.
    pub fn from_line(line: &str) -> Option<Shot> {
        let mut it = line.split_whitespace();
        if it.next()? != "c" {
            return None;
        }
        let mut n = || it.next()?.parse::<i32>().ok();
        let (u, angle, power) = (n()?, n()?, n()?);
        if it.next().is_some() {
            return None;
        }
        let ok = (-U_MAX..=U_MAX).contains(&u)
            && (-18_000..=18_000).contains(&angle)
            && (1..=1000).contains(&power);
        ok.then_some(Shot { u, angle, power })
    }

    /// Where the striker sits on the board, and its velocity, for a seat a `turns` quarter turns round the
    /// board from seat 0's.
    pub fn launch(&self, turns: usize) -> ([f64; 2], [f64; 2]) {
        let (s, c) = sin_cos(self.angle_rad());
        let p = turn(turns, [self.u_m(), STRIKER_V]);
        let d = turn(turns, [s, c]);
        let v = VMAX * self.power_f();
        (p, [d[0] * v, d[1] * v])
    }

    /// Whether it can be played from this position: the striker's place on the base line is clear.
    pub fn playable(&self, board: &Board, turns: usize) -> bool {
        board.clear_at(turn(turns, [self.u_m(), STRIKER_V]), STRIKER_R, STRIKER)
    }
}

/// A point or direction in a seat's frame (x to its right, y away from it), turned onto the board: a quarter
/// turn counter-clockwise for each seat round from seat 0 (south, east, north, west).
pub fn turn(turns: usize, [x, y]: [f64; 2]) -> [f64; 2] {
    match turns % 4 {
        0 => [x, y],
        1 => [-y, x],
        2 => [-x, -y],
        _ => [y, -x],
    }
}

/// The inverse of `turn`.
pub fn unturn(turns: usize, p: [f64; 2]) -> [f64; 2] {
    turn((4 - turns % 4) % 4, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_round_trips_and_junk_is_refused() {
        let s = Shot::new(0.1234, -0.5, 0.75);
        assert_eq!(Shot::from_line(&s.to_line()), Some(s));
        for junk in [
            "",
            "c",
            "c 1 2",
            "c 1 2 3 4",
            "x 1 2 3",
            "c 99999 0 500",
            "c 0 20000 500",
            "c 0 0 0",
            "c 0 0 1001",
            "c a b c",
        ] {
            assert_eq!(Shot::from_line(junk), None, "{junk:?}");
        }
    }

    #[test]
    fn a_shot_on_a_blocked_base_line_is_not_playable() {
        let mut b = Board::new();
        let s = Shot::new(0.0, 0.0, 0.5);
        assert!(s.playable(&b, 0));
        b.place(2, [0.0, STRIKER_V]);
        assert!(!s.playable(&b, 0));
        assert!(s.playable(&b, 2), "the far side's base line is clear");
    }

    #[test]
    fn each_seat_shoots_from_its_own_side_toward_the_middle() {
        let s = Shot::new(0.0, 0.0, 1.0);
        for k in 0..4 {
            let (p, v) = s.launch(k);
            let dot = p[0] * v[0] + p[1] * v[1];
            assert!(dot < 0.0, "seat {k} shoots inward");
        }
        assert!(
            s.launch(1).0[0] > 0.2,
            "seat a quarter turn round sits east"
        );
        let p = [0.1, -0.2];
        assert_eq!(unturn(3, turn(3, p)), p);
    }
}
