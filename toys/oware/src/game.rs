//! Oware abapa, the rules alone (no drawing): the board, a move, sowing, captures, the feeding rule, the
//! grand slam, the end and its count. As the Oware Society gives abapa (its "Abapa Rules" page, quoted in
//! SOURCES.md) and Wikipedia's "Oware" for what that page leaves open (a player who can't feed).
//!
//! Twelve houses, `0..6` the south player's from their left to their right, `6..12` the north player's from
//! *their* left to their right, so sowing counter-clockwise is simply up the indices, round from 11 to 0.
//! A move is one of the mover's own six houses, counted from their left (`Move(0)` to `Move(5)`).

use serde::{Deserialize, Serialize};

/// Houses on the board.
pub const HOUSES: usize = 12;
/// Seeds in all: four in each house.
pub const SEEDS: u8 = 48;
/// Captured seeds that win.
pub const WIN: u8 = 25;
/// Plies with no capture after which the game is "going round in circles" (our reading of "both players
/// decide": the Oware Society leaves it to the players).
pub const ROUND_IN_CIRCLES: u32 = 100;

/// The real rules a reader can turn off, all on in abapa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rules {
    /// A sowing of twelve or more passes over the house it was scooped from.
    pub skip_origin: bool,
    /// The houses behind the last one, two or three each in an unbroken run, are captured too.
    pub chain: bool,
    /// A capture that would take every seed the opponent has takes nothing (abapa: "one forfeits
    /// everything, as this would leave the opponent with no seeds to play with"). Off, it takes them all.
    pub grand_slam_forfeit: bool,
    /// A player whose opponent has no seeds must give them some if any move can.
    pub feeding: bool,
}

impl Rules {
    pub const ABAPA: Rules = Rules {
        skip_origin: true,
        chain: true,
        grand_slam_forfeit: true,
        feeding: true,
    };
}

impl Default for Rules {
    fn default() -> Rules {
        Rules::ABAPA
    }
}

/// One move: a house of the mover's, 0 to 5 from their left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Move(pub u8);

impl Move {
    /// The house it scoops, for `side` (0 south, 1 north).
    pub fn house(self, side: u8) -> usize {
        side as usize * 6 + self.0 as usize
    }

    /// The move as a line of text for a game played by link: its house from the mover's left, "1" to "6".
    pub fn to_line(&self) -> String {
        (self.0 + 1).to_string()
    }

    /// A move from its line, if it is a legal move in `board` under `rules` (junk and illegal moves refused).
    pub fn from_line(line: &str, board: &Board, rules: &Rules) -> Option<Move> {
        let n: u8 = line.trim().parse().ok()?;
        let m = Move(n.checked_sub(1)?);
        (m.0 < 6 && board.legal(rules).contains(&m)).then_some(m)
    }
}

/// The position: seeds in each house, each player's captured seeds and whose move it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Board {
    pub houses: [u8; HOUSES],
    pub stores: [u8; 2],
    /// 0 south, 1 north.
    pub to_move: u8,
}

/// What a sowing did, for the picture and the sound: each seed's house in the order it fell, and the houses
/// captured (last first, as they are taken), with how many seeds each held.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sowing {
    pub from: usize,
    pub drops: Vec<usize>,
    pub captured: Vec<(usize, u8)>,
    /// A grand slam whose capture was forfeited (abapa).
    pub forfeited: bool,
}

/// How a game stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    /// Over: the seeds each side ends with (captured, plus any the end gave them), and why.
    Over {
        seeds: [u8; 2],
        why: End,
    },
}

/// Why a game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// A player has 25 or more (or 24 each).
    Count,
    /// The player to move had no seeds at all: the other took what was on their own side.
    Empty,
    /// The player to move couldn't feed an opponent with none: they took what was on their own side.
    CantFeed,
    /// Round in circles: each kept the seeds on their side.
    Circles,
}

/// The side whose houses `h` is in.
pub fn side_of(h: usize) -> u8 {
    (h / 6) as u8
}

impl Board {
    /// The opening: four seeds in every house, `first` to move.
    pub fn start(first: u8) -> Board {
        Board {
            houses: [4; HOUSES],
            stores: [0; 2],
            to_move: first & 1,
        }
    }

    /// Seeds on `side`'s houses.
    pub fn on_side(&self, side: u8) -> u8 {
        let s = side as usize * 6;
        self.houses[s..s + 6].iter().sum()
    }

    /// The houses a sowing of `seeds` from `from` drops into, in order, skipping the origin on laps of
    /// twelve or more when the rule is on.
    pub fn path(from: usize, seeds: u8, skip_origin: bool) -> impl Iterator<Item = usize> {
        let mut h = from;
        (0..seeds).map(move |_| {
            h = (h + 1) % HOUSES;
            if skip_origin && h == from {
                h = (h + 1) % HOUSES;
            }
            h
        })
    }

    /// Plays `m` for the side to move, without checking it is legal: the board after it and what it did.
    pub fn sow(&self, m: Move, rules: &Rules) -> (Board, Sowing) {
        let me = self.to_move;
        let from = m.house(me);
        let mut b = *self;
        let seeds = b.houses[from];
        b.houses[from] = 0;
        let mut drops = Vec::with_capacity(seeds as usize);
        let mut last = from;
        for h in Board::path(from, seeds, rules.skip_origin) {
            b.houses[h] += 1;
            drops.push(h);
            last = h;
        }
        let mut s = Sowing {
            from,
            drops,
            ..Sowing::default()
        };
        if seeds > 0 {
            let taken = b.capture(last, me, rules, &mut s.captured);
            s.forfeited = taken == Taken::Forfeited;
        }
        b.to_move = 1 - me;
        (b, s)
    }

    /// The same as `sow` with nothing kept but the board (the engine's: no allocation).
    pub fn play(&self, m: Move, rules: &Rules) -> Board {
        let me = self.to_move;
        let from = m.house(me);
        let mut b = *self;
        let seeds = b.houses[from];
        b.houses[from] = 0;
        // whole laps first (eleven houses a lap with the origin skipped, twelve without)
        let lap = if rules.skip_origin { 11 } else { 12 };
        let (laps, rest) = (seeds / lap, seeds % lap);
        if laps > 0 {
            for (h, v) in b.houses.iter_mut().enumerate() {
                if h != from || !rules.skip_origin {
                    *v += laps;
                }
            }
        }
        let mut last = from;
        if rest == 0 && laps > 0 {
            // the last seed of the last lap fell in the house before the origin (or in the origin itself)
            last = if rules.skip_origin {
                (from + HOUSES - 1) % HOUSES
            } else {
                from
            };
        }
        for h in Board::path(from, rest, rules.skip_origin) {
            b.houses[h] += 1;
            last = h;
        }
        if seeds > 0 {
            b.capture_fast(last, me, rules);
        }
        b.to_move = 1 - me;
        b
    }

    /// Captures back from `last` (the house the last seed fell in) for `me`.
    fn capture(&mut self, last: usize, me: u8, rules: &Rules, out: &mut Vec<(usize, u8)>) -> Taken {
        let run = self.run(last, me, rules);
        if run.is_empty() {
            return Taken::None;
        }
        let total: u8 = run.iter().map(|&h| self.houses[h]).sum();
        if rules.grand_slam_forfeit && total == self.on_side(1 - me) {
            return Taken::Forfeited;
        }
        for h in run {
            out.push((h, self.houses[h]));
            self.stores[me as usize] += self.houses[h];
            self.houses[h] = 0;
        }
        Taken::Some
    }

    fn capture_fast(&mut self, last: usize, me: u8, rules: &Rules) {
        let run = self.run(last, me, rules);
        let total: u8 = run.iter().map(|&h| self.houses[h]).sum();
        if run.is_empty() || (rules.grand_slam_forfeit && total == self.on_side(1 - me)) {
            return;
        }
        for h in run {
            self.houses[h] = 0;
        }
        self.stores[me as usize] += total;
    }

    /// The houses a last seed in `last` captures for `me`: it, if it is the opponent's and now holds two or
    /// three, then each before it on the opponent's side while they hold two or three (only it, without the
    /// chain rule).
    fn run(&self, last: usize, me: u8, rules: &Rules) -> Run {
        let mut run = Run::default();
        let mut h = last;
        while side_of(h) != me && matches!(self.houses[h], 2 | 3) {
            run.push(h);
            if !rules.chain || h % 6 == 0 {
                break;
            }
            h -= 1;
        }
        run
    }

    /// The moves the side to move may make: any of its houses with seeds, but if the opponent has none, only
    /// those that give them some (when the feeding rule is on and any move can).
    pub fn legal(&self, rules: &Rules) -> Moves {
        let me = self.to_move;
        let mut out = Moves::default();
        for k in 0..6u8 {
            if self.houses[Move(k).house(me)] > 0 {
                out.push(Move(k));
            }
        }
        if rules.feeding && self.on_side(1 - me) == 0 {
            let mut fed = Moves::default();
            for &m in out.iter() {
                if self.feeds(m) {
                    fed.push(m);
                }
            }
            return fed;
        }
        out
    }

    /// Whether `m` drops a seed on the opponent's side (it reaches past the mover's last house).
    pub fn feeds(&self, m: Move) -> bool {
        self.houses[m.house(self.to_move)] as usize > 5 - m.0 as usize
    }

    /// How the game stands with this board, before the side to move moves (repetition aside: `Game`).
    pub fn status(&self, rules: &Rules) -> Status {
        let [a, b] = self.stores;
        if a >= WIN || b >= WIN || (a == 24 && b == 24) {
            return Status::Over {
                seeds: self.stores,
                why: End::Count,
            };
        }
        let me = self.to_move;
        if self.on_side(me) == 0 {
            // nothing to play: the other player keeps their own side's seeds
            let mut seeds = self.stores;
            seeds[1 - me as usize] += self.on_side(1 - me);
            return Status::Over {
                seeds,
                why: End::Empty,
            };
        }
        if self.legal(rules).is_empty() {
            // seeds, but no move gives the opponent any: the mover takes their own
            let mut seeds = self.stores;
            seeds[me as usize] += self.on_side(me);
            return Status::Over {
                seeds,
                why: End::CantFeed,
            };
        }
        Status::Playing
    }

    /// Each keeps the seeds on their side.
    pub fn split(&self) -> [u8; 2] {
        [
            self.stores[0] + self.on_side(0),
            self.stores[1] + self.on_side(1),
        ]
    }

    /// Whether the board could be a position of the game: 48 seeds in all, a side to move.
    pub fn whole(&self) -> bool {
        let sum: u32 = self.houses.iter().map(|&h| h as u32).sum::<u32>()
            + self.stores.iter().map(|&s| s as u32).sum::<u32>();
        sum == SEEDS as u32 && self.to_move < 2
    }
}

#[derive(PartialEq)]
enum Taken {
    None,
    Some,
    Forfeited,
}

/// A short list of houses (at most six), on the stack.
#[derive(Default, Clone, Copy)]
struct Run {
    h: [usize; 6],
    n: usize,
}

impl Run {
    fn push(&mut self, h: usize) {
        self.h[self.n] = h;
        self.n += 1;
    }
    fn is_empty(&self) -> bool {
        self.n == 0
    }
    fn iter(&self) -> std::slice::Iter<'_, usize> {
        self.h[..self.n].iter()
    }
}

impl IntoIterator for Run {
    type Item = usize;
    type IntoIter = std::iter::Take<std::array::IntoIter<usize, 6>>;
    fn into_iter(self) -> Self::IntoIter {
        self.h.into_iter().take(self.n)
    }
}

/// Up to six moves, on the stack.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Moves {
    m: [Move; 6],
    n: usize,
}

impl Default for Move {
    fn default() -> Move {
        Move(0)
    }
}

impl Moves {
    pub fn push(&mut self, m: Move) {
        if self.n < 6 {
            self.m[self.n] = m;
            self.n += 1;
        }
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    pub fn iter(&self) -> std::slice::Iter<'_, Move> {
        self.m[..self.n].iter()
    }
    pub fn contains(&self, m: &Move) -> bool {
        self.iter().any(|x| x == m)
    }
    pub fn get(&self, i: usize) -> Option<Move> {
        (i < self.n).then(|| self.m[i])
    }
}

/// A whole game: where it began, its moves, and the rules it is played by, so it restores from its move list
/// and knows when it is going round in circles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub first: u8,
    /// Where it began: the opening, or a position set out to show a rule.
    pub start: Board,
    pub moves: Vec<Move>,
    pub rules: Rules,
    #[serde(skip)]
    pub board: Option<Board>,
    #[serde(skip)]
    seen: Vec<Board>,
    #[serde(skip)]
    quiet: u32,
}

impl Game {
    pub fn new(first: u8, rules: Rules) -> Game {
        Game::from(Board::start(first), rules)
    }

    /// A game from a position (one that could be a position of the game: `Board::whole`).
    pub fn from(b: Board, rules: Rules) -> Game {
        Game {
            first: b.to_move,
            start: b,
            moves: Vec::new(),
            rules,
            board: Some(b),
            seen: vec![b],
            quiet: 0,
        }
    }

    /// The position now.
    pub fn board(&self) -> Board {
        self.board.unwrap_or(self.start)
    }

    /// How the game stands, going round in circles included.
    pub fn status(&self) -> Status {
        let b = self.board();
        match b.status(&self.rules) {
            Status::Playing if self.circling() => Status::Over {
                seeds: b.split(),
                why: End::Circles,
            },
            s => s,
        }
    }

    /// The same position with the same player to move seen before, or a long stretch without a capture.
    fn circling(&self) -> bool {
        let b = self.board();
        self.quiet >= ROUND_IN_CIRCLES
            || self.seen[..self.seen.len().saturating_sub(1)].contains(&b)
    }

    /// Plays `m` if it is legal and the game is on: what the sowing did.
    pub fn play(&mut self, m: Move) -> Option<Sowing> {
        if self.status() != Status::Playing || !self.board().legal(&self.rules).contains(&m) {
            return None;
        }
        let (b, s) = self.board().sow(m, &self.rules);
        self.moves.push(m);
        self.quiet = if s.captured.is_empty() {
            self.quiet + 1
        } else {
            // a capture changes what can repeat
            self.seen.clear();
            0
        };
        self.board = Some(b);
        self.seen.push(b);
        Some(s)
    }

    /// The game's moves as lines, one per move, space between.
    pub fn to_lines(&self) -> String {
        let v: Vec<String> = self.moves.iter().map(Move::to_line).collect();
        v.join(" ")
    }

    /// A game given back from its first player, rules and move list, each move checked; None if any isn't
    /// legal where it is played.
    pub fn replay(first: u8, rules: Rules, lines: &str) -> Option<Game> {
        Game::replay_from(Board::start(first), rules, lines)
    }

    /// The same from a position of the game (refused if it isn't one).
    pub fn replay_from(start: Board, rules: Rules, lines: &str) -> Option<Game> {
        if !start.whole() || start.houses.iter().any(|&h| h > SEEDS) {
            return None;
        }
        let mut g = Game::from(start, rules);
        for l in lines.split_whitespace() {
            let m = Move::from_line(l, &g.board(), &g.rules)?;
            g.play(m)?;
        }
        Some(g)
    }

    /// The winner of a game that is over (None while it is on, or for a draw).
    pub fn winner(&self) -> Option<u8> {
        match self.status() {
            Status::Over { seeds: [a, b], .. } if a != b => Some(u8::from(b > a)),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
