//! The river's state at one tick, as `sim.rs` keeps it to go back to, and as the keeper sends it whole to a
//! phone that has just come (or whose river has come apart from the keeper's): every firefly's clock, the
//! night, the far bank's clocks. Only what changes as the night goes on is here; the trees and where each
//! firefly sits come from the night's seed (`River::lay_out`), the same on every phone.
//!
//! On the line it is bytes (little-endian), in base64, in pieces of at most `PIECE` characters (a message is
//! at most 1024 bytes): a version, the night, its seed, its age, order, mean clock, held, when it was won,
//! the stars, the rules, the far bank's pace and mean and each far tree's clock and spread (as their bits),
//! then each firefly's clock in 65536ths. The keeper rounds its own clocks to those 65536ths as it sends, so
//! both rivers are then the same to the bit.

use crate::bank::{Bank, FAR_TREES};
use crate::river::{River, MOST_FLIES};

const VERSION: u8 = 1;
/// Characters of base64 in one piece.
pub const PIECE: usize = 900;
/// The most pieces a whole river takes (2400 clocks and the rest is under eight).
pub const MOST_PIECES: usize = 10;

/// What a tick's river holds that the night's seed doesn't.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snap {
    pub tick: u64,
    pub night: u32,
    pub seed: u64,
    pub age: f32,
    pub order: f32,
    pub mean: f32,
    pub held: f32,
    pub won_at: Option<f32>,
    pub stars: u32,
    pub on: [bool; 2],
    pub phase: Vec<f32>,
    pub lit: Vec<f32>,
    pub far: Vec<(f32, f32)>,
    pub pace: f32,
    pub last_mean: f32,
    /// The state's fingerprint (`hash`), kept with it.
    pub hash: u64,
}

impl Snap {
    /// Fill `self` from the river and bank as they stand at `tick` (reusing its buffers).
    pub fn take(&mut self, tick: u64, river: &River, bank: &Bank) {
        self.tick = tick;
        self.night = river.night;
        self.seed = river.seed;
        self.age = river.age;
        self.order = river.order;
        self.mean = river.mean;
        self.held = river.held;
        self.won_at = river.won_at;
        self.stars = river.stars;
        self.on = river.on;
        self.phase.clear();
        self.lit.clear();
        for f in &river.flies {
            self.phase.push(f.phase);
            self.lit.push(f.lit);
        }
        self.far.clear();
        self.far
            .extend(bank.trees.iter().map(|t| (t.phase, t.spread)));
        self.pace = bank.pace;
        self.last_mean = bank.last_mean;
        self.hash = self.fingerprint();
    }

    /// Put the river and bank back as they stood (the night laid out again if it was another). False if
    /// the snap doesn't fit the night its seed lays out (a broken one): nothing is then changed.
    pub fn put(&self, river: &mut River, bank: &mut Bank) -> bool {
        if self.night != river.night || self.seed != river.seed {
            let mut fresh = River::new(self.night, self.seed);
            if fresh.flies.len() != self.phase.len() {
                return false;
            }
            std::mem::swap(river, &mut fresh);
        }
        if river.flies.len() != self.phase.len()
            || self.lit.len() != self.phase.len()
            || bank.trees.len() != self.far.len()
        {
            return false;
        }
        river.age = self.age;
        river.order = self.order;
        river.mean = self.mean;
        river.held = self.held;
        river.won_at = self.won_at;
        river.stars = self.stars;
        river.on = self.on;
        for ((f, p), l) in river.flies.iter_mut().zip(&self.phase).zip(&self.lit) {
            f.phase = *p;
            f.lit = *l;
        }
        for (t, (p, s)) in bank.trees.iter_mut().zip(&self.far) {
            t.phase = *p;
            t.spread = *s;
        }
        bank.pace = self.pace;
        bank.last_mean = self.last_mean;
        true
    }

    /// FNV-1a over every bit of the state that steers what comes next (not the flashes' ages, which only
    /// draw).
    pub fn fingerprint(&self) -> u64 {
        let mut h = Fnv::default();
        h.u64(self.tick);
        h.u32(self.night);
        h.u64(self.seed);
        for x in [
            self.age,
            self.order,
            self.mean,
            self.held,
            self.pace,
            self.last_mean,
        ] {
            h.u32(x.to_bits());
        }
        h.u32(self.won_at.map_or(u32::MAX, f32::to_bits));
        h.u32(self.stars);
        h.u32(self.on[0] as u32 | (self.on[1] as u32) << 1);
        for p in &self.phase {
            h.u32(p.to_bits());
        }
        for (p, s) in &self.far {
            h.u32(p.to_bits());
            h.u32(s.to_bits());
        }
        h.0
    }

    /// The snap as bytes for the line (its clocks rounded as `round` leaves them: round first).
    pub fn bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(64 + self.far.len() * 8 + self.phase.len() * 2);
        b.push(VERSION);
        b.extend(self.night.to_le_bytes());
        b.extend((self.seed as u32).to_le_bytes());
        for x in [self.age, self.order, self.mean, self.held] {
            b.extend(x.to_bits().to_le_bytes());
        }
        b.extend(self.won_at.map_or(u32::MAX, f32::to_bits).to_le_bytes());
        b.extend(self.stars.to_le_bytes());
        b.push(self.on[0] as u8 | (self.on[1] as u8) << 1);
        b.extend(self.pace.to_bits().to_le_bytes());
        b.extend(self.last_mean.to_bits().to_le_bytes());
        b.push(self.far.len() as u8);
        for (p, s) in &self.far {
            b.extend(p.to_bits().to_le_bytes());
            b.extend(s.to_bits().to_le_bytes());
        }
        b.extend((self.phase.len() as u16).to_le_bytes());
        for p in &self.phase {
            b.extend(clock_q(*p).to_le_bytes());
        }
        b
    }

    /// A snap from the line's bytes, at `tick`, checked: anything out of place is no snap at all. The
    /// flashes' ages are made again from the clocks (`relit`, once the river is laid out).
    pub fn from_bytes(tick: u64, b: &[u8]) -> Option<Snap> {
        let mut r = Reader(b);
        let mut s = Snap::header(tick, &mut r)?;
        for _ in 0..FAR_TREES {
            s.far.push((r.f32()?, r.f32()?));
        }
        let n = r.u16()? as usize;
        if n > MOST_FLIES || r.0.len() != n * 2 {
            return None;
        }
        s.phase = (0..n).map(|_| r.u16().map(clock)).collect::<Option<_>>()?;
        s.lit = vec![9.0; n];
        if !s.fits() {
            return None;
        }
        s.hash = s.fingerprint();
        Some(s)
    }

    /// The snap's numbers before its far trees and fireflies.
    fn header(tick: u64, r: &mut Reader) -> Option<Snap> {
        if r.u8()? != VERSION {
            return None;
        }
        let mut s = Snap {
            tick,
            night: r.u32()?,
            seed: r.u32()? as u64,
            age: r.f32()?,
            order: r.f32()?,
            mean: r.f32()?,
            held: r.f32()?,
            won_at: Some(r.u32()?)
                .filter(|w| *w != u32::MAX)
                .map(f32::from_bits),
            stars: r.u32()?,
            ..Snap::default()
        };
        let on = r.u8()?;
        s.on = [on & 1 != 0, on & 2 != 0];
        s.pace = r.f32()?;
        s.last_mean = r.f32()?;
        (r.u8()? as usize == FAR_TREES && on <= 3).then_some(s)
    }

    /// Whether every number is one a river could hold.
    fn fits(&self) -> bool {
        let fine = |x: f32, lo: f32, hi: f32| x.is_finite() && (lo..=hi).contains(&x);
        self.night <= 100_000
            && self.stars < 100_000
            && fine(self.age, 0.0, 200.0)
            && fine(self.order, 0.0, 1.01)
            && fine(self.mean, 0.0, 1.0)
            && fine(self.held, 0.0, 200.0)
            && self.won_at.is_none_or(|w| fine(w, 0.0, 200.0))
            && fine(self.pace, 0.0, 20.0)
            && fine(self.last_mean, 0.0, 1.0)
            && self
                .far
                .iter()
                .all(|(p, s)| fine(*p, 0.0, 1.0) && fine(*s, 0.0, 1.0))
    }
}

/// A clock in 65536ths, and back: the line's rounding.
fn clock_q(p: f32) -> u16 {
    ((p * 65536.0).floor() as i64).clamp(0, 65535) as u16
}
fn clock(q: u16) -> f32 {
    q as f32 / 65536.0
}

/// The keeper's own river rounded as the line rounds it, and every flash's age made again from its clock
/// (as a phone given the snap makes them), so the two are then the same.
pub fn round(river: &mut River) {
    for f in river.flies.iter_mut() {
        f.phase = clock(clock_q(f.phase));
    }
    relit(river);
}

/// Each firefly's time since it last flashed, from its clock (the line doesn't carry it).
pub fn relit(river: &mut River) {
    let age = river.age;
    for f in river.flies.iter_mut() {
        f.lit = if age >= f.out && f.rate > 0.0 {
            f.phase / f.rate
        } else {
            9.0
        };
    }
}

#[derive(Clone, Copy)]
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    fn u32(&mut self, x: u32) {
        for b in x.to_le_bytes() {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn u64(&mut self, x: u64) {
        self.u32(x as u32);
        self.u32((x >> 32) as u32);
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*a)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|a| a[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits)
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Bytes as base64 (no padding).
pub fn b64(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..=c.len() {
            s.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    s
}

/// Base64 (no padding) back to bytes; None if any character isn't one.
pub fn unb64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for ch in s.bytes() {
        let v = B64.iter().position(|b| *b == ch)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_goes_there_and_back() {
        for n in 0..40usize {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + n) as u8).collect();
            assert_eq!(unb64(&b64(&b)).unwrap(), b);
        }
        assert!(unb64("ab$c").is_none());
    }

    #[test]
    fn a_rounded_river_crosses_the_line_whole() {
        let mut river = crate::opening();
        let bank = Bank::default();
        round(&mut river);
        let mut s = Snap::default();
        s.take(77, &river, &bank);
        let back = Snap::from_bytes(77, &s.bytes()).unwrap();
        assert_eq!(back.hash, s.hash);
        let mut other = River::new(4, 9);
        let mut other_bank = Bank {
            pace: 1.0,
            ..Bank::default()
        };
        assert!(back.put(&mut other, &mut other_bank));
        relit(&mut other);
        let mut again = Snap::default();
        again.take(77, &other, &other_bank);
        assert_eq!(again, s);
    }

    #[test]
    fn broken_bytes_are_no_snap() {
        let river = crate::opening();
        let mut s = Snap::default();
        s.take(1, &river, &Bank::default());
        let b = s.bytes();
        for cut in [0, 1, 10, b.len() / 2, b.len() - 1] {
            assert!(Snap::from_bytes(1, &b[..cut]).is_none());
        }
        let mut bad = b.clone();
        bad[9..13].copy_from_slice(&f32::NAN.to_bits().to_le_bytes());
        assert!(Snap::from_bytes(1, &bad).is_none());
    }
}
