//! The game's rules, apart from any drawing: a hand of dominoes as Cuba plays it (pagat.com's "Cuban
//! Dominoes", SOURCES.md). Four seats round the table, partners opposite (seats 0 and 2, 1 and 3) when
//! playing in pairs; play goes round 0, 1, 2, 3 (counter-clockwise seen from above, as the seats are laid
//! out). A double-nine set gives ten tiles each and fifteen sleep face down, never played; a double-six set
//! gives seven each and none sleep. A tile is laid on one of the line's two open ends, matching it; a double
//! lies across. Who can't go passes (the block game), or in the draw game takes sleeping tiles until one
//! goes. The hand ends when a seat plays its last tile (it "dominoes") or no one can go (the game is
//! blocked: the fewest pips wins it). The winner's side scores the pips left in its opponents' hands, and
//! the first side to 100 wins the game.
//!
//! A move is a small value (`Move`, serde) so that a game can one day be carried move by move.

use serde::{Deserialize, Serialize};

/// The seats at the table.
pub const SEATS: usize = 4;
/// The score that wins the game.
pub const TARGET: u32 = 100;

/// A tile: its two numbers, the smaller first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Tile(pub u8, pub u8);

impl Tile {
    pub fn new(a: u8, b: u8) -> Tile {
        Tile(a.min(b), a.max(b))
    }
    pub fn pips(self) -> u32 {
        self.0 as u32 + self.1 as u32
    }
    pub fn double(self) -> bool {
        self.0 == self.1
    }
    pub fn has(self, n: u8) -> bool {
        self.0 == n || self.1 == n
    }
    /// The number at the other end from `n` (`n` itself on a double).
    pub fn other(self, n: u8) -> u8 {
        if self.0 == n {
            self.1
        } else {
            self.0
        }
    }
}

/// The real variants, as the toy's switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variant {
    /// The highest number on the set: 9 (Havana's double-nine) or 6 (double-six, as Santiago plays).
    pub top: u8,
    /// Partners opposite, scoring together (Cuba's "dominó de parejas"); off, each for themselves.
    pub pairs: bool,
    /// The draw game: who can't go takes sleeping tiles until one goes. Off, the block game: who can't go passes.
    pub draw: bool,
}

impl Default for Variant {
    fn default() -> Variant {
        Variant {
            top: 9,
            pairs: true,
            draw: false,
        }
    }
}

impl Variant {
    /// Every tile of the set, once.
    pub fn set(self) -> Vec<Tile> {
        let mut v = Vec::new();
        for a in 0..=self.top {
            for b in a..=self.top {
                v.push(Tile(a, b));
            }
        }
        v
    }
    /// Tiles in each hand.
    pub fn hand(self) -> usize {
        if self.top >= 9 {
            10
        } else {
            7
        }
    }
    /// The side a seat plays for: its pair (0 or 1), or itself.
    pub fn side(self, seat: usize) -> usize {
        if self.pairs {
            seat % 2
        } else {
            seat
        }
    }
    pub fn sides(self) -> usize {
        if self.pairs {
            2
        } else {
            SEATS
        }
    }
    pub fn partners(self, a: usize, b: usize) -> bool {
        self.side(a) == self.side(b)
    }
}

/// An open end of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum End {
    /// The line's first arm (and the first tile of a hand).
    A,
    B,
}

/// What a seat does on its turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    Play(Tile, End),
    /// Takes one sleeping tile (the draw game, when nothing in hand goes).
    Draw,
    /// Can't go.
    Pass,
}

/// A tile on the table: which arm it extends, and the number it shows outward (the open end it leaves).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Laid {
    pub tile: Tile,
    pub arm: End,
    /// the number facing the line's middle (it matched), and the one left open
    pub inner: u8,
    pub outer: u8,
    pub by: usize,
}

/// How a hand came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Result {
    /// This seat played its last tile.
    Domino(usize),
    /// No one could go; this seat (and its side) had the fewest pips.
    Blocked(usize),
    /// No one could go, and the fewest pips were shared by both sides: no one scores.
    Tied,
}

impl Result {
    pub fn winner(self) -> Option<usize> {
        match self {
            Result::Domino(s) | Result::Blocked(s) => Some(s),
            Result::Tied => None,
        }
    }
}

/// A small random generator (the shuffle; the toy's players' hesitation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rng(pub u64);

impl Rng {
    pub fn bits(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.bits() % n.max(1) as u64) as usize
    }
    pub fn unit(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// One hand being played.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hand {
    pub variant: Variant,
    pub hands: [Vec<Tile>; SEATS],
    /// the sleeping tiles, face down (the draw game takes from the end)
    pub sleeping: Vec<Tile>,
    pub line: Vec<Laid>,
    /// the open numbers at ends A and B (None before the first tile)
    pub ends: Option<[u8; 2]>,
    pub turn: usize,
    /// who led
    pub leader: usize,
    /// passes in a row (four is a block)
    pub passes: usize,
    /// the numbers each seat is known to lack: it passed (or drew) with these ends open (bit n for number n)
    pub lacks: [u16; SEATS],
    /// the first hand of a game must open with the highest double (the double-nine, "la gorda", if dealt)
    pub opening: Option<Tile>,
    pub result: Option<Result>,
}

impl Hand {
    /// Shuffled and dealt; `leader` leads with any tile, or with `None` the holder of the highest double
    /// leads with it (the first hand of a game). A deal giving anyone five doubles is mixed again, as a
    /// player so dealt may ask (and does).
    pub fn deal(variant: Variant, rng: &mut Rng, leader: Option<usize>) -> Hand {
        let variant = Variant {
            top: if variant.top >= 9 { 9 } else { 6 },
            ..variant
        };
        loop {
            let mut set = variant.set();
            for i in (1..set.len()).rev() {
                set.swap(i, rng.below(i + 1));
            }
            let n = variant.hand();
            let hands: [Vec<Tile>; SEATS] =
                std::array::from_fn(|s| set[s * n..(s + 1) * n].to_vec());
            if hands
                .iter()
                .any(|h| h.iter().filter(|t| t.double()).count() >= 5)
            {
                continue;
            }
            let sleeping = set[SEATS * n..].to_vec();
            let (lead, opening) = match leader {
                Some(l) => (l % SEATS, None),
                None => {
                    let best = (0..SEATS)
                        .flat_map(|s| hands[s].iter().map(move |t| (s, *t)))
                        .filter(|(_, t)| t.double())
                        .max_by_key(|(_, t)| t.0);
                    match best {
                        Some((s, t)) => (s, Some(t)),
                        // no double dealt at all: mixed again
                        None => continue,
                    }
                }
            };
            return Hand {
                variant,
                hands,
                sleeping,
                line: Vec::new(),
                ends: None,
                turn: lead,
                leader: lead,
                passes: 0,
                lacks: [0; SEATS],
                opening,
                result: None,
            };
        }
    }

    pub fn over(&self) -> bool {
        self.result.is_some()
    }

    /// The ends `t` can go on now (both when it fits both; the first tile goes on A).
    pub fn fits(&self, t: Tile) -> Vec<End> {
        match self.ends {
            None => match self.opening {
                Some(o) if o != t => vec![],
                _ => vec![End::A],
            },
            Some([a, b]) => {
                let mut v = Vec::new();
                if t.has(a) {
                    v.push(End::A);
                }
                if t.has(b) && (a != b || v.is_empty()) {
                    v.push(End::B);
                }
                v
            }
        }
    }

    /// Every move the seat whose turn it is may make.
    pub fn moves(&self) -> Vec<Move> {
        if self.over() {
            return vec![];
        }
        let mut v: Vec<Move> = Vec::new();
        for &t in &self.hands[self.turn] {
            for e in self.fits(t) {
                v.push(Move::Play(t, e));
            }
        }
        if v.is_empty() {
            if self.variant.draw && !self.sleeping.is_empty() {
                v.push(Move::Draw);
            } else {
                v.push(Move::Pass);
            }
        }
        v
    }

    /// Whether the seat whose turn it is has a tile that goes.
    pub fn can_go(&self) -> bool {
        self.moves().iter().any(|m| matches!(m, Move::Play(..)))
    }

    /// Plays `m` for the seat whose turn it is; false (and nothing changes) if it isn't one of `moves()`.
    pub fn play(&mut self, m: Move) -> bool {
        if !self.moves().contains(&m) {
            return false;
        }
        let s = self.turn;
        match m {
            Move::Play(t, end) => {
                let hand = &mut self.hands[s];
                if let Some(i) = hand.iter().position(|&x| x == t) {
                    hand.remove(i);
                }
                let (inner, outer) = match self.ends {
                    None => (t.0, t.1),
                    Some(ends) => {
                        let n = ends[end as usize];
                        (n, t.other(n))
                    }
                };
                self.line.push(Laid {
                    tile: t,
                    arm: end,
                    inner,
                    outer,
                    by: s,
                });
                self.ends = Some(match (self.ends, end) {
                    (None, _) => [t.0, t.1],
                    (Some([_, b]), End::A) => [outer, b],
                    (Some([a, _]), End::B) => [a, outer],
                });
                self.passes = 0;
                if self.hands[s].is_empty() {
                    self.result = Some(Result::Domino(s));
                } else {
                    self.turn = (s + 1) % SEATS;
                }
            }
            Move::Draw => {
                self.note_lack(s);
                if let Some(t) = self.sleeping.pop() {
                    self.hands[s].push(t);
                }
                // the same seat goes again: draws on, plays what it drew, or passes once none is left
            }
            Move::Pass => {
                self.note_lack(s);
                self.passes += 1;
                if self.passes >= SEATS {
                    self.result = Some(self.blocked());
                } else {
                    self.turn = (s + 1) % SEATS;
                }
            }
        }
        true
    }

    fn note_lack(&mut self, s: usize) {
        if let Some([a, b]) = self.ends {
            self.lacks[s] |= (1 << a) | (1 << b);
        }
    }

    /// Pips left in a seat's hand.
    pub fn count(&self, s: usize) -> u32 {
        self.hands[s].iter().map(|t| t.pips()).sum()
    }

    /// Who wins a blocked game: the fewest pips; a tie between the two sides (or, each for themselves,
    /// between any two) scores for no one.
    fn blocked(&self) -> Result {
        let low = (0..SEATS).map(|s| self.count(s)).min().unwrap_or(0);
        let at: Vec<usize> = (0..SEATS).filter(|&s| self.count(s) == low).collect();
        let first = at[0];
        if at.iter().all(|&s| self.variant.partners(s, first)) {
            Result::Blocked(first)
        } else {
            Result::Tied
        }
    }

    /// What the hand scores, and for which side: the pips left in every opponent's hand.
    pub fn score(&self) -> Option<(usize, u32)> {
        let w = self.result?.winner()?;
        let v = self.variant;
        let pts = (0..SEATS)
            .filter(|&s| !v.partners(s, w))
            .map(|s| self.count(s))
            .sum();
        Some((v.side(w), pts))
    }

    /// What one seat may know: its own tiles and everything on the table, never another's tiles.
    pub fn view(&self, seat: usize) -> View<'_> {
        View {
            me: seat,
            mine: &self.hands[seat],
            line: &self.line,
            ends: self.ends,
            opening: self.opening,
            held: std::array::from_fn(|s| self.hands[s].len()),
            sleeping: self.sleeping.len(),
            lacks: self.lacks,
            variant: self.variant,
            moves: if self.turn == seat {
                self.moves()
            } else {
                vec![]
            },
        }
    }
}

/// What a seat sees of the hand (the toy's players decide from this alone).
pub struct View<'a> {
    pub me: usize,
    pub mine: &'a [Tile],
    pub line: &'a [Laid],
    pub ends: Option<[u8; 2]>,
    pub opening: Option<Tile>,
    /// how many tiles each seat holds
    pub held: [usize; SEATS],
    pub sleeping: usize,
    pub lacks: [u16; SEATS],
    pub variant: Variant,
    pub moves: Vec<Move>,
}

/// A game: hands to 100.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub variant: Variant,
    /// each side's score (two in pairs, four each for themselves)
    pub scores: Vec<u32>,
    pub hand: Hand,
    pub rng: Rng,
    /// hands played
    pub hands: u32,
}

impl Game {
    pub fn new(variant: Variant, seed: u64) -> Game {
        let mut rng = Rng(seed);
        let hand = Hand::deal(variant, &mut rng, None);
        Game {
            variant: hand.variant,
            scores: vec![0; variant.sides()],
            hand,
            rng,
            hands: 0,
        }
    }

    /// The hand is over: its points go to the winner's side. Returns the side and points (None: tied).
    pub fn settle(&mut self) -> Option<(usize, u32)> {
        let s = self.hand.score();
        if let Some((side, pts)) = s {
            if let Some(x) = self.scores.get_mut(side) {
                *x = x.saturating_add(pts);
            }
        }
        self.hands = self.hands.saturating_add(1);
        s
    }

    /// The side that has won the game, if one has reached 100.
    pub fn won(&self) -> Option<usize> {
        let top = *self.scores.iter().max()?;
        (top >= TARGET).then(|| self.scores.iter().position(|&s| s == top).unwrap_or(0))
    }

    /// The next hand: the winner leads it; after a tie, the seat after the last leader.
    pub fn next_hand(&mut self) {
        let lead = match self.hand.result.and_then(|r| r.winner()) {
            Some(w) => w,
            None => (self.hand.leader + 1) % SEATS,
        };
        self.hand = Hand::deal(self.variant, &mut self.rng, Some(lead));
    }

    /// A new game with these rules (the scores cleared, the first hand opened by the highest double).
    pub fn restart(&mut self, variant: Variant) {
        let seed = self.rng.bits();
        *self = Game::new(variant, seed);
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
