//! The loop the element toys share, after the owner's phone game Wrong Way: a car driven the wrong way
//! into oncoming traffic. Here a creature goes where everything else flees (a kite into a grass fire, a
//! goby up a waterfall, a frigatebird into a cloud, a beetle up an avalanching dune), and the flow pours at
//! it. Each toy keeps its own world; this crate keeps the run:
//!
//! - one thumb steers: wherever it is across the screen is where the creature heads, no faster than it can
//!   cross the view in `Feel::cross` seconds, and it keeps that line when the thumb lifts;
//! - the creature goes forward faster and faster (`Feel::start` to `Feel::top` metres a second);
//! - a near thing passed (a catch, a shave) counts, and those that come within `Feel::chain` seconds of
//!   each other make a chain;
//! - one hit ends the run; a touch after that runs again at once (Wrong Way's "tap anywhere: one more");
//! - before the first touch, and a while after a run ends untouched, the toy's own pilot flies it, so
//!   something is already happening (the card in Terra shows it live); a touch takes over in mid-flight.
//!
//! No clock and no randomness of its own: the toy calls `step` with its `dt` and tells the run what its
//! world did (`near`, `hit`).

/// How a creature moves and how a run grows. Distances in metres, times in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    /// how far either side of the middle it may go
    pub half_width: f64,
    /// seconds to cross the whole width at full steering
    pub cross: f64,
    /// forward speed at the start and at most, and the seconds it takes to get most of the way there
    pub start: f64,
    pub top: f64,
    pub ramp: f64,
    /// seconds between near passes that still make one chain
    pub chain: f64,
    /// seconds after a hit before a touch runs again (so the touch that hit isn't the one that restarts)
    pub settle: f64,
    /// seconds a finished run waits untouched before the pilot flies again
    pub idle: f64,
}

/// Who is flying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pilot {
    /// the toy's own, before anyone touches and after a run is left alone
    Own,
    /// the reader's thumb
    Thumb,
}

/// Where a run is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    Going,
    /// hit at this run time; `x` is where
    Over {
        at: f64,
    },
}

/// What happened, for the picture, the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a run began (`thumb`: the reader's)
    Start { thumb: bool },
    /// a near pass: how near (0 touching .. 1 just counted) and how long the chain is now
    Near { how: f64, chain: u32 },
    /// the run ended; `best` if it was the reader's longest yet
    Hit { best: bool },
}

#[derive(Clone, Debug)]
pub struct Run {
    pub feel: Feel,
    pub pilot: Pilot,
    pub stage: Stage,
    /// across (m, 0 the middle) and its speed across (m/s), where the thumb points, and forward speed (m/s)
    pub x: f64,
    pub vx: f64,
    pub target: f64,
    pub speed: f64,
    /// seconds and metres into this run
    pub t: f64,
    pub dist: f64,
    /// near passes this run, the chain now and the run's longest, and when the last came
    pub nears: u32,
    pub chain: u32,
    pub best_chain: u32,
    last_near: f64,
    /// the reader's longest run (m) and most near passes in one run, kept across runs
    pub best: f64,
    pub best_nears: u32,
    /// how many runs the reader has started
    pub runs: u32,
    events: Vec<Event>,
}

impl Run {
    pub fn new(feel: Feel) -> Run {
        Run {
            feel,
            pilot: Pilot::Own,
            stage: Stage::Going,
            x: 0.0,
            vx: 0.0,
            target: 0.0,
            speed: feel.start,
            t: 0.0,
            dist: 0.0,
            nears: 0,
            chain: 0,
            best_chain: 0,
            last_near: -99.0,
            best: 0.0,
            best_nears: 0,
            runs: 0,
            events: Vec::new(),
        }
    }

    pub fn going(&self) -> bool {
        self.stage == Stage::Going
    }

    /// Seconds since the run ended (0 while going).
    pub fn since_over(&self) -> f64 {
        match self.stage {
            Stage::Over { at } => (self.t - at).max(0.0),
            Stage::Going => 0.0,
        }
    }

    /// A new run from where it is now (the world carries on; only the count starts again).
    pub fn begin(&mut self, pilot: Pilot) {
        self.pilot = pilot;
        self.stage = Stage::Going;
        self.t = 0.0;
        self.dist = 0.0;
        self.speed = self.feel.start;
        self.nears = 0;
        self.chain = 0;
        self.best_chain = 0;
        self.last_near = -99.0;
        self.vx = 0.0;
        if pilot == Pilot::Thumb {
            self.runs = self.runs.saturating_add(1);
        }
        self.events.push(Event::Start {
            thumb: pilot == Pilot::Thumb,
        });
    }

    /// A finger came down or moved at `x` across (m). Returns true when the touch started a run (so the
    /// toy can tell a restart from steering).
    pub fn thumb(&mut self, x: f64, down: bool) -> bool {
        let w = self.feel.half_width;
        let x = if x.is_finite() {
            x.clamp(-w, w)
        } else {
            self.x
        };
        match (self.stage, self.pilot) {
            (Stage::Going, Pilot::Own) if down => {
                // a touch takes over in mid-flight: a run of the reader's begins here
                self.begin(Pilot::Thumb);
                self.target = x;
                true
            }
            (Stage::Over { .. }, _) if down && self.since_over() >= self.feel.settle => {
                self.begin(Pilot::Thumb);
                self.target = x;
                true
            }
            (Stage::Going, Pilot::Thumb) => {
                self.target = x;
                false
            }
            _ => false,
        }
    }

    /// The toy's pilot asks to head for `x` (only heard while it flies).
    pub fn steer_own(&mut self, x: f64) {
        if self.pilot == Pilot::Own && x.is_finite() {
            let w = self.feel.half_width;
            self.target = x.clamp(-w, w);
        }
    }

    /// One step: the creature moves toward the thumb's line and forward. Returns metres gone forward.
    pub fn step(&mut self, dt: f64) -> f64 {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        match self.stage {
            Stage::Going => {
                let f = &self.feel;
                let cap = 2.0 * f.half_width / f.cross.max(0.05);
                let want = ((self.target - self.x) * 9.0).clamp(-cap, cap);
                // a little weight: it turns toward the line, it doesn't teleport onto it
                let k = 1.0 - (-dt * 18.0).exp();
                self.vx += (want - self.vx) * k;
                self.x = (self.x + self.vx * dt).clamp(-f.half_width, f.half_width);
                let u = 1.0 - (-self.t / f.ramp.max(1.0)).exp();
                self.speed = f.start + (f.top - f.start) * u;
                let d = self.speed * dt;
                self.dist += d;
                d
            }
            Stage::Over { .. } => {
                self.vx *= (-dt * 3.0).exp();
                // the reader's run waits for a touch a while; the toy's own kite comes again soon
                let wait = match self.pilot {
                    Pilot::Thumb => self.feel.idle,
                    Pilot::Own => self.feel.settle * 3.0,
                };
                if self.since_over() > wait {
                    self.begin(Pilot::Own);
                }
                0.0
            }
        }
    }

    /// The world says the creature passed something near (`how`: 0 touching .. 1 just within reach).
    pub fn near(&mut self, how: f64) {
        if !self.going() {
            return;
        }
        self.chain = if self.t - self.last_near <= self.feel.chain {
            self.chain + 1
        } else {
            1
        };
        self.last_near = self.t;
        self.nears += 1;
        self.best_chain = self.best_chain.max(self.chain);
        self.events.push(Event::Near {
            how: how.clamp(0.0, 1.0),
            chain: self.chain,
        });
    }

    /// The world says the creature was hit: the run ends.
    pub fn hit(&mut self) {
        if !self.going() {
            return;
        }
        self.stage = Stage::Over { at: self.t };
        let mine = self.pilot == Pilot::Thumb;
        let best = mine && self.dist > self.best;
        if mine {
            self.best = self.best.max(self.dist);
            self.best_nears = self.best_nears.max(self.nears);
        }
        self.events.push(Event::Hit { best });
    }

    /// The chain's warmth now (1 just after a near pass, falling to 0 as the chain runs out).
    pub fn heat(&self) -> f64 {
        if self.chain == 0 {
            return 0.0;
        }
        (1.0 - (self.t - self.last_near) / self.feel.chain.max(1e-3)).clamp(0.0, 1.0)
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// What a run keeps across launches: the reader's bests and run count.
    pub fn save(&self) -> String {
        format!("{} {} {}", self.best, self.best_nears, self.runs)
    }

    pub fn restore(&mut self, s: &str) {
        // all three words or none: a word that doesn't parse leaves the run as it was
        let v: Vec<f64> = s
            .split_whitespace()
            .map(|w| w.parse().ok().filter(|x: &f64| x.is_finite()))
            .collect::<Option<Vec<f64>>>()
            .unwrap_or_default();
        if v.len() == 3 {
            self.best = v[0].clamp(0.0, 1e7);
            self.best_nears = v[1].clamp(0.0, 1e6) as u32;
            self.runs = v[2].clamp(0.0, 1e9) as u32;
        }
    }
}

#[cfg(test)]
mod tests;
