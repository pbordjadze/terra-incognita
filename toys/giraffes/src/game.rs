//! The game without the pictures: the fight (`duel.rs`), the two seats, the match and its referee, who
//! steers each bull, and what is heard and felt. The toy (`lib.rs`) draws it and plays its sound; the tests
//! (`tests/bots.rs`) play whole matches on it with no GPU.
//!
//! Who steers: before the first touch both bulls fight well by themselves, so the card is alive. Once a
//! finger has come down in a seat during a match, that bull is its player's until the match ends: a lifted
//! thumb leaves it standing, never handed back to the toy. A seat no one has played this match fights for
//! itself as a beginner would, so one person alone can beat it with effort.

use crate::duel::{Duel, Heard, Mind};
use crate::sound::Cue;
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::{Seat, Seats};
use toy_kit::{Haptic, Phase, PointerEvent};

/// The longest a round goes before the less hurt bull takes it (seconds); with the two level, the next
/// blow of any weight takes it (sudden death) until `ROUND_CAP_S`. Two bulls level with no blow landed at
/// all (two necks held still) are parted at the timer: a draw.
pub const ROUND_MOST_S: f64 = 30.0;
pub const ROUND_CAP_S: f64 = 45.0;
/// How far apart (in blows) two bulls must be at the timer for the less hurt to take it.
const LEVEL: f64 = 0.05;
/// The quickest a bull's guitar plays its run (seconds a note).
const STEP_S: f64 = 0.035;

/// Seconds after the match is won that the winner's `j`th medallion swells again, with a horn's note: the
/// match's last beat, after the round's.
pub fn mark_at(j: usize) -> f64 {
    1.0 + 0.42 * j as f64
}

/// The match's rules: the kit's duel, with time for the round's loser to walk off.
pub fn rules() -> Rules {
    Rules {
        point_pause: 2.4,
        // the match's last beat (the medallions one by one) is seen before a touch can start another
        won_pause: 3.2,
        ..Rules::duel()
    }
}

pub struct Game {
    pub duel: Duel,
    pub seats: Seats,
    pub m: Match,
    pub t: f64,
    /// the stage at the last update, to see it change; how long the winner has stood
    pub stage: Stage,
    pub stood: f64,
    /// each bull's last guitar note (the game's clock)
    noted: [f64; 2],
    /// the scores as last seen, and when each last rose: the new mark fills with a beat
    pub scores: [u32; 2],
    pub scored_at: [f64; 2],
    /// whether a finger has played each seat in this match
    pub claimed: [bool; 2],
    /// past the timer with the bulls level: the next blow takes the round; and the bull it landed on
    pub sudden: bool,
    struck: Option<usize>,
    /// the match won: how many of the winner's medallions have swelled again
    marked: usize,
    /// what is to be heard and felt, for the toy to take
    pub cues: Vec<Cue>,
    pub feels: Vec<Haptic>,
    /// the match's news as it came (for a test to read; the toy clears it)
    pub log: Vec<Event>,
}

impl Game {
    pub fn new(points: [f64; 2], seed: u64) -> Game {
        let seats = Seats::facing(2, points);
        let duel = Duel::seeded(seats.seat(0).size(), seed);
        Game {
            duel,
            seats,
            m: Match::new(rules()),
            t: 0.0,
            stage: Stage::Ready,
            stood: 0.0,
            noted: [0.0; 2],
            scores: [0; 2],
            scored_at: [f64::NEG_INFINITY; 2],
            claimed: [false; 2],
            sudden: false,
            struck: None,
            marked: 0,
            cues: Vec::with_capacity(16),
            feels: Vec::with_capacity(4),
            log: Vec::new(),
        }
    }

    pub fn resize(&mut self, points: [f64; 2]) {
        self.seats.resize(points);
        self.duel.geom = crate::duel::Geom::new(self.seats.seat(0).size());
        self.seats.lift_all();
        for b in &mut self.duel.bulls {
            b.finger = None;
        }
    }

    pub fn seat(&self, i: usize) -> Seat {
        *self.seats.seat(i.min(1))
    }

    /// Places by name: each half's middle, and its away and toward sides (for plans and the demo), and the
    /// thumb's ring near each player's own edge.
    pub fn anchors_named(&self) -> Vec<(String, [f64; 2])> {
        let mut a = Vec::new();
        let g = &self.duel.geom;
        let y = g.py + 0.4 * (g.deep - g.py);
        for (i, name) in ["near", "far"].iter().enumerate() {
            let s = self.seats.seat(i);
            a.push((name.to_string(), s.to_screen([g.across * 0.5, y])));
            a.push((format!("{name}-away"), s.to_screen([g.across * 0.12, y])));
            a.push((format!("{name}-toward"), s.to_screen([g.across * 0.9, y])));
        }
        a
    }

    /// Where bull `i`'s player's thumb goes: low in their half, beside the bull's front legs, so the middle
    /// stays the bulls'.
    pub fn thumb(&self, i: usize) -> [f64; 2] {
        let g = &self.duel.geom;
        self.seat(i).to_screen([
            g.across * 0.62,
            (0.17 * g.deep).max(g.ground + 0.1 * g.unit),
        ])
    }

    /// The sun (its centre on the screen and its radius, points): low in the near bull's sky on its
    /// player's right, under the lowest a head can swing and clear of the neck leant that way, so the heads
    /// always meet against the blue.
    pub fn sun(&self) -> ([f64; 2], f64) {
        use crate::duel::{HEAD_FORE, MARGIN};
        let g = &self.duel.geom;
        let reach = ((g.across - MARGIN - HEAD_FORE * g.unit - g.px) / g.neck).clamp(-1.0, 1.0);
        let lean = reach.asin();
        // the lowest the ossicones come, less the muzzle's and ear's reach below them
        let top = g.py + g.neck * lean.cos() - 0.27 * g.unit;
        // the ring of dots reaches 1.45 radii out
        let r = (0.1 * g.across.min(g.deep))
            .min((top - g.ground) / 3.2)
            .max(4.0);
        let cy = (top - 1.45 * r).max(g.ground + 1.45 * r);
        let cx = g.across - MARGIN - 1.45 * r;
        (self.seat(0).to_screen([cx, cy]), r)
    }

    /// Who steers each bull now.
    pub fn minds(&self) -> [Mind; 2] {
        std::array::from_fn(|i| {
            if matches!(self.stage, Stage::Ready) {
                Mind::Strong
            } else if self.claimed[i] {
                Mind::Person
            } else {
                Mind::Weak
            }
        })
    }

    /// Whether anyone is playing (the phone buzzes for blows only then).
    pub fn played(&self) -> bool {
        !matches!(self.stage, Stage::Ready) && self.claimed.iter().any(|&c| c)
    }

    pub fn pointer(&mut self, e: &PointerEvent) {
        let Some(i) = self.seats.finger(e) else {
            return;
        };
        let i = i.min(1);
        let local = self.seat(i).to_local([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                let before = self.m.stage();
                if self.m.touch(e.t) {
                    self.feels.push(Haptic::Tick);
                }
                let after = self.m.stage();
                if matches!(before, Stage::Ready | Stage::Won { .. })
                    && !matches!(after, Stage::Ready | Stage::Won { .. })
                {
                    // a new match: every seat is the toy's again until a finger plays it
                    self.claimed = [false; 2];
                }
                if !matches!(after, Stage::Ready | Stage::Won { .. }) {
                    self.claimed[i] = true;
                }
                self.duel.bulls[i].finger = Some(e.id);
                self.duel.steer(i, local);
            }
            Phase::Move => {
                if self.duel.bulls[i].finger == Some(e.id) {
                    self.duel.steer(i, local);
                }
            }
            Phase::Up | Phase::Cancel => {
                let b = &mut self.duel.bulls[i];
                if b.finger == Some(e.id) {
                    b.finger = None;
                }
            }
        }
    }

    pub fn update(&mut self, t: f64, dt: f64) {
        if t.is_finite() {
            self.t = t;
        }
        self.m.update(self.t);
        self.hear_match();
        self.referee();
        let seats = [self.seat(0), self.seat(1)];
        let minds = self.minds();
        self.duel.step([&seats[0], &seats[1]], dt, minds);
        self.hear_fight();
    }

    /// The match's news, heard and felt.
    fn hear_match(&mut self) {
        for e in self.m.take_events() {
            self.log.push(e);
            match e {
                Event::Started(_) => {
                    self.duel.new_round();
                    self.sudden = false;
                    self.struck = None;
                }
                Event::Beat(_) => {
                    self.cues.push(Cue::Beat);
                    self.feels.push(Haptic::Tick);
                }
                Event::Go => {
                    self.cues.push(Cue::Go);
                    self.feels.push(Haptic::Soft);
                }
                Event::Point(_) => self.cues.push(Cue::Point),
                Event::Won(_) => {
                    self.cues.push(Cue::Won);
                    self.feels.push(Haptic::Thud);
                }
                _ => {}
            }
        }
    }

    /// The fight's news, heard and felt.
    fn hear_fight(&mut self) {
        let felt = self.played();
        // the band's lead plays the necks' runs only while the fight is on (it rests between rounds)
        let runs = matches!(
            self.stage,
            Stage::Ready | Stage::Countdown { .. } | Stage::Playing { .. }
        );
        let mut heard = std::mem::take(&mut self.duel.heard);
        for h in heard.drain(..) {
            match h {
                Heard::Step { by, step } => {
                    let by = by.min(1);
                    if runs && self.t - self.noted[by] >= STEP_S {
                        self.noted[by] = self.t;
                        self.cues.push(Cue::Step(by, step));
                    }
                }
                Heard::Blow { by, power } => {
                    self.cues.push(Cue::Blow(power as f32));
                    if self.sudden {
                        self.struck = Some(1 - by.min(1));
                    }
                    if felt {
                        self.feels.push(if power >= 1.0 {
                            Haptic::Thud
                        } else {
                            Haptic::Firm
                        });
                    }
                }
                Heard::Clash { power } => {
                    self.cues.push(Cue::Clash(power as f32));
                    if felt {
                        self.feels.push(Haptic::Tick);
                    }
                }
                Heard::Gives { .. } => {}
            }
        }
        self.duel.heard = heard;
    }

    /// Bull `l` has lost the round: it walks away, the other stands tall.
    fn lose(&mut self, l: usize) {
        self.duel.give_up(l);
        self.duel.crown(Some(1 - l));
        self.m.point(Outcome::Seat(1 - l));
    }

    /// The round's rules: blows count only while it is played (or while the bulls fight alone before the
    /// first touch); three and a bull gives up. At the timer the less hurt bull takes it; level, the next
    /// blow does.
    fn referee(&mut self) {
        let stage = self.m.stage();
        self.duel.fighting = matches!(stage, Stage::Playing { .. } | Stage::Ready);
        match stage {
            Stage::Playing { for_s } => self.judge(for_s),
            Stage::Ready => {
                // alone before the first touch: a bull that has had enough walks off, and the two start again
                if let Some(l) = self.duel.beaten() {
                    self.duel.give_up(l);
                    self.duel.crown(Some(1 - l));
                }
                if self.duel.bulls.iter().any(|b| b.walk < -2.9) {
                    self.duel.new_round();
                }
            }
            _ => {}
        }
        self.stood = match stage {
            Stage::Won { for_s, outcome } => {
                if matches!(outcome, Outcome::Seat(_)) {
                    self.beat_marks(for_s);
                }
                for_s
            }
            Stage::Point { left, .. } => (self.m.rules().point_pause - left).max(0.0),
            _ => 0.0,
        };
        if !matches!(stage, Stage::Won { .. }) {
            self.marked = 0;
        }
        self.stage = stage;
        // a mark newly won fills with a beat
        for i in 0..2 {
            let now = self.m.scores().get(i).copied().unwrap_or(0);
            if now > self.scores[i] {
                self.scored_at[i] = self.t;
            }
            self.scores[i] = now;
        }
    }

    /// A round being played, `for_s` seconds in: a bull beaten gives up; at the timer the less hurt bull takes
    /// it, then the one that pushed more; level, the next blow does.
    fn judge(&mut self, for_s: f64) {
        let [a, b] = [self.duel.bulls[0].hurt, self.duel.bulls[1].hurt];
        if let Some(l) = self.duel.beaten() {
            self.lose(l);
        } else if let Some(l) = self.struck.take().filter(|_| self.sudden) {
            self.lose(l);
        } else if for_s > ROUND_CAP_S {
            self.m.point(Outcome::Draw);
        } else if for_s > ROUND_MOST_S && !self.sudden {
            // the low-intensity rule: the bull that stands straighter (less hurt) takes it
            if (a - b).abs() >= LEVEL {
                self.lose(if a > b { 0 } else { 1 });
            } else if let Some(l) = self.pushed_less() {
                // level: the bull that has pushed the other's neck more holds the ground
                self.lose(l);
            } else if a.max(b) <= 0.0 {
                self.m.point(Outcome::Draw);
            } else {
                self.sudden = true;
            }
        }
    }

    /// The match won `for_s` ago: the winner's medallions swell again one by one, each with its chord.
    fn beat_marks(&mut self, for_s: f64) {
        let first = self.m.rules().first_to.clamp(1, 3) as usize;
        while self.marked < first && for_s >= mark_at(self.marked) {
            self.cues.push(Cue::Mark(self.marked));
            self.marked += 1;
        }
    }

    /// The bull that has pushed less, if the two are clearly apart (half a second of pushing or more).
    fn pushed_less(&self) -> Option<usize> {
        let [a, b] = [self.duel.bulls[0].pushed, self.duel.bulls[1].pushed];
        if (a - b).abs() < 0.5 {
            None
        } else {
            Some(if a < b { 0 } else { 1 })
        }
    }

    /// How loud the band's vamp plays: low before the first touch, under the fight while a round is played,
    /// and silent between rounds and once the match is won, so the turnaround and the horns are heard alone.
    pub fn band(&self) -> f32 {
        let busy = (self.duel.bulls.iter().map(|b| b.om.abs()).sum::<f64>() / 8.0).min(1.0) as f32;
        match self.stage {
            Stage::Ready => 0.25 + 0.4 * busy,
            Stage::Countdown { .. } => 0.3,
            Stage::Playing { .. } => 0.35 + 0.65 * busy,
            Stage::Point { .. } | Stage::Won { .. } => 0.0,
        }
    }
}
