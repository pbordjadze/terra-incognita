//! The sound: a concertina in a Johannesburg bioscope, 1916, playing a vastrap for the cartoon, the way a
//! boeremusiek band's lead plays one (the tune is ours). A concertina is free reeds: a brass tongue for each
//! note, set speaking by the bellows' air, slow to start, buzzy, a little sour at the top; its buttons clack
//! and its bellows breathe. Here the hunt plays it:
//!   the tune keeps going, oom-pa under the melody, quicker as the sun goes down and the swallows speed up,
//!   lifted to its upper octave while the fish is on a streak;
//!   a leap is the player's run up the buttons; a catch a full chord squeezed hard and held;
//!   a miss a reed starved of air, sagging flat, and a wheeze of the bellows;
//!   a swallow drinking is two grace notes at the top ("witt-witt"), one pulling up a "splee-plink";
//!   the water's splashes are the hall's effects man with his tray of gravel and his bucket.
//! All through the hall: its walls' short echo and the dull top of a room full of people.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, sine, soft, Ear, Noise, OnePole};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a run up the buttons from a low note (how high it went: 0..1)
    Leap {
        high: f32,
    },
    Catch {
        streak: f32,
    },
    Miss,
    /// the fish breaking the water (how big: 0..1, and where left-right)
    Splash {
        big: f32,
        pan: f32,
    },
    Sip {
        pan: f32,
    },
    Flare {
        pan: f32,
    },
    /// the round's last chord
    Cadence,
    /// the first note of a round
    Start,
}

const MAX_HITS: usize = 32;

#[derive(Default)]
struct Shared {
    hits: Mutex<Vec<Hit>>,
    /// beats a minute; how loud the tune plays (0..1); its octave lift (0..1)
    tempo: Ear,
    level: Ear,
    lift: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Shared>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.0.hits.lock() {
            if v.len() < MAX_HITS {
                v.push(h);
            }
        }
    }
    pub fn tempo(&self, bpm: f32, level: f32, lift: f32) {
        self.0.tempo.set(bpm);
        self.0.level.set(level);
        self.0.lift.set(lift);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// G major on the right hand's row: the scale's degrees as semitones above G4.
const SCALE: [f32; 15] = [
    -5.0, -3.0, -1.0, 0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0, 14.0, 16.0, 17.0, 19.0,
];
/// The melody, eighth notes, scale degrees (3 = the tonic; -1 a rest); sixteen bars of 2/4.
const TUNE: [i8; 64] = [
    7, 5, 7, 5, 6, 4, 6, 4, 5, 3, 5, 7, 6, 5, 4, -1, //
    7, 5, 7, 5, 6, 4, 6, 8, 7, 6, 5, 4, 3, -1, 3, -1, //
    10, 9, 8, 7, 8, 7, 6, 4, 9, 8, 7, 6, 7, 5, 3, -1, //
    5, 7, 9, 10, 9, 8, 7, 6, 5, 4, 6, 4, 3, -1, 3, -1,
];
/// The bass under each bar: I or V (semitones above G2).
const BASS: [f32; 8] = [0.0, 7.0, 0.0, 7.0, 0.0, 7.0, 7.0, 0.0];

const G4: f32 = 392.0;

#[derive(Clone, Copy, Default)]
struct Reed {
    on: bool,
    f: f32,
    phase: f32,
    amp: f32,
    /// seconds sounding, and how long the button is held
    age: f32,
    hold: f32,
    pan: f32,
    /// a starved reed's sag (semitones a second, down)
    sag: f32,
    /// how slowly it speaks (s)
    attack: f32,
}

const REEDS: usize = 20;

#[derive(Clone, Copy, Default)]
struct Hiss {
    left: f32,
    vel: f32,
    pan: f32,
    lp: OnePole,
    /// gravel (crackle) or water (rush)
    gravel: bool,
}

struct Voice {
    shared: Arc<Shared>,
    pending: Vec<Hit>,
    reeds: [Reed; REEDS],
    hiss: [Hiss; 6],
    noise: Noise,
    rate: f32,
    /// beats into the tune, and the next eighth to play
    beat: f64,
    eighth: i64,
    echo: Vec<[f32; 2]>,
    at: usize,
    room: [OnePole; 2],
    breath: OnePole,
    level: f32,
    clack: f32,
}

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            reeds: [Reed::default(); REEDS],
            hiss: [Hiss::default(); 6],
            noise: Noise::new(0x7163),
            rate: 48000.0,
            beat: 0.0,
            eighth: -1,
            // the hall's echo, made once for any rate up to 192 kHz
            echo: vec![[0.0; 2]; 192_000 / 8],
            at: 0,
            room: [OnePole::default(); 2],
            breath: OnePole::default(),
            level: 0.0,
            clack: 0.0,
        }
    }

    fn press(&mut self, semis: f32, amp: f32, hold: f32, pan: f32) {
        let i = (0..REEDS).find(|&i| !self.reeds[i].on).unwrap_or_else(|| {
            (0..REEDS)
                .max_by(|&a, &b| self.reeds[a].age.total_cmp(&self.reeds[b].age))
                .unwrap_or(0)
        });
        self.reeds[i] = Reed {
            on: true,
            f: G4 * 2f32.powf(semis / 12.0),
            phase: self.noise.uniform(),
            amp,
            age: 0.0,
            hold,
            pan,
            sag: 0.0,
            attack: 0.018 + 0.01 * (1.0 - amp).max(0.0),
        };
        self.clack = self.clack.max(0.4 * amp);
    }

    fn splash(&mut self, big: f32, pan: f32, gravel: bool) {
        if let Some(h) = self.hiss.iter_mut().find(|h| h.left <= 0.0) {
            *h = Hiss {
                left: 0.15 + 0.5 * big,
                vel: big,
                pan,
                lp: OnePole::default(),
                gravel,
            };
        }
    }

    fn take_hits(&mut self) {
        if let Ok(mut v) = self.shared.hits.try_lock() {
            self.pending.append(&mut v);
        }
        let lift = if self.shared.lift.get() > 0.5 {
            12.0
        } else {
            0.0
        };
        for k in 0..self.pending.len() {
            match self.pending[k] {
                Hit::Leap { high } => {
                    let n = 3 + (high * 3.0) as usize;
                    for j in 0..n {
                        self.press_at(SCALE[3 + j.min(10)] + lift, 0.4, 0.06, j as f32 * 0.035);
                    }
                }
                Hit::Catch { streak } => {
                    let up = (streak.min(5.0) - 1.0).max(0.0);
                    let root = [0.0, 2.0, 4.0, 5.0, 7.0][up as usize % 5];
                    for s in [-12.0, 0.0, 4.0, 7.0, 12.0] {
                        self.press(s + root, 0.62, 0.55, s / 30.0);
                    }
                    self.press(-24.0 + root, 0.5, 0.6, 0.0);
                }
                Hit::Miss => {
                    self.press(-1.0, 0.5, 0.5, 0.1);
                    if let Some(r) = self.last_pressed() {
                        r.sag = 6.0;
                    }
                    self.press(5.0, 0.3, 0.4, -0.1);
                    if let Some(r) = self.last_pressed() {
                        r.sag = 4.0;
                    }
                    self.splash(0.4, 0.0, false);
                }
                Hit::Splash { big, pan } => self.splash(big, pan, big < 0.7),
                Hit::Sip { pan } => {
                    self.press_at(24.0, 0.2, 0.035, 0.0);
                    self.press_at(24.0, 0.18, 0.035, 0.09);
                    let _ = pan;
                }
                Hit::Flare { pan } => {
                    self.press_at(26.0, 0.22, 0.05, 0.0);
                    self.press_at(31.0, 0.2, 0.08, 0.07);
                    let _ = pan;
                }
                Hit::Cadence => {
                    for s in [-5.0, -1.0, 2.0, 7.0] {
                        self.press(s, 0.45, 0.4, 0.0);
                    }
                    for s in [-12.0, 0.0, 4.0, 7.0, 12.0] {
                        self.press_at(s, 0.5, 1.4, 0.45);
                    }
                }
                Hit::Start => {
                    self.eighth = -1;
                    self.beat = -0.5;
                    self.press(-5.0, 0.4, 0.15, 0.0);
                }
            }
        }
        self.pending.clear();
    }

    fn last_pressed(&mut self) -> Option<&mut Reed> {
        self.reeds
            .iter_mut()
            .filter(|r| r.on)
            .min_by(|a, b| a.age.total_cmp(&b.age))
    }

    /// A note pressed `delay` seconds from now: started with a negative age, so it speaks then.
    fn press_at(&mut self, semis: f32, amp: f32, hold: f32, delay: f32) {
        self.press(semis, amp, hold, 0.2);
        if let Some(r) = self.last_pressed() {
            r.age = -delay;
        }
    }

    /// The tune's next eighth note, when the beat reaches it.
    fn tune(&mut self, dt: f32) {
        let bpm = self.shared.tempo.get().clamp(60.0, 220.0);
        let level = self.shared.level.get().clamp(0.0, 1.0);
        self.level += (level - self.level) * (dt * 3.0).min(1.0);
        self.beat += (dt * bpm / 60.0) as f64;
        let e = (self.beat * 2.0).floor() as i64;
        if e == self.eighth || self.level < 0.01 {
            self.eighth = e;
            return;
        }
        self.eighth = e;
        let lift = if self.shared.lift.get() > 0.5 {
            12.0
        } else {
            0.0
        };
        let i = e.rem_euclid(64) as usize;
        let len = 60.0 / bpm * 0.5;
        let a = 0.3 * self.level;
        if TUNE[i] >= 0 {
            self.press(SCALE[TUNE[i] as usize] + lift, a, len * 0.8, 0.15);
        }
        // the left hand: the bass on the down beat, the chord on the off
        let bar = (e.rem_euclid(64) / 8) as usize;
        let root = BASS[bar];
        match i % 4 {
            0 => self.press(root - 24.0, a * 0.8, len * 0.9, -0.2),
            2 => {
                // (both chords major: G and D)
                let third = 4.0;
                for s in [root - 12.0, root - 12.0 + third, root - 5.0] {
                    self.press(s, a * 0.42, len * 0.55, -0.15);
                }
            }
            _ => {}
        }
    }

    fn reeds(&mut self, dt: f32) -> [f32; 2] {
        let rate = self.rate;
        let mut out = [0.0f32; 2];
        for r in self.reeds.iter_mut().filter(|r| r.on) {
            r.age += dt;
            if r.age < 0.0 {
                continue;
            }
            let env = (r.age / r.attack).min(1.0) * fall((r.age - r.hold).max(0.0), 0.035);
            if r.age > r.hold + 0.6 {
                r.on = false;
                continue;
            }
            if r.sag > 0.0 {
                r.f *= 2f32.powf(-r.sag * dt / 12.0);
            }
            r.phase += r.f / rate;
            r.phase -= r.phase.floor();
            let ph = r.phase;
            // a free reed: rich in harmonics, its upper ones a little brighter as the air pushes harder
            let b = 0.55 + 0.3 * r.amp;
            let mut x = sine(ph) + 0.6 * b * sine(2.0 * ph) + 0.42 * b * sine(3.0 * ph);
            x += 0.3 * b * b * sine(4.0 * ph) + 0.18 * b * b * sine(5.0 * ph);
            if r.f * 6.0 < rate * 0.45 {
                x += 0.12 * b * b * sine(6.0 * ph);
            }
            let v = x * env * r.amp * 0.28;
            let (l, rr) = pan(r.pan);
            out[0] += v * l;
            out[1] += v * rr;
        }
        out
    }

    fn hisses(&mut self) -> [f32; 2] {
        let dt = 1.0 / self.rate;
        let rate = self.rate;
        let mut out = [0.0f32; 2];
        for k in 0..self.hiss.len() {
            if self.hiss[k].left <= 0.0 {
                continue;
            }
            let w = self.noise.white();
            let crack = self.noise.uniform();
            let h = &mut self.hiss[k];
            h.left -= dt;
            let env = (h.left / (0.15 + 0.5 * h.vel)).clamp(0.0, 1.0);
            let x = if h.gravel {
                // gravel shaken in a tray: a crackle of small grains
                if crack > 0.985 {
                    w * 2.5
                } else {
                    w * 0.15
                }
            } else {
                w
            };
            let y = h.lp.low(x, if h.gravel { 3500.0 } else { 1400.0 }, rate);
            let v = y * env * env * 0.18 * h.vel.max(0.3);
            let (l, r) = pan(h.pan);
            out[0] += v * l;
            out[1] += v * r;
        }
        out
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = (rate as f32).max(8000.0);
        self.take_hits();
        let dt = 1.0 / self.rate;
        let rate = self.rate;
        let delay = ((0.083 * rate) as usize).clamp(1, self.echo.len() - 1);
        for frame in out.chunks_mut(channels.max(1)) {
            self.tune(dt);
            let a = self.reeds(dt);
            let b = self.hisses();
            // the bellows' breath while the tune plays, and a button's clack
            let w = self.noise.white();
            let br = self.breath.low(w, 600.0, rate) * 0.012 * self.level;
            let ck = if self.clack > 0.0 {
                let c = self.noise.white() * self.clack;
                self.clack = rest(self.clack * fall(dt, 0.004));
                c * 0.12
            } else {
                0.0
            };
            let mut l = a[0] + b[0] + br + ck;
            let mut r = a[1] + b[1] + br + ck;
            // the hall: a short echo off its back wall, and its dull top
            let j = (self.at + self.echo.len() - delay) % self.echo.len();
            let e = self.echo[j];
            self.echo[self.at] = [rest(l + e[1] * 0.3), rest(r + e[0] * 0.3)];
            self.at = (self.at + 1) % self.echo.len();
            l += e[1] * 0.22;
            r += e[0] * 0.22;
            l = self.room[0].low(l, 4800.0, rate);
            r = self.room[1].low(r, 4800.0, rate);
            put(frame, soft(l * 1.4), soft(r * 1.4));
        }
    }
}
