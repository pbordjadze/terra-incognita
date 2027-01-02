//! The small ensemble, in the manner of Vernon Elliott's scores for Smallfilms: a bassoon leading, a soft
//! piano under it. The bassoon is a reed's buzz (a band-limited sawtooth, as a double reed's pressure
//! wave is near one) through the instrument's two formants, about 450 and 1150 Hz, with a little breath
//! and, held long, a slow vibrato; the piano is a struck string's few partials. The tunes are short,
//! playful and a little melancholy, in D dorian; each says what happened on the board.

use std::f32::consts::TAU;
use toy_kit::voice::{fall, rest, Noise, Svf};

/// Which tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tune {
    /// The cards set out: a game begins.
    Start,
    /// A king in check.
    Check,
    /// Castled: a hop.
    Castle,
    /// A pawn made a piece: a run up.
    Promote,
    /// Mate, for the winner's side (0 White, 1 Black: White's tune sits higher).
    Mate(u8),
    /// A drawn game.
    Draw,
    /// A candle relit: one to three notes for its length, none for the lamp.
    Candle(u8),
    /// The theme, between the board's tunes: its first half or its second.
    Theme(u8),
}

/// A note: semitones from D3 (146.8 Hz; None a rest), and its length in beats.
type Note = (Option<i8>, f32);

const START: &[Note] = &[
    (Some(0), 0.5),
    (Some(3), 0.5),
    (Some(7), 0.5),
    (Some(5), 0.75),
    (Some(3), 0.25),
    (Some(5), 1.5),
];
const CHECK: &[Note] = &[(Some(7), 0.35), (Some(0), 0.9)];
const CASTLE: &[Note] = &[(Some(0), 0.25), (Some(7), 0.25), (Some(12), 0.6)];
const PROMOTE: &[Note] = &[
    (Some(0), 0.2),
    (Some(2), 0.2),
    (Some(3), 0.2),
    (Some(5), 0.2),
    (Some(7), 0.2),
    (Some(12), 1.0),
];
const MATE: &[Note] = &[
    (Some(12), 0.75),
    (Some(10), 0.25),
    (Some(9), 0.5),
    (Some(7), 0.5),
    (Some(5), 1.0),
    (None, 0.25),
    (Some(3), 0.5),
    (Some(2), 0.5),
    (Some(-2), 0.5),
    (Some(0), 2.5),
];
const DRAW: &[Note] = &[
    (Some(5), 0.75),
    (Some(3), 0.75),
    (Some(5), 0.75),
    (Some(7), 2.0),
];

/// The theme the bassoon comes back to while the game goes on, in two halves, a rest after each: a tune
/// written for the toy in D dorian, walking and a little sad, as Elliott's were (none of his notes).
const THEME_A: &[Note] = &[
    (Some(0), 1.0),
    (Some(3), 0.5),
    (Some(7), 0.5),
    (Some(5), 1.0),
    (Some(3), 0.5),
    (Some(2), 0.5),
    (Some(0), 2.0),
    (None, 0.5),
    (Some(-2), 0.5),
    (Some(0), 0.5),
    (Some(3), 0.5),
    (Some(2), 1.0),
    (Some(0), 0.5),
    (Some(-2), 0.5),
    (Some(-5), 2.0),
    (None, 1.0),
];
const THEME_B: &[Note] = &[
    (Some(7), 0.5),
    (Some(9), 0.5),
    (Some(10), 1.0),
    (Some(9), 0.5),
    (Some(7), 0.5),
    (Some(5), 1.5),
    (Some(3), 0.5),
    (Some(5), 0.5),
    (Some(7), 0.5),
    (Some(3), 1.0),
    (Some(2), 0.5),
    (Some(-2), 0.5),
    (Some(0), 2.5),
    (None, 1.0),
];
/// Seconds of quiet before the theme comes back.
const THEME_AFTER: f32 = 2.5;

fn tune(t: Tune) -> (&'static [Note], i8, f32) {
    // the notes, a transposition, and the beat (s)
    match t {
        Tune::Start => (START, 0, 0.3),
        Tune::Check => (CHECK, 0, 0.32),
        Tune::Castle => (CASTLE, 0, 0.22),
        Tune::Promote => (PROMOTE, 5, 0.14),
        Tune::Mate(0) => (MATE, 0, 0.42),
        Tune::Mate(_) => (MATE, -5, 0.42),
        Tune::Draw => (DRAW, 0, 0.38),
        Tune::Candle(n) => (&START[..(n as usize).min(3)], 12, 0.12),
        Tune::Theme(0) => (THEME_A, 0, 0.36),
        Tune::Theme(_) => (THEME_B, 0, 0.36),
    }
}

fn hz(semis: i8) -> f32 {
    146.83 * 2f32.powf(semis as f32 / 12.0)
}

/// The band-limited step a sawtooth needs at its wrap (polyBLEP), so the reed doesn't alias.
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// A piano note: a few inharmonic partials decaying, the higher faster.
#[derive(Clone, Copy, Default)]
struct Piano {
    f: f32,
    age: f32,
    amp: f32,
    on: bool,
}

impl Piano {
    fn tick(&mut self, sr: f32) -> f32 {
        if !self.on {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / sr;
        let mut y = 0.0;
        for k in 1..=5 {
            let kf = k as f32;
            let f = self.f * kf * (1.0 + 0.0004 * kf * kf);
            y += (TAU * f * t).sin() * fall(t, 1.6 / kf) / kf;
        }
        let attack = (t / 0.004).min(1.0);
        if t > 6.0 {
            self.on = false;
        }
        y * self.amp * attack
    }
}

/// The ensemble: the bassoon, its tune's place, the piano under it.
pub struct Ensemble {
    notes: &'static [Note],
    shift: i8,
    beat: f32,
    /// the note playing and the time left in it (s); None: no tune
    at: Option<(usize, f32)>,
    phase: f32,
    f: f32,
    env: f32,
    held: f32,
    formant: [Svf; 3],
    breath: Noise,
    piano: [Piano; 3],
    next_piano: usize,
    gain: f32,
    /// whether the tune playing is the theme (its notes struck on the piano too), the quiet since a tune
    /// ended (s), and which half of the theme comes next
    theme: bool,
    quiet: f32,
    half: u8,
}

impl Default for Ensemble {
    fn default() -> Ensemble {
        Ensemble {
            notes: &[],
            shift: 0,
            beat: 0.3,
            at: None,
            phase: 0.0,
            f: 146.83,
            env: 0.0,
            held: 0.0,
            formant: [Svf::default(); 3],
            breath: Noise::new(0x00BA_5500),
            piano: [Piano::default(); 3],
            next_piano: 0,
            gain: 1.0,
            theme: false,
            // the theme begins soon after the toy opens
            quiet: THEME_AFTER - 0.4,
            half: 0,
        }
    }
}

impl Ensemble {
    /// Begins a tune (a later one takes over from one still playing, except that a mate's or a draw's is
    /// never cut by a smaller one).
    pub fn play(&mut self, t: Tune, gain: f32) {
        let (notes, shift, beat) = tune(t);
        let long = |n: &[Note]| std::ptr::eq(n, MATE) || std::ptr::eq(n, DRAW);
        if self.at.is_some() && long(self.notes) && !long(notes) {
            return;
        }
        self.notes = notes;
        self.shift = shift;
        self.beat = beat;
        self.gain = gain;
        self.theme = matches!(t, Tune::Theme(_));
        self.at = None;
        self.begin(0);
        // the piano under it: the tune's first note an octave down
        if matches!(t, Tune::Start | Tune::Mate(_) | Tune::Draw) {
            if let Some((Some(n), _)) = notes.first() {
                let p = &mut self.piano[self.next_piano];
                *p = Piano {
                    f: hz(n + shift - 12),
                    age: 0.0,
                    amp: 0.22,
                    on: true,
                };
                self.next_piano = (self.next_piano + 1) % 3;
            }
        }
    }

    fn strike(&mut self, f: f32, amp: f32) {
        self.piano[self.next_piano] = Piano {
            f,
            age: 0.0,
            amp,
            on: true,
        };
        self.next_piano = (self.next_piano + 1) % 3;
    }

    fn begin(&mut self, i: usize) {
        match self.notes.get(i) {
            Some(&(n, beats)) => {
                if let Some(n) = n {
                    self.f = hz(n + self.shift);
                    self.held = 0.0;
                    // the theme's long notes have the piano under them, an octave and a fifth down
                    if self.theme && beats >= 1.0 {
                        self.strike(hz(n + self.shift - 12), 0.16);
                        self.strike(hz(n + self.shift - 19), 0.1);
                    }
                }
                self.at = Some((i, beats * self.beat));
            }
            None => {
                self.at = None;
                self.quiet = 0.0;
            }
        }
    }

    pub fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        if self.at.is_none() {
            self.quiet += dt;
            if self.quiet > THEME_AFTER {
                self.quiet = 0.0;
                let h = self.half;
                self.half = (h + 1) % 2;
                self.play(Tune::Theme(h), 0.5);
            }
        }
        let mut sounding = false;
        if let Some((i, left)) = self.at {
            sounding = self.notes[i].0.is_some() && left > 0.06;
            if left <= 0.0 {
                self.begin(i + 1);
            } else {
                self.at = Some((i, left - dt));
            }
        }
        // the reed speaks in 35 ms, stops in 80
        let target = if sounding { 1.0 } else { 0.0 };
        let rate = if sounding { dt / 0.035 } else { dt / 0.08 };
        self.env = rest(self.env + (target - self.env) * rate.min(1.0));
        self.held += dt;
        let mut y = 0.0;
        if self.env > 1e-5 {
            let vib = 1.0 + 0.004 * ((self.held - 0.25).max(0.0) * 5.2 * TAU).sin();
            let f = self.f * vib;
            let step = f / sr;
            self.phase += step;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            let saw = 2.0 * self.phase - 1.0 - blep(self.phase, step);
            let x = saw + self.breath.white() * 0.06;
            let a = self.formant[0].tick(x, 450.0, 0.35, sr).band;
            let b = self.formant[1].tick(x, 1150.0, 0.3, sr).band;
            let body = self.formant[2].tick(x, 900.0, 1.2, sr).low;
            y = (0.9 * a + 0.45 * b + 0.35 * body) * self.env * self.gain * 0.5;
        } else {
            self.phase = 0.0;
        }
        for p in &mut self.piano {
            y += p.tick(sr);
        }
        y
    }
}
