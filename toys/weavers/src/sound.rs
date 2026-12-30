//! The sound: kwela, the street music of South Africa's 1950s, the decade the drawtoons were still
//! being made, played as it was by a pennywhistle over a guitar's vamp, heard off a cinema's optical
//! track. Each weaver is a pennywhistle: yours, each friend's in its own register, and the colony's small
//! high ones chattering. A straw pushed in is a note, bent up into its pitch as the pennywhistlers bent
//! theirs, higher for a straw higher on the nest; a tap, the weaver's call. Under it a guitar, plucked
//! strings (Karplus and Strong's), vamps the turn I–I–IV–V while the colony builds, plays on thinner when
//! the genet comes and the colony's whistles chatter in alarm, and softly at night, when each warm
//! chamber is a note and the night's count a strummed chord.
//!
//! Everything is made live from the game (`Hit`, and `Ears` the audio thread reads), every buffer before
//! the audio thread runs.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{rest, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What sounds.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A pennywhistle phrase: whose whistle (0 the colony's, 1.. a weaver's ink), up to four pitches (Hz,
    /// 0 for none), each note's length (s), how strong, where (-1 left .. 1 right).
    Whistle {
        who: u8,
        notes: [f32; 4],
        each: f32,
        vel: f32,
        pan: f32,
    },
    /// The guitar strummed: a chord (0 I, 1 IV, 2 V), how hard.
    Strum { chord: u8, vel: f32 },
    /// A peck: a dry knock.
    Knock { vel: f32, pan: f32 },
}

/// What the audio thread reads from the game each block.
#[derive(Default)]
pub struct Ears {
    /// the vamp's level (0 silent .. 1)
    pub vamp: Ear,
    /// the colony's alarm (0 .. 1)
    pub alarm: Ear,
    /// the colony's busy chatter (0 .. 1)
    pub chatter: Ear,
}

const MAX_HITS: usize = 48;
const WHISTLES: usize = 10;
const STRINGS: usize = 8;
/// The key: G.
pub const G4: f32 = 392.0;

struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    pub ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                hits: Vec::with_capacity(MAX_HITS),
            })),
            ears: Arc::new(Ears::default()),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.shared.clone(), self.ears.clone()))
    }
}

/// A degree of G major's pentatonic scale, from G4, as Hz.
pub fn degree(k: i32) -> f32 {
    const STEPS: [i32; 5] = [0, 2, 4, 7, 9];
    let oct = k.div_euclid(5);
    let s = STEPS[k.rem_euclid(5) as usize] + 12 * oct;
    G4 * 2f32.powf(s as f32 / 12.0)
}

/// Each whistle's register (times the written pitch) and its breath.
fn register(who: u8) -> (f32, f32) {
    match who {
        0 => (4.0, 0.1),
        1 => (2.0, 0.16),
        2 => (1.5, 0.2),
        3 => (1.0, 0.22),
        _ => (2.5, 0.18),
    }
}

#[derive(Clone, Copy, Default)]
struct Whistle {
    on: bool,
    who: u8,
    notes: [f32; 4],
    each: f32,
    t: f32,
    vel: f32,
    pan: f32,
    phase: f32,
    freq: f32,
    env: f32,
    vib: f32,
    breath: Svf,
}

impl Whistle {
    fn target(&self) -> Option<(f32, f32)> {
        let i = (self.t / self.each.max(1e-3)) as usize;
        if i >= 4 || self.notes[i] <= 0.0 {
            return None;
        }
        let into = self.t - i as f32 * self.each;
        Some((self.notes[i], into))
    }

    fn tick(&mut self, sr: f32, noise: f32) -> f32 {
        let dt = 1.0 / sr;
        let (reg, breath) = register(self.who);
        let (goal, into, target) = match self.target() {
            Some((f, into)) => {
                // the bend: each note comes up into its pitch from below, as kwela players bend theirs
                let bend = (1.0 - into / 0.045).max(0.0);
                (1.0, into, f * reg * 2f32.powf(-1.8 * bend * bend / 12.0))
            }
            // the last note dies away where it was
            None => (0.0, 1.0, self.freq.clamp(100.0, 8000.0)),
        };
        if self.freq <= 0.0 {
            self.freq = target;
        }
        self.freq += (target - self.freq) * (1.0 - (-dt / 0.006).exp());
        self.vib = (self.vib + 5.8 * dt).fract();
        let depth = 0.006 * ((into - 0.12) / 0.1).clamp(0.0, 1.0);
        let hz = self.freq * (1.0 + depth * (TAU * self.vib).sin());
        self.phase = (self.phase + hz * dt).fract();
        let tau = if goal > 0.5 { 0.008 } else { 0.035 };
        self.env = rest(self.env + (goal - self.env) * (1.0 - (-dt / tau).exp()));
        self.t += dt;
        if goal < 0.5 && self.env < 1e-4 {
            self.on = false;
        }
        let tone = (TAU * self.phase).sin()
            + 0.12 * (2.0 * TAU * self.phase).sin()
            + 0.04 * (3.0 * TAU * self.phase).sin();
        // breath: the air through the fipple, at the note, and a chiff at each note's start
        let b = self.breath.tick(noise, hz.min(sr * 0.4), 6.0, sr).band;
        let chiff = (1.0 - into / 0.02).max(0.0) * noise * 0.3;
        (tone + breath * 2.5 * b + chiff) * self.env * self.vel
    }
}

/// A plucked string: a delay line, its loop softened each pass (Karplus and Strong, 1983).
struct String1 {
    buf: Vec<f32>,
    len: usize,
    at: usize,
    last: f32,
    pan: f32,
    damp: f32,
}

impl String1 {
    fn new(most: usize) -> String1 {
        String1 {
            buf: vec![0.0; most.max(2)],
            len: 2,
            at: 0,
            last: 0.0,
            pan: 0.0,
            damp: 0.996,
        }
    }

    fn pluck(&mut self, hz: f32, sr: f32, vel: f32, noise: &mut Noise, pan: f32, damp: f32) {
        self.len = ((sr / hz.max(30.0)) as usize).clamp(2, self.buf.len());
        self.at = 0;
        self.pan = pan;
        self.damp = damp;
        // a pick's attack: noise, a little rounded
        let mut lp = 0.0;
        for k in 0..self.len {
            lp += (noise.white() - lp) * 0.55;
            self.buf[k] = lp * vel;
        }
        for x in &mut self.buf[self.len..] {
            *x = 0.0;
        }
    }

    fn tick(&mut self) -> f32 {
        let y = self.buf[self.at];
        let n = self.buf[(self.at + 1) % self.len];
        let v = rest(0.5 * (y + n) * self.damp);
        self.buf[self.at] = v;
        self.at = (self.at + 1) % self.len;
        self.last = y;
        y
    }
}

/// The chords of the turn (G, C, D), their strings bottom up, and their bass.
const CHORDS: [[f32; 4]; 3] = [
    [196.0, 246.9, 293.7, 392.0],
    [261.6, 329.6, 392.0, 523.3],
    [293.7, 370.0, 440.0, 587.3],
];
const BASS: [[f32; 2]; 3] = [[98.0, 146.8], [130.8, 196.0], [146.8, 220.0]];
/// The turn, a chord a half bar: I I IV V (one of the two progressions most heard in kwela).
const TURN: [usize; 4] = [0, 0, 1, 2];
const TEMPO: f32 = 112.0;
const MOST_RATE: f32 = 192_000.0;

struct Band {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    whistles: [Whistle; WHISTLES],
    strings: Vec<String1>,
    next_string: usize,
    /// strums waiting their few milliseconds, string by string: (samples to wait, chord, string, vel)
    strum: [(i32, u8, u8, f32); 8],
    rate: f32,
    noise: Noise,
    tracks: [Track; 2],
    low: [OnePole; 2],
    /// the vamp's clock: eighths, and samples into this one
    eighth: u32,
    into: f32,
    vamp: f32,
    alarm: f32,
    chatter: f32,
    chirp_wait: f32,
    knock_env: f32,
    knock_pan: f32,
    knock_f: Svf,
    flutter: f32,
}

impl Band {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Band {
        let most = (MOST_RATE / 60.0) as usize + 8;
        Band {
            shared,
            ears,
            pending: Vec::with_capacity(MAX_HITS),
            whistles: [Whistle::default(); WHISTLES],
            strings: (0..STRINGS).map(|_| String1::new(most)).collect(),
            next_string: 0,
            strum: [(-1, 0, 0, 0.0); 8],
            rate: 0.0,
            noise: Noise::new(0x51_EAF7),
            tracks: [Track::new(6500.0, 0.003), Track::new(6500.0, 0.003)],
            low: [OnePole::default(); 2],
            eighth: 0,
            into: 0.0,
            vamp: 0.0,
            alarm: 0.0,
            chatter: 0.0,
            chirp_wait: 0.0,
            knock_env: 0.0,
            knock_pan: 0.0,
            knock_f: Svf::default(),
            flutter: 0.0,
        }
    }

    fn reset(&mut self, rate: f32) {
        self.rate = rate;
        self.whistles = [Whistle::default(); WHISTLES];
        for s in &mut self.strings {
            s.len = 2;
            s.buf.fill(0.0);
        }
        self.strum = [(-1, 0, 0, 0.0); 8];
    }

    fn whistle(&mut self, who: u8, notes: [f32; 4], each: f32, vel: f32, pan: f32) {
        if !notes
            .iter()
            .all(|f| f.is_finite() && (0.0..5000.0).contains(f))
            || notes[0] <= 0.0
        {
            return;
        }
        let slot = (0..WHISTLES)
            .find(|&k| !self.whistles[k].on)
            .unwrap_or_else(|| {
                (0..WHISTLES)
                    .max_by(|&a, &b| self.whistles[a].t.total_cmp(&self.whistles[b].t))
                    .unwrap_or(0)
            });
        self.whistles[slot] = Whistle {
            on: true,
            who: who.min(4),
            notes,
            each: each.clamp(0.02, 1.5),
            t: 0.0,
            vel: vel.clamp(0.0, 1.0),
            pan: pan.clamp(-1.0, 1.0),
            ..Whistle::default()
        };
    }

    fn strum_chord(&mut self, chord: u8, vel: f32) {
        // down across four strings, a few milliseconds apart
        let gap = (0.006 * self.rate) as i32;
        let mut n = 0;
        for slot in self.strum.iter_mut() {
            if slot.0 < 0 && n < 4 {
                *slot = (gap * n, chord.min(2), n as u8, vel);
                n += 1;
            }
        }
    }

    fn take(&mut self) {
        match self.shared.lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Whistle {
                    who,
                    notes,
                    each,
                    vel,
                    pan,
                } => self.whistle(who, notes, each, vel, pan),
                Hit::Strum { chord, vel } => self.strum_chord(chord, vel.clamp(0.0, 1.0)),
                Hit::Knock { vel, pan } => {
                    self.knock_env = vel.clamp(0.0, 1.0);
                    self.knock_pan = pan.clamp(-1.0, 1.0);
                }
            }
        }
        self.pending.clear();
    }

    fn pluck(&mut self, hz: f32, vel: f32, pan: f32, damp: f32) {
        let k = self.next_string;
        self.next_string = (k + 1) % STRINGS;
        let rate = self.rate;
        self.strings[k].pluck(hz, rate, vel, &mut self.noise, pan, damp);
    }

    /// The vamp, eighth by eighth: the bass on the beats, the chord chopped on the off-beats.
    fn groove(&mut self) {
        let beat = 60.0 / TEMPO;
        // swung eighths: the first of a pair longer
        let len = if self.eighth.is_multiple_of(2) {
            0.58
        } else {
            0.42
        } * beat
            * self.rate;
        self.into += 1.0;
        if self.into < len {
            return;
        }
        self.into = 0.0;
        self.eighth = (self.eighth + 1) % 16;
        if self.vamp < 0.02 {
            return;
        }
        let chord = TURN[(self.eighth / 4) as usize % 4];
        let v = self.vamp;
        match self.eighth % 4 {
            0 => self.pluck(BASS[chord][0], 0.9 * v, -0.1, 0.997),
            2 => self.pluck(BASS[chord][1], 0.7 * v, -0.1, 0.997),
            _ => {
                for (n, hz) in CHORDS[chord].iter().enumerate() {
                    self.pluck(*hz, 0.32 * v, 0.25 + 0.05 * n as f32, 0.985);
                }
            }
        }
    }

    /// The colony's own chatter, and its alarm when the genet is up: little high whistles at random.
    fn colony(&mut self) {
        self.chirp_wait -= 1.0 / self.rate;
        if self.chirp_wait > 0.0 {
            return;
        }
        let busy = self.chatter * 0.8 + self.alarm * 1.6;
        let mean = 1.0 / (0.2 + busy * 3.0);
        self.chirp_wait = mean * (0.3 + 1.4 * self.noise.uniform());
        if busy < 0.02 {
            return;
        }
        let k = (self.noise.uniform() * 7.0) as i32;
        let a = degree(k + 3);
        let b = degree(k + 4 + (self.noise.uniform() * 2.0) as i32);
        let pan = self.noise.white() * 0.8;
        if self.alarm > 0.1 && self.noise.uniform() < self.alarm {
            // the alarm: a harsh run of the same two, quick, lower and louder than the chatter
            let (a, b) = (degree(k - 2), degree(k - 1));
            self.whistle(0, [a, b, a, b], 0.035, 0.28, pan);
        } else {
            self.whistle(0, [a, b, 0.0, 0.0], 0.05, 0.18 * busy.min(1.0), pan);
        }
    }

    fn step(&mut self) -> [f32; 2] {
        let sr = self.rate;
        for i in 0..self.strum.len() {
            let (wait, chord, string, vel) = self.strum[i];
            if wait < 0 {
                continue;
            }
            if wait == 0 {
                self.strum[i].0 = -1;
                let hz = CHORDS[chord as usize][string as usize];
                self.pluck(hz, vel, 0.2, 0.994);
            } else {
                self.strum[i].0 = wait - 1;
            }
        }
        self.groove();
        self.colony();
        let (mut l, mut r) = (0.0, 0.0);
        for k in 0..WHISTLES {
            if !self.whistles[k].on {
                continue;
            }
            let n = self.noise.white();
            let w = &mut self.whistles[k];
            let s = w.tick(sr, n) * 0.3;
            l += s * (0.6 - 0.4 * w.pan);
            r += s * (0.6 + 0.4 * w.pan);
        }
        for s in &mut self.strings {
            let x = s.tick() * 0.5;
            l += x * (0.6 - 0.35 * s.pan);
            r += x * (0.6 + 0.35 * s.pan);
        }
        if self.knock_env > 1e-4 {
            let n = self.noise.white();
            let k = self.knock_f.tick(n, 1900.0, 3.0, sr).band * self.knock_env * 0.8;
            self.knock_env = rest(self.knock_env * (1.0 - 1.0 / (0.025 * sr)));
            l += k * (0.6 - 0.4 * self.knock_pan);
            r += k * (0.6 + 0.4 * self.knock_pan);
        }
        // the optical track: its highs gone soft, the low end thin, the grain's hiss, the projector's flutter
        self.flutter = (self.flutter + 24.0 / sr).fract();
        let fl = 1.0 + 0.008 * (TAU * self.flutter).sin();
        let mono_hiss = self.noise.white() * 0.002;
        let mut out = [0.0; 2];
        for (ch, x) in [l, r].into_iter().enumerate() {
            let y = self.track_tick(x, ch) * fl + mono_hiss;
            out[ch] = soft(y * 3.4);
        }
        out
    }

    /// The optical track, one channel: its top cut where the slit blurs it, its bottom thin.
    fn track_tick(&mut self, x: f32, ch: usize) -> f32 {
        let y = self.tracks[ch].tick(x, self.rate);
        y - self.low[ch].low(y, 90.0, self.rate)
    }
}

impl Synth for Band {
    fn prepare(&mut self, rate: f64) {
        self.reset((rate as f32).clamp(8000.0, MOST_RATE));
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = (rate as f32).clamp(8000.0, MOST_RATE);
        if (self.rate - rate).abs() > 1.0 {
            self.reset(rate);
        }
        self.take();
        let goal_v = finite(self.ears.vamp.get());
        let goal_a = finite(self.ears.alarm.get());
        self.chatter = finite(self.ears.chatter.get());
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            self.vamp = rest(self.vamp + (goal_v - self.vamp) * 0.00005);
            self.alarm = rest(self.alarm + (goal_a - self.alarm) * 0.0002);
            let o = self.step();
            if channels >= 2 {
                out[f * channels] = o[0];
                out[f * channels + 1] = o[1];
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (o[0] + o[1]);
            }
        }
    }
}

fn finite(x: f32) -> f32 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(s: &Sound, secs: f32) -> f32 {
        let mut b = s.synth();
        b.prepare(48_000.0);
        let mut out = vec![0.0f32; 4800 * 2];
        let mut sum = 0.0;
        let mut n = 0.0;
        for _ in 0..(secs * 10.0) as usize {
            b.render(&mut out, 2, 48_000.0);
            for x in &out {
                sum += x * x;
                n += 1.0;
            }
        }
        (sum / n).sqrt()
    }

    #[test]
    fn the_alarm_and_the_vamp_are_heard() {
        let s = Sound::default();
        s.ears.vamp.set(0.5);
        s.ears.alarm.set(1.0);
        s.ears.chatter.set(0.4);
        assert!(rms(&s, 6.0) > 0.02, "{}", rms(&s, 6.0));
    }

    #[test]
    fn a_peck_leaves_the_band_playing() {
        let s = Sound::default();
        s.ears.vamp.set(0.5);
        s.ears.alarm.set(1.0);
        s.ears.chatter.set(0.8);
        s.hit(Hit::Knock { vel: 0.9, pan: 0.1 });
        s.hit(Hit::Whistle {
            who: 0,
            notes: [degree(7), degree(5), degree(7), 0.0],
            each: 0.04,
            vel: 0.7,
            pan: 0.1,
        });
        let r = rms(&s, 6.0);
        assert!(r.is_finite() && r > 0.02, "{r}");
    }

    #[test]
    fn a_whistle_dies_away_at_its_last_pitch() {
        let mut w = Whistle {
            on: true,
            who: 0,
            notes: [degree(3), 0.0, 0.0, 0.0],
            each: 0.06,
            vel: 0.5,
            ..Whistle::default()
        };
        for k in 0..48_000 {
            let x = w.tick(48_000.0, ((k * 7919) % 13) as f32 / 6.5 - 1.0);
            assert!(
                x.is_finite() && w.freq.is_finite() && w.freq < 8000.0,
                "{k} {}",
                w.freq
            );
        }
        assert!(!w.on);
    }
}
