//! A whole game: the opening throw, the turns, the end, and the game as a list of moves, each a short line
//! of text ("o:35" for the opening throw, white's die then black's; "64:24/18,13/9*" for a turn: the dice,
//! then each checker's step, `bar` and `off` by name, `*` a hit; "52:-" when nothing could be played). A line
//! is checked against the game before it is taken, and a game is given back from its lines alone.

use super::turn::{apply, Turn};
use super::{other, Position, Rules, Step, BAR, CHECKERS, OFF};

/// Where a game is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Each side throws one die; the higher starts, playing both.
    Opening,
    /// `Game::side` is to throw.
    Roll,
    /// `Game::side` is playing its throw (`Game::turn`).
    Moving,
    /// Won: one point, or two for a mars (the loser bore off none).
    Over { winner: u8, points: u8 },
}

/// One move of the record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// The opening throw: white's die, black's.
    Opening([u8; 2]),
    /// A turn: the dice and each step, from and to in the mover's numbering.
    Turn { dice: [u8; 2], steps: Vec<(u8, u8)> },
}

fn point_text(p: u8) -> String {
    match p {
        BAR => "bar".into(),
        OFF => "off".into(),
        p => p.to_string(),
    }
}

fn point_parse(s: &str) -> Option<u8> {
    match s {
        "bar" => Some(BAR),
        "off" => Some(OFF),
        s => s.parse().ok().filter(|p| (1..=24).contains(p)),
    }
}

fn die_parse(c: char) -> Option<u8> {
    c.to_digit(10)
        .map(|d| d as u8)
        .filter(|d| (1..=6).contains(d))
}

impl Move {
    /// The move as one line of text.
    pub fn to_line(&self) -> String {
        match self {
            Move::Opening([w, b]) => format!("o:{w}{b}"),
            Move::Turn { dice, steps } => {
                let s: Vec<String> = steps
                    .iter()
                    .map(|&(f, t)| format!("{}/{}", point_text(f), point_text(t)))
                    .collect();
                let s = if s.is_empty() {
                    "-".into()
                } else {
                    s.join(",")
                };
                format!("{}{}:{s}", dice[0], dice[1])
            }
        }
    }

    /// A line read as a move, if it is well made (not yet checked against a game: `Move::from_line`).
    pub(crate) fn parse(line: &str) -> Option<Move> {
        let line = line.trim();
        if line.len() > 80 {
            return None;
        }
        let (head, body) = line.split_once(':')?;
        if head == "o" {
            let mut c = body.chars();
            let (w, b) = (die_parse(c.next()?)?, die_parse(c.next()?)?);
            return c.next().is_none().then_some(Move::Opening([w, b]));
        }
        let mut c = head.chars();
        let dice = [die_parse(c.next()?)?, die_parse(c.next()?)?];
        if c.next().is_some() {
            return None;
        }
        let mut steps = Vec::new();
        if body != "-" {
            for part in body.split(',') {
                let (f, t) = part.trim().trim_end_matches('*').split_once('/')?;
                steps.push((point_parse(f)?, point_parse(t)?));
                if steps.len() > 4 {
                    return None;
                }
            }
        }
        Some(Move::Turn { dice, steps })
    }

    /// A line read as the next move of `game`: None for a junk line or a move the game doesn't allow.
    pub fn from_line(line: &str, game: &Game) -> Option<Move> {
        let m = Move::parse(line)?;
        let mut g = game.clone();
        g.apply(&m).then_some(m)
    }
}

/// A game of nardi.
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub rules: Rules,
    pub pos: Position,
    pub phase: Phase,
    /// The side to throw or playing.
    pub side: u8,
    pub turn: Option<Turn>,
    /// Whether each side has played its first turn (long nardi's head rule).
    pub played: [bool; 2],
    pub moves: Vec<Move>,
}

impl Game {
    pub fn new(rules: Rules) -> Game {
        Game {
            rules,
            pos: Position::start(rules.variant),
            phase: Phase::Opening,
            side: 0,
            turn: None,
            played: [false; 2],
            moves: Vec::new(),
        }
    }

    /// The opening throw, white's die and black's: the higher starts with both (a tie throws again).
    pub fn opening(&mut self, w: u8, b: u8) -> bool {
        if self.phase != Phase::Opening || !(1..=6).contains(&w) || !(1..=6).contains(&b) {
            return false;
        }
        self.moves.push(Move::Opening([w, b]));
        if w != b {
            self.side = if w > b { 0 } else { 1 };
            self.begin([w, b]);
        }
        true
    }

    /// The side to move throws `dice`.
    pub fn roll(&mut self, dice: [u8; 2]) -> bool {
        if self.phase != Phase::Roll || !dice.iter().all(|d| (1..=6).contains(d)) {
            return false;
        }
        self.begin(dice);
        true
    }

    fn begin(&mut self, dice: [u8; 2]) {
        let first = !self.played[self.side as usize];
        self.turn = Some(Turn::new(&self.pos, &self.rules, self.side, dice, first));
        self.phase = Phase::Moving;
    }

    /// The steps that may be made now (none unless a turn is being played).
    pub fn legal(&self) -> Vec<Step> {
        match (&self.turn, self.phase) {
            (Some(t), Phase::Moving) => t.legal(&self.pos, &self.rules),
            _ => Vec::new(),
        }
    }

    /// Makes a step if it is legal now; the game ends at once when the last checker comes off.
    pub fn step(&mut self, s: Step) -> bool {
        if self.phase != Phase::Moving {
            return false;
        }
        let Some(t) = self.turn.as_mut() else {
            return false;
        };
        if !t.play(&mut self.pos, &self.rules, s) {
            return false;
        }
        if self.pos.off[self.side as usize] == CHECKERS {
            self.record_turn();
            let loser = other(self.side) as usize;
            let points = if self.pos.off[loser] == 0 { 2 } else { 1 };
            self.phase = Phase::Over {
                winner: self.side,
                points,
            };
            self.turn = None;
        }
        true
    }

    /// The step from `from` to `to` that is legal now, if one is (the die is the smallest that makes it).
    pub fn find(&self, from: u8, to: u8) -> Option<Step> {
        let mut l = self.legal();
        l.sort_by_key(|s| s.die);
        l.into_iter().find(|s| s.from == from && s.to == to)
    }

    /// Whether the turn being played may end now.
    pub fn may_end(&self) -> bool {
        match (&self.turn, self.phase) {
            (Some(t), Phase::Moving) => t.may_end(&self.pos, &self.rules),
            _ => false,
        }
    }

    /// Whether nothing more can be played in this turn.
    pub fn turn_done(&self) -> bool {
        match (&self.turn, self.phase) {
            (Some(t), Phase::Moving) => t.done(&self.pos, &self.rules),
            _ => false,
        }
    }

    fn record_turn(&mut self) {
        if let Some(t) = &self.turn {
            self.moves.push(Move::Turn {
                dice: t.dice,
                steps: t.steps.iter().map(|s| (s.from, s.to)).collect(),
            });
        }
    }

    /// Ends the turn, if it may end: the other side is to throw.
    pub fn end_turn(&mut self) -> bool {
        if !self.may_end() {
            return false;
        }
        self.record_turn();
        self.played[self.side as usize] = true;
        self.turn = None;
        self.side = other(self.side);
        self.phase = Phase::Roll;
        true
    }

    /// Plays a whole move (the opening throw, or a turn's throw and steps, ending it); false and the game
    /// as it was if the move isn't allowed.
    pub fn apply(&mut self, m: &Move) -> bool {
        let before = self.clone();
        let ok = match m {
            Move::Opening([w, b]) => self.opening(*w, *b),
            Move::Turn { dice, steps } => {
                // the opening's winner plays the opening throw: its line repeats those dice
                let opened = self.phase == Phase::Moving
                    && self
                        .turn
                        .as_ref()
                        .is_some_and(|t| t.steps.is_empty() && sorted(t.dice) == sorted(*dice));
                (opened || self.roll(*dice)) && self.play_steps(steps)
            }
        };
        if !ok {
            *self = before;
        }
        ok
    }

    /// Plays the steps (each with whichever die makes it, backtracking where a bearing off could take more
    /// than one) and ends the turn.
    fn play_steps(&mut self, steps: &[(u8, u8)]) -> bool {
        let Some(first) = steps.first() else {
            return self.end_turn();
        };
        let options: Vec<Step> = self
            .legal()
            .into_iter()
            .filter(|s| (s.from, s.to) == *first)
            .collect();
        for s in options {
            let mut g = self.clone();
            if g.step(s) {
                if matches!(g.phase, Phase::Over { .. }) {
                    if steps.len() == 1 {
                        *self = g;
                        return true;
                    }
                    continue;
                }
                if g.play_steps(&steps[1..]) {
                    *self = g;
                    return true;
                }
            }
        }
        false
    }

    /// The game as lines, one a move.
    pub fn to_lines(&self) -> Vec<String> {
        self.moves.iter().map(Move::to_line).collect()
    }

    /// A game given back from its lines under `rules`, every one checked: None if any is junk or illegal.
    /// The turn being played when the lines were taken is not in them: the game resumes at its throw.
    pub fn from_lines(rules: Rules, lines: &[String]) -> Option<Game> {
        let mut g = Game::new(rules);
        if lines.len() > 2000 {
            return None;
        }
        for l in lines {
            let m = Move::parse(l)?;
            if !g.apply(&m) {
                return None;
            }
        }
        // (an opening's winner whose turn was not yet played resumes at the opening's throw, as it began)
        Some(g)
    }

    /// The pips each side still has to go.
    pub fn pips(&self) -> [u32; 2] {
        [
            self.pos.pips(self.rules.variant, 0),
            self.pos.pips(self.rules.variant, 1),
        ]
    }

    /// The board after step `s` by the side to move (not made).
    pub fn after(&self, s: Step) -> Position {
        let mut p = self.pos;
        apply(&mut p, &self.rules, self.side, s);
        p
    }
}

fn sorted(d: [u8; 2]) -> [u8; 2] {
    [d[0].max(d[1]), d[0].min(d[1])]
}
