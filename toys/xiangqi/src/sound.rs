//! The sound: the game's own, the discs, at the heart of it, and round it the band of a Hua County shadow
//! troupe (SOURCES.md, The sound). A disc slapped down is wood on a board, as the old men in the park slap
//! theirs; a capture is two discs knocking and one lifted off; a lifted disc's hide rustles, one let go where
//! it can't go slides back. The band answers the game: after every slap the yueqin player plucks a note,
//! its pitch the file the disc landed on in the bitter mode of Shaanxi's opera; a check is the copper bowl,
//! the wanwan that names the troupe's music, struck; the toy's hand thinking is the clappers played softly at
//! the back; a new game the clappers' roll; a game won, the beaten general knocking down onto the cloth with
//! the bowl and the clappers hurrying, then the yueqin's cadence and the bowl.
//!
//! All of it made live: struck modes (a phasor a partial), plucked strings (a harmonic series, brightest at
//! the pluck), noise through resonant filters. Nothing recorded.

use crate::play::Cue;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, soft, Noise, Svf};
use toy_kit::Synth;

const MAX_CUES: usize = 48;
const MAX_NOTES: usize = 40;
const MAX_LATER: usize = 32;
const PARTS: usize = 12;
/// The sum's gain before its soft limit, for about -16 LUFS through a game.
const GAIN: f32 = 3.3;

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < MAX_CUES {
                s.cues.push(c);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// One partial ringing: a turning phasor and its fall.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32) -> Partial {
        let f = freq.min(rate * 0.45);
        let w = TAU * f / rate;
        Partial {
            re: 0.0,
            im: amp,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau.max(1e-4) * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

/// A struck or plucked thing: its partials, a burst of noise through a resonance at its start, where it
/// sits, how long it has rung.
struct Note {
    parts: [Partial; PARTS],
    len: usize,
    burst: f32,
    burst_tau: f32,
    burst_hz: f32,
    burst_q: f32,
    svf: Svf,
    pan: f32,
    age: f32,
    life: f32,
}

/// Something the band plays a little after its cue.
#[derive(Clone, Copy)]
enum Later {
    Pluck { hz: f32, vel: f32, pan: f32 },
    Clap { vel: f32, pan: f32 },
    Bowl { vel: f32 },
    Slap { loud: f32, pan: f32 },
}

pub struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Cue>,
    notes: Vec<Note>,
    later: Vec<(f32, Later)>,
    noise: Noise,
    rate: f32,
    now: f32,
    /// the room: a slow low-pass on the sum, the park's open air
    air: [f32; 2],
}

/// The bitter mode (kuyin) of qinqiang, Shaanxi's opera, on G: sol la do re mi with fa sharpened a little
/// and ti flattened, the notes its laments lean on (semitones above sol).
const KUYIN: [f32; 9] = [0.0, 2.0, 3.6, 5.0, 7.0, 8.4, 10.0, 12.0, 14.0];
const SOL: f32 = 196.0;

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_CUES),
            notes: Vec::with_capacity(MAX_NOTES),
            later: Vec::with_capacity(MAX_LATER),
            noise: Noise::new(0x51A9),
            rate: 48_000.0,
            now: 0.0,
            air: [0.0; 2],
        }
    }

    fn note(&mut self, modes: &[(f32, f32, f32)], burst: (f32, f32, f32, f32), pan: f32) {
        if self.notes.len() >= MAX_NOTES {
            // the oldest gives way
            self.notes.remove(0);
        }
        let mut parts = [Partial::default(); PARTS];
        let mut life: f32 = burst.1 * 8.0;
        for (k, &(f, a, tau)) in modes.iter().take(PARTS).enumerate() {
            parts[k] = Partial::new(f, a, tau, self.rate);
            life = life.max(tau * 7.0);
        }
        self.notes.push(Note {
            parts,
            len: modes.len().min(PARTS),
            burst: burst.0,
            burst_tau: burst.1,
            burst_hz: burst.2,
            burst_q: burst.3,
            svf: Svf::default(),
            pan,
            age: 0.0,
            life: life.min(6.0),
        });
    }

    fn later(&mut self, after: f32, l: Later) {
        if self.later.len() < MAX_LATER {
            self.later.push((self.now + after, l));
        }
    }

    /// Wood on wood: a disc's flat face slapped onto the board.
    fn slap(&mut self, loud: f32, pan: f32) {
        let v = loud.clamp(0.0, 1.0) * 0.6;
        let bright = 0.5 + 0.5 * v;
        let j = 1.0 + 0.03 * self.noise.white();
        let modes = [
            (118.0 * j, 0.30 * v, 0.05),
            (262.0 * j, 0.32 * v, 0.07),
            (571.0 * j, 0.22 * v, 0.045),
            (1130.0 * j, 0.14 * v * bright, 0.03),
            (2240.0 * j, 0.08 * v * bright, 0.018),
            (3610.0 * j, 0.05 * v * bright, 0.01),
        ];
        self.note(&modes, (0.9 * v, 0.004, 1800.0, 0.7), pan);
    }

    /// Two discs knocking edge to edge, then the taken one lifted off.
    fn click(&mut self, pan: f32) {
        let modes = [
            (2890.0, 0.18, 0.02),
            (4170.0, 0.12, 0.014),
            (5930.0, 0.07, 0.009),
            (1460.0, 0.10, 0.03),
        ];
        self.note(&modes, (0.5, 0.002, 4200.0, 1.2), pan);
        self.later(0.09, Later::Clap { vel: 0.25, pan });
    }

    /// The wanwan: a copper bowl struck, its partials inharmonic and each split in two, so it beats.
    fn bowl(&mut self, vel: f32) {
        let f0 = 1046.0;
        let mut modes = [(0.0, 0.0, 0.0); 8];
        for (k, (r, a, tau)) in [
            (1.0, 0.22, 2.2),
            (2.74, 0.12, 1.2),
            (5.18, 0.07, 0.7),
            (8.32, 0.04, 0.4),
        ]
        .into_iter()
        .enumerate()
        {
            modes[2 * k] = (f0 * r, a * vel, tau);
            modes[2 * k + 1] = (f0 * r + 1.3 + k as f32, a * vel * 0.8, tau * 0.9);
        }
        self.note(&modes, (0.25 * vel, 0.002, 6000.0, 2.0), 0.0);
    }

    /// The yueqin: a moon lute plucked with a plectrum, short and bright.
    fn pluck(&mut self, hz: f32, vel: f32, pan: f32) {
        let mut modes = [(0.0, 0.0, 0.0); 8];
        for (k, m) in modes.iter_mut().enumerate() {
            let n = (k + 1) as f32;
            // its round body: the low partials ring longest, the plectrum's bite brightens the start
            *m = (
                hz * n * (1.0 + 0.0007 * n * n),
                vel * 0.16 / n.powf(0.8),
                0.9 / n.powf(0.7),
            );
        }
        self.note(&modes, (0.18 * vel, 0.003, hz * 6.0, 1.0), pan);
    }

    /// The clappers (bangzi): two hard wood blocks.
    fn clap(&mut self, vel: f32, pan: f32) {
        let modes = [
            (1720.0, 0.25 * vel, 0.035),
            (2650.0, 0.12 * vel, 0.02),
            (980.0, 0.08 * vel, 0.03),
        ];
        self.note(&modes, (0.6 * vel, 0.0025, 2400.0, 1.5), pan);
    }

    fn rustle(&mut self, vel: f32, tau: f32, hz: f32, pan: f32) {
        self.note(&[], (vel, tau, hz, 0.6), pan);
    }

    fn take(&mut self) {
        // drained into a Vec of our own made once: nothing is allocated on the audio thread
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.cues),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            self.play(self.pending[i]);
        }
        self.pending.clear();
    }

    fn play(&mut self, c: Cue) {
        match c {
            Cue::Slap { loud, pan } => {
                self.slap(loud, pan);
                if loud > 0.6 {
                    // the yueqin answers: the file the disc landed on, from its pan
                    let deg = (((pan + 1.0) * 0.5 * 8.0).round() as usize).min(8);
                    let hz = SOL * 2f32.powf(KUYIN[deg] / 12.0);
                    self.later(0.13, Later::Pluck { hz, vel: 0.7, pan });
                }
            }
            Cue::Click { pan } => self.click(pan),
            Cue::Lift { pan } => self.rustle(0.10, 0.03, 3200.0, pan),
            Cue::Back { pan } => self.rustle(0.09, 0.16, 900.0, pan),
            Cue::Check { pan } => {
                self.bowl(1.0);
                self.later(0.32, Later::Clap { vel: 0.5, pan });
            }
            Cue::Won(w) => self.cadence(w.is_some()),
            Cue::Fall { pan } => self.fall(pan),
            Cue::Flame(n) => {
                let hz = SOL * 2f32.powf(KUYIN[(n as usize * 2).min(8)] / 12.0);
                self.pluck(hz, 0.8, 0.6);
            }
            Cue::Reset => {
                for k in 0..5 {
                    let t = 0.5 * (1.0 - 0.8f32.powi(k));
                    self.later(
                        t * 1.6,
                        Later::Clap {
                            vel: 0.4 + 0.12 * k as f32,
                            pan: -0.2,
                        },
                    );
                }
            }
            Cue::Drum { pan } => {
                let v = 0.12 + 0.05 * self.noise.uniform();
                self.clap(v, pan);
            }
        }
    }

    /// The beaten general falls over: the disc's edge knocks the cloth, it rocks and lies flat, a heavier wood
    /// on the board than a move's slap; the band strikes the bowl with it, and the clappers hurry after.
    fn fall(&mut self, pan: f32) {
        let modes = [
            (86.0, 0.42, 0.09),
            (197.0, 0.34, 0.08),
            (431.0, 0.2, 0.05),
            (902.0, 0.1, 0.03),
            (1870.0, 0.05, 0.015),
        ];
        self.note(&modes, (0.7, 0.006, 900.0, 0.8), pan);
        // it rocks on its rim twice before it lies still
        for &(dt, v) in &[(0.11, 0.5), (0.19, 0.3), (0.24, 0.18)] {
            self.later(dt, Later::Slap { loud: v, pan });
        }
        self.bowl(1.0);
        for k in 0..6 {
            let t = 0.35 + 0.42 * (1.0 - 0.75f32.powi(k));
            self.later(
                t,
                Later::Clap {
                    vel: 0.55 - 0.05 * k as f32,
                    pan: 0.1,
                },
            );
        }
    }

    /// A game's end: after the beaten general has fallen (`fall`), the yueqin's falling phrase home to sol, the
    /// bowl under its last note; drawn, the bowl twice and no phrase.
    fn cadence(&mut self, won: bool) {
        if won {
            // the phrase starts once the general is down (play.rs: FALL_FROM + FALL_FOR) and the clappers done
            let start = 1.95;
            for (k, &deg) in [7usize, 6, 4, 5, 3, 1, 0].iter().enumerate() {
                let hz = SOL * 2f32.powf(KUYIN[deg] / 12.0);
                let pan = -0.3 + 0.1 * k as f32;
                self.later(start + 0.19 * k as f32, Later::Pluck { hz, vel: 0.85, pan });
            }
            self.later(start + 0.19 * 6.0, Later::Bowl { vel: 0.8 });
        } else {
            self.later(0.1, Later::Bowl { vel: 0.6 });
            self.later(0.9, Later::Bowl { vel: 0.45 });
        }
    }

    fn due(&mut self) {
        let mut i = 0;
        while i < self.later.len() {
            if self.later[i].0 <= self.now {
                let (_, l) = self.later.swap_remove(i);
                match l {
                    Later::Pluck { hz, vel, pan } => self.pluck(hz, vel, pan),
                    Later::Clap { vel, pan } => self.clap(vel, pan),
                    Later::Bowl { vel } => self.bowl(vel),
                    Later::Slap { loud, pan } => self.slap(loud, pan),
                }
            } else {
                i += 1;
            }
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        self.notes.clear();
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
            self.notes.clear();
        }
        self.take();
        let channels = channels.max(1);
        let frames = out.len() / channels;
        let dt = 1.0 / self.rate;
        let sr = self.rate;
        for f in 0..frames {
            if f % 64 == 0 {
                self.due();
            }
            let mut l = 0.0;
            let mut r = 0.0;
            for k in 0..self.notes.len() {
                let n = &mut self.notes[k];
                let mut s: f32 = n.parts[..n.len].iter_mut().map(|p| p.tick()).sum();
                let env = n.burst * fall(n.age, n.burst_tau);
                if env > 0.0 {
                    let w = self.noise.white() * env;
                    s += n.svf.tick(w, n.burst_hz.min(sr * 0.4), n.burst_q, sr).band;
                }
                n.age += dt;
                let (gl, gr) = pan(n.pan * 0.7);
                l += s * gl;
                r += s * gr;
            }
            // the open air of the park: a little of the sum, softened, under it
            self.air[0] = rest(self.air[0] + (l - self.air[0]) * 0.02);
            self.air[1] = rest(self.air[1] + (r - self.air[1]) * 0.02);
            let ol = soft((l + 0.3 * self.air[1]) * GAIN);
            let or = soft((r + 0.3 * self.air[0]) * GAIN);
            put(&mut out[f * channels..(f + 1) * channels], ol, or);
        }
        self.now += frames as f32 * dt;
        if self.now > 1e5 {
            // (the clock starts again rather than losing its precision)
            for l in &mut self.later {
                l.0 -= self.now;
            }
            self.now = 0.0;
        }
        self.notes.retain(|n| n.age < n.life);
    }
}
