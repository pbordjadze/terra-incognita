//! The organ's 35 pipes, as Ivan Stamać tuned them and as a stopped flue pipe speaks.
//!
//! The tuning (Stamać's paper on the organ, `SOURCES.md`): seven sections of five pipes, the sections
//! "alternately tuned to two musically cognate chords of the diatonic major scale": D, G, d, g, h in the
//! odd sections (G major) and C, G, c, e, a in the even ones (C with a sixth), in the order g – c6 – g – c6
//! – g – c6 – g from north-west to south-east. Helmholtz's letters: C is the C two octaves below middle C,
//! c the one below it, h the German B. Equal temperament is assumed (the paper doesn't say).
//!
//! The pipe: "stopped flue pipes (pipes with mouths labiums and with tuning stoppers)". A stopped pipe is a
//! quarter-wave resonator: the stopper reflects the wave back unchanged, the mouth turns it over, so its
//! resonances are the odd harmonics only, which is the round, hollow tone the designers chose it for. Here
//! the pipe's air column is a delay line of half the period, fed back turned over through the loss of the
//! mouth (`Pipe::tick`): the odd resonances come out of it, not from a table. The jet at the labium is what
//! drives it: a sheet of air flapping in and out of the mouth at the pipe's own frequency once the pipe has
//! taken it over, and turbulent noise before then and always beside it. So a pipe starts with a breath, its
//! note grows out of the breath as the jet locks on (the slower the lower the pipe), goes a little sharp
//! as the pressure rises, and overblows to its twelfth (the third harmonic, the next a stopped pipe has)
//! when the sea pushes too hard, as the paper says "some pipes occasionally" do. When the water falls back,
//! air is drawn in through the pipe: a breath without a note.

use std::f32::consts::TAU;
use toy_kit::voice::{rest, settled, Noise};

/// Helmholtz's octaves in Hz: C (C2), c (C3).
const C2: f32 = 65.406;

/// The two chords, low to high, in semitones above C2: D G d g h, and C G c e a.
pub const CHORDS: [[f32; 5]; 2] = [[2.0, 7.0, 14.0, 19.0, 23.0], [0.0, 7.0, 12.0, 16.0, 21.0]];

/// The seven sections' chords, north-west (left) to south-east (right): g – c6 – g – c6 – g – c6 – g.
pub fn chord_of(section: usize) -> usize {
    section % 2
}

pub const SECTIONS: usize = 7;
pub const PER: usize = 5;
pub const PIPES: usize = SECTIONS * PER;

/// What pipe `p` (section-major) would be cut to with the tuning switched off: lengths sawn anyhow, a
/// whole tone or more off and not in any chord (the same every run).
const UNTUNED: [f32; PIPES] = [
    3.1, 8.6, 13.3, 18.2, 24.4, 1.4, 5.8, 11.2, 17.5, 20.3, 2.6, 9.4, 15.1, 17.9, 22.2, 0.6, 6.2,
    13.7, 15.4, 23.1, 3.6, 8.1, 12.4, 18.8, 21.6, 1.1, 5.3, 14.6, 16.6, 22.7, 2.2, 9.0, 11.6, 19.4,
    24.1,
];

/// Pipe `p`'s speaking pitch (Hz), tuned or not.
pub fn pitch(p: usize, tuned: bool) -> f32 {
    let semis = if tuned {
        CHORDS[chord_of(p / PER)][p % PER]
    } else {
        UNTUNED[p % PIPES]
    };
    C2 * 2f32.powf(semis / 12.0)
}

/// Longest air column a pipe needs, in samples, at the highest rate a device plays (a C2 stopped pipe at
/// 96 kHz is half a period of 734 samples; room for the lowest untuned pipe and a pitch bend under it).
pub const COLUMN: usize = 1024;
/// The highest rate the columns are made for.
pub const MAX_RATE: f32 = 96_000.0;

/// One stopped flue pipe, its air column a delay line made once (never on the audio thread).
pub struct Pipe {
    column: Vec<f32>,
    w: usize,
    /// the mouth's loss on the returning wave (a one-pole low-pass's state)
    lip: f32,
    /// the turbulence's colour (a one-pole high-pass's state)
    hiss: f32,
    /// wind on the pipe now (0..~1.6), following what the sea gives it
    pub wind: f32,
    /// the jet locked to the pipe, 0..1 of the wind (it takes a few periods)
    lock: f32,
    phase: f32,
    /// 0 speaking its note, 1 overblown to the twelfth
    over: f32,
    overblown: bool,
    /// the air column's energy, roughly, to stop ticking a pipe that has rung down
    pub ring: f32,
    noise: Noise,
}

/// What the stopper, the mouth and the jet are, at one rate, for one pitch.
#[derive(Clone, Copy, Default)]
pub struct Voicing {
    /// the column's length (samples, fractional)
    pub len: f32,
    /// the feedback through the mouth: e^(-π / 2Q), a pipe's resonance Q about 40
    pub g: f32,
    /// the mouth's low-pass coefficient
    pub a: f32,
    pub hz: f32,
    /// per-sample rates: the wind's, the jet's locking
    pub k_wind: f32,
    pub k_lock: f32,
}

impl Voicing {
    pub fn new(hz: f32, rate: f32) -> Voicing {
        let rate = rate.clamp(8_000.0, MAX_RATE);
        let hz = hz.clamp(30.0, rate * 0.2);
        let a = 0.86;
        // the low-pass delays the wave (1 - a) / a samples at low frequencies: the column is that much shorter
        let len = (rate / (2.0 * hz) - (1.0 - a) / a).clamp(2.0, COLUMN as f32 - 2.0);
        // a lower pipe takes longer to speak: some ten periods, and never under 15 ms
        let lock_s = 0.015 + 6.0 / hz;
        Voicing {
            len,
            g: (-std::f32::consts::PI / (2.0 * 38.0)).exp(),
            a,
            hz,
            k_wind: 1.0 - (-1.0 / (0.004 * rate)).exp(),
            k_lock: 1.0 - (-1.0 / (lock_s * rate)).exp(),
        }
    }
}

impl Pipe {
    pub fn new(seed: u32) -> Pipe {
        Pipe {
            column: vec![0.0; COLUMN],
            w: 0,
            lip: 0.0,
            hiss: 0.0,
            wind: 0.0,
            lock: 0.0,
            phase: 0.0,
            over: 0.0,
            overblown: false,
            ring: 0.0,
            noise: Noise::new(seed),
        }
    }

    /// Whether there is anything to compute: wind on it, or its column still ringing.
    pub fn awake(&self, target: f32) -> bool {
        target.abs() > 1e-4 || self.wind.abs() > 1e-4 || self.ring > 1e-7
    }

    /// One sample. `target` is the sea's push on the pipe's air (negative: air drawn back in through it).
    #[inline]
    pub fn tick(&mut self, v: &Voicing, target: f32, rate: f32) -> f32 {
        self.wind = settled(rest(self.wind + (target - self.wind) * v.k_wind));
        let blow = self.wind.max(0.0);
        // the jet locks on as the wind holds, and lets go at once when it drops
        let want = blow.min(1.6);
        let k = if want > self.lock { v.k_lock } else { v.k_wind };
        self.lock = rest(self.lock + (want - self.lock) * k);
        // overblowing: past a push it jumps to the twelfth, and comes back only well under it
        if blow > 1.3 {
            self.overblown = true;
        } else if blow < 1.05 {
            self.overblown = false;
        }
        let to = if self.overblown { 1.0 } else { 0.0 };
        self.over = rest(self.over + (to - self.over) * v.k_wind * 0.3);
        // a flue pipe goes a little sharp as it is blown harder
        let hz = v.hz * (1.0 + 0.006 * (blow - 0.6));
        self.phase += hz / rate;
        self.phase -= self.phase.floor();
        // the jet's flap: a sine bent by how hard it is driven, a little off centre (some even harmonic)
        // (driven hard, as a narrow plastic pipe with a low cut-up is: its odd partials only some 10 dB under
        // the note, so a chord is a chord through a phone's speaker too, not only a hum under 250 Hz)
        let drive = 1.8 + 4.2 * blow;
        let s = (TAU * self.phase).sin() * (1.0 - self.over)
            + (TAU * 3.0 * self.phase).sin() * self.over;
        let jet = (drive * (s + 0.12)).tanh() - (drive * 0.12).tanh();
        // turbulence: the wind's own (louder at the start, before the jet locks), and the breath drawn in
        let white = self.noise.white();
        self.hiss = rest(0.55 * self.hiss + white);
        let rough = white - 0.55 * self.hiss;
        let breath = self.wind.abs() * (0.18 + 0.5 * (blow - self.lock).max(0.0));
        let x = self.lock * jet * 0.8 + rough * breath;
        self.column_tick(v, x * (1.0 - v.g))
    }

    /// The air column: half a period of delay, turned over at the mouth through its loss.
    #[inline]
    fn column_tick(&mut self, v: &Voicing, x: f32) -> f32 {
        let n = COLUMN;
        let pos = self.w as f32 + n as f32 - v.len;
        let i0 = pos.floor();
        let fr = pos - i0;
        let i0 = i0 as usize % n;
        let back = self.column[i0] + (self.column[(i0 + 1) % n] - self.column[i0]) * fr;
        self.lip = rest(self.lip + (back - self.lip) * v.a);
        let y = settled(x - v.g * self.lip);
        self.column[self.w] = rest(y);
        self.w = (self.w + 1) % n;
        self.ring = rest(self.ring * 0.9995 + y * y * 0.0005);
        y
    }

    /// Lets the column fall silent (a rate change: the old samples mean nothing at the new one).
    pub fn hush(&mut self) {
        self.column.iter_mut().for_each(|x| *x = 0.0);
        self.lip = 0.0;
        self.ring = 0.0;
    }
}
