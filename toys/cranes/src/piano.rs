//! The picture house's piano, played from a roll that follows the film: a slow waltz in F for the night,
//! quickening and brightening for the dawn, a rolled chord as each wave goes up. An upright, its two
//! strings a note a little out of tune with each other as a hard-worked one is, felt hammers, the roll's
//! notes a little uneven. Runs on the audio thread: fixed arrays, nothing allocated.

use std::f32::consts::TAU;
use toy_kit::voice::rest;

#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32, phase: f32) -> Partial {
        let w = TAU * freq.min(rate * 0.45) / rate;
        Partial {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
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

const PARTS: usize = 10;
const KEYS: usize = 22;

#[derive(Clone, Copy, Default)]
struct Key {
    parts: [Partial; PARTS],
    age: f32,
    thump: f32,
    pan: f32,
    on: bool,
}

/// The chords of each scene, a bar each (semitones above F: root, then the chord's tones).
const DUSK: [[i32; 4]; 4] = [[0, 0, 4, 7], [2, 2, 5, 9], [5, 5, 9, 12], [7, 7, 11, 14]];
const NIGHT: [[i32; 4]; 8] = [
    [0, 0, 4, 7],
    [4, 4, 7, 11],
    [5, 5, 9, 12],
    [0, 0, 4, 7],
    [2, 2, 5, 9],
    [7, 7, 11, 14],
    [0, 0, 4, 7],
    [0, 0, 4, 7],
];
const PREDAWN: [[i32; 4]; 4] = [[2, 2, 5, 9], [5, 5, 9, 12], [0, 0, 4, 7], [7, 7, 10, 14]];
const DAWN: [[i32; 4]; 8] = [
    [0, 0, 4, 7],
    [7, 4, 7, 11],
    [2, 2, 5, 9],
    [5, 5, 9, 12],
    [0, 0, 4, 7],
    [7, 7, 11, 14],
    [0, 0, 4, 7],
    [0, 0, 4, 12],
];

const F2: f32 = 87.307;

pub struct Piano {
    keys: [Key; KEYS],
    rate: f32,
    /// samples into the beat, and which beat (of the bar) and bar
    pos: f32,
    beat: u32,
    bar: u32,
    seed: u32,
    /// a rolled chord to play: its notes left, and when the next sounds
    roll: [i32; 6],
    roll_n: usize,
    roll_in: f32,
    /// whether the roll has begun (its first chord is struck at once, not a beat in)
    begun: bool,
}

impl Piano {
    pub fn new() -> Piano {
        Piano {
            keys: [Key::default(); KEYS],
            rate: 48_000.0,
            pos: 0.0,
            beat: 0,
            bar: 0,
            seed: 0x51A0,
            roll: [0; 6],
            roll_n: 0,
            roll_in: 0.0,
            begun: false,
        }
    }

    pub fn set_rate(&mut self, rate: f32) {
        if (rate - self.rate).abs() > 1.0 {
            self.rate = rate;
            self.keys = [Key::default(); KEYS];
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// One key struck: `semi` semitones above F2, `vel` 0..1.
    pub fn strike(&mut self, semi: i32, vel: f32) {
        let f = F2 * 2f32.powf(semi as f32 / 12.0);
        let slot = (0..KEYS).find(|&k| !self.keys[k].on).unwrap_or_else(|| {
            (0..KEYS)
                .max_by(|&a, &b| self.keys[a].age.total_cmp(&self.keys[b].age))
                .unwrap_or(0)
        });
        let rate = self.rate;
        let mut parts = [Partial::default(); PARTS];
        // two strings, a few cents apart, five partials each, stretched a little (a piano's stiffness)
        let detune = 1.0 + 0.0035 + 0.002 * self.rnd();
        let bright = 0.5 + 0.5 * vel;
        for s in 0..2 {
            for h in 0..5 {
                let n = (h + 1) as f32;
                let stretch = (1.0 + 0.0004 * n * n).sqrt();
                let ff = f * n * stretch * if s == 1 { detune } else { 1.0 };
                let amp = vel * 0.16 / n.powf(1.3 - 0.5 * bright) * if s == 1 { 0.8 } else { 1.0 };
                let tau = (2.6 - 0.25 * n) * (220.0 / f).sqrt().clamp(0.5, 1.8);
                let ph = self.rnd() * TAU;
                parts[s * 5 + h] = Partial::new(ff, amp, tau.max(0.25), rate, ph);
            }
        }
        let pan = ((semi as f32 - 24.0) / 30.0).clamp(-0.6, 0.6);
        self.keys[slot] = Key {
            parts,
            age: 0.0,
            thump: vel * 0.05,
            pan,
            on: true,
        };
    }

    /// A rolled chord, as the roll marks one for a wave going up.
    pub fn flourish(&mut self, chord: [i32; 4]) {
        self.roll = [
            chord[0] + 12,
            chord[1] + 24,
            chord[2] + 24,
            chord[3] + 24,
            chord[1] + 36,
            chord[2] + 36,
        ];
        self.roll_n = 6;
        self.roll_in = 0.0;
    }

    fn chord(scene: u8, bar: u32) -> [i32; 4] {
        match scene {
            0 => DUSK[(bar % 4) as usize],
            1 => NIGHT[(bar % 8) as usize],
            2 => PREDAWN[(bar % 4) as usize],
            _ => DAWN[(bar % 8) as usize],
        }
    }

    pub fn now_chord(&self, scene: u8) -> [i32; 4] {
        Piano::chord(scene, self.bar)
    }

    /// The roll moves on a sample: `scene` 0 dusk .. 3 dawn, `stir` how lively (0..1), `play` false when
    /// the picture has gone dark.
    fn advance(&mut self, scene: u8, stir: f32, play: bool) {
        let bpm = [66.0, 60.0, 70.0, 84.0][scene.min(3) as usize] + 10.0 * stir;
        let beat_len = self.rate * 60.0 / bpm;
        if play && !self.begun {
            self.begun = true;
            self.on_beat(scene, stir);
        }
        // the roll's eighths: on the beat and half way
        let half = (self.pos < beat_len * 0.5) && (self.pos + 1.0 >= beat_len * 0.5);
        self.pos += 1.0;
        if self.pos >= beat_len {
            self.pos -= beat_len;
            self.beat += 1;
            if self.beat >= 3 {
                self.beat = 0;
                self.bar = self.bar.wrapping_add(1);
            }
            if play {
                self.on_beat(scene, stir);
            }
        } else if half && play && (scene >= 2 || stir > 0.3) {
            let c = Piano::chord(scene, self.bar);
            let k = (self.beat as usize * 2 + 1) % 3 + 1;
            let v = (0.22 + 0.25 * stir) * (0.85 + 0.3 * self.rnd());
            self.strike(c[k] + 36, v);
        }
    }

    fn on_beat(&mut self, scene: u8, stir: f32) {
        let c = Piano::chord(scene, self.bar);
        let soft = if scene == 1 { 0.75 } else { 1.0 };
        let j = 0.9 + 0.2 * self.rnd();
        if self.beat == 0 {
            self.strike(c[0], 0.55 * soft * j);
            if scene == 3 || stir > 0.5 {
                // a melody note on top, from the chord
                let top = c[1 + (self.bar % 3) as usize] + 36;
                self.strike(top, (0.35 + 0.2 * stir) * j);
            }
        } else {
            for &n in &c[1..] {
                self.strike(n + 24, 0.26 * soft * j);
            }
        }
    }

    /// One sample, stereo.
    pub fn tick(&mut self, scene: u8, stir: f32, play: bool) -> [f32; 2] {
        self.advance(scene, stir, play);
        if self.roll_n > 0 {
            self.roll_in -= 1.0;
            if self.roll_in <= 0.0 {
                let i = 6 - self.roll_n;
                let n = self.roll[i];
                self.strike(n, 0.5);
                self.roll_n -= 1;
                self.roll_in = self.rate * 0.045;
            }
        }
        let dt = 1.0 / self.rate;
        let mut out = [0.0f32; 2];
        for k in &mut self.keys {
            if !k.on {
                continue;
            }
            let mut s = 0.0;
            for p in &mut k.parts {
                s += p.tick();
            }
            // the felt's thump, a low knock that dies at once
            s += k.thump * (k.age * TAU * 70.0).sin();
            k.thump = rest(k.thump * 0.9985);
            k.age += dt;
            out[0] += s * (0.55 - 0.3 * k.pan);
            out[1] += s * (0.55 + 0.3 * k.pan);
            if k.age > 6.0 {
                k.on = false;
            }
        }
        out
    }
}

impl Default for Piano {
    fn default() -> Piano {
        Piano::new()
    }
}
