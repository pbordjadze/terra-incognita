//! The sound: the 1955 film it is drawn after was silent, and its policeman sways to music in the manner
//! of Thai classical dancers, so the river is played as a Thai *piphat* ensemble would play it, made live:
//! - your tap a *ranat ek* bar (rosewood, a hard mallet), doubled at the octave and sounded over a low
//!   bar of the same degree, the tree you tap its note, with the ching's small closed stroke on it;
//! - a friend's tap a *khong wong* kettle gong, bronze and long, with an open ching;
//! - each tree's flashes, when its fireflies flash together, a soft lower bar (*ranat thum*) for that tree,
//!   so a river in many rhythms ripples and a river in one strikes one chord on the beat;
//! - once the river nearly agrees, the *ching*, the small cymbals that keep the ensemble's time, on the
//!   beat: an open "ching" and a closed, damped stroke in turn;
//! - a friend coming, a run of three gongs rising; going, two falling;
//! - a night won, a run up the ranat; and low under it all, water against the boat.
//!
//! The scale is Thai: seven equal steps to the octave (SOURCES.md). Every voice is a few decaying sine
//! modes (a struck bar's or a gong's), from a pool made once, so the audio thread never allocates.

use std::sync::Arc;
use toy_kit::voice::{pan, put, rest, settled, sine, soft, Ear, Noise, OnePole, Pink};
use toy_kit::Synth;

use crate::river::MOST_TREES;

/// What the sound hears from the river (the toy writes, the audio thread reads).
#[derive(Default)]
pub struct Ears {
    /// Taps not yet heard, by the tree they were nearest (yours and friends').
    pub tap: [Ear; MOST_TREES],
    pub friend: [Ear; MOST_TREES],
    /// A tree's fireflies flashed together.
    pub group: [Ear; MOST_TREES],
    /// Each tree's place across the river (-1 left .. 1 right).
    pub pans: [Ear; MOST_TREES],
    /// The beat, when the river nearly agrees (its strength: 2 once the river is one), and a night won.
    pub ching: Ear,
    /// A friend came, or went.
    pub came: Ear,
    pub went: Ear,
    pub won: Ear,
    /// The night's light (1 night, 0 day): the fireflies' voices fade with it.
    pub light: Ear,
}

/// Seven equal steps to the octave.
fn step(base: f32, deg: f32) -> f32 {
    base * (deg / 7.0).exp2()
}

/// The degrees each tree's bar sounds, left to right.
const DEGREES: [f32; MOST_TREES] = [0.0, 2.0, 4.0, 5.0, 7.0];
const RANAT_EK: f32 = 523.0;
const RANAT_THUM: f32 = 196.0;
const KHONG: f32 = 294.0;

const MODES: usize = 5;
const VOICES: usize = 48;

#[derive(Clone, Copy, Default)]
struct Mode {
    hz: f32,
    amp: f32,
    fall: f32,
    phase: f32,
}

#[derive(Clone, Copy, Default)]
struct Voice {
    modes: [Mode; MODES],
    /// The mallet's or the cymbal's noise at the strike, and how fast it dies.
    click: f32,
    click_fall: f32,
    l: f32,
    r: f32,
    /// Seconds to wait before striking (a run's later notes).
    wait: f32,
}

impl Voice {
    fn quiet(&self) -> bool {
        self.wait <= 0.0 && self.click < 1e-5 && self.modes.iter().all(|m| m.amp < 1e-5)
    }
}

/// One kind of struck thing: each mode's ratio to the note, its level and how long it rings (s).
struct Kind {
    modes: [(f32, f32, f32); MODES],
    click: (f32, f32),
}

const BAR: Kind = Kind {
    modes: [
        (1.0, 1.0, 0.6),
        (2.0, 0.42, 0.38),
        (3.94, 0.3, 0.12),
        (5.8, 0.14, 0.06),
        (8.6, 0.06, 0.03),
    ],
    click: (0.6, 0.005),
};
const LOW_BAR: Kind = Kind {
    modes: [
        (1.0, 1.0, 0.55),
        (2.0, 0.2, 0.3),
        (3.1, 0.12, 0.12),
        (5.2, 0.03, 0.05),
        (0.0, 0.0, 0.01),
    ],
    click: (0.12, 0.006),
};
const GONG: Kind = Kind {
    modes: [
        (1.0, 1.0, 1.8),
        (1.004, 0.7, 1.6),
        (1.52, 0.32, 0.9),
        (2.01, 0.42, 1.1),
        (2.93, 0.16, 0.5),
    ],
    click: (0.15, 0.01),
};
/// The ching's few high modes (absolute, Hz: the cymbals are small and thick).
const CHING: Kind = Kind {
    modes: [
        (2380.0, 0.5, 0.9),
        (3311.0, 0.45, 0.8),
        (4527.0, 0.35, 0.6),
        (6012.0, 0.25, 0.45),
        (7340.0, 0.15, 0.3),
    ],
    click: (0.3, 0.003),
};

pub struct Sound {
    ears: Arc<Ears>,
    voices: [Voice; VOICES],
    next: usize,
    noise: Noise,
    pink: Pink,
    water: OnePole,
    lap: f32,
    /// The ching's next stroke open (true) or closed.
    open: bool,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        // (the sine table made here, off the audio thread)
        let _ = sine(0.25);
        Sound {
            ears,
            voices: [Voice::default(); VOICES],
            next: 0,
            noise: Noise::new(0x5e1a),
            pink: Pink::default(),
            water: OnePole::default(),
            lap: 0.0,
            open: true,
        }
    }

    /// Strikes `kind` at `hz` (`abs`: the kind's modes are in Hz already), `level` loud, `ring` times its
    /// length, panned, after `wait` seconds.
    #[allow(clippy::too_many_arguments)] // one strike's whole description, as a player would give it
    fn strike(
        &mut self,
        kind: &Kind,
        hz: f32,
        abs: bool,
        level: f32,
        ring: f32,
        p: f32,
        wait: f32,
        sr: f32,
    ) {
        // the quietest voice gives way when the pool is full
        let i = (0..VOICES)
            .find(|&k| self.voices[(self.next + k) % VOICES].quiet())
            .map_or(self.next, |k| (self.next + k) % VOICES);
        self.next = (i + 1) % VOICES;
        let (l, r) = pan(p);
        let v = &mut self.voices[i];
        for (m, &(ratio, amp, tau)) in v.modes.iter_mut().zip(&kind.modes) {
            m.hz = if abs { ratio } else { ratio * hz };
            m.amp = if m.hz > 0.0 && m.hz < sr * 0.45 {
                amp * level
            } else {
                0.0
            };
            m.fall = (-1.0 / (tau * ring).max(1e-3) / sr).exp();
            m.phase = 0.0;
        }
        v.click = kind.click.0 * level;
        v.click_fall = (-1.0 / kind.click.1 / sr).exp();
        v.l = l;
        v.r = r;
        v.wait = wait;
    }

    fn take_events(&mut self, sr: f32) {
        let light = self.ears.light.get().clamp(0.0, 1.0);
        for t in 0..MOST_TREES {
            let p = self.ears.pans[t].get().clamp(-1.0, 1.0);
            let taps = self.ears.tap[t].take();
            if taps > 0.0 {
                // the ranat ek in octaves, as it is played
                let hz = step(RANAT_EK, DEGREES[t]);
                self.strike(&BAR, hz, false, 0.34, 1.2, p, 0.0, sr);
                self.strike(&BAR, hz * 2.0, false, 0.14, 0.9, p, 0.0, sr);
                // and under it, the same degree on a low bar, so a tap has a body
                let low = step(RANAT_THUM, DEGREES[t]) * 2.0;
                self.strike(&LOW_BAR, low, false, 0.26, 1.2, p, 0.0, sr);
                // and the ching's small closed stroke on it, the cymbals' "chap", so a tap lands
                self.strike(&CHING, 0.0, true, 0.075, 0.12, p * 0.5, 0.0, sr);
            }
            if self.ears.friend[t].take() > 0.0 {
                let hz = step(KHONG, DEGREES[t]);
                self.strike(&GONG, hz, false, 0.3, 1.0, p, 0.0, sr);
                // a friend's lands with the ching too, open, so it rings on a little
                self.strike(&CHING, 0.0, true, 0.06, 0.35, p * 0.5, 0.0, sr);
            }
            if self.ears.group[t].take() > 0.0 && light > 0.05 {
                let hz = step(RANAT_THUM, DEGREES[t]);
                self.strike(&LOW_BAR, hz, false, 0.26 * light, 1.0, p, 0.0, sr);
            }
        }
        let ching = self.ears.ching.take().min(2.0);
        if ching > 0.0 {
            let ring = if self.open { 1.0 } else { 0.07 };
            let level = if ching > 1.5 { 0.3 } else { 0.16 };
            self.strike(
                &CHING,
                0.0,
                true,
                level,
                ring * (0.5 + ching * 0.5),
                0.0,
                0.0,
                sr,
            );
            self.open = !self.open;
        }
        if self.ears.came.take() > 0.0 {
            for k in 0..3 {
                let hz = step(KHONG, k as f32 * 2.0);
                self.strike(
                    &GONG,
                    hz,
                    false,
                    0.22,
                    0.8,
                    0.3 - k as f32 * 0.3,
                    k as f32 * 0.16,
                    sr,
                );
            }
        }
        if self.ears.went.take() > 0.0 {
            for k in 0..2 {
                let hz = step(KHONG, 4.0 - k as f32 * 3.0);
                self.strike(&GONG, hz, false, 0.16, 0.9, 0.0, k as f32 * 0.24, sr);
            }
        }
        if self.ears.won.take() > 0.0 {
            for k in 0..8 {
                let hz = step(RANAT_EK, k as f32);
                let p = -0.6 + k as f32 * 0.17;
                self.strike(&BAR, hz, false, 0.45, 1.2, p, k as f32 * 0.09, sr);
            }
            self.strike(&GONG, KHONG * 0.5, false, 0.5, 1.6, 0.0, 0.8, sr);
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.clamp(8000.0, 192_000.0) as f32;
        self.take_events(sr);
        let dt = 1.0 / sr;
        for frame in out.chunks_mut(channels.max(1)) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for v in self.voices.iter_mut() {
                if v.wait > 0.0 {
                    v.wait -= dt;
                    continue;
                }
                if v.quiet() {
                    continue;
                }
                let mut s = v.click * self.noise.white();
                v.click = rest(v.click * v.click_fall);
                for m in v.modes.iter_mut() {
                    if m.amp < 1e-5 {
                        m.amp = 0.0;
                        continue;
                    }
                    m.phase += m.hz * dt;
                    m.phase -= m.phase.floor();
                    s += sine(m.phase) * m.amp;
                    m.amp = rest(m.amp * m.fall);
                }
                l += s * v.l;
                r += s * v.r;
            }
            // the river against the boat: slow swells of low noise
            self.lap += dt * 0.31;
            self.lap -= self.lap.floor();
            let swell = 0.5 + 0.5 * sine(self.lap) * sine(self.lap * 2.3 + 0.2);
            let w = settled(
                self.water
                    .low(self.pink.tick(self.noise.white()), 380.0, sr),
            ) * 0.05
                * swell;
            let (yl, yr) = (soft((l + w) * 0.62), soft((r + w * 0.8) * 0.62));
            put(frame, yl, yr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_sounds_and_dies_away() {
        let ears = Arc::new(Ears::default());
        ears.light.set(1.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 4800];
        ears.tap[1].add(1.0);
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().any(|v| v.abs() > 0.1));
        for _ in 0..100 {
            s.render(&mut out, 2, 48_000.0);
        }
        assert!(s.voices.iter().all(|v| v.quiet()));
        assert!(out.iter().all(|v| v.is_finite() && v.abs() < 0.05));
    }

    #[test]
    fn a_crowd_of_strikes_never_clips() {
        let ears = Arc::new(Ears::default());
        ears.light.set(1.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 256];
        for _ in 0..200 {
            for t in 0..MOST_TREES {
                ears.tap[t].add(1.0);
                ears.friend[t].add(1.0);
                ears.group[t].add(1.0);
            }
            ears.ching.add(2.0);
            ears.came.add(1.0);
            ears.went.add(1.0);
            ears.won.add(1.0);
            s.render(&mut out, 2, 44_100.0);
            assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        }
    }

    #[test]
    fn seven_equal_steps_make_an_octave() {
        assert!((step(100.0, 7.0) - 200.0).abs() < 1e-3);
    }
}
