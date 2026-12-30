//! Who is on the ropes, and how they move. The four players' places (the front two of each line) are held
//! by friends while they're here and by the crew when they aren't: a friend who comes runs in from the
//! side and takes the rope from the crewman, who steps back up the beach; one who goes lets go, waves, and
//! walks off, and the crewman takes the rope again. Every phone sees the same, from the same news.
//!
//! The crew lean on the song's pull, all together (or each to his own time, with the song's rule off); a
//! player leans when they pull, and every pull leaves a mark where it was made (`Mark`).

use crate::game::{self, Phase, Pull, SEATS};
use crate::play::Ev;

/// How long a friend takes to run in and take the rope, and to let go, wave and walk off (s).
pub const ARRIVE: f64 = 1.8;
pub const LEAVE: f64 = 2.6;
/// How long a pull's mark shows (s).
pub const MARK: f64 = 0.7;
const MARKS: usize = 24;

#[derive(Clone, Copy, Debug, Default)]
pub struct Seat {
    /// a player holds the place now
    pub here: bool,
    /// when they came (toy clock, s), and when they went
    pub came: f64,
    pub went: Option<f64>,
    /// their last pull: when, and what it was worth
    pub pulled: f64,
    pub pull: Option<Pull>,
    /// their steps back up the beach (a pull is half a step)
    pub steps: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub seat: u8,
    pub t: f64,
    pub pull: Option<Pull>,
}

pub struct Crew {
    pub seats: [Seat; SEATS],
    pub marks: Vec<Mark>,
    /// my seat (seen last)
    pub me: u8,
    pub t: f64,
}

impl Default for Crew {
    fn default() -> Crew {
        let mut seats = [Seat {
            pulled: -10.0,
            came: -10.0,
            ..Seat::default()
        }; SEATS];
        seats[0].here = true;
        Crew {
            seats,
            marks: Vec::with_capacity(MARKS),
            me: 0,
            t: 0.0,
        }
    }
}

impl Crew {
    fn come(&mut self, s: u8, t: f64) {
        if let Some(seat) = self.seats.get_mut(usize::from(s)) {
            if !seat.here {
                seat.here = true;
                seat.came = t;
                seat.went = None;
            }
        }
    }

    fn go(&mut self, s: u8, t: f64) {
        if let Some(seat) = self.seats.get_mut(usize::from(s)) {
            if seat.here {
                seat.here = false;
                seat.went = Some(t);
            }
        }
    }

    /// The seats hauling now (from the play): whoever has come and gone without news is set right.
    pub fn follow(&mut self, me: u8, here: &[u8], t: f64) {
        self.t = t;
        if me != self.me {
            // my seat moved (a room joined, or left): I walk over to my new place
            let old = self.me;
            self.me = me;
            if !here.contains(&old) {
                self.go(old, t);
            }
        }
        for s in 0..SEATS as u8 {
            if here.contains(&s) {
                self.come(s, t);
            } else {
                self.go(s, t);
            }
        }
    }

    pub fn event(&mut self, e: &Ev, t: f64) {
        if *e == Ev::Joined {
            // a room taken: everyone in it comes onto the ropes from now, me too
            for s in &mut self.seats {
                s.here = false;
                s.went = None;
            }
        }
        if let Ev::Pull { seat, pull, .. } = *e {
            if let Some(s) = self.seats.get_mut(usize::from(seat)) {
                s.pulled = t;
                s.pull = pull;
                if pull != Some(Pull::Slack) {
                    s.steps += 0.5;
                }
            }
            if self.marks.len() >= MARKS {
                self.marks.remove(0);
            }
            self.marks.push(Mark { seat, t, pull });
        }
        let now = t;
        self.marks.retain(|m| now - m.t < MARK);
    }

    /// How present a player is in their place (0..1), and how far through arriving or leaving.
    pub fn presence(&self, s: usize) -> Presence {
        let seat = &self.seats[s];
        if seat.here {
            let k = ((self.t - seat.came) / ARRIVE).clamp(0.0, 1.0) as f32;
            Presence::Coming(k)
        } else if let Some(w) = seat.went {
            let k = ((self.t - w) / LEAVE).clamp(0.0, 1.0) as f32;
            if k >= 1.0 {
                Presence::Away
            } else {
                Presence::Going(k)
            }
        } else {
            Presence::Away
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Presence {
    /// arriving (1: on the rope)
    Coming(f32),
    /// leaving (1: gone)
    Going(f32),
    Away,
}

/// How far back a crewman of a line leans now, by the song's clock: on the pull, all together; with the
/// rule off, each at his own moment.
pub fn crew_lean(g: &game::Game, line: usize, i: usize) -> f32 {
    match g.ph {
        Phase::Haul => {
            let into = g.c - game::SET;
            let off = if g.rt {
                (game::hash(line as u32, i as u32, 5) - 0.5) as f64 * 0.12
            } else {
                let k = (into / game::BEAT).floor() as u32;
                (game::hash(g.n ^ k, i as u32 * 3 + 1, line as u32) - 0.5) as f64 * 1.6
            };
            let ph = (into - off).rem_euclid(game::BEAT);
            let d = (ph - game::PULL - 0.1) / 0.32;
            (0.25 + 0.75 * (-d * d).exp()) as f32
        }
        Phase::Set => 0.1,
        Phase::Beach => 0.6,
        Phase::Catch => 0.0,
    }
}

/// How far back a player leans, from their last pull.
pub fn player_lean(seat: &Seat, t: f64) -> f32 {
    let a = (t - seat.pulled).max(0.0);
    let k = (-a / 0.38).exp() as f32;
    match seat.pull {
        Some(Pull::Slack) => 0.2 - 0.3 * k,
        _ => 0.2 + 0.8 * k,
    }
}
