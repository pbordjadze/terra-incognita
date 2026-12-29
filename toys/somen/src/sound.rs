//! The flume's sound, prescored as *Kumo to Chūrippu* was (its songs and Ryūtarō Hirota's music for the
//! Shochiku orchestra recorded first, the drawings timed to them; SOURCES.md), and heard off a 1940s optical
//! track. A flute plays a little tune in the yonanuki major of Japan's school songs over a pizzicato bass,
//! and the tune runs as fast as the water does: tilt the flume and the music hurries or dawdles at once. The
//! water itself murmurs and bubbles faster when it runs faster; the bundle drops with a harp's run down and a
//! splash; each snap of chopsticks is a woodblock's tock, each mouthful a celesta's note; a bundle that
//! reaches the guest who asked is a xylophone's run up; what tumbles into the tub, a bassoon's low note; a
//! touch knocks the bamboo. The tune and the instruments are drawn, not taken from the film.

use std::sync::Arc;
use toy_kit::voice::{put, rest, settled, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

/// What the sound hears from the flume.
#[derive(Default)]
pub struct Ears {
    /// The water's speed, 0 (slowest) .. 1 (fastest).
    pub water: Ear,
    /// Counters: knocks (touches), drops, snaps, mouthfuls, mouthfuls for the asker, tub arrivals, bowls
    /// shown on a finished tray (with the last one's fill), rounds ended.
    pub knock: Ear,
    pub drop: Ear,
    pub snap: Ear,
    pub catch: Ear,
    pub asked: Ear,
    pub tub: Ear,
    pub reveal: Ear,
    pub reveal_fill: Ear,
    pub ended: Ear,
    /// The asker's noodles in another's mouth; a bowl set on the player's stack (and how many there are).
    pub stolen: Ear,
    pub bowl: Ear,
    pub bowl_n: Ear,
}

impl Ears {
    pub fn bump(e: &Ear) {
        e.set((e.get() + 1.0) % 100_000.0);
    }
}

/// The tune: eighths, in steps of the yonanuki major (C D E G A, then up an octave), -1 a rest. Drawn.
const TUNE: [i32; 32] = [
    2, 3, 4, 3, 2, 1, 0, -1, 2, 2, 3, 4, 5, 4, 3, -1, 4, 5, 4, 3, 2, 3, 1, -1, 2, 1, 0, 1, 2, 3, 0,
    -1,
];
/// The bass under it, a quarter at a time: the steps' roots.
const BASS: [i32; 16] = [0, 3, 0, 3, 0, 3, 4, 3, 4, 3, 0, 3, 1, 3, 0, 0];
const SCALE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];

fn step_hz(step: i32, base: f32) -> f32 {
    let s = step.max(0);
    let oct = s / 5;
    let semis = SCALE[(s % 5) as usize] + 12.0 * oct as f32;
    base * 2f32.powf(semis / 12.0)
}

/// A struck voice: two partials under one fall (celesta, harp, pizzicato, woodblock, xylophone, bamboo).
#[derive(Clone, Copy, Default)]
struct Tone {
    hz: f32,
    ratio: f32,
    second: f32,
    amp: f32,
    ph: [f32; 2],
    env: Strike,
    pan: f32,
}

impl Tone {
    fn tick(&mut self, sr: f32) -> f32 {
        if !self.env.sounding() {
            return 0.0;
        }
        let e = self.env.tick(sr);
        let a = (self.ph[0] * std::f32::consts::TAU).sin();
        let b = (self.ph[1] * std::f32::consts::TAU).sin();
        self.ph[0] = (self.ph[0] + self.hz / sr).fract();
        self.ph[1] = (self.ph[1] + self.hz * self.ratio / sr).fract();
        // the upper partial dies first
        let age = self.env.age().min(10.0);
        let up = (-age * 9.0).exp();
        (a + b * self.second * up) * e * self.amp
    }
}

/// A note waiting its turn (an arpeggio's later notes), in samples.
#[derive(Clone, Copy, Default)]
struct Pending {
    wait: f32,
    tone: Tone,
    decay: f32,
    live: bool,
}

pub struct Sound {
    ears: Arc<Ears>,
    heard: [f32; 11],
    noise: Noise,
    pink: Pink,
    tones: [Tone; 20],
    next_tone: usize,
    pending: [Pending; 12],
    /// The tune's place (eighths) and the flute's state.
    clock: f32,
    eighth: i32,
    flute_hz: Glide,
    flute_target: f32,
    flute_ph: [f32; 3],
    flute_env: f32,
    flute_on: bool,
    vib: f32,
    breath: Svf,
    water: Glide,
    bed: Svf,
    bubble: [f32; 3],
    splash: f32,
    splash_f: Svf,
    bassoon: (f32, f32, f32),
    bassoon_lp: OnePole,
    track: toy_kit::voice::optical::Track,
    hp: OnePole,
    catches: u32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            heard: [0.0; 11],
            noise: Noise::new(0x50_4E),
            pink: Pink::default(),
            tones: [Tone::default(); 20],
            next_tone: 0,
            pending: [Pending::default(); 12],
            clock: 0.0,
            eighth: -1,
            flute_hz: Glide::default(),
            flute_target: 523.25,
            flute_ph: [0.0; 3],
            flute_env: 0.0,
            flute_on: false,
            vib: 0.0,
            breath: Svf::default(),
            water: Glide::default(),
            bed: Svf::default(),
            bubble: [0.0; 3],
            splash: 0.0,
            splash_f: Svf::default(),
            bassoon: (0.0, 0.0, 0.0),
            bassoon_lp: OnePole::default(),
            track: toy_kit::voice::optical::Track::new(5200.0, 0.0025),
            hp: OnePole::default(),
            catches: 0,
        }
    }

    #[allow(clippy::too_many_arguments)] // a struck note's every quality, named where it is struck
    fn strike(
        &mut self,
        hz: f32,
        ratio: f32,
        second: f32,
        amp: f32,
        decay: f32,
        pan: f32,
        delay: f32,
    ) {
        let tone = Tone {
            hz,
            ratio,
            second,
            amp,
            pan,
            ..Default::default()
        };
        if delay > 0.0 {
            if let Some(p) = self.pending.iter_mut().find(|p| !p.live) {
                *p = Pending {
                    wait: delay,
                    tone,
                    decay,
                    live: true,
                };
            }
            return;
        }
        let i = self.next_tone % self.tones.len();
        self.next_tone = (i + 1) % self.tones.len();
        self.tones[i] = tone;
        self.tones[i].env.start(0.002, decay);
    }

    /// What changed since the last block, struck now.
    fn listen(&mut self, sr: f32) {
        let e = self.ears.clone();
        let now = [
            e.knock.get(),
            e.drop.get(),
            e.snap.get(),
            e.catch.get(),
            e.asked.get(),
            e.tub.get(),
            e.reveal.get(),
            e.ended.get(),
            e.stolen.get(),
            e.bowl.get(),
            0.0,
        ];
        let mut fresh = [false; 10];
        for i in 0..10 {
            fresh[i] = now[i] != self.heard[i];
            self.heard[i] = now[i];
        }
        let _ = sr;
        if fresh[0] {
            // the bamboo knocked: a hollow tube's odd partials
            self.strike(420.0, 3.0, 0.5, 0.32, 0.28, -0.2, 0.0);
        }
        if fresh[1] {
            for k in 0..6 {
                let hz = step_hz(9 - k, 392.0);
                self.strike(hz, 2.0, 0.25, 0.16, 0.7, -0.6, k as f32 * 0.045);
            }
            self.splash = 1.0;
        }
        if fresh[2] {
            self.strike(1150.0, 2.7, 0.6, 0.12, 0.07, 0.1, 0.0);
        }
        if fresh[3] {
            self.catches = self.catches.wrapping_add(1);
            let step = 5 + (self.catches % 5) as i32;
            self.strike(step_hz(step, 523.25), 4.0, 0.3, 0.13, 1.0, 0.2, 0.0);
        }
        if fresh[4] {
            for k in 0..3 {
                self.strike(
                    step_hz(5 + k * 2, 523.25),
                    3.9,
                    0.5,
                    0.2,
                    0.5,
                    0.3,
                    k as f32 * 0.07,
                );
            }
        }
        if fresh[5] {
            self.bassoon = (146.8, 1.0, 0.0);
        }
        if fresh[6] {
            let fill = e.reveal_fill.get().clamp(0.0, 1.0);
            if fill >= 0.4 {
                let step = 5 + (fill * 4.0).round() as i32;
                self.strike(step_hz(step, 523.25), 4.0, 0.4, 0.22, 1.2, 0.0, 0.0);
            } else {
                self.strike(130.8, 2.0, 0.2, 0.12, 0.35, 0.0, 0.0);
            }
        }
        if fresh[8] {
            // someone else's mouthful: a soft fall of two pizzicato notes, a sigh, never a jeer
            self.strike(step_hz(4, 196.0), 2.0, 0.3, 0.16, 0.35, -0.3, 0.0);
            self.strike(step_hz(2, 196.0), 2.0, 0.3, 0.14, 0.5, -0.3, 0.12);
        }
        if fresh[9] {
            // a bowl set on the stack: porcelain's clink, a step higher for each
            let n = e.bowl_n.get().clamp(1.0, 5.0) as i32;
            self.strike(step_hz(6 + n, 523.25), 2.76, 0.6, 0.2, 0.5, 0.25, 0.0);
            self.strike(
                step_hz(6 + n, 523.25) * 1.5,
                2.3,
                0.4,
                0.08,
                0.3,
                0.25,
                0.03,
            );
        }
        if fresh[7] {
            for (k, s) in [0, 2, 4, 5].iter().enumerate() {
                self.strike(
                    step_hz(*s + 5, 261.6),
                    2.0,
                    0.3,
                    0.12,
                    1.8,
                    0.0,
                    k as f32 * 0.02,
                );
            }
        }
    }

    fn pend(&mut self, n: f32) {
        for i in 0..self.pending.len() {
            if !self.pending[i].live {
                continue;
            }
            self.pending[i].wait -= n;
            if self.pending[i].wait <= 0.0 {
                self.pending[i].live = false;
                let p = self.pending[i];
                let j = self.next_tone % self.tones.len();
                self.next_tone = (j + 1) % self.tones.len();
                self.tones[j] = p.tone;
                self.tones[j].env.start(0.002, p.decay);
            }
        }
    }

    /// The tune's next eighth, if one is due: the flute's note and, on the quarter, the bass.
    fn tune(&mut self, sr: f32, water: f32) {
        let eighths_per_s = 2.2 + 4.4 * water;
        self.clock += eighths_per_s / sr;
        let e = self.clock.floor() as i32;
        if e == self.eighth {
            return;
        }
        self.eighth = e;
        if self.clock > 1.0e6 {
            self.clock = 0.0;
        }
        let i = e.rem_euclid(32) as usize;
        let step = TUNE[i];
        self.flute_on = step >= 0;
        if step >= 0 {
            self.flute_target = step_hz(step, 523.25);
            if self.flute_hz.v < 1.0 {
                self.flute_hz.v = self.flute_target;
            }
            self.flute_env = 0.0;
        }
        if i.is_multiple_of(2) {
            let root = BASS[(i / 2) % 16];
            self.strike(step_hz(root, 65.4), 2.0, 0.4, 0.3, 0.42, 0.0, 0.0);
        }
    }

    /// One sample of the flute: a sine with its two next partials, a breath, a slow vibrato.
    fn flute(&mut self, sr: f32) -> f32 {
        let hz = self.flute_hz.to(self.flute_target, Glide::rate(0.025, sr));
        self.vib = (self.vib + 5.4 / sr).fract();
        let hz = hz * (1.0 + 0.004 * (self.vib * std::f32::consts::TAU).sin());
        // tongued at each note, held, let go over a rest
        let target = if self.flute_on { 1.0 } else { 0.0 };
        let rate = if self.flute_on { 30.0 } else { 9.0 };
        self.flute_env = rest(self.flute_env + (target - self.flute_env) * (rate / sr).min(1.0));
        let mut y = 0.0;
        for (k, a) in [(1.0, 1.0), (2.0, 0.22), (3.0, 0.07)] {
            let i = (k as usize) - 1;
            self.flute_ph[i] = (self.flute_ph[i] + hz * k / sr).fract();
            y += (self.flute_ph[i] * std::f32::consts::TAU).sin() * a;
        }
        let breath = self.breath.tick(self.noise.white(), hz * 2.0, 0.6, sr).band;
        (y + breath * 0.12) * self.flute_env * 0.11
    }

    /// The water: a murmur that brightens with speed, bubbles that come faster.
    fn water(&mut self, sr: f32, w: f32) -> f32 {
        let white = self.noise.white();
        let p = self.pink.tick(white);
        let murmur = self.bed.tick(p, 500.0 + 1700.0 * w, 1.1, sr).band * (0.05 + 0.06 * w);
        // a bubble: a short sine whose pitch rises as it closes
        if self.bubble[2] <= 0.0 && self.noise.uniform() < (3.0 + 22.0 * w) / sr {
            self.bubble = [0.0, 500.0 + 900.0 * self.noise.uniform(), 1.0];
        }
        let mut b = 0.0;
        if self.bubble[2] > 0.0 {
            self.bubble[0] = (self.bubble[0] + self.bubble[1] / sr).fract();
            self.bubble[1] *= 1.0 + 9.0 / sr;
            self.bubble[2] = rest(self.bubble[2] * (1.0 - 60.0 / sr));
            b = (self.bubble[0] * std::f32::consts::TAU).sin() * self.bubble[2] * 0.03;
            if self.bubble[2] < 1e-3 {
                self.bubble[2] = 0.0;
            }
        }
        let splash = if self.splash > 0.0 {
            self.splash = rest(self.splash * (1.0 - 9.0 / sr));
            self.splash_f.tick(white, 2600.0, 1.2, sr).band * self.splash * 0.3
        } else {
            0.0
        };
        murmur + b + splash
    }

    /// The bassoon's low note as something reaches the tub.
    fn bassoon(&mut self, sr: f32) -> f32 {
        let (hz, env, ph) = self.bassoon;
        if env <= 0.0 {
            return 0.0;
        }
        let ph = (ph + hz / sr).fract();
        let x = (ph * std::f32::consts::TAU).sin()
            + 0.5 * (ph * 2.0 * std::f32::consts::TAU).sin()
            + 0.3 * (ph * 3.0 * std::f32::consts::TAU).sin();
        let env = rest(env * (1.0 - 5.0 / sr));
        let hz = (hz * (1.0 - 0.9 / sr)).max(98.0);
        self.bassoon = (hz, if env < 1e-3 { 0.0 } else { env }, ph);
        self.bassoon_lp.low(x * env, 700.0, sr) * 0.16
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = if rate.is_finite() && rate > 1000.0 {
            rate as f32
        } else {
            48_000.0
        };
        let channels = channels.max(1);
        self.listen(sr);
        let w = self.ears.water.get().clamp(0.0, 1.0);
        let frames = out.len() / channels;
        self.pend(frames as f32 / sr);
        let wr = Glide::rate(0.15, sr);
        for frame in out.chunks_mut(channels) {
            let water = self.water.to(w, wr);
            self.tune(sr, water);
            let mut l = 0.0;
            let mut r = 0.0;
            for t in self.tones.iter_mut() {
                let y = t.tick(sr);
                l += y * (1.0 - t.pan) * 0.5;
                r += y * (1.0 + t.pan) * 0.5;
            }
            let mid = self.flute(sr) + self.water(sr, water) + self.bassoon(sr);
            let mono = (l + r) * 0.5 + mid;
            // the optical track: its highs gone, its hiss, the lows the speaker can't give
            let y = self.track.tick(mono, sr);
            let y = y - self.hp.low(y, 70.0, sr);
            let side = (l - r) * 0.3;
            let y = settled(soft(y * 1.6));
            put(frame, y + side, y - side);
        }
    }
}
