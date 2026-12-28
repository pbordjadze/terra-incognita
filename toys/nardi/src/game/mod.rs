//! Nardi, the game alone: no drawing, no clock, no dice of its own (the toy throws them). Two variants as
//! Tbilisi plays them: short nardi (backgammon: the two sides go round opposite ways, a lone checker is hit
//! and goes to the bar) and long nardi (both go round the same way from one head point, nothing is hit, a
//! single checker holds a point, and a wall of six may not shut every enemy checker in). `SOURCES.md` quotes
//! the rules followed.
//!
//! Points are counted from each side's own end, as players count them: a side moves from its 24-point down
//! to its 1-point and then off. 25 is the bar, 0 is off. Side 0 is white (the bottom seat), side 1 black.

mod record;
mod turn;

#[cfg(test)]
mod tests;

pub use record::{Game, Move, Phase};
pub use turn::{plays, Play, Turn};

/// Checkers a side.
pub const CHECKERS: u8 = 15;
/// The bar's number (a step from it enters), and off's (a step to it bears off).
pub const BAR: u8 = 25;
pub const OFF: u8 = 0;
/// Long nardi's head: every checker starts on the side's own 24-point.
pub const HEAD: u8 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Variant {
    /// Short nardi (backgammon).
    Short,
    /// Long nardi.
    Long,
}

/// The rules in play: the variant and the rules a reader can switch off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rules {
    pub variant: Variant,
    /// A double is played four times (off: twice, like any throw).
    pub doubles_four: bool,
    /// Short nardi: a lone checker is hit and goes to the bar (off: a lone checker holds its point, as in
    /// long nardi).
    pub hitting: bool,
    /// Long nardi: no wall of six points unless an enemy checker is already past it.
    pub six_block: bool,
    /// Both dice must be used if they can be (and the larger if only one can).
    pub forced: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            variant: Variant::Short,
            doubles_four: true,
            hitting: true,
            six_block: true,
            forced: true,
        }
    }
}

impl Rules {
    /// Whether a lone checker can be hit under these rules.
    pub fn hits(&self) -> bool {
        self.variant == Variant::Short && self.hitting
    }
}

/// One checker's move by one die: from a point (or the bar) to a point (or off).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Step {
    pub from: u8,
    pub to: u8,
    pub die: u8,
    /// It hit a lone enemy checker there (short nardi).
    pub hit: bool,
}

/// Where every checker is. `pts` is the board in white's numbering less one (index 0 is white's 1-point):
/// positive counts are white's, negative black's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Position {
    pub pts: [i8; 24],
    pub bar: [u8; 2],
    pub off: [u8; 2],
}

/// The board's index of `side`'s point `p` (1 to 24).
#[inline]
pub fn index(v: Variant, side: u8, p: u8) -> usize {
    let p = p as usize - 1;
    match (side, v) {
        (0, _) => p,
        (_, Variant::Short) => 23 - p,
        (_, Variant::Long) => (p + 12) % 24,
    }
}

/// The other side.
#[inline]
pub fn other(side: u8) -> u8 {
    1 - side
}

impl Position {
    pub fn empty() -> Position {
        Position {
            pts: [0; 24],
            bar: [0; 2],
            off: [0; 2],
        }
    }

    /// The opening position: short nardi's two, five, three and five on the 24, 13, 8 and 6-points; long
    /// nardi's fifteen on the head.
    pub fn start(v: Variant) -> Position {
        let mut pos = Position::empty();
        let layout: &[(u8, u8)] = match v {
            Variant::Short => &[(24, 2), (13, 5), (8, 3), (6, 5)],
            Variant::Long => &[(HEAD, 15)],
        };
        for side in 0..2 {
            for &(p, n) in layout {
                pos.put(v, side, p, n as i8);
            }
        }
        pos
    }

    /// `side`'s checkers on its point `p` (0 if the point is the other side's or empty).
    #[inline]
    pub fn own(&self, v: Variant, side: u8, p: u8) -> u8 {
        let c = self.pts[index(v, side, p)];
        if side == 0 {
            c.max(0) as u8
        } else {
            (-c).max(0) as u8
        }
    }

    /// The other side's checkers on `side`'s point `p`.
    #[inline]
    pub fn theirs(&self, v: Variant, side: u8, p: u8) -> u8 {
        let c = self.pts[index(v, side, p)];
        if side == 0 {
            (-c).max(0) as u8
        } else {
            c.max(0) as u8
        }
    }

    /// Adds `n` (or takes, if negative) of `side`'s checkers on its point `p`.
    #[inline]
    pub fn put(&mut self, v: Variant, side: u8, p: u8, n: i8) {
        let i = index(v, side, p);
        if side == 0 {
            self.pts[i] += n;
        } else {
            self.pts[i] -= n;
        }
    }

    /// Checkers `side` still has on the board or the bar.
    pub fn left(&self, side: u8) -> u8 {
        CHECKERS - self.off[side as usize]
    }

    /// Whether every one of `side`'s checkers still in play is in its home (points 1 to 6).
    pub fn all_home(&self, v: Variant, side: u8) -> bool {
        if self.bar[side as usize] > 0 {
            return false;
        }
        let home: u8 = (1..=6).map(|p| self.own(v, side, p)).sum();
        home + self.off[side as usize] == CHECKERS
    }

    /// `side`'s pip count: how far all its checkers have still to go.
    pub fn pips(&self, v: Variant, side: u8) -> u32 {
        let mut n = self.bar[side as usize] as u32 * 25;
        for p in 1..=24u8 {
            n += self.own(v, side, p) as u32 * p as u32;
        }
        n
    }

    /// Whether the two sides can still meet (once they have passed, it is a race).
    pub fn contact(&self, v: Variant) -> bool {
        if self.bar[0] > 0 || self.bar[1] > 0 {
            return true;
        }
        // white's farthest back checker, in white's numbering, against black's farthest back, mapped to it
        let back = |side: u8| (1..=24u8).rev().find(|&p| self.own(v, side, p) > 0);
        match (back(0), back(1)) {
            (Some(w), Some(b)) => match v {
                // black's point b is white's 25 - b: they have passed when white's last is below black's last
                Variant::Short => w > 25 - b,
                // same way round: long nardi always has contact until one side is home
                Variant::Long => !(self.all_home(v, 0) || self.all_home(v, 1)),
            },
            _ => false,
        }
    }

    /// Whether the counts add up: fifteen a side, nothing negative, no point held by both (for a restore).
    pub fn whole(&self) -> bool {
        let mut n = [
            self.bar[0] as u32 + self.off[0] as u32,
            self.bar[1] as u32 + self.off[1] as u32,
        ];
        for &c in &self.pts {
            if c > 0 {
                n[0] += c as u32;
            } else {
                n[1] += (-c) as u32;
            }
        }
        n == [CHECKERS as u32; 2]
    }
}

/// The die a step from `from` to `to` takes exactly (bearing off may take a larger one: `Step::die`).
pub fn distance(from: u8, to: u8) -> u8 {
    from.saturating_sub(to)
}
