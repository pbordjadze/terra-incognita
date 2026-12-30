//! The shared clock: the dish, the water and the reef step `STEP_HZ` times a second of the night's clock
//! (the keeper's, which every friend follows), not of the frame's, so two phones that see the same night step
//! it alike; and a night's dish laid the same on every phone.

use crate::dye::Light;
use crate::{draw, night, water, Spawning, STEP_HZ};

impl Spawning {
    /// The dish at a night's beginning, the same on every phone: the water as the dawn left it, easing into
    /// the dusk (the dawn's wiped the last of the oil), a few drops opening in it as the hand lays them, and on the first
    /// night already stirred, as if the show had been running.
    pub(crate) fn open_dish(&mut self) {
        let first = self.night.round == 0 && self.night.t == night::OPENING_S;
        if first {
            self.shown = Light {
                sun: self.night.sun(),
                dawn: 0.0,
            };
        }
        self.dye.oil.clear();
        if first {
            self.dye.fill(self.shown);
        }
        self.stepped = (self.clock() * STEP_HZ) as u32;
        self.next_drop = 3.0;
        self.next_rock = 1.5;
        self.blooms.clear();
        self.pending.clear();
        self.flares.clear();
        for (k, (x, y, r)) in [
            (0.22, 0.36, 4.2),
            (0.7, 0.5, 5.0),
            (0.45, 0.66, 3.4),
            (0.82, 0.3, 2.8),
            (0.3, 0.55, 2.2),
            (0.6, 0.27, 2.0),
        ]
        .into_iter()
        .enumerate()
        {
            let dye = draw::REEF_DYES[k % draw::REEF_DYES.len()];
            self.dye.oil.pour(x, y, dye, r, !first);
        }
        if first {
            self.dye.t = self.stir_clock();
            for _ in 0..40 {
                self.dye.step(0.1, self.shown, 0.0, true);
            }
        }
    }

    /// Tonight's clock (seconds since its sunset, the dawn's after it).
    pub(crate) fn clock(&self) -> f32 {
        self.night.t + self.dawn.unwrap_or(0.0)
    }

    /// The eddies' clock: the night's, carried on from night to night.
    fn stir_clock(&self) -> f32 {
        (self.night.round % 1000) as f32 * 61.0 + self.clock()
    }

    /// One step of the shared clock: the reef sets and lets go, the bundles rise, the dish is stirred.
    pub(crate) fn step_world(&mut self, dt: f32) -> water::Heard {
        // (the step's own time, not the frame's, for everything the step reads of the night)
        let frame_t = self.night.t;
        if self.dawn.is_none() {
            self.night.t = self.stepped as f32 / STEP_HZ;
        }
        let heard = self.step_at(dt);
        self.night.t = frame_t;
        heard
    }

    fn step_at(&mut self, dt: f32) -> water::Heard {
        self.water.steps = self.stepped as u64;
        self.nudge_fish();
        self.due_hands();
        self.tend(dt);
        let goal = self.light();
        // (slowly, so the dawn's pale water and the next dusk dissolve into each other over seconds)
        let k = (dt * 0.2).min(1.0);
        self.shown.sun += (goal.sun - self.shown.sun) * k;
        self.shown.dawn += (goal.dawn - self.shown.dawn) * k;
        self.water.fill_up = self.rules.fill;
        self.water.cross = self.rules.cross;
        let pts = self.points();
        let before = self
            .reef
            .iter()
            .map(|c| c.emitting > 0.0)
            .collect::<Vec<_>>();
        let emitted = self.water.emit(&mut self.reef, dt, pts);
        let light = match self.dawn {
            Some(_) => self.sun(),
            None => self.night.light(),
        };
        self.water.settling = self.dawn.is_some();
        if self.water.settling {
            self.water.dawn(dt);
        }
        let heard = self.water.step(dt, light, pts[1] / pts[0].max(1.0));
        self.dish(dt, &emitted, &before);
        self.dye.t = self.stir_clock();
        self.dye.step(
            dt,
            self.shown,
            self.water.current + self.water.wind,
            self.motion,
        );
        heard
    }
}
