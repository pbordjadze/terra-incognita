//! One round of the contest: two males on neighbouring territories, singing in turn. The one whose turn it
//! is sings the song so far, call for call, then adds one; then it is the other's. A wrong copy, or too long
//! a silence, loses the round; a song grown to [`LONGEST`] goes to the bird who sang its last call (the other
//! has no room left to answer), so a round always ends with a winner. With the rule of immediate variety on, a call added may not be the one just
//! sung (males sing "with immediate variety", Dalziell et al. 2022): its button folds away for the add.
//!
//! A bird no finger has taken sings by itself ([`Contest::bird`]), remembering less well as the song grows.

use crate::calls::CALLS;

/// The longest song a round can reach (then the bird who sang its last call wins).
pub const LONGEST: usize = 24;

/// How long a bird may stay silent: before the first call of its turn, and between calls (seconds).
pub const PATIENCE_FIRST: f64 = 4.5;
pub const PATIENCE: f64 = 3.0;
/// Sudden death: past a song of [`HURRY_FROM`] calls the patience between calls shortens by
/// [`HURRY`] a call, to [`QUICKEST`], so a long round always comes to an end.
pub const HURRY_FROM: usize = 5;
pub const HURRY: f64 = 0.3;
pub const QUICKEST: f64 = 0.6;

/// Why a round ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// This seat sang the wrong call.
    Wrong(usize),
    /// This seat was silent too long.
    Silent(usize),
    /// The song reached [`LONGEST`]: this seat, whose turn it would be, has no room to answer.
    Full(usize),
}

impl End {
    /// The seat that lost (every round has one).
    pub fn loser(self) -> usize {
        match self {
            End::Wrong(s) | End::Silent(s) | End::Full(s) => s,
        }
    }
}

/// What a call sung did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sung {
    /// The right next call of the copy.
    Copied,
    /// The new call at the end: the turn passes.
    Added,
    /// The wrong call: the round is lost.
    Wrong,
    /// Not this bird's turn, or the round is over, or the add would repeat the last call: nothing.
    Ignored,
}

/// A tiny deterministic random source.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f64) as usize).min(n.saturating_sub(1))
    }
}

#[derive(Clone, Debug)]
pub struct Contest {
    song: [u8; LONGEST],
    len: usize,
    /// Whose turn, and how far into the copy (== len: the add is next).
    pub turn: usize,
    pub pos: usize,
    /// Seconds since the turn's last call (or its start).
    pub quiet: f64,
    pub end: Option<End>,
    /// Immediate variety: the add may not repeat the last call.
    pub variety: bool,
    /// When each self-singing bird sings next (seconds of quiet), and how it remembers.
    wait: f64,
    rng: Rng,
}

impl Contest {
    pub fn new(first: usize, variety: bool, seed: u64) -> Contest {
        let mut rng = Rng::new(seed);
        let wait = 0.9 + 0.5 * rng.unit();
        Contest {
            song: [0; LONGEST],
            len: 0,
            turn: first % 2,
            pos: 0,
            quiet: 0.0,
            end: None,
            variety,
            wait,
            rng,
        }
    }

    /// A bird singing by itself starts this song soon (the birds alone, after the last was sung back).
    pub fn eager(&mut self) {
        self.wait = 0.3 + 0.2 * self.rng.unit();
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The song so far.
    pub fn song(&self) -> &[u8] {
        &self.song[..self.len]
    }

    /// Whether the turn's bird is at the add (it has copied the whole song).
    pub fn adding(&self) -> bool {
        self.end.is_none() && self.pos >= self.len
    }

    /// The call the add may not be (immediate variety), if any.
    pub fn folded(&self) -> Option<usize> {
        if self.variety && self.adding() && self.len > 0 {
            Some(self.song[self.len - 1] as usize)
        } else {
            None
        }
    }

    /// How long the turn's bird may still stay silent, as a share of its patience (1 fresh, 0 out).
    pub fn patience_left(&self) -> f64 {
        let p = if self.pos == 0 {
            PATIENCE_FIRST
        } else {
            let over = self.len.saturating_sub(HURRY_FROM) as f64;
            (PATIENCE - HURRY * over).max(QUICKEST)
        };
        (1.0 - self.quiet / p).clamp(0.0, 1.0)
    }

    /// Seat `seat` sings call `k`.
    pub fn sing(&mut self, seat: usize, k: usize) -> Sung {
        if self.end.is_some() || seat != self.turn || k >= CALLS {
            return Sung::Ignored;
        }
        if self.pos < self.len {
            if self.song[self.pos] as usize == k {
                self.pos += 1;
                self.quiet = 0.0;
                self.wait = self.pace();
                Sung::Copied
            } else {
                self.end = Some(End::Wrong(seat));
                Sung::Wrong
            }
        } else {
            if self.folded() == Some(k) {
                return Sung::Ignored;
            }
            self.song[self.len] = k as u8;
            self.len += 1;
            self.turn = 1 - self.turn;
            if self.len >= LONGEST {
                self.end = Some(End::Full(self.turn));
            }
            self.pos = 0;
            self.quiet = 0.0;
            self.wait = 0.8 + 0.6 * self.rng.unit();
            Sung::Added
        }
    }

    /// The clock moves on: a bird silent past its patience loses.
    pub fn run(&mut self, dt: f64) {
        if self.end.is_some() || !dt.is_finite() {
            return;
        }
        self.quiet += dt.clamp(0.0, 10.0);
        if self.patience_left() <= 0.0 {
            self.end = Some(End::Silent(self.turn));
        }
    }

    /// A self-singing bird's gap between calls of a copy (seconds).
    fn pace(&mut self) -> f64 {
        0.42 + 0.22 * self.rng.unit()
    }

    /// The call a bird singing by itself sings now, if it is time (its seat's turn and its wait over).
    /// It copies well, though less surely as the song grows, and adds a call unlike the last. A `young`
    /// bird (the side a lone player plays against, in a match) remembers far less well: a first-timer who
    /// copies even a little beats him sometimes, and one who copies carefully beats him most rounds.
    pub fn bird(&mut self, seat: usize, young: bool) -> Option<usize> {
        if self.end.is_some() || seat != self.turn || self.quiet < self.wait {
            return None;
        }
        if self.pos < self.len {
            let right = self.song[self.pos] as usize;
            // a grown bird misremembers each call of a song of n about once in (80 / n) tries; a young
            // one about one call in four of a short song, almost one in two by a song of five
            let n = self.len as f64;
            let slip = if young { 0.2 + 0.05 * n } else { 0.012 * n };
            if self.rng.unit() < slip {
                return Some((right + 1 + self.rng.below(CALLS - 1)) % CALLS);
            }
            Some(right)
        } else {
            let last = self.len.checked_sub(1).map(|i| self.song[i] as usize);
            let mut k = self.rng.below(CALLS);
            if self.variety && Some(k) == last {
                k = (k + 1 + self.rng.below(CALLS - 1)) % CALLS;
            }
            Some(k)
        }
    }

    /// The contest as a save: the song, whose turn, how far.
    pub fn save(&self) -> String {
        let song: String = self.song().iter().map(|&k| char::from(b'0' + k)).collect();
        let end = match self.end {
            None => "-".to_string(),
            Some(End::Wrong(s)) => format!("w{s}"),
            Some(End::Silent(s)) => format!("s{s}"),
            Some(End::Full(s)) => format!("f{s}"),
        };
        format!("{} {} {} {} {}", self.turn, self.pos, self.quiet, end, song)
    }

    /// A contest given back (None for one that isn't whole).
    pub fn restored(s: &str, variety: bool, seed: u64) -> Option<Contest> {
        let mut it = s.split_whitespace();
        let turn: usize = it.next()?.parse().ok()?;
        let pos: usize = it.next()?.parse().ok()?;
        let quiet: f64 = it.next()?.parse().ok()?;
        let end = end_of(it.next()?)?;
        let song = it.next().unwrap_or("");
        if turn > 1
            || !(0.0..=PATIENCE_FIRST + 1.0).contains(&quiet)
            || song.len() > LONGEST
            || pos > song.len()
        {
            return None;
        }
        let mut c = Contest::new(turn, variety, seed);
        for b in song.bytes() {
            let k = b.checked_sub(b'0')? as usize;
            if k >= CALLS {
                return None;
            }
            c.song[c.len] = k as u8;
            c.len += 1;
        }
        c.pos = pos;
        c.quiet = quiet;
        c.end = end;
        Some(c)
    }
}

/// How a saved round ended: "-" not yet, or the end's letter and seat (None for junk).
fn end_of(s: &str) -> Option<Option<End>> {
    Some(match s {
        "-" => None,
        "f0" => Some(End::Full(0)),
        "f1" => Some(End::Full(1)),
        "w0" => Some(End::Wrong(0)),
        "w1" => Some(End::Wrong(1)),
        "s0" => Some(End::Silent(0)),
        "s1" => Some(End::Silent(1)),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_then_add_passes_the_turn() {
        let mut c = Contest::new(0, true, 1);
        assert_eq!(c.sing(0, 2), Sung::Added);
        assert_eq!(c.turn, 1);
        assert_eq!(c.sing(0, 1), Sung::Ignored);
        assert_eq!(c.sing(1, 2), Sung::Copied);
        // the add may not repeat the call just sung
        assert_eq!(c.folded(), Some(2));
        assert_eq!(c.sing(1, 2), Sung::Ignored);
        assert_eq!(c.sing(1, 3), Sung::Added);
        assert_eq!(c.song(), &[2, 3]);
        assert_eq!(c.sing(0, 3), Sung::Wrong);
        assert_eq!(c.end, Some(End::Wrong(0)));
    }

    #[test]
    fn without_variety_a_call_may_repeat() {
        let mut c = Contest::new(0, false, 1);
        c.sing(0, 1);
        c.sing(1, 1);
        assert_eq!(c.folded(), None);
        assert_eq!(c.sing(1, 1), Sung::Added);
    }

    #[test]
    fn a_bird_alone_keeps_to_variety_only_while_the_rule_is_on() {
        for variety in [true, false] {
            let mut repeats = 0;
            for seed in 0..200 {
                let mut c = Contest::new(0, variety, seed);
                c.sing(0, 2);
                c.sing(1, 2);
                // past its wait, at the add
                c.quiet = 2.0;
                if c.bird(1, false) == Some(2) {
                    repeats += 1;
                }
            }
            assert_eq!(
                repeats == 0,
                variety,
                "{repeats} repeats with variety {variety}"
            );
        }
    }

    #[test]
    fn silence_loses() {
        let mut c = Contest::new(1, true, 1);
        for _ in 0..100 {
            c.run(0.05);
        }
        assert_eq!(c.end, Some(End::Silent(1)));
    }

    #[test]
    fn two_birds_alone_sing_a_while_then_one_slips() {
        let mut lens = Vec::new();
        for seed in 0..40 {
            let mut c = Contest::new(0, true, seed);
            let mut t = 0.0;
            while c.end.is_none() && t < 400.0 {
                for s in 0..2 {
                    if let Some(k) = c.bird(s, false) {
                        c.sing(s, k);
                    }
                }
                c.run(0.02);
                t += 0.02;
            }
            assert!(matches!(c.end, Some(End::Wrong(_)) | Some(End::Full(_))));
            lens.push(c.len());
        }
        let mean = lens.iter().sum::<usize>() as f64 / lens.len() as f64;
        assert!((4.0..14.0).contains(&mean), "mean song {mean}");
    }

    #[test]
    fn a_save_comes_back_and_junk_does_not() {
        let mut c = Contest::new(0, true, 3);
        c.sing(0, 1);
        c.sing(1, 1);
        c.quiet = 2.666666666666572;
        let back = Contest::restored(&c.save(), true, 3).unwrap();
        assert_eq!(back.save(), c.save());
        assert_eq!(back.song(), c.song());
        assert_eq!((back.turn, back.pos), (1, 1));
        c.sing(1, 0);
        c.sing(0, 3);
        assert!(c.end.is_some());
        assert_eq!(
            Contest::restored(&c.save(), true, 3).unwrap().save(),
            c.save()
        );
        for junk in [
            "",
            "x",
            "2 0 0 - 1",
            "0 5 0 - 12",
            "0 0 NaN - 1",
            "0 0 0 - 19",
            "0 0 0 q 1",
        ] {
            assert!(Contest::restored(junk, true, 1).is_none(), "{junk}");
        }
    }
}
