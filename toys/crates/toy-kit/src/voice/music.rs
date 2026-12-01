//! Sound computed the way Bell Labs computed it from 1957, in Max Mathews' MUSIC programs: unit
//! generators wired by hand, chiefly an oscillator that steps through a stored function table (`Osc`
//! over a `Table`), the same oscillator used slowly as an envelope, and a random generator (`Rand`).
//! Pure, exact and a little cold. What is attested and what is our reading: `docs/voices.md`.

use super::Noise;

/// A stored function: one cycle of a wave, or an envelope's shape, as a table of numbers.
#[derive(Clone, Debug)]
pub struct Table(Vec<f32>);

/// The tables' length.
pub const LEN: usize = 512;

impl Table {
    /// A wave as a sum of harmonics: `amps[k]` the strength of harmonic k + 1, peak set to one.
    pub fn harmonics(amps: &[f32]) -> Table {
        let mut t: Vec<f32> = (0..LEN)
            .map(|i| {
                let x = i as f32 / LEN as f32;
                amps.iter()
                    .enumerate()
                    .map(|(k, a)| a * (std::f32::consts::TAU * (k + 1) as f32 * x).sin())
                    .sum()
            })
            .collect();
        let peak = t.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
        t.iter_mut().for_each(|v| *v /= peak);
        Table(t)
    }
    /// An envelope from straight segments: (where, 0..1 of the table; level) points, in order.
    pub fn segments(points: &[(f32, f32)]) -> Table {
        let t = (0..LEN)
            .map(|i| {
                let x = i as f32 / (LEN - 1) as f32;
                let mut y = points.first().map_or(0.0, |p| p.1);
                for w in points.windows(2) {
                    let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                    if x >= x0 && x <= x1 {
                        y = y0 + (y1 - y0) * (x - x0) / (x1 - x0).max(1e-6);
                    }
                }
                if let Some(last) = points.last() {
                    if x > last.0 {
                        y = last.1;
                    }
                }
                y
            })
            .collect();
        Table(t)
    }
    fn at(&self, phase: f32) -> f32 {
        // truncated, not interpolated: the oscillator reads the entry it is on
        self.0[((phase * LEN as f32) as usize).min(LEN - 1)]
    }
}

/// The oscillator: steps through a table at `hz` cycles a second, scaled by `amp`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Osc {
    phase: f32,
}

impl Osc {
    pub fn tick(&mut self, table: &Table, hz: f32, amp: f32, sr: f32) -> f32 {
        let y = table.at(self.phase) * amp;
        self.phase = super::settled((self.phase + hz / sr).rem_euclid(1.0));
        y
    }
}

/// An oscillator run once through an envelope table over `dur` seconds, then silent (a note's life).
#[derive(Clone, Copy, Debug)]
pub struct Once {
    t: f32,
    dur: f32,
}

impl Default for Once {
    fn default() -> Self {
        Once { t: 1.0, dur: 1.0 }
    }
}

impl Once {
    pub fn start(&mut self, dur: f32) {
        *self = Once {
            t: 0.0,
            dur: dur.max(1e-3),
        };
    }
    pub fn sounding(&self) -> bool {
        self.t < 1.0
    }
    pub fn tick(&mut self, table: &Table, sr: f32) -> f32 {
        if self.t >= 1.0 {
            return 0.0;
        }
        let y = table.at(self.t);
        self.t += 1.0 / (self.dur * sr);
        y
    }
}

/// The random generator: a new random value `hz` times a second, joined by straight lines.
#[derive(Clone, Copy, Debug)]
pub struct Rand {
    noise: Noise,
    from: f32,
    to: f32,
    t: f32,
}

impl Rand {
    pub fn new(seed: u32) -> Rand {
        Rand {
            noise: Noise::new(seed),
            from: 0.0,
            to: 0.0,
            t: 1.0,
        }
    }
    pub fn tick(&mut self, hz: f32, sr: f32) -> f32 {
        if hz.is_finite() {
            self.t += hz.max(0.0) / sr;
        }
        if self.t >= 1.0 {
            self.t -= self.t.floor();
            self.from = self.to;
            self.to = self.noise.white();
        }
        self.from + (self.to - self.from) * self.t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sine_table_oscillates_at_its_pitch() {
        let sine = Table::harmonics(&[1.0]);
        let mut o = Osc::default();
        let ys: Vec<f32> = (0..48_000)
            .map(|_| o.tick(&sine, 100.0, 1.0, 48_000.0))
            .collect();
        let ups = ys.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((99..=101).contains(&ups), "{ups}");
    }

    #[test]
    fn an_envelope_runs_once() {
        let env = Table::segments(&[(0.0, 0.0), (0.1, 1.0), (1.0, 0.0)]);
        let mut n = Once::default();
        n.start(0.1);
        let ys: Vec<f32> = (0..9600).map(|_| n.tick(&env, 48_000.0)).collect();
        assert!(ys.iter().fold(0.0f32, |m, v| m.max(*v)) > 0.95);
        assert!(!n.sounding());
        assert_eq!(*ys.last().unwrap(), 0.0);
    }
}
