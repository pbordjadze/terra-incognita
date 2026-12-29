//! A round: the masons lay storey after storey on the tower (`tower.rs`), stopping for the century's
//! pause after the third, up to the bell chamber (1372); then the centuries pass, the clay creeping
//! under the soft south side, to 2001. The player bends each storey back as it is laid and draws soil
//! from under the high side. A tower that stands to the end takes its bow whole, its storeys counted;
//! one whose ground gave way bows as the heap it fell to. Then the curtain comes down, the round's tower
//! is kept as a mark in the player's colour (standing, or a heap), and it opens on bare ground for the
//! next player.
//!
//! Left alone, the masons lay each storey square on the one under it, as they did before 1272, so the
//! lean carries up the tower and it falls before the bell chamber: the tower plays itself, and a round
//! no one touched leaves no mark.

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
/// The centuries from the bell chamber (1372) to the tower's saving (2001), seconds.
pub const AGES_S: f32 = 6.5;
/// The dawn at the centuries' end (the tower saved), seconds before it.
pub const DAWN_S: f32 = 2.0;
/// The clay's creep under the south side through them (radians a second): left to itself, a tower
/// finished leaning a few degrees is carried past where the ground gives; a few drills under the north
/// side hold it, as they did in 1999.
pub const CREEP: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Lay {
        t: f32,
    },
    Pause {
        t: f32,
    },
    /// The centuries after the bell chamber, the tower finished, its ground creeping.
    Ages {
        t: f32,
    },
    Fall {
        t: f32,
    },
    Curtain {
        t: f32,
    },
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
    /// The curtain call: the round's tower takes its bow, its `n` storeys rung if it stood; a heap's
    /// stones knock instead.
    Bow {
        n: usize,
        stood: bool,
    },
    /// The centuries begin (the bell chamber is on), and end with the tower standing.
    Ages,
    Stood,
    Ground(Event),
}

/// A round's tower kept as a mark: its storeys' kinds and bends, the lean it had at the end, and its
/// player's colour; if its ground gave way, the heap it fell to (each storey's middle, metres from the
/// tower's foot on the lawn, and its angle).
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub storeys: Vec<(Kind, f32)>,
    pub lean: f32,
    pub colour: u8,
    pub heap: Option<Vec<Rubble>>,
}

/// One storey of a heap: its middle (metres from the tower's foot, on the lawn) and its angle.
pub type Rubble = ([f32; 2], f32);

impl Mark {
    /// The storeys standing at the end (none in a heap).
    pub fn standing(&self) -> usize {
        if self.heap.is_some() {
            0
        } else {
            self.storeys.len()
        }
    }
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
    /// How dark the sky is (0 day, 1 night): it dims through the century's pause and falls to one
    /// slow night through the centuries, eased, never flickering.
    pub night: f32,
    /// How far the moon has crossed the night sky (0 to 1).
    pub moon: f32,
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
            night: 0.0,
            moon: 0.0,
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

    /// The bend the storey coming down is aimed at, from the top's axis: the hand bends it as far as one
    /// storey can be bent; left alone, the masons lay it square on the one under it.
    fn aim(&self) -> f32 {
        self.hand.map_or(0.0, |h| h.clamp(-1.0, 1.0) * BEND_MAX)
    }

    /// The angle the storey coming down would stand at from the true vertical (+ south), as drawn.
    pub fn coming_angle(&self) -> f32 {
        self.tower.top_angle() + self.bend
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

    /// Whether the tower is standing in a round (not falling, not behind the curtain).
    pub fn standing(&self) -> bool {
        matches!(
            self.phase,
            Phase::Lay { .. } | Phase::Pause { .. } | Phase::Ages { .. }
        )
    }

    /// A drill under one side, if the tower stands.
    pub fn drill(&mut self, side: f32) -> bool {
        self.played = true;
        self.standing() && self.tower.drill(side)
    }

    /// The sky's one slow evening: a dimming through the century's pause, then through the centuries a
    /// dusk, a moonlit night and, near the end, a dawn (2001); a fall keeps the sky as it is, and behind
    /// the curtain it comes back to day. Eased over seconds, so the whole sky never flashes.
    fn dusk(&mut self, dt: f32) {
        let (aim, tau) = match self.phase {
            Phase::Lay { .. } => (0.0, 1.2),
            Phase::Pause { .. } => (0.45, 0.9),
            Phase::Ages { t } if t < AGES_S - DAWN_S => (1.0, 1.3),
            Phase::Ages { .. } => (0.15, 1.1),
            Phase::Fall { .. } => (self.night, 1.0),
            Phase::Curtain { .. } => (0.0, 1.0),
        };
        self.night += (aim - self.night) * (1.0 - (-dt / tau).exp());
        if self.night > 0.5 {
            self.moon = (self.moon + dt * 0.11).min(1.0);
        } else if self.night < 0.1 {
            self.moon = 0.0;
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        let k = 1.0 - (-dt / 0.15).exp();
        self.bend += (self.aim() - self.bend) * k;
        let paused = matches!(self.phase, Phase::Pause { .. });
        let ages = matches!(self.phase, Phase::Ages { .. });
        self.dusk(dt);
        self.tower.creep = if ages { CREEP } else { 0.0 };
        self.phase = match self.phase {
            Phase::Lay { t } => self.lay(t + dt),
            Phase::Pause { t } if t + dt >= PAUSE_S => {
                self.happened.push(Happened::Resumed);
                Phase::Lay { t: 0.0 }
            }
            Phase::Pause { t } => Phase::Pause { t: t + dt },
            Phase::Ages { t } if t + dt >= AGES_S && self.tower.fall.is_none() => self.stood(),
            Phase::Ages { t } => Phase::Ages { t: t + dt },
            Phase::Fall { t } => self.falling(t + dt),
            Phase::Curtain { t } => self.drawing(t, t + dt),
        };
        // behind the curtain a standing tower is held as it was (its bow shows it so)
        if self.tower.fall.is_some() || !matches!(self.phase, Phase::Curtain { .. }) {
            self.tower.step(dt, paused);
        }
        for e in self.tower.events.drain(..) {
            self.happened.push(Happened::Ground(e));
        }
        if self.tower.fall.is_some() && self.standing() {
            self.phase = Phase::Fall { t: 0.0 };
        }
        self.happened.truncate(64);
    }

    fn lay(&mut self, t: f32) -> Phase {
        let n = self.tower.storeys.len();
        if n >= REAL.min(MAX_STOREYS) {
            return Phase::Ages { t: 0.0 };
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
        if n >= REAL {
            self.happened.push(Happened::Ages);
            return Phase::Ages { t: 0.0 };
        }
        Phase::Lay { t: 0.0 }
    }

    /// The centuries are over and the tower stands: it takes its bow whole.
    fn stood(&mut self) -> Phase {
        self.happened.push(Happened::Stood);
        self.called = self.played;
        if self.played {
            self.keep(None);
        }
        self.happened.push(Happened::Curtain { closing: true });
        Phase::Curtain { t: 0.0 }
    }

    fn falling(&mut self, t: f32) -> Phase {
        let rested = self.tower.fallen() && t > 2.4;
        if !(rested || t > 7.0) {
            return Phase::Fall { t };
        }
        self.called = self.played;
        if self.played {
            let heap = self.tower.fall.as_ref().map(|f| {
                // (brought down at once, a storey still in the air is laid where it was going)
                f.pieces
                    .iter()
                    .map(|p| {
                        if p.resting {
                            return ([p.mid[0], p.mid[1] - f.lawn], p.angle);
                        }
                        let q = std::f32::consts::FRAC_PI_2;
                        let flat = (p.angle / q).round() * q;
                        let (sn, cs) = flat.sin_cos();
                        let y = p.kind.r() * sn.abs() + 0.5 * p.kind.h() * cs.abs();
                        ([p.mid[0], y], flat)
                    })
                    .map(|(m, a)| (m, a.rem_euclid(std::f32::consts::TAU)))
                    .collect()
            });
            self.keep(Some(heap.unwrap_or_default()));
        }
        self.happened.push(Happened::Curtain { closing: true });
        Phase::Curtain { t: 0.0 }
    }

    /// The round's tower kept as a mark in this player's colour (standing, or its heap); the oldest of
    /// five goes.
    fn keep(&mut self, heap: Option<Vec<Rubble>>) {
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
            heap,
        });
        if self.marks.len() > PLAYERS {
            self.marks.remove(0);
        }
        self.colour = (self.colour + 1) % PLAYERS as u8;
    }

    fn drawing(&mut self, was: f32, t: f32) -> Phase {
        let hold = self.hold();
        if self.called && was < CURTAIN_S && t >= CURTAIN_S {
            if let Some(m) = self.marks.last() {
                self.happened.push(Happened::Bow {
                    n: m.storeys.len(),
                    stood: m.heap.is_none(),
                });
            }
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

    /// The marks and whose turn it is, as text (`Toy::save`): a mark's colour and lean, then a storey
    /// each, its kind and bend, and where it lies in its heap if it fell (`@x@y@angle`).
    pub fn save(&self) -> String {
        let mut s = format!("pisa2;{}", self.colour);
        for m in &self.marks {
            s.push_str(&format!(";{},{:.4}", m.colour, m.lean));
            for (i, (k, b)) in m.storeys.iter().enumerate() {
                let c = match k {
                    Kind::Ground => 'g',
                    Kind::Loggia => 'l',
                    Kind::Chamber => 'c',
                };
                s.push_str(&format!(",{c}{b:.4}"));
                if let Some(r) = m.heap.as_ref().and_then(|h| h.get(i)) {
                    s.push_str(&format!("@{:.2}@{:.2}@{:.3}", r.0[0], r.0[1], r.1));
                }
            }
        }
        s
    }

    /// Takes back what `save` wrote; anything it can't read is left as it was.
    pub fn restore(&mut self, saved: &str) {
        let mut parts = saved.split(';');
        if parts.next() != Some("pisa2") {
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

fn finite(s: &str) -> Option<f32> {
    s.parse::<f32>().ok().filter(|v| v.is_finite())
}

fn mark(p: &str) -> Option<Mark> {
    let mut f = p.split(',');
    let colour = f.next()?.parse::<u8>().ok()? % PLAYERS as u8;
    let lean = finite(f.next()?)?;
    let mut storeys = Vec::with_capacity(MAX_STOREYS);
    let mut heap = Vec::with_capacity(MAX_STOREYS);
    for s in f.take(MAX_STOREYS) {
        let mut bits = s.split('@');
        let first = bits.next()?;
        let kind = match first.get(..1)? {
            "g" => Kind::Ground,
            "l" => Kind::Loggia,
            "c" => Kind::Chamber,
            _ => return None,
        };
        let b = finite(first.get(1..)?)?;
        storeys.push((kind, b.clamp(-BEND_MAX, BEND_MAX)));
        if let (Some(x), Some(y), Some(a)) = (bits.next(), bits.next(), bits.next()) {
            let (x, y, a) = (finite(x)?, finite(y)?, finite(a)?);
            heap.push((
                [x.clamp(-300.0, 300.0), y.clamp(-10.0, 60.0)],
                a.clamp(-7.0, 7.0),
            ));
        }
    }
    let heap = match heap.len() {
        0 => None,
        n if n == storeys.len() => Some(heap),
        _ => return None,
    };
    Some(Mark {
        storeys,
        lean: lean.clamp(-0.2, 0.2),
        colour,
        heap,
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
        assert!(fell && most <= REAL, "{most}");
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
            heap: None,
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
            "pisa2",
            "pisa2;x",
            "pisa2;1;2,NaN,g0",
            "pisa2;9;1,0.1,q1",
            "pisa2;1;2,0.1,g0@1@2,l0@inf@0@0",
            "\u{0}",
        ] {
            let mut k = Game::new(3);
            k.restore(junk);
            assert!(k.marks.len() <= PLAYERS);
        }
    }

    /// A round from bare ground, played by `f` (the hand, and a drill), to its curtain: the mark it left
    /// and the seconds it took.
    fn played(seed: u32, f: impl Fn(&Game) -> (Option<f32>, Option<f32>)) -> (Mark, f32) {
        let mut g = Game::new(seed);
        g.tower.clear(seed | 1);
        g.phase = Phase::Lay { t: 0.0 };
        let mut secs = 0.0;
        while !matches!(g.phase, Phase::Curtain { .. }) && secs < 90.0 {
            g.played = true;
            let (hand, drill) = f(&g);
            g.hand = hand;
            if let Some(d) = drill {
                g.drill(d);
            }
            g.step(1.0 / 60.0);
            secs += 1.0 / 60.0;
        }
        (g.marks.last().cloned().expect("a mark"), secs)
    }

    fn plumb(g: &Game) -> Option<f32> {
        Some((-g.tower.top_angle() / BEND_MAX).clamp(-1.0, 1.0))
    }

    /// The sky never flickers: over a whole round left alone, it darkens and lightens at most a few
    /// times, each slowly (no frame moves it more than a fiftieth of the way).
    #[test]
    fn the_centuries_pass_as_one_slow_dusk() {
        let mut g = Game::new(1);
        let (mut last, mut rising, mut turns) = (g.night, false, 0);
        for _ in 0..(40 * 60) {
            g.step(1.0 / 60.0);
            let d = g.night - last;
            assert!(d.abs() < 1.0 / 50.0, "{d}");
            if d.abs() > 1e-4 {
                if (d > 0.0) != rising {
                    turns += 1;
                }
                rising = d > 0.0;
            }
            last = g.night;
        }
        assert!(turns <= 6, "{turns}");
    }

    #[test]
    fn laid_square_or_only_plumb_it_falls_in_the_centuries() {
        for seed in [1, 2, 3] {
            let (m, _) = played(seed, |_| (None, None));
            assert!(m.heap.is_some() && m.standing() == 0, "alone {seed}");
            let (m, _) = played(seed, |g| (plumb(g), None));
            assert!(m.heap.is_some(), "plumb {seed}");
        }
    }

    #[test]
    fn bent_back_and_drilled_it_stands_and_is_counted() {
        for seed in [1, 2, 3] {
            let (m, secs) = played(seed, |g| {
                let ages = matches!(g.phase, Phase::Ages { .. });
                (plumb(g), (ages && g.tower.lean > 0.06).then_some(-1.0))
            });
            assert!(m.heap.is_none(), "{seed}");
            assert_eq!(m.standing(), REAL);
            assert!(secs < 45.0, "{secs}");
        }
    }

    #[test]
    fn a_heap_comes_back_from_its_save() {
        let (m, _) = played(2, |_| (None, None));
        let mut g = Game::new(3);
        g.marks.push(m.clone());
        let mut h = Game::new(3);
        h.restore(&g.save());
        let back = &h.marks[0];
        assert_eq!(back.storeys.len(), m.storeys.len());
        let (a, b) = (back.heap.as_ref().unwrap(), m.heap.as_ref().unwrap());
        assert!((a[3].0[0] - b[3].0[0]).abs() < 0.01 && (a[3].1 - b[3].1).abs() < 0.001);
    }
}
