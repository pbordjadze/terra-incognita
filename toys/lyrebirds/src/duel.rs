//! The match around the contest, and who sings for each seat. No GPU here: `duel_tests.rs` plays whole
//! matches with bots (`cargo test -p lyrebirds`).
//!
//! Before the first touch the two birds sing alone, both grown birds. In a match, a seat a finger has
//! touched is that finger's until the match ends: the toy never takes it back mid-match, so a player who
//! lifts his thumb is silent and loses (a silent match is over in half a minute, and the birds sing alone
//! again once the next match begins with no finger in that half). A
//! seat no finger has touched in the match is sung by a young bird ([`Contest::bird`]), so one person alone
//! can beat the toy's side with care.

use crate::calls::{self, Mode};
use crate::song::{Contest, Sung};
use toy_kit::rounds::{Event, Match, Rules, Stage};

/// The most calls the winner sings back.
pub const ENCORE: usize = 12;

/// A call sung by a bird no finger plays.
#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub seat: usize,
    pub k: usize,
    pub sung: Sung,
}

#[derive(Clone, Debug)]
pub struct Duel {
    pub game: Match,
    pub contest: Contest,
    /// When a finger last touched each seat in this match (Some: the seat is someone's).
    pub played: [Option<f64>; 2],
    /// The birds alone: when they start their next song, and which of them won the last.
    pub rest_until: f64,
    pub alone_won: Option<usize>,
    pub variety: bool,
    seed: u64,
    /// Matches begun (the first singer of a match's first round alternates with it).
    matches: u32,
}

impl Default for Duel {
    fn default() -> Duel {
        Duel::new()
    }
}

/// How long the winner takes to sing `song` back, quickly (seconds).
pub fn sung_back(song: &[u8], mode: Mode) -> f64 {
    let n = song.len().min(ENCORE);
    let secs: f32 = song[song.len() - n..]
        .iter()
        .map(|&k| calls::call(mode, k as usize).seconds)
        .sum();
    0.35 + secs as f64 / 2.2
}

impl Duel {
    pub fn new() -> Duel {
        Duel::seeded(1)
    }

    /// A duel whose songs come from `seed`.
    pub fn seeded(seed: u64) -> Duel {
        Duel {
            game: Match::new(Rules {
                point_pause: 2.6,
                won_pause: 2.0,
                ..Rules::duel()
            }),
            contest: Contest::new(0, true, 1),
            played: [None; 2],
            rest_until: 0.0,
            alone_won: None,
            variety: true,
            seed,
            matches: 0,
        }
    }

    pub fn alone(&self) -> bool {
        matches!(self.game.stage(), Stage::Ready)
    }

    fn new_contest(&mut self, first: usize) {
        self.seed = self.seed.wrapping_add(1);
        self.contest = Contest::new(first, self.variety, self.seed);
    }

    /// A finger down in seat `s` at `t`, on card `card` (None: anywhere else in the half). The match takes
    /// it (to start, while counting in, while a result stands): None. Otherwise his bird sings that card.
    pub fn touch(&mut self, s: usize, t: f64, card: Option<usize>) -> Option<Sung> {
        let s = s.min(1);
        let fresh = matches!(self.game.stage(), Stage::Ready | Stage::Won { .. });
        if self.game.touch(t) {
            if fresh && !matches!(self.game.stage(), Stage::Ready | Stage::Won { .. }) {
                // a new match: only the seat that started it is someone's, until the other is touched
                self.played = [None; 2];
                self.matches = self.matches.wrapping_add(1);
            }
            self.played[s] = Some(t);
            return None;
        }
        self.played[s] = Some(t);
        card.map(|k| self.contest.sing(s, k))
    }

    /// The match's events since last asked. A round begun gets its contest.
    pub fn events(&mut self) -> Vec<Event> {
        let evs = self.game.take_events();
        for ev in &evs {
            if let Event::Started(r) = *ev {
                // (the first match's first round is the bottom's, as before any match)
                let m = self.matches.saturating_sub(1) as usize;
                let first = (r as usize + 1 + m) % 2;
                self.new_contest(first);
            }
        }
        evs
    }

    /// The round in play, or the two birds alone: the birds no finger plays sing (each call into `out`),
    /// and the clock runs. A round ended scores it; a song of the birds alone ended is given back (with its
    /// winner) so he can sing it back before they start again.
    pub fn play(
        &mut self,
        t: f64,
        dt: f64,
        mode: Mode,
        out: &mut Vec<Call>,
    ) -> Option<(usize, Contest)> {
        let alone = self.alone();
        if !(alone || self.game.playing()) || (alone && t < self.rest_until) {
            return None;
        }
        for s in 0..2 {
            if alone || self.played[s].is_none() {
                if let Some(k) = self.contest.bird(s, !alone) {
                    let sung = self.contest.sing(s, k);
                    if sung != Sung::Ignored {
                        out.push(Call { seat: s, k, sung });
                    }
                }
            }
        }
        self.contest.run(dt);
        let end = self.contest.end?;
        let winner = 1 - end.loser();
        if alone {
            self.alone_won = Some(winner);
            let done = self.contest.clone();
            // they begin again as soon as the winner has sung the song back: no silence between
            self.rest_until = t + (sung_back(done.song(), mode) + 0.1).clamp(1.2, 4.0);
            self.new_contest(winner);
            self.contest.eager();
            Some((winner, done))
        } else {
            self.game.point(toy_kit::rounds::Outcome::Seat(winner));
            None
        }
    }
}
