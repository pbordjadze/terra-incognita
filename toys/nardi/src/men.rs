//! The checkers as things: each of the thirty has its own number (0 to 14 white's, 15 to 29 black's), so it
//! keeps its own brushstrokes wherever it goes. `Men` is where each one is shown, which follows the game's
//! board a step behind while a checker is in the air.

use crate::game::{index, Position, Variant, BAR, OFF};

#[derive(Clone, Debug, PartialEq)]
pub struct Men {
    pub pts: [Vec<u8>; 24],
    pub bar: [Vec<u8>; 2],
    pub off: [Vec<u8>; 2],
}

pub fn side_of(id: u8) -> u8 {
    u8::from(id >= 15)
}

impl Men {
    /// Each checker of a board given its number in turn.
    pub fn from_position(pos: &Position) -> Men {
        let mut m = Men {
            pts: Default::default(),
            bar: Default::default(),
            off: Default::default(),
        };
        let mut next = [0u8, 15u8];
        let mut take = |side: usize| {
            let id = next[side];
            next[side] += 1;
            id.min(29)
        };
        for (i, &c) in pos.pts.iter().enumerate() {
            let side = usize::from(c < 0);
            for _ in 0..c.unsigned_abs() {
                let id = take(side);
                m.pts[i].push(id);
            }
        }
        for side in 0..2 {
            for _ in 0..pos.bar[side] {
                let id = take(side);
                m.bar[side].push(id);
            }
            for _ in 0..pos.off[side] {
                let id = take(side);
                m.off[side].push(id);
            }
        }
        m
    }

    fn stack(&mut self, v: Variant, side: u8, p: u8) -> &mut Vec<u8> {
        match p {
            BAR => &mut self.bar[side as usize],
            OFF => &mut self.off[side as usize],
            p => &mut self.pts[index(v, side, p)],
        }
    }

    /// Lifts the top checker of `side`'s point `p` (or bar), if it is `side`'s.
    pub fn take(&mut self, v: Variant, side: u8, p: u8) -> Option<u8> {
        let s = self.stack(v, side, p);
        match s.last() {
            Some(&id) if side_of(id) == side => s.pop(),
            _ => None,
        }
    }

    /// Lifts whatever lone checker stands on `side`'s point `p` (a hit), the other side's.
    pub fn take_any(&mut self, v: Variant, side: u8, p: u8) -> Option<u8> {
        self.stack(v, side, p).pop()
    }

    pub fn put(&mut self, v: Variant, side: u8, p: u8, id: u8) {
        self.stack(v, side, p).push(id);
    }

    /// The board this shows (to check it against the game's).
    pub fn position(&self) -> Position {
        let mut pos = Position::empty();
        for (i, s) in self.pts.iter().enumerate() {
            for &id in s {
                pos.pts[i] += if side_of(id) == 0 { 1 } else { -1 };
            }
        }
        for side in 0..2 {
            pos.bar[side] = self.bar[side].len() as u8;
            pos.off[side] = self.off[side].len() as u8;
        }
        pos
    }
}
