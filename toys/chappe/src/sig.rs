//! The machine's positions and the code (theatrum-belli's account, SOURCES.md): a regulator, the long beam on
//! the mast, horizontal or vertical when a signal is finished and at 45 degrees while one is being formed; an
//! indicator at each of its ends, with eight positions 45 degrees apart less the one in line with the beam,
//! so seven. 2 × 7 × 7 = 98 signals.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// The regulator's four positions: the two that finish a signal, and the two obliques it is formed in.
pub const H: u8 = 0;
pub const V: u8 = 1;
pub const OBLIQUE_R: u8 = 2;
pub const OBLIQUE_L: u8 = 3;
/// An indicator's positions, 1 to 7 (0, in line with the beam, is never used).
pub const POSITIONS: u8 = 7;

/// The regulator 4.6 m long, an indicator about 2 m (metres, as the scene measures them).
pub const BEAM: f32 = 4.6;
pub const BEAM_W: f32 = 0.35;
pub const WING: f32 = 2.0;
pub const WING_W: f32 = 0.3;

/// Where the three pieces are set: the regulator (0 to 3) and the two indicators (1 to 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Arms {
    pub reg: u8,
    pub l: u8,
    pub r: u8,
}

/// A finished signal: the regulator horizontal or vertical, and the indicators.
pub type Sig = Arms;

impl Arms {
    /// Held to what the machine can do: a junk number from a friend becomes the nearest real position.
    pub fn valid(reg: u8, l: u8, r: u8) -> Arms {
        Arms {
            reg: reg.min(OBLIQUE_L),
            l: l.clamp(1, POSITIONS),
            r: r.clamp(1, POSITIONS),
        }
    }

    /// The machine at rest, between dispatches: the beam level, the wings folded down.
    pub fn rest() -> Arms {
        Arms { reg: H, l: 6, r: 6 }
    }

    /// Both wings raised, the beam level: the line's salute when a dispatch arrives whole (ours, not Chappe's).
    pub fn salute() -> Arms {
        Arms { reg: H, l: 2, r: 2 }
    }

    pub fn finished(&self) -> bool {
        self.reg <= V
    }

    /// The same pieces, the beam in its working position (the oblique nearer the one it is in).
    pub fn working(&self) -> Arms {
        let reg = if self.finished() { OBLIQUE_R } else { self.reg };
        Arms { reg, ..*self }
    }

    /// The pieces' angles (radians): the beam's from the horizontal, and each wing's from the beam.
    pub fn angles(&self) -> [f32; 3] {
        [reg_angle(self.reg), wing_angle(self.l), wing_angle(self.r)]
    }

    /// As four small numbers for a message.
    pub fn code(&self) -> [u8; 3] {
        [self.reg, self.l, self.r]
    }
}

/// The beam's angle for a position (it is the same beam either way round, so angles are taken modulo π).
pub fn reg_angle(reg: u8) -> f32 {
    match reg {
        H => 0.0,
        V => FRAC_PI_2,
        OBLIQUE_R => FRAC_PI_4,
        _ => PI - FRAC_PI_4,
    }
}

/// A wing's angle from the beam's outward line: position k is k × 45 degrees round from it.
pub fn wing_angle(k: u8) -> f32 {
    k.clamp(1, POSITIONS) as f32 * FRAC_PI_4
}

/// The position nearest a wing's angle (radians from the beam's outward line), never the one in line.
pub fn nearest_wing(a: f32) -> u8 {
    let k = (a.rem_euclid(2.0 * PI) / FRAC_PI_4).round() as i32 % 8;
    match k {
        0 if a.rem_euclid(2.0 * PI) > PI => 7,
        0 => 1,
        k => k as u8,
    }
}

/// The beam's position nearest an angle (radians, modulo π).
pub fn nearest_reg(a: f32) -> u8 {
    let k = (a.rem_euclid(PI) / FRAC_PI_4).round() as i32 % 4;
    [H, OBLIQUE_R, V, OBLIQUE_L][k as usize]
}

/// The shortest turn from `a` to `b` (radians), in a period `p` (π for the beam, 2π for a wing).
pub fn turn(a: f32, b: f32, p: f32) -> f32 {
    let d = (b - a).rem_euclid(p);
    if d > p * 0.5 {
        d - p
    } else {
        d
    }
}

/// The signals of a dispatch: the code book's numbers for its words, each a page and a line (invented here:
/// the 1794 vocabulary's pages are not in our sources), as signals. The same dispatch on every phone.
pub fn dispatch(id: u32, len: usize) -> Vec<Sig> {
    let mut s = id.wrapping_mul(0x9E37_79B9).wrapping_add(0x7F4A_7C15);
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let reg = (s & 1) as u8;
        let l = 1 + ((s >> 3) % 7) as u8;
        let r = 1 + ((s >> 9) % 7) as u8;
        // a wing folded back down the beam is hard to read: the code books kept clear of the hardest
        let r = if r == 4 && l == 4 { 3 } else { r };
        let a = Arms { reg, l, r };
        // never the rest or the salute, and never the same twice running (a station can't finish what it shows)
        let mut a = a;
        while a == Arms::rest() || a == Arms::salute() || out.last() == Some(&a) {
            a.l = 1 + (a.l % 7);
        }
        out.push(a);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wings_snap_but_never_in_line() {
        for k in 1..=7u8 {
            assert_eq!(nearest_wing(wing_angle(k)), k);
        }
        assert_eq!(nearest_wing(0.05), 1);
        assert_eq!(nearest_wing(-0.05), 7);
        assert_eq!(nearest_reg(0.1), H);
        assert_eq!(nearest_reg(PI - 0.1), H);
        assert_eq!(nearest_reg(1.5), V);
    }

    #[test]
    fn a_dispatch_is_the_same_everywhere_and_finished() {
        let a = dispatch(3, 6);
        assert_eq!(a, dispatch(3, 6));
        assert!(a.iter().all(|s| s.finished() && (1..=7).contains(&s.l)));
        assert_ne!(dispatch(3, 6), dispatch(4, 6));
    }
}
