//! The hush and the count: how long since the last burst began, a player's male turned away from for waving
//! out of step, and each male's visits this low tide (the beach's own, against which a seat must win).
use super::{Beach, Doing, Female, Said, FLEE_S, SPURNED_S};

impl Beach {
    /// Every female walking to male i turns away from him and passes him by a while; if none was, the one
    /// nearest him does, so the whole table sees a wave out of step answered: she wheels round and hurries
    /// off, scuffing the mud.
    pub(super) fn spurn(&mut self, i: usize) {
        let (t, u) = (self.t, self.u);
        let him = self.males[i].pos;
        let away = |fe: &Female| {
            let d = [fe.pos[0] - him[0], fe.pos[1] - him[1]];
            (d[0].hypot(d[1]), d[1].atan2(d[0]))
        };
        let mut any = false;
        for fe in &mut self.females {
            if fe.doing == Doing::Walk && fe.target == i && fe.pull > 0.0 {
                fe.pull = 0.0;
                fe.passed = (i, t + SPURNED_S);
                fe.flee = (t + FLEE_S, away(fe).1);
                any = true;
            }
        }
        if !any {
            let near = (0..self.females.len())
                .filter(|&f| self.females[f].doing == Doing::Walk)
                .map(|f| (f, away(&self.females[f])))
                .filter(|(_, (d, _))| *d < 9.0 * u)
                .min_by(|a, b| a.1 .0.total_cmp(&b.1 .0));
            if let Some((f, (_, ang))) = near {
                let fe = &mut self.females[f];
                fe.pull = 0.0;
                fe.passed = (i, t + SPURNED_S);
                fe.flee = (t + FLEE_S, ang);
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
