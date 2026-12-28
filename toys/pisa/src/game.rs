//! A round: the masons lay storey after storey on the tower (`tower.rs`), stopping for the century's
//! pause after the third; the player bends each storey as it is laid and draws soil from under the
//! ground, until the ground gives way and it falls. Then the curtain comes down, the round's tower is
//! kept as a mark in the player's colour, and it opens on bare ground for the next player.
//!
//! Left alone, the masons lay each storey plumb, as the builders did from 1272, and the tower plays
//! itself; a round no one touched leaves no mark.

use crate::tower::{Event, Kind, Tower, BEND_MAX, MAX_STOREYS, PAUSE_AFTER, REAL};

/// Seconds a storey takes to come down and be set: quick for the first, slower as it climbs.
pub fn lay_s(n: usize) -> f32 {
    if n < 4 {
        2.0
    } else {
        3.0
    }
}
/// The part of a storey's laying spent coming down on its rope (the rest it sits, mortared, still
/// bending to the hand).
pub const DROP: f32 = 0.7;
/// The century's pause, seconds.
pub const PAUSE_S: f32 = 2.8;
/// The curtain closing and opening, seconds each.
pub const CURTAIN_S: f32 = 0.9;
/// The curtain call: how long the curtain stays down with the round's tower taking its bow on it (a
/// round no one played has none).
pub const CALL_S: f32 = 2.6;
/// Players' marks kept (each a colour).
pub const PLAYERS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Lay { t: f32 },
    Pause { t: f32 },
    Fall { t: f32 },
    Curtain { t: f32 },
}

/// What the round did, for the sound and the haptics (beside the tower's own `Event`s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happened {
    /// A storey was set: its kind and how many stand now.
    Set {
        kind: Kind,
        n: usize,
    },
    /// The mason's mallet on the storey being set.
    Tap,
    Paused,
    Resumed,
    Curtain {
        closing: bool,
    },
    /// The curtain call: the round's tower takes its bow, its `n` storeys rung.
    Bow {
        n: usize,
    },
    Ground(Event),
}

/// A round's tower kept as a mark: its storeys' kinds and bends, the lean it had as it gave way, and
/// its player's colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub storeys: Vec<(Kind, f32)>,
    pub lean: f32,
    pub colour: u8,
}

pub struct Game {
    pub tower: Tower,
    pub phase: Phase,
    /// The bend the storey coming down is given now (radians from the top's axis), eased toward the hand.
    pub bend: f32,
    /// The hand: -1 lay it leaning north as far as it goes, 1 south, 0 plumb; None for the masons' own
    /// (plumb).
    pub hand: Option<f32>,
    /// Someone has played this round.
    pub played: bool,
    pub marks: Vec<Mark>,
    /// This round's colour.
    pub colour: u8,
    /// Seconds into this round, and rounds begun.
    pub t: f32,
    pub round: u32,
    /// The days the sky has turned (it turns fast through the century's pause).
    pub days: f32,
    pub happened: Vec<Happened>,
    tapped: u32,
    /// This curtain has a call: the round just played left its mark.
    pub called: bool,
}

impl Game {
    pub fn new(seed: u32) -> Game {
        let mut g = Game {
            tower: Tower::new(seed),
            phase: Phase::Lay { t: 0.0 },
            bend: 0.0,
            hand: None,
            played: false,
            marks: Vec::with_capacity(PLAYERS + 1),
            colour: 0,
            t: 0.0,
            round: 0,
            days: 0.3,
            happened: Vec::with_capacity(32),
            tapped: 0,
            called: false,
        };
        g.open();
        g
    }

    /// The first round opens with building well under way: four storeys up, past the century's pause,
    /// the fifth coming down, the lean begun.
    fn open(&mut self) {
        for k in 0..4 {
            let plumb = if k < PAUSE_AFTER {
                0.0
            } else {
                -self.tower.top_angle()
            };
            self.tower.lay(plumb);
            for _ in 0..120 {
                self.tower.step(1.0 / 60.0, false);
            }
            if k + 1 == PAUSE_AFTER {
                for _ in 0..(PAUSE_S * 60.0) as usize {
                    self.tower.step(1.0 / 60.0, true);
                }
            }
        }
        self.tower.events.clear();
        self.phase = Phase::Lay { t: 0.9 };
        self.bend = -self.tower.top_angle();
    }

    /// The bend the storey coming down is aimed at: the hand holds it at an angle to the true vertical
    /// (level in the hand, laid plumb, as the masons lay it left alone), as far as one storey can be bent.
    fn aim(&self) -> f32 {
        let lean = self.hand.map_or(0.0, |h| h.clamp(-1.0, 1.0) * BEND_MAX);
        (lean - self.tower.top_angle()).clamp(-BEND_MAX, BEND_MAX)
    }

    /// Whether a storey is coming down now, and how far through its laying (0 to 1).
    pub fn laying(&self) -> Option<f32> {
        match self.phase {
            Phase::Lay { t } => Some(t / lay_s(self.tower.storeys.len())),
            _ => None,
        }
    }

    /// The curtain's closing (0 open, 1 closed).
    pub fn curtain(&self) -> f32 {
        match self.phase {
            Phase::Curtain { t } if t < CURTAIN_S => smooth(t / CURTAIN_S),
            Phase::Curtain { t } if t < CURTAIN_S + self.hold() => 1.0,
            Phase::Curtain { t } => smooth(2.0 - (t - self.hold()) / CURTAIN_S),
            _ => 0.0,
        }
    }

    /// How long the curtain stays down: the curtain call's, or a breath.
    fn hold(&self) -> f32 {
        if self.called {
            CALL_S
        } else {
            0.2
        }
    }

    /// The curtain call, while it lasts: the round's mark and how far through (0 to 1).
    pub fn call(&self) -> Option<(&Mark, f32)> {
        match self.phase {
            Phase::Curtain { t } if self.called && t >= CURTAIN_S * 0.6 => {
                // over before the curtain begins to open
                let u = (t - CURTAIN_S * 0.6) / (CALL_S + CURTAIN_S * 0.4 + 0.1);
                self.marks.last().filter(|_| u < 1.0).map(|m| (m, u))
            }
            _ => None,
        }
    }

    /// A touch on the stage: someone is playing; once the tower is down, it brings the curtain down at
    /// once for the next player.
    pub fn touched(&mut self) {
        self.played = true;
        if let Phase::Fall { t } = self.phase {
            if t > 1.0 {
                self.phase = Phase::Fall { t: 99.0 };
            }
        }
    }

    /// A drill under one side, if the tower stands.
    pub fn drill(&mut self, side: f32) -> bool {
        self.played = true;
        matches!(self.phase, Phase::Lay { .. } | Phase::Pause { .. }) && self.tower.drill(side)
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        let k = 1.0 - (-dt / 0.25).exp();
        self.bend += (self.aim() - self.bend) * k;
        let paused = matches!(self.phase, Phase::Pause { .. });
        // two days and nights through the century's pause, so the sky comes back to the same hour (no faster:
        // the whole sky darkening and lightening more often reads as flashing)
        self.days += dt * if paused { 2.0 / PAUSE_S } else { 0.006 };
        self.phase = match self.phase {
            Phase::Lay { t } => self.lay(t + dt),
            Phase::Pause { t } if t + dt >= PAUSE_S => {
                self.happened.push(Happened::Resumed);
                Phase::Lay { t: 0.0 }
            }
            Phase::Pause { t } => Phase::Pause { t: t + dt },
            Phase::Fall { t } => self.falling(t + dt),
            Phase::Curtain { t } => self.drawing(t, t + dt),
        };
        self.tower.step(dt, paused);
        for e in self.tower.events.drain(..) {
            self.happened.push(Happened::Ground(e));
        }
        if self.tower.fall.is_some()
            && matches!(self.phase, Phase::Lay { .. } | Phase::Pause { .. })
        {
            self.phase = Phase::Fall { t: 0.0 };
        }
        self.happened.truncate(64);
    }

    fn lay(&mut self, t: f32) -> Phase {
        let n = self.tower.storeys.len();
        if n >= MAX_STOREYS {
            return Phase::Lay { t: t.min(1.0) };
        }
        let len = lay_s(n);
        // the mallet: three taps as it is set in its mortar
        let p = t / len;
        let taps = ((p - DROP) / (1.0 - DROP) * 3.0).floor().clamp(0.0, 3.0) as u32;
        if p > DROP && taps > self.tapped {
            self.happened.push(Happened::Tap);
            self.tapped = taps;
        }
        if t < len {
            return Phase::Lay { t };
        }
        self.tapped = 0;
        let kind = self.tower.next_kind();
        self.tower.lay(self.bend);
        // the next storey starts from the top's axis, until the hand or the masons bend it
        self.bend = 0.0;
        let n = self.tower.storeys.len();
        self.happened.push(Happened::Set { kind, n });
        if n == PAUSE_AFTER {
            self.happened.push(Happened::Paused);
            return Phase::Pause { t: 0.0 };
        }
        Phase::Lay { t: 0.0 }
    }

    fn falling(&mut self, t: f32) -> Phase {
        let rested = self.tower.fallen() && t > 2.4;
        if !(rested || t > 7.0) {
            return Phase::Fall { t };
        }
        self.called = self.played;
        if self.played {
            self.keep();
        }
        self.happened.push(Happened::Curtain { closing: true });
        Phase::Curtain { t: 0.0 }
    }

    /// The round's tower kept as a mark in this player's colour; the oldest of five goes.
    fn keep(&mut self) {
        let storeys = self
            .tower
            .storeys
            .iter()
            .map(|s| (s.kind, s.bend))
            .collect();
        let lean = self.tower.lean.clamp(-0.2, 0.2);
        self.marks.push(Mark {
            storeys,
            lean,
            colour: self.colour,
        });
        if self.marks.len() > PLAYERS {
            self.marks.remove(0);
        }
        self.colour = (self.colour + 1) % PLAYERS as u8;
    }

    fn drawing(&mut self, was: f32, t: f32) -> Phase {
        let hold = self.hold();
        if self.called && was < CURTAIN_S && t >= CURTAIN_S {
            let n = self.marks.last().map_or(0, |m| m.storeys.len());
            self.happened.push(Happened::Bow { n });
        }
        if was < CURTAIN_S + hold && t >= CURTAIN_S + hold {
            // behind the curtain: bare ground for the next round
            let seed = 0x9157_0000 ^ self.round.wrapping_mul(2_654_435_761);
            self.tower.clear(seed | 1);
            self.round += 1;
            self.played = false;
            self.bend = 0.0;
            self.t = 0.0;
            self.tapped = 0;
            self.happened.push(Happened::Curtain { closing: false });
        }
        if t >= 2.0 * CURTAIN_S + hold {
            self.called = false;
            return Phase::Lay { t: 0.0 };
        }
        Phase::Curtain { t }
    }

    /// The marks and whose turn it is, as text (`Toy::save`).
    pub fn save(&self) -> String {
        let mut s = format!("pisa1;{}", self.colour);
        for m in &self.marks {
            s.push_str(&format!(";{},{:.4}", m.colour, m.lean));
            for (k, b) in &m.storeys {
                let c = match k {
                    Kind::Ground => 'g',
                    Kind::Loggia => 'l',
                    Kind::Chamber => 'c',
                };
                s.push_str(&format!(",{c}{b:.4}"));
            }
        }
        s
    }

    /// Takes back what `save` wrote; anything it can't read is left as it was.
    pub fn restore(&mut self, saved: &str) {
        let mut parts = saved.split(';');
        if parts.next() != Some("pisa1") {
            return;
        }
        let Some(colour) = parts.next().and_then(|c| c.parse::<u8>().ok()) else {
            return;
        };
        let mut marks = Vec::with_capacity(PLAYERS + 1);
        for p in parts.take(PLAYERS) {
            if let Some(m) = mark(p) {
                marks.push(m);
            }
        }
        self.colour = colour % PLAYERS as u8;
        self.marks = marks;
    }
}

fn mark(p: &str) -> Option<Mark> {
    let mut f = p.split(',');
    let colour = f.next()?.parse::<u8>().ok()? % PLAYERS as u8;
    let lean = f.next()?.parse::<f32>().ok()?;
    if !lean.is_finite() {
        return None;
    }
    let mut storeys = Vec::with_capacity(MAX_STOREYS);
    for s in f.take(MAX_STOREYS) {
        let kind = match s.get(..1)? {
            "g" => Kind::Ground,
            "l" => Kind::Loggia,
            "c" => Kind::Chamber,
            _ => return None,
        };
        let b = s.get(1..)?.parse::<f32>().ok()?;
        if !b.is_finite() {
            return None;
        }
        storeys.push((kind, b.clamp(-BEND_MAX, BEND_MAX)));
    }
    Some(Mark {
        storeys,
        lean: lean.clamp(-0.2, 0.2),
        colour,
    })
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How many of a mark's storeys the real tower had (for drawing the line at the real height).
pub fn real_of(m: &Mark) -> usize {
    m.storeys.len().min(REAL)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            g.step(1.0 / 60.0);
        }
    }

    #[test]
    fn left_alone_it_builds_falls_and_opens_again_without_a_mark() {
        let mut g = Game::new(3);
        assert_eq!(g.tower.storeys.len(), 4);
        let mut most = 0;
        let mut fell = false;
        for _ in 0..60 * 90 {
            g.step(1.0 / 60.0);
            most = most.max(g.tower.storeys.len());
            fell |= matches!(g.phase, Phase::Fall { .. });
            if fell && matches!(g.phase, Phase::Lay { .. }) {
                break;
            }
        }
        assert!(fell && most > REAL, "{most}");
        assert!(g.marks.is_empty());
        assert_eq!(g.tower.storeys.len(), 0);
    }

    #[test]
    fn a_played_round_leaves_its_mark_and_passes_the_colour_on() {
        let mut g = Game::new(3);
        g.touched();
        g.hand = Some(0.0);
        run(&mut g, 70.0);
        assert_eq!(g.marks.len(), 1, "{:?}", g.phase);
        assert_eq!(g.marks[0].colour, 0);
        assert_eq!(g.colour, 1);
    }

    #[test]
    fn a_round_takes_under_a_minute() {
        let mut g = Game::new(5);
        run(&mut g, 2.0);
        // past the opening, from bare ground: the masons alone
        g.tower.give_way();
        while !matches!(g.phase, Phase::Curtain { .. }) {
            g.step(1.0 / 60.0);
        }
        while matches!(g.phase, Phase::Curtain { .. }) {
            g.step(1.0 / 60.0);
        }
        assert_eq!(g.tower.storeys.len(), 0);
        let mut secs = 0.0;
        while !matches!(g.phase, Phase::Fall { .. }) && secs < 120.0 {
            g.step(1.0 / 60.0);
            secs += 1.0 / 60.0;
        }
        assert!(secs < 55.0, "{secs}");
    }

    #[test]
    fn marks_come_back_and_garbage_is_ignored() {
        let mut g = Game::new(3);
        g.marks.push(Mark {
            storeys: vec![(Kind::Ground, 0.0), (Kind::Loggia, -0.05)],
            lean: 0.07,
            colour: 2,
        });
        g.colour = 3;
        let s = g.save();
        let mut h = Game::new(3);
        h.restore(&s);
        assert_eq!(h.colour, 3);
        assert_eq!(h.marks.len(), 1);
        assert!((h.marks[0].storeys[1].1 + 0.05).abs() < 1e-3);
        for junk in [
            "",
            "pisa1",
            "pisa1;x",
            "pisa1;1;2,NaN,g0",
            "pisa1;9;1,0.1,q1",
            "\u{0}",
        ] {
            let mut k = Game::new(3);
            k.restore(junk);
            assert!(k.marks.len() <= PLAYERS);
        }
    }
}
