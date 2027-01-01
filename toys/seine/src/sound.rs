//! The sound of the haul, made live from it: the haul song as the crews sing it, a caller and the lines
//! answering on the pull (vocables, not words: the sounds that "steady the tempo and co-ordination"), a
//! stick knocked on a canoe's edge to keep the time, the whistle blown while they pull (Polly Hill saw one
//! at Ketu in 1963), the rope's creak in the hands, the surf, the fish, the basins.
//!
//! The film's own score was played on the kora (`kora.rs`): here it answers the haul's moments, a run up
//! when a friend takes a rope and down when one goes, a note climbing for every basin filled, a flourish as
//! the bag comes up the sand.
//!
//! The voices are formant voices: a buzz from a glottal pulse shaped by three resonances that glide from
//! vowel to vowel. Your pull is a grunt with the rope's creak; a friend's is their own voice's "hey", each
//! seat its own pitch and vowel, from their side of the beach.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{
    fall, pan, put, semis, settled, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf,
};
use toy_kit::Synth;

/// Things struck, from the haul.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// the caller's call: up to three notes (semitones over his voice), which phrase
    Call {
        phrase: u8,
    },
    /// the lines' answer on the pull; `spread` how far apart they come in (s)
    Answer {
        spread: f32,
    },
    /// a pull: whose seat, its worth (0 slack, 1 near, 2 good, 3 nothing to haul), whether mine
    Pull {
        seat: u8,
        worth: u8,
        mine: bool,
    },
    /// the stick on the canoe's edge, and the whistle
    Knock,
    Whistle,
    /// a fish leaping out over the float line (-1 left .. 1 right)
    Splash {
        pan: f32,
    },
    /// a basin filled (its number)
    Basin {
        k: u8,
    },
    /// the beach's cheer as the bag comes up
    Cheer,
    /// the singing between hauls: the crew's over the catch, or the women's carrying it off; the call or
    /// the answer, which phrase
    Joy {
        women: bool,
        answer: bool,
        phrase: u8,
    },
    /// someone came onto the ropes, or went (their side)
    Greet {
        pan: f32,
    },
    Farewell {
        pan: f32,
    },
}

const MAX_HITS: usize = 48;
const SINGERS: usize = 18;

#[derive(Default)]
pub struct Shared {
    hits: Mutex<Vec<Hit>>,
    /// the breakers' loudness (0..1) and the haul's (the song's level: 0 between nets)
    pub surf: Ear,
    pub song: Ear,
}

#[derive(Clone)]
pub struct Sound(pub Arc<Shared>);

impl Default for Sound {
    fn default() -> Sound {
        let s = Shared::default();
        if let Ok(mut h) = s.hits.lock() {
            h.reserve(MAX_HITS);
        }
        s.song.set(1.0);
        Sound(Arc::new(s))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.hits.lock() {
            if s.len() < MAX_HITS {
                s.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone(), 48_000.0))
    }
}

/// Vowels' first three formants (Hz): a, e, i, o, u.
const VOWELS: [[f32; 3]; 5] = [
    [730.0, 1150.0, 2650.0],
    [470.0, 1950.0, 2600.0],
    [310.0, 2250.0, 3000.0],
    [480.0, 820.0, 2550.0],
    [340.0, 720.0, 2450.0],
];
const A: u8 = 0;
const E: u8 = 1;
const I: u8 = 2;
const O: u8 = 3;
const U: u8 = 4;

/// The caller's phrases: three notes each (semitones over his voice; the pentatonic of the answer).
const PHRASES: [[f32; 3]; 4] = [
    [7.0, 9.0, 7.0],
    [4.0, 7.0, 4.0],
    [9.0, 7.0, 4.0],
    [2.0, 4.0, 0.0],
];

/// One sung syllable or phrase: a pitch through up to three notes, a vowel gliding to another.
#[derive(Clone, Copy, Default)]
struct Singer {
    on: bool,
    t: f32,
    dur: f32,
    hz: f32,
    notes: [f32; 3],
    n: usize,
    v: [u8; 2],
    gain: f32,
    pan: f32,
    rough: f32,
    phase: f32,
    vib: f32,
    pitch: Glide,
    f: [Svf; 3],
    src: OnePole,
}

impl Singer {
    #[allow(clippy::too_many_arguments)] // a sung note is all of these at once
    fn start(
        &mut self,
        delay: f32,
        dur: f32,
        hz: f32,
        notes: &[f32],
        v: [u8; 2],
        gain: f32,
        pan: f32,
        rough: f32,
    ) {
        let mut ns = [0.0; 3];
        for (k, x) in notes.iter().take(3).enumerate() {
            ns[k] = *x;
        }
        *self = Singer {
            on: true,
            t: -delay,
            dur,
            hz,
            notes: ns,
            n: notes.len().clamp(1, 3),
            v,
            gain,
            pan,
            rough,
            ..Singer::default()
        };
    }

    fn tick(&mut self, noise: &mut Noise, sr: f32) -> (f32, f32) {
        if !self.on {
            return (0.0, 0.0);
        }
        self.t += 1.0 / sr;
        if self.t < 0.0 {
            return (0.0, 0.0);
        }
        if self.t > self.dur + 0.15 {
            self.on = false;
            return (0.0, 0.0);
        }
        let f = (self.t / self.dur).clamp(0.0, 0.999);
        let note = self.notes[((f * self.n as f32) as usize).min(self.n - 1)];
        let target = semis(self.hz, note);
        if self.pitch.v < 20.0 {
            self.pitch.v = target * 0.94;
        }
        let hz = self.pitch.to(target, Glide::rate(0.035, sr));
        self.vib = (self.vib + 5.2 / sr).fract();
        let hz = hz * (1.0 + 0.012 * (TAU * self.vib).sin() * f);
        self.phase = (self.phase + hz / sr).fract();
        // the glottal pulse: a ramp's fall made soft, and breath
        let pulse = 1.0 - 2.0 * self.phase;
        let src = self.src.low(
            pulse * pulse * pulse + noise.white() * self.rough,
            3800.0,
            sr,
        );
        let va = VOWELS[usize::from(self.v[0]).min(4)];
        let vb = VOWELS[usize::from(self.v[1]).min(4)];
        let g = (f * 1.6).min(1.0);
        let mut y = 0.0;
        for k in 0..3 {
            let fk = va[k] + (vb[k] - va[k]) * g;
            let b = self.f[k].tick(src, fk, 0.16 + 0.05 * k as f32, sr).band;
            y += b * [1.0, 0.55, 0.3][k];
        }
        // the envelope: in quick, held, out
        let att = (self.t / 0.03).min(1.0);
        let rel = ((self.dur + 0.15 - self.t) / 0.15).clamp(0.0, 1.0);
        let accent = 1.0 + 0.6 * fall(self.t, 0.08);
        let a = att * rel * accent * self.gain;
        let (l, r) = pan(self.pan);
        let s = settled(y * a);
        (s * l, s * r)
    }
}

/// A struck body: a few modes ringing down.
#[derive(Clone, Copy, Default)]
struct Modal {
    s: Strike,
    hz: [f32; 3],
    amp: [f32; 3],
    ph: [f32; 3],
    pan: f32,
    noise: f32,
}

impl Modal {
    fn strike(&mut self, hz: [f32; 3], amp: [f32; 3], decay: f32, pan: f32, noise: f32) {
        self.hz = hz;
        self.amp = amp;
        self.ph = [0.0; 3];
        self.pan = pan;
        self.noise = noise;
        self.s.start(0.0015, decay);
    }
    fn tick(&mut self, n: &mut Noise, sr: f32) -> (f32, f32) {
        if !self.s.sounding() {
            return (0.0, 0.0);
        }
        let e = self.s.tick(sr);
        let mut y = 0.0;
        for k in 0..3 {
            self.ph[k] = (self.ph[k] + self.hz[k] / sr).fract();
            y += (TAU * self.ph[k]).sin() * self.amp[k];
        }
        let age = self.s.age();
        y += n.white() * self.noise * fall(age.min(1.0), 0.01);
        let (l, r) = pan(self.pan);
        (y * e * l, y * e * r)
    }
}

pub struct Voice {
    shared: Arc<Shared>,
    hits: Vec<Hit>,
    singers: [Singer; SINGERS],
    next: usize,
    knocks: [Modal; 6],
    basins: [Modal; 4],
    splash: [(Strike, Svf, f32, f32); 6],
    creak: [(Strike, Svf, f32, f32); 4],
    whistle: Strike,
    whistle_ph: f32,
    noise: Noise,
    pink: [Pink; 2],
    surf_lp: [OnePole; 2],
    surf: Glide,
    kora: crate::kora::Kora,
    sr: f32,
    k: usize,
}

impl Voice {
    fn new(shared: Arc<Shared>, sr: f32) -> Voice {
        Voice {
            shared,
            hits: Vec::with_capacity(MAX_HITS),
            singers: [Singer::default(); SINGERS],
            next: 0,
            knocks: [Modal::default(); 6],
            basins: [Modal::default(); 4],
            splash: [(Strike::default(), Svf::default(), 0.0, 3200.0); 6],
            creak: [(Strike::default(), Svf::default(), 0.0, 900.0); 4],
            whistle: Strike::default(),
            whistle_ph: 0.0,
            noise: Noise::new(0x5E1E),
            pink: [Pink::default(), Pink::default()],
            surf_lp: [OnePole::default(); 2],
            surf: Glide::default(),
            kora: crate::kora::Kora::new(sr),
            sr,
            k: 0,
        }
    }

    fn singer(&mut self) -> &mut Singer {
        // the next free one, or the oldest
        let i = (0..SINGERS)
            .map(|k| (self.next + k) % SINGERS)
            .find(|i| !self.singers[*i].on)
            .unwrap_or(self.next);
        self.next = (i + 1) % SINGERS;
        &mut self.singers[i]
    }

    fn rand(&mut self) -> f32 {
        self.noise.uniform()
    }

    fn take(&mut self) {
        if let Ok(mut h) = self.shared.hits.try_lock() {
            self.hits.extend(h.drain(..).take(MAX_HITS));
        }
        let hits = std::mem::take(&mut self.hits);
        for h in &hits {
            self.play(*h);
        }
        self.hits = hits;
        self.hits.clear();
    }

    fn play(&mut self, h: Hit) {
        let song = self.shared.song.get().clamp(0.0, 1.0);
        match h {
            Hit::Call { phrase } => {
                let p = PHRASES[usize::from(phrase) % PHRASES.len()];
                let v = [[A, E], [O, E], [E, A], [A, O]][usize::from(phrase) % 4];
                self.singer()
                    .start(0.0, 0.78, 196.0, &p, v, 0.55 * song, 0.0, 0.05);
            }
            Hit::Answer { spread } => {
                let voices = [
                    (130.0, 0.0),
                    (130.0, 7.0),
                    (98.0, 12.0),
                    (146.0, 0.0),
                    (110.0, 7.0),
                ];
                for (k, (hz, n)) in voices.iter().enumerate() {
                    let d = self.rand() * spread.clamp(0.0, 1.2);
                    let det = 1.0 + (self.rand() - 0.5) * 0.02;
                    let pn = (k as f32 / 4.0 - 0.5) * 1.2;
                    self.singer().start(
                        d,
                        0.5,
                        hz * det,
                        &[*n, *n - 2.0],
                        [O, E],
                        0.3 * song,
                        pn,
                        0.12,
                    );
                }
            }
            Hit::Pull { seat, worth, mine } => self.pull(seat, worth, mine),
            Hit::Knock => {
                let k = self.k % self.knocks.len();
                self.k += 1;
                self.knocks[k].strike([820.0, 2150.0, 3900.0], [0.5, 0.25, 0.1], 0.09, 0.15, 0.4);
            }
            Hit::Whistle => {
                self.whistle.start(0.01, 0.32);
            }
            Hit::Splash { pan } => {
                if let Some(s) = self.splash.iter_mut().find(|s| !s.0.sounding()) {
                    s.0.start(0.002, 0.12);
                    s.2 = pan;
                }
            }
            Hit::Basin { k } => {
                let i = usize::from(k) % self.basins.len();
                let f = 300.0 + f32::from(k % 5) * 17.0;
                self.basins[i].strike([f, f * 2.32, f * 4.11], [0.25, 0.15, 0.08], 0.7, 0.0, 0.8);
                // and the kora climbs a note for every basin filled
                let n = crate::kora::NOTES[usize::from(k) % crate::kora::NOTES.len()];
                self.kora.pluck(n, 0.0, 0.5, 0.2);
            }
            Hit::Cheer => {
                for (k, n) in [5usize, 7, 9, 8, 6].iter().enumerate() {
                    self.kora
                        .pluck(crate::kora::NOTES[*n], k as f32 * 0.11, 0.45, -0.2);
                }
                for k in 0..6 {
                    let d = self.rand() * 0.3;
                    let hz = 150.0 + self.rand() * 90.0;
                    let pn = (k as f32 / 5.0 - 0.5) * 1.6;
                    self.singer()
                        .start(d, 0.9, hz, &[0.0, 5.0, 7.0], [E, I], 0.22, pn, 0.15);
                }
            }
            Hit::Joy {
                women,
                answer,
                phrase,
            } => self.joy(women, answer, phrase),
            Hit::Greet { pan } => {
                // a friend on the ropes: a run up the kora from their side
                for (k, n) in [3usize, 4, 5, 7].iter().enumerate() {
                    self.kora
                        .pluck(crate::kora::NOTES[*n], k as f32 * 0.09, 0.45, pan);
                }
                self.singer()
                    .start(0.0, 0.5, 196.0, &[4.0, 9.0], [A, E], 0.5, pan * 0.3, 0.05);
                self.singer()
                    .start(0.45, 0.3, 130.0, &[7.0], [E, E], 0.4, pan, 0.1);
            }
            Hit::Farewell { pan } => {
                // and going: the run down, softly
                for (k, n) in [7usize, 5, 4, 3, 1].iter().enumerate() {
                    self.kora
                        .pluck(crate::kora::NOTES[*n], k as f32 * 0.14, 0.38, pan);
                }
                self.singer()
                    .start(0.0, 0.6, 196.0, &[9.0, 4.0], [O, A], 0.45, pan * 0.3, 0.05);
            }
        }
    }

    /// The singing between hauls, on the haul song's beat: the crew's over the catch, bright and all
    /// together, and the women's, higher, as they carry it off up the beach.
    fn joy(&mut self, women: bool, answer: bool, phrase: u8) {
        let p = PHRASES[usize::from(phrase) % PHRASES.len()];
        let (lead, low, v) = if women {
            (294.0, 220.0, [[A, E], [E, A]])
        } else {
            (220.0, 130.0, [[E, I], [A, E]])
        };
        if !answer {
            let vv = v[usize::from(phrase) % 2];
            let pn = if women { 0.25 } else { -0.15 };
            self.singer().start(0.0, 0.8, lead, &p, vv, 0.42, pn, 0.05);
            return;
        }
        for k in 0..5 {
            let d = self.rand() * 0.08;
            let det = 1.0 + (self.rand() - 0.5) * 0.025;
            let pn = (k as f32 / 4.0 - 0.5) * 1.3;
            let n = [0.0, 7.0, 12.0, 4.0, 0.0][k];
            let hz = if k == 2 { low * 0.75 } else { low };
            self.singer()
                .start(d, 0.7, hz * det, &[n, n + 2.0, n], v[1], 0.24, pn, 0.1);
        }
        if !women {
            // and hands clapped on the answer
            let k = self.k % self.knocks.len();
            self.k += 1;
            self.knocks[k].strike([1400.0, 2900.0, 5200.0], [0.3, 0.18, 0.08], 0.05, -0.2, 0.9);
        }
    }

    fn pull(&mut self, seat: u8, worth: u8, mine: bool) {
        let side = if seat.is_multiple_of(2) { -0.6 } else { 0.6 };
        if let Some(c) = self.creak.iter_mut().find(|c| !c.0.sounding()) {
            c.0.start(0.004, if worth == 0 { 0.12 } else { 0.22 });
            c.2 = side;
        }
        if mine {
            // a grunt on the rope
            let hz = if worth == 0 { 100.0 } else { 118.0 };
            self.singer()
                .start(0.0, 0.16, hz, &[0.0], [U, A], 0.5, side * 0.5, 0.3);
            return;
        }
        // a friend's own "hey", their seat's pitch and vowel
        let (hz, v) = [
            (165.0, [A, E]),
            (220.0, [E, I]),
            (147.0, [O, E]),
            (247.0, [I, E]),
        ][usize::from(seat % 4)];
        let gain = if worth == 0 { 0.25 } else { 0.42 };
        self.singer()
            .start(0.0, 0.26, hz, &[0.0, 2.0], v, gain, side, 0.08);
    }

    fn surf(&mut self, sr: f32) -> (f32, f32) {
        let level = self
            .surf
            .to(self.shared.surf.get().clamp(0.0, 1.0), Glide::rate(0.3, sr));
        let w0 = self.noise.white();
        let w1 = self.noise.white();
        let a = self.pink[0].tick(w0);
        let b = self.pink[1].tick(w1);
        let hz = 500.0 + 1700.0 * level;
        let l = self.surf_lp[0].low(a, hz, sr);
        let r = self.surf_lp[1].low(b, hz, sr);
        let g = 0.05 + 0.4 * level * level;
        (l * g, r * g)
    }

    fn effects(&mut self, sr: f32) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        let n = &mut self.noise;
        for k in self.knocks.iter_mut().chain(self.basins.iter_mut()) {
            let (a, b) = k.tick(n, sr);
            l += a;
            r += b;
        }
        for (s, f, p, hz) in self.splash.iter_mut().chain(self.creak.iter_mut()) {
            if !s.sounding() {
                continue;
            }
            let e = s.tick(sr);
            let y = f.tick(n.white(), *hz, 0.4, sr).band * e * 0.5;
            let (a, b) = pan(*p);
            l += y * a;
            r += y * b;
        }
        if self.whistle.sounding() {
            // (its age read before the tick: on its last sample the tick ends it, and an ended strike's
            // age is infinite)
            let age = self.whistle.age();
            let e = self.whistle.tick(sr);
            let trill = 0.6 + 0.4 * (TAU * age * 31.0).sin();
            self.whistle_ph = (self.whistle_ph + 2950.0 / sr).fract();
            let y = (TAU * self.whistle_ph).sin() * e * trill * 0.08;
            l += y;
            r += y;
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.sr = rate as f32;
        self.kora = crate::kora::Kora::new(self.sr);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, _rate: f64) {
        self.take();
        let sr = self.sr;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = self.surf(sr);
            for s in &mut self.singers {
                let (a, b) = s.tick(&mut self.noise, sr);
                l += a;
                r += b;
            }
            let (a, b) = self.effects(sr);
            l += a;
            r += b;
            let (a, b) = self.kora.tick(&mut self.noise);
            l += a;
            r += b;
            put(frame, soft(l * 0.6), soft(r * 0.6));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hit_sounds_finite() {
        let hits = [
            Hit::Call { phrase: 3 },
            Hit::Answer { spread: 0.7 },
            Hit::Pull {
                seat: 1,
                worth: 2,
                mine: false,
            },
            Hit::Pull {
                seat: 0,
                worth: 0,
                mine: true,
            },
            Hit::Knock,
            Hit::Whistle,
            Hit::Splash { pan: 0.6 },
            Hit::Basin { k: 4 },
            Hit::Cheer,
            Hit::Joy {
                women: true,
                answer: true,
                phrase: 2,
            },
            Hit::Joy {
                women: false,
                answer: false,
                phrase: 1,
            },
            Hit::Greet { pan: 0.7 },
            Hit::Farewell { pan: -0.7 },
        ];
        for h in hits {
            let s = Sound::default();
            let mut v = s.synth();
            s.hit(h);
            let mut buf = vec![0.0f32; 4800 * 2];
            for k in 0..30 {
                v.render(&mut buf, 2, 48_000.0);
                assert!(buf.iter().all(|x| x.is_finite()), "{h:?} block {k}");
            }
        }
    }
}
