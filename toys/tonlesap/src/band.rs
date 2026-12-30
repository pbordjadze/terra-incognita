//! The instruments, each a few struck resonators (a mode a two-pole resonator, rung by one sample): the
//! roneat ek's bars, the kong vong's bossed gongs, the skor thom's drum, the chhing's little cymbals, and the
//! knocks of the river (an oar on its thole, the shutter). None allocates once made.

use std::f32::consts::TAU;

/// One mode: rings at `hz`, falls 60 dB in `decay` seconds.
#[derive(Clone, Copy, Default)]
pub struct Mode {
    y: [f32; 2],
    a1: f32,
    a2: f32,
    gain: f32,
}

impl Mode {
    pub fn tune(&mut self, hz: f32, decay: f32, sr: f32) {
        let w = TAU * hz.clamp(10.0, sr * 0.45) / sr;
        let r = (-6.9 / (decay.max(0.005) * sr)).exp();
        self.a1 = 2.0 * r * w.cos();
        self.a2 = -r * r;
        self.gain = w.sin();
    }
    pub fn tick(&mut self, x: f32) -> f32 {
        let y = self.a1 * self.y[0] + self.a2 * self.y[1] + x * self.gain;
        self.y = [toy_kit::voice::settled(toy_kit::voice::rest(y)), self.y[0]];
        y
    }
    pub fn quiet(&self) -> bool {
        self.y[0].abs() < 1e-6 && self.y[1].abs() < 1e-6
    }
}

/// A set of modes struck together: each (ratio to the fundamental, level, decay in seconds).
#[derive(Clone, Copy)]
pub struct Struck<const N: usize> {
    modes: [Mode; N],
    levels: [f32; N],
    kick: f32,
}

impl<const N: usize> Default for Struck<N> {
    fn default() -> Self {
        Struck {
            modes: [Mode::default(); N],
            levels: [0.0; N],
            kick: 0.0,
        }
    }
}

impl<const N: usize> Struck<N> {
    pub fn strike(&mut self, hz: f32, amp: f32, shape: &[(f32, f32, f32); N], sr: f32) {
        for (i, &(ratio, level, decay)) in shape.iter().enumerate() {
            self.modes[i].tune(hz * ratio, decay, sr);
            self.levels[i] = level;
        }
        self.kick = amp;
    }
    pub fn tick(&mut self) -> f32 {
        let x = std::mem::take(&mut self.kick);
        let mut out = 0.0;
        for (m, l) in self.modes.iter_mut().zip(self.levels.iter()) {
            out += m.tick(x * l);
        }
        out
    }
    pub fn quiet(&self) -> bool {
        self.kick == 0.0 && self.modes.iter().all(|m| m.quiet())
    }
}

/// The roneat ek's bar (bamboo or hard wood, a wax-and-lead mallet): a free bar's overtones, 2.76 and 5.40
/// times the note, dying fast; the mallet's knock is the short highest mode.
pub const BAR: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 0.9),
    (2.756, 0.35, 0.28),
    (5.404, 0.12, 0.09),
    (9.0, 0.25, 0.012),
];
/// A kong vong gong, bossed bronze: a hum, its strike tone a little sharp of twice it, a shimmer.
pub const GONG: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 3.5),
    (2.03, 0.55, 2.4),
    (2.94, 0.3, 1.6),
    (4.12, 0.15, 0.9),
];
/// The skor thom, a big barrel drum struck with sticks: a low thump and its head's overtone.
pub const DRUM: [(f32, f32, f32); 3] = [(1.0, 1.0, 0.45), (1.58, 0.5, 0.25), (2.9, 0.25, 0.05)];
/// The chhing, two small cymbals: open, they ring ("chhing"); closed, they choke ("chhap").
pub const CHHING: [(f32, f32, f32); 4] = [
    (1.0, 0.6, 0.7),
    (1.47, 0.5, 0.55),
    (2.09, 0.4, 0.4),
    (2.71, 0.3, 0.3),
];
pub const CHHAP: [(f32, f32, f32); 4] = [
    (1.0, 0.6, 0.06),
    (1.47, 0.5, 0.05),
    (2.09, 0.4, 0.04),
    (2.71, 0.3, 0.03),
];
/// A wooden knock (an oar on its thole, the shutter's blade): one dull mode and a click.
pub const KNOCK: [(f32, f32, f32); 2] = [(1.0, 1.0, 0.07), (3.1, 0.4, 0.02)];

/// The Khmer scale in theory: seven equal steps to the octave. The roneat's melodies keep to five of them.
pub const PENTA: [i32; 5] = [0, 1, 2, 4, 5];

/// The frequency of pentatonic position `p` (0 the lowest; five to an octave of seven equal steps) above
/// `root`.
pub fn pitch(root: f32, p: i32) -> f32 {
    let octave = p.div_euclid(5);
    let step = PENTA[p.rem_euclid(5) as usize] + 7 * octave;
    root * 2f32.powf(step as f32 / 7.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_struck_bar_rings_and_dies() {
        let mut b: Struck<4> = Struck::default();
        b.strike(523.0, 1.0, &BAR, 48_000.0);
        let mut peak: f32 = 0.0;
        for _ in 0..4_800 {
            peak = peak.max(b.tick().abs());
        }
        assert!(peak > 0.05);
        for _ in 0..240_000 {
            b.tick();
        }
        assert!(b.quiet());
    }

    #[test]
    fn five_positions_make_an_octave() {
        assert!((pitch(500.0, 5) - 1000.0).abs() < 0.01);
        assert!(pitch(500.0, 3) > pitch(500.0, 2));
    }
}
