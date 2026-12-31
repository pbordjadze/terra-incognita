//! The hush and the count: how long since the last burst began, a player's male turned away from for waving
//! out of step, and each male's visits this low tide (the beach's own, against which a seat must win).
use super::{Beach, Doing, Said, SPURNED_S};
use std::f32::consts::PI;

impl Beach {
    /// Every female walking to male i turns away from him and passes him by a while.
    pub(super) fn spurn(&mut self, i: usize) {
        let t = self.t;
        for fe in &mut self.females {
            if fe.doing == Doing::Walk && fe.target == i && fe.pull > 0.0 {
                fe.pull = 0.0;
                fe.passed = (i, t + SPURNED_S);
                fe.heading += PI * 0.8;
            }
        }
        self.said.push(Said::OutOfStep { male: i });
    }

    /// The seat of the male female `f` is walking to now, if she is walking to a seat's.
    pub fn walking_to(&self, f: usize) -> Option<usize> {
        let fe = self.females.get(f)?;
        if fe.doing != Doing::Walk || fe.pull <= 0.0 {
            return None;
        }
        self.males.get(fe.target)?.seat
    }

    /// How long since the last burst began (seconds): once past `QUIET`, the next wave leads.
    pub fn hush(&self) -> f32 {
        self.t - self.last_wave
    }

    /// A new low tide's count: no male has had a visit.
    pub fn clear_visits(&mut self) {
        self.visits = vec![0; self.males.len()];
    }

    /// The most visits any male the beach plays has had (its own, and the seats no finger plays).
    pub fn beach_best(&self) -> (u32, Option<usize>) {
        let best = (0..self.males.len())
            .filter(|&i| !self.males[i].human)
            .max_by_key(|&i| self.visits.get(i).copied().unwrap_or(0));
        let n = best.and_then(|i| self.visits.get(i).copied()).unwrap_or(0);
        (n, best.filter(|_| n > 0))
    }
}
