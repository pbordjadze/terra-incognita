//! The morning's sound: a small button accordion, as a puppet film's wandering musician might play, on a
//! 35 mm optical track (SOURCES.md: the instrument is drawn; the film's score is Wiliam Bukový's). Its
//! bellows are the beetle's stance: stood on its head into the fog wind, the bellows press and the bass
//! chord sounds, fuller the more of its back meets the wind; stood level, only air. Each gulp of fog water
//! is the next note of a tune on the treble reeds, so a beetle drinking well plays a melody. Too steep,
//! the bellows wheeze on a tense chord; a tumble is a run down the keys and wooden knocks. The puppet's
//! joints creak as it is tipped, a drop meeting its lacquer ticks, and the fog wind blows over it all.
//! At the payoff the tune is played up the scale, a note for every tenth of a full belly.

use std::sync::Arc;
use toy_kit::voice::{put, rest, settled, soft, Ear, Glide, Noise, OnePole, Strike, Svf};
use toy_kit::Synth;

#[derive(Default)]
pub struct Ears {
    /// The fog (0..1), how much of its back meets the wind (0..1), the gust (0..1), how fast it is being
    /// tipped (0..1), how near it is to losing its hold (0..1), how full it is (0..1).
    pub fog: Ear,
    pub facing: Ear,
    pub gust: Ear,
    pub creak: Ear,
    pub slip: Ear,
    pub full: Ear,
    /// Counters: drops caught, gulps, tumbles, payoffs, touches.
    pub caught: Ear,
    pub gulps: Ear,
    pub tumbles: Ear,
    pub shows: Ear,
    pub touch: Ear,
}

/// D major's pentatonic, from D4 (Hz): the tune's notes (drawn).
const SCALE: [f32; 10] = [
    293.66, 329.63, 369.99, 440.0, 493.88, 587.33, 659.26, 739.99, 880.0, 987.77,
];
/// The tune the gulps walk through (indices into SCALE).
const TUNE: [usize; 16] = [2, 3, 4, 3, 2, 1, 0, 1, 2, 4, 5, 4, 3, 2, 3, 0];
/// The bass and its chord (Hz): D and A, and the chord buttons D major and a tense one for the slip.
const BASS: [f32; 2] = [73.42, 110.0];
const CHORD: [f32; 3] = [146.83, 185.0, 220.0];
const TENSE: [f32; 3] = [155.56, 185.0, 207.65];

/// A free reed: a saw with its edges rounded (PolyBLEP), two reeds a few cents apart beating.
#[derive(Clone, Copy, Default)]
struct Reed {
    ph: [f32; 2],
}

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

impl Reed {
    fn tick(&mut self, hz: f32, sr: f32) -> f32 {
        let mut y = 0.0;
        for (k, cents) in [-6.0f32, 7.0].iter().enumerate() {
            let f = hz * (1.0 + cents * 0.000_578);
            let dt = (f / sr).clamp(0.0, 0.45);
            let t = self.ph[k];
            y += (2.0 * t - 1.0) - blep(t, dt);
            self.ph[k] = settled((t + dt).fract());
        }
        y * 0.5
    }
}

/// A treble note: its reed, pitch and envelope.
#[derive(Clone, Copy, Default)]
struct Note {
    reed: Reed,
    hz: f32,
    env: Strike,
    due: f32,
}

const NOTES: usize = 12;

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    bass: [Reed; 5],
    notes: [Note; NOTES],
    next_note: usize,
    tune: usize,
    seen: [f32; 5],
    lv: [Glide; 6],
    tick: Strike,
    tick_f: Svf,
    knock: Strike,
    knock_f: Svf,
    creak_f: Svf,
    creak_env: f32,
    wind_f: Svf,
    tone: Svf,
    track: OnePole,
    hum: OnePole,
    lfo: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let seen = [
            ears.caught.get(),
            ears.gulps.get(),
            ears.tumbles.get(),
            ears.shows.get(),
            ears.touch.get(),
        ];
        Sound {
            ears,
            noise: Noise::new(0xF06B),
            bass: [Reed::default(); 5],
            notes: [Note {
                due: f32::INFINITY,
                ..Default::default()
            }; NOTES],
            next_note: 0,
            tune: 0,
            seen,
            lv: [Glide::default(); 6],
            tick: Strike::default(),
            tick_f: Svf::default(),
            knock: Strike::default(),
            knock_f: Svf::default(),
            creak_f: Svf::default(),
            creak_env: 0.0,
            wind_f: Svf::default(),
            tone: Svf::default(),
            track: OnePole::default(),
            hum: OnePole::default(),
            lfo: 0.0,
        }
    }

    /// A treble note `delay` s from now.
    fn play(&mut self, hz: f32, delay: f32) {
        let n = &mut self.notes[self.next_note];
        n.hz = hz;
        n.due = delay;
        self.next_note = (self.next_note + 1) % NOTES;
    }

    fn events(&mut self) {
        let now = [
            self.ears.caught.get(),
            self.ears.gulps.get(),
            self.ears.tumbles.get(),
            self.ears.shows.get(),
            self.ears.touch.get(),
        ];
        if now[0] != self.seen[0] {
            self.tick.start(0.0005, 0.04);
        }
        if now[1] != self.seen[1] {
            // the next note of the tune
            let hz = SCALE[TUNE[self.tune % TUNE.len()]];
            self.tune = (self.tune + 1) % TUNE.len();
            self.play(hz, 0.0);
        }
        if now[2] != self.seen[2] {
            // a run down the keys, and the puppet knocking down the sand
            for k in 0..7 {
                self.play(SCALE[9 - k], k as f32 * 0.07);
            }
            self.knock.start(0.001, 0.5);
        }
        if now[3] != self.seen[3] {
            // the payoff: up the scale, a note a tenth of a full belly
            let n = (self.ears.full.get().clamp(0.0, 1.0) * 10.0)
                .round()
                .max(1.0) as usize;
            for k in 0..n.min(10) {
                self.play(SCALE[k], 0.6 + k as f32 * 0.16);
            }
        }
        if now[4] != self.seen[4] {
            self.knock.start(0.001, 0.12);
        }
        self.seen = now;
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if sr.is_nan() || sr <= 1000.0 || channels == 0 {
            return;
        }
        self.events();
        let targets = [
            self.ears.fog.get().clamp(0.0, 1.0),
            self.ears.facing.get().clamp(0.0, 1.0),
            self.ears.gust.get().clamp(0.0, 1.0),
            self.ears.creak.get().clamp(0.0, 1.0),
            self.ears.slip.get().clamp(0.0, 1.0),
            self.ears.full.get().clamp(0.0, 1.0),
        ];
        let g = Glide::rate(0.08, sr);
        for frame in out.chunks_mut(channels) {
            for (k, t) in targets.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [fog, facing, gust, creak, slip, _full] = self.lv.map(|l| l.v);
            // the bellows: pressed as its back meets the fog wind
            let press = (facing * (0.35 + 0.65 * fog)).clamp(0.0, 1.0);
            let wheeze = slip;
            let mut bass = 0.0;
            for (k, hz) in BASS.iter().enumerate() {
                bass += self.bass[k].tick(*hz, sr) * 0.5;
            }
            let mut chord = 0.0;
            for k in 0..3 {
                let hz = CHORD[k] + (TENSE[k] - CHORD[k]) * wheeze;
                chord += self.bass[2 + k].tick(hz, sr) * 0.33;
            }
            // the wheeze trembles the bellows
            self.lfo = (self.lfo + 7.0 / sr).fract();
            let trem = 1.0 - wheeze * 0.5 * (0.5 + 0.5 * (self.lfo * std::f32::consts::TAU).sin());
            let reeds = (bass * 0.6 + chord * 0.45) * press * press * trem;
            let reeds = self.tone.tick(reeds, 1400.0 + 1800.0 * press, 0.7, sr).low;
            // the treble notes
            let mut treble = 0.0;
            for n in self.notes.iter_mut() {
                if n.due.is_finite() {
                    n.due -= 1.0 / sr;
                    if n.due <= 0.0 {
                        n.due = f32::INFINITY;
                        n.env.start(0.025, 0.9);
                    }
                }
                if n.env.sounding() {
                    let e = n.env.tick(sr);
                    treble += n.reed.tick(n.hz, sr) * e * 0.3;
                }
            }
            // a drop on the lacquer
            let te = self.tick.tick(sr);
            let tick = self.tick_f.tick(self.noise.white(), 4200.0, 3.0, sr).band * te * 0.5;
            // the joints creaking as it is tipped: grains through a narrow wooden band
            if self.noise.uniform() < creak * 0.004 * (48_000.0 / sr) {
                self.creak_env = 1.0;
            }
            self.creak_env = rest(self.creak_env * (1.0 - 90.0 / sr));
            let creak_s = self
                .creak_f
                .tick(
                    self.noise.white() * self.creak_env,
                    820.0 + 300.0 * creak,
                    6.0,
                    sr,
                )
                .band
                * 0.9;
            // the puppet knocking on the set
            let ke = self.knock.tick(sr);
            let knock = self.knock_f.tick(self.noise.white(), 380.0, 2.0, sr).band * ke * 0.9;
            // the fog wind
            let wind = self
                .wind_f
                .tick(self.noise.white(), 500.0 + 900.0 * gust, 0.8, sr)
                .band
                * (0.015 + 0.06 * fog * (0.4 + gust));
            let mix = reeds * 0.5 + treble + tick + creak_s + knock + wind;
            // the optical track: its narrow band, its hiss
            let lo = self.hum.low(mix, 90.0, sr);
            let y = self.track.low(mix - lo, 6500.0, sr) + self.noise.white() * 0.002;
            let y = soft(y * 2.6);
            put(frame, y, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drinking_beetle_sounds_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.fog.set(1.0);
        ears.facing.set(0.6);
        ears.creak.set(0.8);
        ears.gulps.set(3.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        ears.tumbles.set(1.0);
        ears.shows.set(1.0);
        ears.slip.set(1.0);
        s.render(&mut out, 2, 44_100.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.05));
        s.render(&mut out, 1, 0.0);
    }
}
