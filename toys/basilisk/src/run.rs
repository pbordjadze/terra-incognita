//! The run: a young basilisk crossing a creek on the water, a foot at a time, after Glasheen and McMahon
//! (Nature, 1996) and Hsieh and Lauder (PNAS, 2004). Each step is a slap, a stroke and a recovery: the foot
//! slaps the surface, strokes down and back and opens a pocket of air behind it, and must be pulled out
//! before the pocket closes over it. The slap gives a little of the lift, the stroke most of it.
//!
//! What the game makes of it (ours, not the papers'): the lizard's support is one number, `h`, that its
//! weight drains all the time and each step adds to. A step's stroke needs time to open its pocket, so a
//! step that comes too soon after the last gives only its slap; a step that comes after the last foot's
//! pocket has closed comes too late: that foot is caught and drags. The film runs `SLOW` times slower than
//! life (as the scientists' high-speed films did), and the pocket closes sooner the further out it gets,
//! because it is going faster (the tightening is the game's).

/// The rules as switches (`Toy::switches`), in order.
pub const RULES: [&str; 3] = [
    "Slap, then stroke",
    "The pocket closes",
    "Light enough for the water",
];

/// Bank to bank (m): the creek mouth it crosses (a size of ours; young ones run 10 to 20 m).
pub const CREEK: f64 = 10.0;
/// How much slower than life the film runs: about sixteen steps a second become four.
pub const SLOW: f64 = 4.0;
/// How far a full step carries it (m): about 1.5 m/s at about sixteen steps a second (rough).
pub const STEP: f64 = 0.09;
/// How fast its weight drains its support (a unit a second, screen time).
const WEIGHT: f64 = 1.0;
/// The forgiving first metres (m): over these the weight comes on, and a foot tapped twice is read as the
/// other.
pub const GRACE: f64 = 2.5;
/// A move of the clock longer than this between frames (screen s) is a jump, not time run: the host's
/// frames come at most a tenth of a second apart.
pub const GAP: f64 = 1.0;
/// The most trail marks kept (a run is at most about 110 steps, and some splashes).
pub const MAX_MARKS: usize = 240;

/// Screen seconds after a slap that its pocket closes, where the lizard is: it tightens on the way out.
pub fn closes(x: f64) -> f64 {
    let u = (x / CREEK).clamp(0.0, 1.0);
    0.62 - 0.4 * u
}

/// How much of its weight bears on it where it is: about half on the first step, all of it by `GRACE`.
pub fn weight(x: f64) -> f64 {
    WEIGHT * (0.55 + 0.45 * (x / GRACE).clamp(0.0, 1.0))
}

/// What a step was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// before the last stroke had opened its pocket: only a slap
    Soon,
    /// a full stroke
    Good,
    /// a full stroke in the middle of the window: the streak grows
    Sweet,
}

/// What happened, for the sound, the haptics and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Step {
        foot: usize,
        q: Quality,
        streak: u32,
    },
    /// the same foot twice: the other never stepped, a stumble
    Stumble { foot: usize },
    /// a foot left in after its pocket closed: it drags
    Caught { foot: usize },
    /// out of support: under it goes
    Sink { x: f64 },
    /// across
    Home,
}

/// A foot: when it last slapped, whether it is still in the water, and its pocket's openness (0..1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    pub slap: f64,
    pub down: bool,
    pub pocket: f64,
    /// how deep its stroke has gone (0..1)
    pub stroke: f64,
}

/// A mark the run left on the water: what each step was (0 a slap alone, 1 a full stroke, 2 a sweet one,
/// 3 a foot caught, 4 where it went under), so the run's trail reads as how it was run.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub x: f64,
    pub t: f64,
    pub kind: u8,
    /// the streak of sweet steps when it was made
    pub n: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// on the near bank, waiting
    Bank,
    Run,
    /// under the water, swimming on
    Under {
        at: f64,
        x: f64,
    },
    /// on the far bank
    Across {
        at: f64,
    },
}

pub struct Run {
    pub on: [bool; 3],
    pub stage: Stage,
    /// where it is (m from the near bank), where its steps have taken it, and its support (0..1)
    pub x: f64,
    pub goal: f64,
    pub h: f64,
    pub feet: [Foot; 2],
    /// the foot that last struck, and when (screen s)
    pub last: usize,
    pub last_t: f64,
    pub streak: u32,
    pub best: f64,
    pub best_streak: u32,
    pub marks: Vec<Mark>,
    pub events: Vec<Event>,
    /// a stumble's or a drag's lurch (decays), for the picture
    pub lurch: f64,
    /// when each foot was last caught by its closing pocket (screen s), for the picture's drag
    pub caught: [f64; 2],
    /// when the flag last moved to a new furthest (screen s)
    pub best_t: f64,
    /// screen time now
    pub t: f64,
    /// when this go left the bank (screen s)
    pub started: f64,
    /// whether this go is the reader's: one the lizard runs by itself (at launch, or idle) leaves the
    /// furthest, its flag and the best streak alone
    pub counts: bool,
}

impl Run {
    pub fn new() -> Run {
        Run {
            on: [true; 3],
            stage: Stage::Bank,
            x: 0.0,
            goal: 0.0,
            h: 0.85,
            feet: [Foot::default(); 2],
            last: 1,
            last_t: 0.0,
            streak: 0,
            best: 0.0,
            best_streak: 0,
            marks: Vec::with_capacity(MAX_MARKS),
            events: Vec::with_capacity(16),
            lurch: 0.0,
            caught: [-100.0; 2],
            best_t: -100.0,
            t: 0.0,
            started: -100.0,
            counts: true,
        }
    }

    /// Back on the near bank for the next go (the best is kept).
    pub fn reset(&mut self) {
        self.stage = Stage::Bank;
        self.x = 0.0;
        self.goal = 0.0;
        self.h = 0.85;
        self.feet = [Foot::default(); 2];
        self.last = 1;
        self.streak = 0;
        self.marks.clear();
        self.lurch = 0.0;
        self.caught = [-100.0; 2];
    }

    /// Moves the clock to `t`. A jump of more than `GAP` (the first frame on the host's clock, which has
    /// run since the host opened, or back from the background) shifts every time the run holds with it,
    /// so it takes up where it was instead of finding each foot left in the water; the jump is returned
    /// for the toy's own times, else 0.
    pub fn rebase(&mut self, t: f64) -> f64 {
        let gap = t - self.t;
        if gap.abs() <= GAP {
            return 0.0;
        }
        self.shift(gap);
        gap
    }

    /// Every time the run holds, `gap` later.
    pub fn shift(&mut self, gap: f64) {
        self.t += gap;
        self.last_t += gap;
        self.started += gap;
        self.best_t += gap;
        for c in &mut self.caught {
            *c += gap;
        }
        for f in &mut self.feet {
            f.slap += gap;
        }
        for m in &mut self.marks {
            m.t += gap;
        }
        match &mut self.stage {
            Stage::Under { at, .. } | Stage::Across { at } => *at += gap,
            Stage::Bank | Stage::Run => {}
        }
    }

    pub fn adult(&self) -> bool {
        !self.on[2]
    }

    /// The lift one full stroke gives where it is now: just enough, at the window's late edge, to hold
    /// its weight for that long; a slap alone gives a quarter of it; a grown lizard's feet are too small
    /// for its weight (not much over a third).
    fn lift(&self) -> f64 {
        let mut k = 1.1 * WEIGHT * closes(self.x);
        if !self.on[0] {
            k *= 0.25;
        }
        if self.adult() {
            k *= 0.38;
        }
        k
    }

    fn mark(&mut self, kind: u8) {
        if self.marks.len() >= MAX_MARKS {
            self.marks.remove(0);
        }
        self.marks.push(Mark {
            x: self.x,
            t: self.t,
            kind,
            n: self.streak,
        });
    }

    /// A foot (0 left, 1 right) comes down now. Returns false when nothing could step (under water).
    pub fn step(&mut self, foot: usize, t: f64) -> bool {
        let foot = foot.min(1);
        match self.stage {
            Stage::Bank => {
                // the first step leaves the bank: a full one
                self.stage = Stage::Run;
                self.last_t = t - 0.6 * closes(0.0);
                self.started = t;
            }
            Stage::Run => {}
            _ => return false,
        }
        self.t = t;
        // in the first metres a foot tapped twice is taken for the other: the lizard changes feet itself
        let foot = if foot == self.last && self.x < GRACE && self.feet[foot].down {
            1 - foot
        } else {
            foot
        };
        if foot == self.last && self.feet[foot].down {
            // the same foot again: the other never came forward; it slaps, and stumbles
            self.events.push(Event::Stumble { foot });
            self.h -= 0.08;
            self.streak = 0;
            self.lurch = 1.0;
            self.feet[foot].slap = t;
            self.feet[foot].stroke = 0.0;
            self.mark(0);
            return true;
        }
        let close = closes(self.x);
        let i = t - self.last_t;
        let k = self.lift();
        let (q, lift) = if i < 0.42 * close {
            (Quality::Soon, 0.2 * k)
        } else {
            let full = (i / (0.5 * close)).min(1.0);
            let sweet = i >= 0.5 * close && i <= 0.82 * close;
            (if sweet { Quality::Sweet } else { Quality::Good }, k * full)
        };
        self.h = (self.h + lift).min(1.0);
        match q {
            Quality::Sweet => self.streak += 1,
            Quality::Good => {}
            Quality::Soon => self.streak = 0,
        }
        if self.counts {
            self.best_streak = self.best_streak.max(self.streak);
        }
        let gain = match q {
            Quality::Soon => 0.3,
            _ => 1.0,
        };
        self.goal += STEP * gain;
        // the other foot is pulled out as this one comes down
        let other = 1 - foot;
        self.feet[other].down = false;
        self.feet[foot] = Foot {
            slap: t,
            down: true,
            pocket: 0.0,
            stroke: 0.0,
        };
        self.last = foot;
        self.last_t = t;
        self.events.push(Event::Step {
            foot,
            q,
            streak: self.streak,
        });
        self.mark(match q {
            Quality::Sweet => 2,
            Quality::Good => 1,
            Quality::Soon => 0,
        });
        true
    }

    /// Time passes (screen s).
    pub fn tick(&mut self, t: f64, dt: f64) {
        self.t = t;
        self.lurch *= (-dt * 5.0).exp();
        match self.stage {
            Stage::Bank => {
                self.h = 0.85;
                return;
            }
            Stage::Under { at, x } => {
                // it swims on under the water, slower
                if t - at < 3.0 {
                    self.x = x + 0.12 * (t - at).min(3.0);
                }
                return;
            }
            Stage::Across { at } => {
                self.x = CREEK + 0.15 * ((t - at) / 1.5).min(1.0);
                return;
            }
            Stage::Run => {}
        }
        let dt = dt.min(0.1);
        self.h -= weight(self.x) * dt;
        self.x += (self.goal - self.x) * (1.0 - (-dt * 9.0).exp());
        let close = closes(self.x);
        for f in 0..2 {
            let foot = &mut self.feet[f];
            if !foot.down {
                foot.pocket = (foot.pocket - dt / 0.08).max(0.0);
                continue;
            }
            let age = t - foot.slap;
            // the stroke opens the pocket over the first half of the window, which then closes over it
            foot.stroke = (age / (0.5 * close)).min(1.0);
            foot.pocket = if age < 0.5 * close {
                age / (0.5 * close)
            } else {
                (1.0 - (age - 0.5 * close) / (0.5 * close)).max(0.0)
            };
            if age > close && self.on[1] {
                // left in too long: the pocket closed over it and the water holds the foot
                foot.down = false;
                self.events.push(Event::Caught { foot: f });
                self.caught[f] = t;
                self.h -= 0.3;
                self.streak = 0;
                self.lurch = 1.0;
                self.goal = self.x + 0.3 * (self.goal - self.x);
                self.mark(3);
                // the drag costs support and the streak, not the go: the next foot, come at once,
                // strokes in full (a caught foot used to make the next a slap alone, and one late step
                // sank a newcomer)
                self.last_t = t - 0.6 * close;
            }
        }
        if self.goal >= CREEK {
            self.stage = Stage::Across { at: t };
            self.x = self.x.min(CREEK);
            if self.counts && self.best < CREEK {
                self.best_t = t;
                self.best = CREEK;
            }
            self.events.push(Event::Home);
        } else if self.h <= 0.0 {
            self.h = 0.0;
            self.stage = Stage::Under { at: t, x: self.x };
            if self.counts && self.x > self.best {
                self.best = self.x;
                self.best_t = t;
            }
            self.events.push(Event::Sink { x: self.x });
            self.mark(4);
        }
    }

    /// How long since the go ended, or None while it is on (or not begun).
    pub fn ended(&self) -> Option<f64> {
        match self.stage {
            Stage::Under { at, .. } | Stage::Across { at } => Some(self.t - at),
            _ => None,
        }
    }
}

impl Default for Run {
    fn default() -> Self {
        Run::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A steady four steps a second crosses; one step a second sinks it soon.
    #[test]
    fn rhythm_crosses_and_slowness_sinks() {
        let mut r = Run::new();
        let mut t = 0.0;
        let mut next = 0.0;
        let mut foot = 0;
        while t < 60.0 && r.ended().is_none() {
            if t >= next {
                let gap = closes(r.x) * 0.66;
                r.step(foot, t);
                foot = 1 - foot;
                next = t + gap;
            }
            t += 0.01;
            r.tick(t, 0.01);
        }
        assert!(
            matches!(r.stage, Stage::Across { .. }),
            "{:?} at {}",
            r.stage,
            r.x
        );
        let mut r = Run::new();
        let mut t = 0.0;
        let mut next = 0.0;
        while t < 20.0 && r.ended().is_none() {
            if t >= next {
                r.step(foot, t);
                foot = 1 - foot;
                next = t + 1.0;
            }
            t += 0.01;
            r.tick(t, 0.01);
        }
        assert!(matches!(r.stage, Stage::Under { .. }));
        assert!(r.x < 1.0);
    }

    /// A newcomer's first go carries a few metres: a steady alternating three taps a second gets past
    /// 2 m (it crosses), and so do eight taps a second on one spot (the first metres forgive the same
    /// foot twice) before the mash runs out after them.
    #[test]
    fn a_first_go_carries() {
        for (gap, alternate) in [(1.0 / 3.0, true), (0.125, false), (0.3, false)] {
            let mut r = Run::new();
            let (mut t, mut next, mut foot, mut furthest) = (0.0, 0.0, 0, 0.0_f64);
            while t < 60.0 && r.ended().is_none() {
                if t >= next {
                    r.step(foot, t);
                    if alternate {
                        foot = 1 - foot;
                    }
                    next = t + gap;
                }
                t += 0.01;
                r.tick(t, 0.01);
                furthest = furthest.max(r.x);
            }
            assert!(
                furthest > 2.0,
                "gap {gap} alternate {alternate}: {furthest}"
            );
            if !alternate {
                assert!(
                    matches!(r.stage, Stage::Under { .. }) && r.x < 4.0,
                    "{}",
                    r.x
                );
            }
        }
    }

    /// One step left too late in a good run drags a foot but doesn't end the go.
    #[test]
    fn one_late_step_is_survived() {
        let mut r = Run::new();
        let (mut t, mut next, mut foot, mut i) = (0.0, 0.0, 0, 0);
        while t < 12.0 && r.ended().is_none() {
            if t >= next {
                let c = closes(r.x);
                r.step(foot, t);
                foot = 1 - foot;
                next = t + c * if i == 18 { 1.18 } else { 0.64 };
                i += 1;
            }
            t += 0.01;
            r.tick(t, 0.01);
        }
        assert!(r.ended().is_none() && r.x > 2.5, "{:?} {}", r.stage, r.x);
    }

    /// A go the lizard runs by itself, across or under, leaves the reader's furthest, its flag and their
    /// best streak where they were.
    #[test]
    fn its_own_goes_dont_count() {
        for gap in [0.66, 2.0] {
            let mut r = Run::new();
            r.best = 1.5;
            r.best_streak = 2;
            r.counts = false;
            let (mut t, mut next, mut foot) = (0.0, 0.0, 0);
            while t < 60.0 && r.ended().is_none() {
                if t >= next {
                    let g = closes(r.x) * gap;
                    r.step(foot, t);
                    foot = 1 - foot;
                    next = t + g;
                }
                t += 0.01;
                r.tick(t, 0.01);
            }
            assert!(r.ended().is_some(), "gap {gap}");
            if gap < 1.0 {
                assert!(matches!(r.stage, Stage::Across { .. }), "{:?}", r.stage);
            }
            assert_eq!(
                (r.best, r.best_streak, r.best_t),
                (1.5, 2, -100.0),
                "gap {gap}"
            );
        }
    }

    /// Without its stroke it can't stay up however well it steps; grown, it sinks within a few metres.
    #[test]
    fn switches_bite() {
        for sw in [0, 2] {
            let mut r = Run::new();
            r.on[sw] = false;
            let (mut t, mut next, mut foot) = (0.0, 0.0, 0);
            while t < 60.0 && r.ended().is_none() {
                if t >= next {
                    let gap = closes(r.x) * 0.55;
                    r.step(foot, t);
                    foot = 1 - foot;
                    next = t + gap;
                }
                t += 0.01;
                r.tick(t, 0.01);
            }
            assert!(matches!(r.stage, Stage::Under { .. }), "switch {sw}");
            assert!(r.x < 4.0, "switch {sw}: {}", r.x);
        }
    }

    /// Runs a good go in frames from `t0` for `secs`, a step every two thirds of a window (a reader's
    /// touch, coming between frames), returning the events.
    fn go(r: &mut Run, t0: f64, secs: f64, foot: &mut usize, next: &mut f64) -> Vec<Event> {
        let mut t = t0;
        while t < t0 + secs {
            *next += r.rebase(t);
            r.tick(t, 1.0 / 60.0);
            if t >= *next {
                let g = closes(r.x) * 0.66;
                r.step(*foot, t);
                *foot = 1 - *foot;
                *next = t + g;
            }
            t += 1.0 / 60.0;
        }
        std::mem::take(&mut r.events)
    }

    fn bad(e: &[Event]) -> bool {
        e.iter().any(|e| {
            matches!(
                e,
                Event::Caught { .. } | Event::Stumble { .. } | Event::Sink { .. }
            )
        })
    }

    /// The phone slept a minute mid-run: back, no foot was left in the water all that time, and the
    /// go goes on as it was.
    #[test]
    fn back_from_the_background_takes_up_where_it_was() {
        let mut r = Run::new();
        let (mut foot, mut next) = (0, 0.0);
        assert!(!bad(&go(&mut r, 0.0, 3.0, &mut foot, &mut next)));
        let (x, h) = (r.x, r.h);
        // its rhythm comes back with the clock
        let e = go(&mut r, 63.0, 0.05, &mut foot, &mut next);
        assert!(!bad(&e), "{e:?}");
        assert_eq!(r.stage, Stage::Run);
        assert!(
            (r.x - x).abs() < 0.2 && (r.h - h).abs() < 0.2,
            "{x} {h} to {} {}",
            r.x,
            r.h
        );
        assert!(!bad(&go(&mut r, 63.05, 2.0, &mut foot, &mut next)));
    }

    /// Its first frame comes five minutes into the host's clock, mid-run: as calm as from nought.
    #[test]
    fn opening_late_on_the_hosts_clock_is_as_from_nought() {
        let mut r = Run::new();
        let (mut foot, mut next) = (0, 0.0);
        go(&mut r, 0.0, 2.0, &mut foot, &mut next);
        // the toy's opening: its clock begins at nought with the shell's
        let now = r.t;
        r.shift(-now);
        next -= now;
        let e = go(&mut r, 300.0, 2.0, &mut foot, &mut next);
        assert!(!bad(&e), "{e:?}");
        assert!(e.iter().any(|e| matches!(e, Event::Step { .. })));
    }
}
