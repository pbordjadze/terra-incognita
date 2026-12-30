//! The four women as a band and the game round them: who plays which part, when each stroke falls, and, for
//! a woman a player has taken, whether the player's strokes fall on her pulses.
//!
//! Left alone the women play on and on (`Mode::Free`). A touch starts a match (`rounds::Match`, the whole
//! table together): the leader counts one bar in, then a piece of eight bars, every seat a finger has
//! touched played by that finger and every other seat by its woman. The piece is held when each player
//! struck enough of her woman's pulses and not too many others; three held in a row win, a piece that
//! falls apart ends the match. Each piece is faster than the last and its timing tighter.
//!
//! Every stroke the women play is planned a little ahead (`Planned`), with its time on the toy's clock, so
//! the sound can start it at its sample and the picture at its frame.

use crate::song::{self, Clock, Kind, Note, PART};
use toy_kit::rounds::{Event, Match, Outcome, Play, Rules, Stage};

/// How far ahead strokes are planned (s): more than a frame's jitter, less than the gap before the end of a
/// piece is judged.
pub const AHEAD: f64 = 0.08;
/// The pulse a piece's count-in bar starts on, its first scored pulse, and the finale's.
const FIRST: i64 = song::PULSES;
const FINALE: i64 = song::PULSES * 9;
/// The free band's tempo (quarter notes a minute).
const FREE_BPM: f64 = 100.0;

/// A piece's tempo, timing window (s either side of the pulse) and the share of a woman's pulses a player
/// must strike, by how many pieces the table has held in a row.
pub fn level(held: u32) -> (f64, f64, f64) {
    match held {
        0 => (100.0, 0.16, 0.5),
        1 => (112.0, 0.13, 0.55),
        _ => (124.0, 0.10, 0.6),
    }
}

/// Something the band will do at `t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    /// a woman's stroke; `finale` is the piece's last, thrown by all of them together; `dead`, a player's
    /// pulse let go: her hands come down late and flat, holding no air (the real mistake, heard)
    Stroke {
        seat: usize,
        kind: Kind,
        vel: f32,
        finale: bool,
        dead: bool,
    },
    /// a sung note: by the leader alone, or by the group; `secs` long
    Note { note: Note, group: bool, secs: f32 },
    /// the leader's count-in call (1 to 3)
    Call(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planned {
    pub t: f64,
    pub what: Plan,
}

/// One of a played woman's pulses in a piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub t: f64,
    pub state: BeatState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeatState {
    Waiting,
    Hit,
    Missed,
}

/// A piece being played.
#[derive(Clone, Debug)]
pub struct Piece {
    pub clock: Clock,
    pub window: f64,
    pub need: f64,
    /// each seat's pulses in the scored bars
    pub beats: [Vec<Beat>; 4],
    /// strokes a player made that fell on none of her pulses
    pub stray: [u32; 4],
    judged: bool,
}

impl Piece {
    fn new(clock: Clock, held: u32, interlock: bool) -> Piece {
        let (_, window, need) = level(held);
        let beats = std::array::from_fn(|s| {
            (FIRST..FINALE)
                .filter(|&n| song::strikes(s, n, interlock))
                .map(|n| Beat {
                    t: clock.at(n),
                    state: BeatState::Waiting,
                })
                .collect()
        });
        Piece {
            clock,
            window,
            need,
            beats,
            stray: [0; 4],
            judged: false,
        }
    }

    /// The share of seat `s`'s pulses struck, strays counting half a pulse against it.
    pub fn score(&self, s: usize) -> f64 {
        let b = &self.beats[s];
        let hit = b.iter().filter(|x| x.state == BeatState::Hit).count() as f64;
        hit / (b.len() as f64 + 0.5 * self.stray[s] as f64).max(1.0)
    }

    /// When the piece is judged: once its last scored pulse's window has closed, before the finale is due.
    fn judge_at(&self) -> f64 {
        let last = self.clock.at(FINALE - 1) + self.window + 0.005;
        last.min(self.clock.at(FINALE) - AHEAD - 0.01)
    }
}

#[derive(Clone, Debug)]
pub enum Mode {
    /// the women playing on their own, a pulse at `clock`
    Free(Clock),
    /// a piece of the match
    Piece(Piece),
    /// between pieces: they rest
    Rest,
}

/// How a player's stroke fell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fell {
    /// on one of her woman's pulses, `err` seconds off it (late positive)
    Hit { err: f64 },
    /// on none of them
    Stray,
    /// outside a piece's scored bars: just a stroke
    Free,
}

/// How long after a pulse's window closes its miss is still heard (s): later, after a pause, it passes silently.
const MISS_HEARD: f64 = 0.25;

pub struct Band {
    pub game: Match,
    pub mode: Mode,
    /// the seats a finger has taken in this match
    pub joined: [bool; 4],
    /// the rules (switches): each woman her own part; air under the hand
    pub interlock: bool,
    /// the next pulse not yet planned, of the mode's clock
    next: i64,
    /// what was planned since the last `take`
    planned: Vec<Planned>,
    /// the last outcome, for the picture: held or lost, and when
    pub last: Option<(bool, f64)>,
    now: f64,
}

impl Band {
    pub fn new() -> Band {
        Band {
            game: Match::new(Rules {
                players: 4,
                play: Play::Together,
                first_to: 3,
                countdown: 0.0,
                point_pause: 2.0,
                won_pause: 1.5,
            }),
            // opening mid-phrase, two bars in: already playing
            mode: Mode::Free(Clock::new(-4.8, FREE_BPM)),
            joined: [false; 4],
            interlock: true,
            next: 16,
            planned: Vec::with_capacity(64),
            last: None,
            now: 0.0,
        }
    }

    /// A finger came down in seat `s` at `t` (its own time). Starts a match from rest; takes the seat; says how
    /// the stroke fell.
    pub fn touch(&mut self, s: usize, t: f64) -> Fell {
        let s = s.min(3);
        let before = self.game.stage();
        self.game.touch(t);
        self.events(t);
        match before {
            Stage::Won { .. } if matches!(self.game.stage(), Stage::Won { .. }) => {
                return Fell::Free
            }
            _ => {}
        }
        let fresh = !self.joined[s];
        self.joined[s] = true;
        let Mode::Piece(p) = &mut self.mode else {
            return Fell::Free;
        };
        if t < p.clock.at(FIRST) - p.window || p.judged {
            return Fell::Free;
        }
        // a friend joining a piece under way is scored from now: the pulses already gone were her woman's
        if fresh {
            p.beats[s].retain(|b| b.t + p.window >= t);
        }
        let best = p.beats[s]
            .iter_mut()
            .filter(|b| b.state == BeatState::Waiting && (b.t - t).abs() <= p.window)
            .min_by(|a, b| (a.t - t).abs().total_cmp(&(b.t - t).abs()));
        match best {
            Some(b) => {
                b.state = BeatState::Hit;
                Fell::Hit { err: t - b.t }
            }
            None => {
                p.stray[s] = p.stray[s].saturating_add(1);
                Fell::Stray
            }
        }
    }

    /// The clock moves on to `t`: the match's, the piece's judging, and the strokes planned up to `t + AHEAD`.
    pub fn update(&mut self, t: f64) {
        if !t.is_finite() {
            return;
        }
        self.now = t;
        self.game.update(t);
        self.events(t);
        let joined = self.joined;
        if let Mode::Piece(p) = &mut self.mode {
            for (seat, beats) in p.beats.iter_mut().enumerate() {
                // a player's miss is heard as her woman's flat stroke: only a player's (the women play the other
                // seats), one an update, and only a miss just gone (after a pause the backlog passes in silence)
                let mut heard = !joined[seat];
                for b in beats.iter_mut() {
                    if b.state == BeatState::Waiting && b.t + p.window < t {
                        b.state = BeatState::Missed;
                        if heard || t - (b.t + p.window) > MISS_HEARD {
                            continue;
                        }
                        heard = true;
                        self.planned.push(Planned {
                            t,
                            what: Plan::Stroke {
                                seat,
                                kind: PART[seat],
                                vel: 0.5,
                                finale: false,
                                dead: true,
                            },
                        });
                    }
                }
            }
            if !p.judged && t >= p.judge_at() {
                p.judged = true;
                let held = (0..4)
                    .filter(|&s| self.joined[s])
                    .all(|s| p.score(s) >= p.need);
                self.last = Some((held, t));
                // the finale is thrown only for a held piece
                if held {
                    let at = p.clock.at(FINALE);
                    for seat in 0..4 {
                        self.planned.push(Planned {
                            t: at,
                            what: Plan::Stroke {
                                seat,
                                kind: Kind::Scoop,
                                vel: 1.0,
                                finale: true,
                                dead: false,
                            },
                        });
                    }
                }
                self.game.point(Outcome::Table { held });
                self.events(t);
            }
        }
        self.plan(t + AHEAD);
    }

    /// What the match said, turned into the band's modes.
    fn events(&mut self, t: f64) {
        for e in self.game.take_events() {
            match e {
                Event::Go => {
                    let (held, _) = self.game.held();
                    let (bpm, ..) = level(held);
                    // a breath before the count-in, so the first touch's own stroke rings alone
                    let clock = Clock::new(t + 0.35, bpm);
                    self.mode = Mode::Piece(Piece::new(clock, held, self.interlock));
                    self.next = 0;
                }
                Event::Point(_) => self.mode = Mode::Rest,
                Event::Won(_) => {
                    self.joined = [false; 4];
                    // they start again on their own a while after the end
                    self.mode = Mode::Free(Clock::new(t + 2.4, FREE_BPM));
                    self.next = 0;
                }
                _ => {}
            }
        }
    }

    /// Plans every pulse before `until`.
    fn plan(&mut self, until: f64) {
        let (clock, piece) = match &self.mode {
            Mode::Free(c) => (*c, false),
            Mode::Piece(p) => (p.clock, true),
            Mode::Rest => return,
        };
        // a clock jump: no backlog of strokes, start from now
        let now_pulse = clock.pulse_of(self.now);
        if self.next < now_pulse {
            self.next = now_pulse.max(self.next);
        }
        while clock.at(self.next) < until && self.planned.len() < 60 {
            let n = self.next;
            self.next += 1;
            if n < 0 || (piece && n >= FINALE) {
                continue;
            }
            let at = clock.at(n);
            let bar = n.div_euclid(song::PULSES);
            let pulse = n.rem_euclid(song::PULSES);
            if piece && bar == 0 {
                if let Some(k) = song::COUNT.iter().position(|&c| c == pulse) {
                    self.planned.push(Planned {
                        t: at,
                        what: Plan::Call(k as u32 + 1),
                    });
                }
            }
            let count_in = piece && bar == 0;
            self.plan_strokes(n, at, piece, count_in);
            if count_in {
                continue;
            }
            let phrase_bar = if piece { bar - 1 } else { bar };
            let (notes, group) = song::phrase(phrase_bar);
            for note in notes.iter().filter(|x| x.pulse == pulse) {
                self.planned.push(Planned {
                    t: at,
                    what: Plan::Note {
                        note: *note,
                        group,
                        secs: (note.len as f64 * clock.pulse) as f32,
                    },
                });
            }
        }
    }

    /// The women's strokes on pulse `n` (at `at`): every seat not a player's. The downbeat a little harder:
    /// the women lean on the one; under the count-in the others keep the water going full, so the pool
    /// never falls quiet.
    fn plan_strokes(&mut self, n: i64, at: f64, piece: bool, count_in: bool) {
        let pulse = n.rem_euclid(song::PULSES);
        for seat in 0..4 {
            if (piece && self.joined[seat]) || !song::strikes(seat, n, self.interlock) {
                continue;
            }
            let vel = match (count_in, pulse == 0) {
                (true, _) => 0.85,
                (false, true) => 1.0,
                (false, false) => 0.82,
            };
            self.planned.push(Planned {
                t: at,
                what: Plan::Stroke {
                    seat,
                    kind: PART[seat],
                    vel,
                    finale: false,
                    dead: false,
                },
            });
        }
    }

    /// What was planned since the last call.
    pub fn take(&mut self, into: &mut Vec<Planned>) {
        into.append(&mut self.planned);
    }

    /// The next time seat `s`'s woman strikes (or, for a played seat, ought to), after `t`.
    pub fn next_strike(&self, s: usize, t: f64) -> Option<f64> {
        match &self.mode {
            Mode::Rest => None,
            Mode::Piece(p) if self.joined[s] => p.beats[s]
                .iter()
                .find(|b| b.state == BeatState::Waiting && b.t > t - 0.02)
                .map(|b| b.t),
            Mode::Piece(p) => {
                let from = p.clock.pulse_of(t).max(-1) + 1;
                (from..FINALE)
                    .find(|&n| song::strikes(s, n, self.interlock))
                    .map(|n| p.clock.at(n))
            }
            Mode::Free(c) => {
                let from = c.pulse_of(t).max(-1) + 1;
                (from..from + song::PULSES)
                    .find(|&n| song::strikes(s, n, self.interlock))
                    .map(|n| c.at(n))
            }
        }
    }

    /// Whether a piece is being played and seat `s` is a player's.
    pub fn played(&self, s: usize) -> bool {
        matches!(self.mode, Mode::Piece(_)) && self.joined[s.min(3)]
    }

    pub fn piece(&self) -> Option<&Piece> {
        match &self.mode {
            Mode::Piece(p) => Some(p),
            _ => None,
        }
    }

    /// The pulse clock now playing, if any.
    pub fn clock(&self) -> Option<Clock> {
        match &self.mode {
            Mode::Free(c) => Some(*c),
            Mode::Piece(p) => Some(p.clock),
            Mode::Rest => None,
        }
    }

    /// The match as a save: at rest (a piece under way is not kept: the table starts it again), the best run
    /// kept.
    pub fn save(&self) -> String {
        let mut m = self.game.clone();
        if !matches!(m.stage(), Stage::Ready) {
            m.restart();
        }
        m.save()
    }

    /// The match given back (a piece under way is not: the table starts it again).
    pub fn restore(&mut self, saved: &str) {
        if let Some(mut m) = Match::restored(saved) {
            if !matches!(m.stage(), Stage::Ready) {
                m.restart();
            }
            self.game = m;
        }
    }
}

impl Default for Band {
    fn default() -> Band {
        Band::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(
        b: &mut Band,
        from: f64,
        to: f64,
        taps: &mut dyn FnMut(f64) -> Vec<usize>,
    ) -> Vec<Planned> {
        let mut out = Vec::new();
        let mut t = from;
        while t < to {
            for s in taps(t) {
                b.touch(s, t);
            }
            b.update(t);
            b.take(&mut out);
            t += 1.0 / 60.0;
        }
        out
    }

    #[test]
    fn alone_it_plays_every_part() {
        let mut b = Band::new();
        let out = run(&mut b, 0.0, 5.0, &mut |_| vec![]);
        for s in 0..4 {
            assert!(out
                .iter()
                .any(|p| matches!(p.what, Plan::Stroke { seat, .. } if seat == s)));
        }
        assert_eq!(b.game.stage(), Stage::Ready);
    }

    #[test]
    fn a_player_on_her_pulses_holds_the_piece_and_one_doing_nothing_loses_it() {
        // a perfect player in seat 0: tap on each of her beats
        let mut b = Band::new();
        b.touch(0, 1.0);
        let beats: Vec<f64> = b.piece().unwrap().beats[0].iter().map(|x| x.t).collect();
        let mut i = 0;
        run(&mut b, 1.0, 40.0, &mut |t| {
            if i < beats.len() && t >= beats[i] {
                i += 1;
                vec![0]
            } else {
                vec![]
            }
        });
        assert!(b.game.held().1 >= 1, "held {:?}", b.game.held());
        // an idle one: touches once to start and never again
        let mut b = Band::new();
        b.touch(0, 1.0);
        run(&mut b, 1.0, 40.0, &mut |_| vec![]);
        assert_eq!(b.game.held().1, 0);
        assert!(matches!(b.game.stage(), Stage::Won { .. } | Stage::Ready));
    }

    fn dead(out: &[Planned], s: usize) -> usize {
        out.iter()
            .filter(|p| matches!(p.what, Plan::Stroke { seat, dead: true, .. } if seat == s))
            .count()
    }

    #[test]
    fn only_a_players_misses_sound_and_a_pause_does_not_burst() {
        let mut b = Band::new();
        b.touch(0, 1.0);
        let mut out = run(&mut b, 1.0, 8.0, &mut |_| vec![]);
        // the women's seats are played, never missed aloud
        for s in 1..4 {
            assert_eq!(dead(&out, s), 0, "seat {s}");
        }
        assert!(dead(&out, 0) > 0);
        // ten seconds away: the piece's remaining pulses pass without a burst of strokes
        out.clear();
        b.update(18.0);
        b.take(&mut out);
        assert!(dead(&out, 0) <= 1, "{} dead strokes at once", dead(&out, 0));
    }

    #[test]
    fn a_friend_joining_late_and_playing_well_keeps_the_piece() {
        let mut b = Band::new();
        b.touch(0, 1.0);
        let piece = b.piece().unwrap();
        let mine: Vec<f64> = piece.beats[0].iter().map(|x| x.t).collect();
        // the friend comes in three quarters of the way through
        let late = mine[0] + 0.75 * (mine[mine.len() - 1] - mine[0]);
        let theirs: Vec<f64> = piece.beats[2]
            .iter()
            .map(|x| x.t)
            .filter(|&t| t > late)
            .collect();
        let (mut i, mut j) = (0, 0);
        run(&mut b, 1.0, 40.0, &mut |t| {
            let mut v = vec![];
            if i < mine.len() && t >= mine[i] {
                i += 1;
                v.push(0);
            }
            if j < theirs.len() && t >= theirs[j] {
                j += 1;
                v.push(2);
            }
            v
        });
        assert!(b.game.held().1 >= 1, "held {:?}", b.game.held());
    }

    #[test]
    fn mashing_loses() {
        let mut b = Band::new();
        b.touch(1, 1.0);
        let mut last = 1.0;
        run(&mut b, 1.0, 30.0, &mut |t| {
            if t - last >= 0.125 {
                last = t;
                vec![1]
            } else {
                vec![]
            }
        });
        assert_eq!(b.game.held().1, 0);
    }
}
