//! The lights, cycling by themselves: every way's cars stopped together and people crossing from every
//! corner (the walk, then its flashing end), then the cars' turn while the corners fill, then a moment of
//! red every way while the last cars clear the crossing. Shibuya gives
//! people about 40 to 50 seconds (SOURCES.md); the cars' turn is shortened here, so the crowd comes round
//! sooner than the real two minutes.

/// How long people walk, how long the walk light flashes, how long the cars go, and how long it is red
/// every way before people walk again (s).
pub const WALK_S: f32 = 42.0;
pub const FLASH_S: f32 = 6.0;
pub const CARS_S: f32 = 27.0;
pub const CLEAR_S: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Walk,
    Flash,
    Cars,
    /// red every way: the cars clear the crossing before people walk
    Clear,
}

pub struct Signal {
    pub phase: Phase,
    /// when the phase began (the toy's seconds)
    pub since: f32,
    /// how many walks have begun
    pub walks: u32,
}

impl Signal {
    pub fn new(t: f32) -> Signal {
        Signal {
            phase: Phase::Cars,
            since: t,
            walks: 0,
        }
    }

    fn length(&self) -> f32 {
        match self.phase {
            Phase::Walk => WALK_S,
            Phase::Flash => FLASH_S,
            Phase::Cars => CARS_S,
            Phase::Clear => CLEAR_S,
        }
    }

    /// Moves on with time; true when a walk has just begun.
    pub fn step(&mut self, t: f32) -> bool {
        if t - self.since < self.length() {
            return false;
        }
        let next = match self.phase {
            Phase::Walk => Phase::Flash,
            Phase::Flash => Phase::Cars,
            Phase::Cars => Phase::Clear,
            Phase::Clear => Phase::Walk,
        };
        self.set(next, t)
    }

    /// Changes the lights now (a finger on a corner): the walk ends; or the cars are stopped (people go
    /// once the crossing is clear of them); or, with no car moving, people go now.
    pub fn change(&mut self, t: f32) -> bool {
        match self.phase {
            Phase::Walk => self.set(Phase::Flash, t),
            Phase::Cars => self.set(Phase::Clear, t),
            Phase::Flash | Phase::Clear => self.set(Phase::Walk, t),
        }
    }

    fn set(&mut self, p: Phase, t: f32) -> bool {
        self.phase = p;
        self.since = t;
        if p == Phase::Walk {
            self.walks += 1;
        }
        p == Phase::Walk
    }

    /// Whether people may step off the kerb now.
    pub fn go(&self) -> bool {
        self.phase == Phase::Walk
    }

    /// How long people have to cross from now (s): the rest of the walk and its flashing end.
    pub fn left(&self, t: f32) -> f32 {
        match self.phase {
            Phase::Walk => WALK_S - self.age(t) + FLASH_S,
            Phase::Flash => FLASH_S - self.age(t),
            Phase::Cars | Phase::Clear => 0.0,
        }
    }

    /// The stop lamp: lit whenever people may not start across (the cars' turn, and red every way).
    pub fn stop_lamp(&self) -> bool {
        matches!(self.phase, Phase::Cars | Phase::Clear)
    }

    /// The walk lamp: lit, or blinking as it flashes (0 or 1).
    pub fn walk_lamp(&self, t: f32) -> bool {
        match self.phase {
            Phase::Walk => true,
            Phase::Flash => ((t - self.since) * 2.0).fract() >= 0.5,
            Phase::Cars | Phase::Clear => false,
        }
    }

    /// Sets the lights' clock back by `by` seconds.
    pub fn shift(&mut self, by: f32) {
        self.since -= by;
    }

    /// Seconds into the current phase.
    pub fn age(&self, t: f32) -> f32 {
        t - self.since
    }
}
