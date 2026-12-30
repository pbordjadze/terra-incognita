//! The game of go as the Nihon Ki-in and Kansai Ki-in's Japanese Rules of Go (1989) play it, with the
//! Nihon Ki-in's komi of 6.5 (2003): the board and its captures (`board.rs`), the moves as lines of text
//! ("D4", "pass") for play by link, the game kept as its list of moves so it restores from them, and the
//! end: two passes stop it, the dead stones are agreed, and territory is counted (`score.rs`). Pure: no
//! drawing, no clock.

pub mod board;
pub mod score;
#[cfg(test)]
mod tests;

pub use board::{Board, Illegal, Rules};

/// The columns' letters (there is no I, as on every go board since the West's first books).
pub const COLUMNS: &[u8] = b"ABCDEFGHJKLMNOPQRST";

/// White's komi, the Nihon Ki-in's since 2003.
pub const KOMI: f32 = 6.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Color {
    Black,
    White,
}

impl Color {
    pub fn other(self) -> Color {
        match self {
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }
    /// 0 for Black, 1 for White.
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn cell(self) -> u8 {
        match self {
            Color::Black => board::BLACK,
            Color::White => board::WHITE,
        }
    }
    pub fn of_cell(c: u8) -> Option<Color> {
        match c {
            board::BLACK => Some(Color::Black),
            board::WHITE => Some(Color::White),
            _ => None,
        }
    }
}

/// A move: a stone at a column and row (from 0, the row from Black's edge), or a pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Move {
    Play(u8, u8),
    Pass,
}

impl Move {
    /// The move as a line of text: "D4" (column letter without I, row from 1 at Black's edge), or "pass".
    pub fn to_line(&self) -> String {
        match *self {
            Move::Pass => "pass".into(),
            Move::Play(x, y) => {
                let c = COLUMNS.get(x as usize).copied().unwrap_or(b'?') as char;
                format!("{c}{}", y as u32 + 1)
            }
        }
    }

    /// A line read back as a move, if it is one on a board of `size` lines (not yet checked as legal).
    pub fn parse(line: &str, size: usize) -> Option<Move> {
        let s = line.trim();
        if s.eq_ignore_ascii_case("pass") {
            return Some(Move::Pass);
        }
        let mut chars = s.chars();
        let c = chars.next()?.to_ascii_uppercase();
        let x = COLUMNS.iter().position(|&l| l as char == c)?;
        let rest = chars.as_str();
        if rest.is_empty() || rest.len() > 2 || !rest.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let y: usize = rest.parse().ok()?;
        (x < size && (1..=size).contains(&y)).then(|| Move::Play(x as u8, (y - 1) as u8))
    }
}

/// What a move did, for the picture and the sound.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Played {
    /// The points whose stones were taken off.
    pub taken: Vec<u16>,
    /// The taken stones were the mover's own (a suicide, the rule switched off).
    pub own: bool,
}

/// Where a game is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Playing,
    /// Two passes stopped it: the dead stones are being agreed (article 9).
    Stopped,
}

/// A game: its board, its moves, its rules.
#[derive(Clone, Debug)]
pub struct Game {
    pub board: Board,
    pub moves: Vec<Move>,
    pub rules: Rules,
    /// The rules in force from each move on: (the number of moves played when they took effect, the
    /// rules), the first at 0, so the moves replay under the rules each was played by.
    pub ruled: Vec<(usize, Rules)>,
    size: usize,
}

/// The most moves a game keeps: past this every move is a pass (a cycle of kos played forever, with the
/// ko rule off, must still end).
pub const MOST_MOVES: usize = 1200;

impl Game {
    pub fn new(size: usize, rules: Rules) -> Game {
        let board = Board::new(size, rules);
        Game {
            size: board.size(),
            board,
            moves: Vec::new(),
            rules,
            ruled: vec![(0, rules)],
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn to_play(&self) -> Color {
        self.board.to_play
    }

    pub fn phase(&self) -> Phase {
        if self.board.passes >= 2 {
            Phase::Stopped
        } else {
            Phase::Playing
        }
    }

    pub fn point(&self, m: Move) -> Option<u16> {
        match m {
            Move::Play(x, y) if (x as usize) < self.size && (y as usize) < self.size => {
                Some(self.board.at(x as usize, y as usize))
            }
            _ => None,
        }
    }

    pub fn move_at(&self, p: u16) -> Move {
        let (x, y) = self.board.xy(p);
        Move::Play(x as u8, y as u8)
    }

    /// Whether `m` may be played now.
    pub fn legal(&self, m: Move) -> Result<(), Illegal> {
        match m {
            Move::Pass => Ok(()),
            Move::Play(..) => {
                let p = self.point(m).ok_or(Illegal::Occupied)?;
                if self.moves.len() >= MOST_MOVES {
                    return Err(Illegal::Occupied);
                }
                self.board.legal(p, self.board.to_play)
            }
        }
    }

    /// Plays `m` if legal; a move after the game stopped resumes it (article 9.3): a stone is the
    /// player to move resuming at the other's request, and a pass is the player to move asking to resume,
    /// giving the other the first move; either way the passes before it no longer count.
    pub fn play(&mut self, m: Move) -> Result<Played, Illegal> {
        self.legal(m)?;
        let mut out = Played::default();
        match m {
            Move::Pass => {
                let stopped = self.phase() == Phase::Stopped;
                self.board.pass();
                if stopped {
                    self.board.passes = 0;
                }
            }
            Move::Play(..) => {
                let p = self.point(m).ok_or(Illegal::Occupied)?;
                let c = self.board.to_play;
                let taken = &mut out.taken;
                self.board.play_with(p, c, &mut |s| taken.push(s));
                out.own = self.board.get(p) == board::EMPTY;
            }
        }
        self.moves.push(m);
        Ok(out)
    }

    /// A line from the other phone, checked against this position: a junk or illegal one is refused.
    pub fn from_line(&self, line: &str) -> Option<Move> {
        let m = Move::parse(line, self.size)?;
        self.legal(m).ok().map(|_| m)
    }

    /// The game again from its moves (every one checked); None if any is illegal.
    pub fn replay(size: usize, rules: Rules, moves: &[Move]) -> Option<Game> {
        let mut g = Game::new(size, rules);
        for &m in moves {
            g.play(m).ok()?;
        }
        Some(g)
    }

    /// The moves as one line of text ("D4 E5 pass").
    pub fn line(&self) -> String {
        self.moves
            .iter()
            .map(Move::to_line)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A game read back from `line` (its moves separated by spaces), each move under the rules `ruled`
    /// says were in force (as `Game::ruled`; empty for `rules` throughout). None if any move is illegal
    /// under its rules, or `ruled` isn't in order within the moves.
    pub fn from_moves_line(
        size: usize,
        rules: Rules,
        ruled: &[(usize, Rules)],
        line: &str,
    ) -> Option<Game> {
        let first = ruled.first().map_or(rules, |r| r.1);
        if ruled.first().is_some_and(|r| r.0 != 0) || ruled.windows(2).any(|w| w[0].0 >= w[1].0) {
            return None;
        }
        let mut g = Game::new(size, first);
        let mut next = ruled.iter().skip(1).peekable();
        for w in line.split_whitespace() {
            while let Some(&&(at, r)) = next.peek() {
                if at > g.moves.len() {
                    break;
                }
                g.set_rules(r);
                next.next();
            }
            let m = g.from_line(w)?;
            g.play(m).ok()?;
        }
        if let Some(&(at, r)) = next.next() {
            if at != g.moves.len() || next.next().is_some() {
                return None;
            }
            g.set_rules(r);
        }
        Some(g)
    }

    /// Turns a rule on or off from now on (the moves already played stand, and replay under the rules
    /// they were played by).
    pub fn set_rules(&mut self, rules: Rules) {
        self.rules = rules;
        self.board.rules = rules;
        let at = self.moves.len();
        if self.ruled.last().is_some_and(|r| r.0 == at) {
            self.ruled.pop();
        }
        if self.ruled.last().is_none_or(|r| r.1 != rules) {
            self.ruled.push((at, rules));
        }
    }
}
