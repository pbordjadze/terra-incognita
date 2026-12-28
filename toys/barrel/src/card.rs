//! A card: the impressions pressed on it (which stamp, where, turned how, how hard, how the hand slid,
//! how wet the pad was) and when it was left in the barrel. That is the whole gift, a few bytes a stamp:
//!
//! ```text
//! u8   version (1)
//! u32  when it was left, in minutes since 1970
//! u8   impressions (at most MOST)
//! then for each: u8 stamp (0..7: the box's), u8 x, u8 y (across and down the card, 0..255),
//!                i8 turn (milliradians / 4), u8 weight (0..255), i8 slip x, i8 slip y (eighths of a point),
//!                u8 the pad's load (0..255)
//! ```
//!
//! A link is anyone's to write: everything read is checked, and a card that can't be read is refused.

use crate::designs::{Kind, IN_BOX};
use crate::log::EPOCH;
use toy_kit::gift::{Reader, Writer};

/// The most impressions a card holds.
pub const MOST: usize = 24;
const VERSION: u8 = 1;

/// One impression on a card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Imp {
    pub kind: Kind,
    /// where its middle is, across and down the card (0..1)
    pub at: [f32; 2],
    pub turn: f32,
    pub weight: f32,
    /// points
    pub slip: [f32; 2],
    pub load: f32,
}

impl Imp {
    /// What the bytes keep of it (so a card pressed again from its bytes is the card that was sent).
    pub fn kept(self) -> Imp {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
        let s = |v: f32| (v * 8.0).round().clamp(-127.0, 127.0) / 8.0;
        Imp {
            kind: self.kind,
            at: [q(self.at[0]), q(self.at[1])],
            turn: (self.turn * 250.0).round().clamp(-127.0, 127.0) / 250.0,
            weight: q(self.weight),
            slip: [s(self.slip[0]), s(self.slip[1])],
            load: q(self.load),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub imps: Vec<Imp>,
}

impl Card {
    pub fn bytes(&self, left: f64) -> Vec<u8> {
        let mut w = Writer::default();
        let minutes = ((left.max(EPOCH)) / 60.0).floor().min(u32::MAX as f64) as u32;
        w.u8(VERSION)
            .u32(minutes)
            .u8(self.imps.len().min(MOST) as u8);
        for m in self.imps.iter().take(MOST) {
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            let s = |v: f32| (v * 8.0).round().clamp(-127.0, 127.0) as i8 as u8;
            w.u8(m.kind as u8)
                .u8(q(m.at[0]))
                .u8(q(m.at[1]))
                .u8((m.turn * 250.0).round().clamp(-127.0, 127.0) as i8 as u8)
                .u8(q(m.weight))
                .u8(s(m.slip[0]))
                .u8(s(m.slip[1]))
                .u8(q(m.load));
        }
        w.0
    }

    /// The card and when it was left, from a gift's bytes; None if they aren't a card. A leaving time in the
    /// future (a clock set wrong) is taken as now.
    pub fn read(bytes: &[u8], now: f64) -> Option<(Card, f64)> {
        let mut r = Reader::new(bytes);
        if r.u8()? != VERSION {
            return None;
        }
        let left = r.u32()? as f64 * 60.0;
        if !(left >= EPOCH) {
            return None;
        }
        let left = left.min(now.max(EPOCH));
        let n = r.u8()? as usize;
        if n > MOST || r.left() != n * 8 {
            return None;
        }
        let mut imps = Vec::with_capacity(n);
        for _ in 0..n {
            let k = r.u8()?;
            if k as usize >= IN_BOX {
                return None;
            }
            let kind = Kind::from_index(k)?;
            let u = |b: u8| b as f32 / 255.0;
            let x = u(r.u8()?);
            let y = u(r.u8()?);
            let turn = r.u8()? as i8 as f32 / 250.0;
            let weight = u(r.u8()?);
            let sx = r.u8()? as i8 as f32 / 8.0;
            let sy = r.u8()? as i8 as f32 / 8.0;
            let load = u(r.u8()?);
            imps.push(Imp {
                kind,
                at: [x, y],
                turn,
                weight,
                slip: [sx, sy],
                load,
            });
        }
        Some((Card { imps }, left))
    }
}

/// The barrel's own cards, waiting for a ship: arrangements of the box's stamps the toy made, never anyone's.
pub fn own(i: u64) -> Card {
    use crate::noise::Rng;
    let mut r = Rng::new(i ^ 0xCA2D);
    let mut imps = Vec::new();
    let mut put = |kind: Kind, x: f32, y: f32, r: &mut Rng| {
        imps.push(Imp {
            kind,
            at: [x + r.signed() * 0.02, y + r.signed() * 0.03],
            turn: r.signed() * 0.05,
            weight: r.range(0.35, 0.85),
            slip: [0.0, 0.0],
            load: r.range(0.7, 1.0),
        });
    };
    match i % 4 {
        0 => {
            put(Kind::Whale, 0.36, 0.55, &mut r);
            put(Kind::Flukes, 0.78, 0.45, &mut r);
        }
        1 => {
            put(Kind::Bark, 0.30, 0.45, &mut r);
            put(Kind::Porpoise, 0.60, 0.70, &mut r);
            put(Kind::Porpoise, 0.82, 0.62, &mut r);
        }
        2 => {
            for k in 0..4 {
                put(
                    Kind::Flukes,
                    0.16 + 0.22 * k as f32,
                    0.5 + 0.08 * (k % 2) as f32,
                    &mut r,
                );
            }
        }
        _ => {
            put(Kind::Sunfish, 0.22, 0.5, &mut r);
            put(Kind::Schooner, 0.52, 0.45, &mut r);
            put(Kind::Barrel, 0.82, 0.55, &mut r);
        }
    }
    Card { imps }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: f64 = 1_798_459_200.0;

    #[test]
    fn a_card_comes_back_from_its_bytes() {
        let c = Card {
            imps: own(1).imps.iter().map(|m| m.kept()).collect(),
        };
        let b = c.bytes(NOON - 3600.0);
        let (d, left) = Card::read(&b, NOON).unwrap();
        assert_eq!(d, c);
        assert!((left - (NOON - 3600.0)).abs() < 60.0);
        // later than now: now
        let (_, l2) = Card::read(&c.bytes(NOON + 9e5), NOON).unwrap();
        assert!(l2 <= NOON);
        // cut, padded, a stamp not in the box, a time before 2026
        assert!(Card::read(&b[..b.len() - 1], NOON).is_none());
        let mut more = b.clone();
        more.push(0);
        assert!(Card::read(&more, NOON).is_none());
        let mut island = b.clone();
        island[6] = 7;
        assert!(Card::read(&island, NOON).is_none());
        assert!(Card::read(&c.bytes(0.0)[..], NOON).is_some());
        let mut old = b.clone();
        old[1..5].copy_from_slice(&1000u32.to_le_bytes());
        assert!(Card::read(&old, NOON).is_none());
        for junk in [
            &[][..],
            &[1],
            &[2, 0, 0, 0, 0, 0],
            &[1, 255, 255, 255, 255, 30],
        ] {
            assert!(Card::read(junk, NOON).is_none());
        }
    }
}
