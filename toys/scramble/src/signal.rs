//! The lights, cycling by themselves: every way's cars stopped together and people crossing from every
//! corner (the walk, then its flashing end), then the cars' turn while the corners fill. Shibuya gives
//! people about 40 to 50 seconds (SOURCES.md); the cars' turn is shortened here, so the crowd comes round
//! sooner than the real two minutes.

/// How long people walk, how long the walk light flashes, how long the cars go (s).
pub const WALK_S: f32 = 38.0;
pub const FLASH_S: f32 = 6.0;
pub const CARS_S: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Walk,
    Flash,
    Cars,
}

pub struct Signal {
    pub phase: Phase,
    /// when the phase began (the toy's seconds)
    pub since: f32,
    /// how many walks have begun: each begins a fresh sheet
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
            Phase::Cars => Phase::Walk,
        };
        self.set(next, t)
    }

    /// Changes the lights now (a finger on a corner): the cars stop and people go, or the walk ends.
    pub fn change(&mut self, t: f32) -> bool {
        match self.phase {
            Phase::Walk => self.set(Phase::Flash, t),
            Phase::Flash | Phase::Cars => self.set(Phase::Walk, t),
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

    /// The walk lamp: lit, or blinking as it flashes (0 or 1).
    pub fn walk_lamp(&self, t: f32) -> bool {
        match self.phase {
            Phase::Walk => true,
            Phase::Flash => ((t - self.since) * 2.0).fract() >= 0.5,
            Phase::Cars => false,
        }
    }

    /// Seconds into the current phase.
    pub fn age(&self, t: f32) -> f32 {
        t - self.since
    }
}
