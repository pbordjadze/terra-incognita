//! The Light Prop's machine, laid over the strait as a second exposure (`film.wgsl`, `machine`).
//!
//! Moholy-Nagy's Prop turned a perforated, polished disc, rods, a glass spiral and wire netting in front of
//! bulbs switched by a drum, and threw their light and hard shadows on a wall; *Lichtspiel* films them and lays
//! one shot over another. Here the turning plate is a close-up of the crystals over the strait: it follows the
//! pillar whose crystals flash most, flares as they flash, spins as a falling plate flutters, and at each of
//! the drum's phases glides to a new place and size and turns the other way, so the superimposition sweeps.
//! A gust (a shake) prints a few frames as the negative, as the film has a brief negative passage.

/// How strongly the machine is laid over the strait while the drum turns, and while a finger plays.
const WEIGHT_DRUM: f32 = 0.6;
const WEIGHT_PLAY: f32 = 0.25;
/// How long a gust's negative lasts (s).
const NEGATIVE: f32 = 0.25;

/// What the lab needs to draw the machine this frame (shares of the screen; radians).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub weight: f32,
    pub centre: [f32; 2],
    pub radius: f32,
    pub spin: f32,
    pub squash: f32,
    pub flare: f32,
    pub negative: bool,
    pub net: f32,
}

pub struct Machine {
    weight: f32,
    centre: [f32; 2],
    radius: f32,
    spin: f32,
    turn: f32,
    net: f32,
    flare: f32,
    negative: f32,
    phase: usize,
    t: f32,
}

impl Default for Machine {
    fn default() -> Self {
        Machine {
            weight: WEIGHT_DRUM,
            centre: [0.5, 0.3],
            radius: 0.42,
            spin: 0.0,
            turn: 1.0,
            net: 0.0,
            flare: 0.0,
            negative: 0.0,
            phase: usize::MAX,
            t: 0.0,
        }
    }
}

/// Where the drum's phase `n` puts the plate: its centre (share of the screen) and radius (share of the width).
fn berth(n: usize) -> ([f32; 2], f32) {
    let f = n as f32;
    let x = 0.5 + 0.22 * (f * 2.4).sin();
    let y = 0.3 + 0.07 * (f * 1.3).cos();
    ([x, y], 0.36 + 0.14 * ((n * 7 % 3) as f32 / 2.0))
}

impl Machine {
    /// A gust: the negative's few frames.
    pub fn gust(&mut self) {
        self.negative = NEGATIVE;
    }

    /// `drum` is the drum's phase while it turns; `toward` the share across the screen of the pillar flashing
    /// most and `flash` how much; `slow` for Reduce Motion.
    pub fn step(
        &mut self,
        dt: f32,
        drum: Option<usize>,
        toward: Option<f32>,
        flash: f32,
        slow: bool,
    ) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        let k = |tau: f32| 1.0 - (-dt / tau).exp();
        let want = if drum.is_some() {
            WEIGHT_DRUM
        } else {
            WEIGHT_PLAY
        };
        self.weight += (want - self.weight) * k(1.0);
        let n = drum.unwrap_or(self.phase.min(31));
        if drum.is_some() && n != self.phase {
            self.phase = n;
            self.turn = if n.is_multiple_of(2) { 1.0 } else { -1.3 };
        }
        let (mut c, r) = berth(n);
        if let Some(x) = toward.filter(|x| x.is_finite()) {
            c[0] = c[0] * 0.5 + x.clamp(0.3, 0.7) * 0.5;
        }
        let glide = k(1.6);
        self.centre[0] += (c[0] - self.centre[0]) * glide;
        self.centre[1] += (c[1] - self.centre[1]) * glide;
        self.radius += (r - self.radius) * glide;
        let rate = if slow { 0.12 } else { 0.55 };
        self.spin = (self.spin + self.turn * rate * dt) % std::f32::consts::TAU;
        self.net = (self.net - self.turn * rate * 0.6 * dt) % std::f32::consts::TAU;
        let f = if flash.is_finite() {
            flash.clamp(0.0, 3.0)
        } else {
            0.0
        };
        self.flare += (f - self.flare) * k(if f > self.flare { 0.05 } else { 0.4 });
        self.negative = (self.negative - dt).max(0.0);
    }

    pub fn play(&self, slow: bool) -> Play {
        Play {
            weight: self.weight,
            centre: self.centre,
            radius: self.radius,
            spin: self.spin,
            squash: 0.5 + 0.22 * (self.t * if slow { 0.1 } else { 0.45 }).sin(),
            flare: self.flare,
            negative: self.negative > 0.0 && !slow,
            net: self.net,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_finite_and_on_screen() {
        let mut m = Machine::default();
        for i in 0..2000 {
            let dt = [0.016, 1e9, f32::NAN, 0.0][i % 4];
            m.step(dt, Some(i / 7), Some(f32::NAN), f32::INFINITY, false);
            let p = m.play(false);
            assert!(p.spin.is_finite() && p.flare.is_finite() && p.weight.is_finite());
            assert!((0.0..=1.0).contains(&p.centre[0]) && (0.0..=1.0).contains(&p.centre[1]));
        }
    }
}
