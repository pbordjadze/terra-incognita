//! The sound, as a lantern evening of the 1930s might have had it from a gramophone beside the lantern,
//! a 78 rpm shellac disc (SOURCES.md: the pairing is ours), and all of it the valley's own:
//!
//! - the water: pink noise through a band, as loud as the water running down the channels, its gurgle
//!   resonant blips in the stones, quicker the more there is; the springs' trickle into the pool always;
//! - each day's sunrise: a phrase on the mijwiz, the Levant's double cane pipe, its two pipes a hair
//!   apart in tune so they beat, one unbroken breath, in the bayati mode, a different phrase each family;
//! - the stone of the pool's outlet lifted (a grind, the gush) or dropped, a sluice stone scraped across;
//! - crickets at night; and what a finger sets going: sparrows and swifts, chukars whirring up, olives
//!   dropping on soil, a wooden door, a goat, a stone in the pool, the stick's notches, a call from the
//!   watchtower, and the train's chuffs and whistle;
//! - all through the shellac's narrow band, its hiss and crackle, and the swish of its 78 turns a minute.

use crate::life;
use crate::valley::Event;
use std::sync::Arc;
use toy_kit::voice::{pan, put, rest, semis, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

const SHOTS: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum Kind {
    #[default]
    Chirp,
    Flush,
    Rustle,
    Olive,
    Door,
    Bleat,
    Plunk,
    Tick,
    Call,
    Grind,
    Thunk,
    Scrape,
    Whistle,
}

#[derive(Default)]
struct Ears {
    flow: Ear,
    pool_out: Ear,
    night: Ear,
    train: Ear,
    train_pan: Ear,
    dawn: Ear,
    family: Ear,
    /// one count an event kind (Kind as usize), and the last pan each
    counts: [Ear; 13],
    pans: [Ear; 13],
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Ears>);

impl Sound {
    /// A sunrise's phrase on the reed, for the family whose day it is.
    pub fn dawn(&self, f: usize) {
        self.0.family.set(f as f32);
        self.0.dawn.add(1.0);
    }

    fn shot(&self, k: Kind, p: f32) {
        self.0.pans[k as usize].set(p);
        self.0.counts[k as usize].add(1.0);
    }

    pub fn hear(&self, events: &[Event], sounds: &[life::Sound]) {
        for e in events {
            match *e {
                Event::Outlet(true) => self.shot(Kind::Grind, 0.0),
                Event::Outlet(false) => self.shot(Kind::Thunk, 0.0),
                Event::Divert(p) => self.shot(Kind::Scrape, if p % 2 == 0 { -0.4 } else { 0.4 }),
                Event::Dawn(f) => self.dawn(f),
                Event::Drinks(p) => self.shot(Kind::Plunk, if p % 2 == 0 { -0.3 } else { 0.3 }),
                Event::Dusk => {}
            }
        }
        for s in sounds {
            let (k, p) = match *s {
                life::Sound::Chirp(p) => (Kind::Chirp, p),
                life::Sound::Flush(p) => (Kind::Flush, p),
                life::Sound::Rustle(p) => (Kind::Rustle, p),
                life::Sound::Olive(p) => (Kind::Olive, p),
                life::Sound::Door(p) => (Kind::Door, p),
                life::Sound::Bleat(p) => (Kind::Bleat, p),
                life::Sound::Plunk(p) => (Kind::Plunk, p),
                life::Sound::Stick => (Kind::Tick, 0.15),
                life::Sound::Call(p) => (Kind::Call, p),
                life::Sound::Whistle => (Kind::Whistle, 0.0),
            };
            self.shot(k, p);
        }
    }

    /// The water running, the pool's outflow, how dark it is, and the train (none: below 0) and where.
    pub fn levels(&self, flow: f32, out: f32, night: f32, train: Option<f32>) {
        let e = &self.0;
        e.flow.set(flow);
        e.pool_out.set(out);
        e.night.set(night);
        e.train.set(if train.is_some() { 1.0 } else { 0.0 });
        e.train_pan.set(train.unwrap_or(0.0));
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            noise: Noise::new(0x00ba_771e),
            pink: Pink::default(),
            water: [Svf::default(); 2],
            gurgle: Svf::default(),
            gurgle_env: Strike::default(),
            gurgle_hz: 600.0,
            trickle: Svf::default(),
            levels: [Glide::default(); 4],
            shots: [Shot::default(); SHOTS],
            reed: Reed::default(),
            crickets: 0.0,
            chuff: Strike::default(),
            chuff_lp: OnePole::default(),
            chuff_t: 0.0,
            disc: Disc::default(),
        })
    }
}

#[derive(Default, Clone, Copy)]
struct Shot {
    kind: Kind,
    env: Strike,
    pan: f32,
    f: Svf,
    g: Svf,
    phase: f32,
    phase2: f32,
    pitch: f32,
}

/// The mijwiz: two cane pipes with reeds, one breath through both.
#[derive(Default, Clone, Copy)]
struct Reed {
    on: bool,
    t: f32,
    phrase: usize,
    phase: [f32; 2],
    hz: Glide,
    breath: Glide,
    f1: Svf,
    f2: Svf,
}

/// Bayati on D: the second a quarter tone flat (degrees in semitones).
const BAYATI: [f32; 8] = [0.0, 1.5, 3.0, 5.0, 7.0, 8.0, 10.0, 12.0];
/// Eight short phrases (degrees, and each note's length in beats): a family's own at its sunrise.
const PHRASES: [[(usize, f32); 7]; 8] = [
    [
        (4, 1.0),
        (3, 0.5),
        (2, 0.5),
        (1, 1.0),
        (2, 0.5),
        (1, 0.5),
        (0, 2.0),
    ],
    [
        (0, 0.5),
        (1, 0.5),
        (2, 1.0),
        (3, 1.0),
        (2, 0.5),
        (1, 0.5),
        (0, 2.0),
    ],
    [
        (3, 1.0),
        (4, 0.5),
        (3, 0.5),
        (2, 1.0),
        (1, 0.5),
        (2, 0.5),
        (1, 2.0),
    ],
    [
        (5, 0.5),
        (4, 0.5),
        (3, 1.0),
        (4, 0.5),
        (3, 0.5),
        (2, 1.0),
        (1, 2.0),
    ],
    [
        (2, 1.0),
        (3, 0.5),
        (4, 0.5),
        (3, 1.0),
        (2, 0.5),
        (1, 0.5),
        (0, 2.0),
    ],
    [
        (7, 1.0),
        (5, 0.5),
        (4, 0.5),
        (3, 1.0),
        (2, 0.5),
        (1, 0.5),
        (0, 2.0),
    ],
    [
        (1, 0.5),
        (2, 0.5),
        (1, 0.5),
        (0, 0.5),
        (1, 1.0),
        (2, 1.0),
        (0, 2.0),
    ],
    [
        (4, 0.5),
        (5, 0.5),
        (4, 1.0),
        (3, 0.5),
        (2, 0.5),
        (1, 1.0),
        (0, 2.0),
    ],
];
const BEAT: f32 = 0.32;
const D4: f32 = 293.66;

/// The shellac disc: its band, its hiss and crackle, its swish once a turn.
#[derive(Default, Clone, Copy)]
struct Disc {
    hp: [OnePole; 2],
    lp: [[OnePole; 2]; 2],
    turn: f32,
    crackle: f32,
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    water: [Svf; 2],
    gurgle: Svf,
    gurgle_env: Strike,
    gurgle_hz: f32,
    trickle: Svf,
    levels: [Glide; 4],
    shots: [Shot; SHOTS],
    reed: Reed,
    crickets: f32,
    chuff: Strike,
    chuff_lp: OnePole,
    chuff_t: f32,
    disc: Disc,
}

fn phase_step(p: &mut f32, hz: f32, sr: f32) -> f32 {
    *p = (*p + hz / sr).fract();
    *p
}

impl Voice {
    fn start(&mut self, kind: Kind, pan: f32) {
        // a free voice, or the oldest
        let i = self
            .shots
            .iter()
            .position(|s| !s.env.sounding())
            .unwrap_or_else(|| {
                (0..SHOTS)
                    .max_by(|&a, &b| self.shots[a].env.age().total_cmp(&self.shots[b].env.age()))
                    .unwrap_or(0)
            });
        let r = self.noise.uniform();
        let (a, d, pitch) = match kind {
            Kind::Chirp => (0.002, 0.12, 3200.0 + 1600.0 * r),
            Kind::Flush => (0.01, 0.9, 32.0),
            Kind::Rustle => (0.02, 0.5, 2600.0),
            Kind::Olive => (0.001, 0.08, 220.0 + 80.0 * r),
            Kind::Door => (0.001, 0.25, 190.0),
            Kind::Bleat => (0.04, 0.7, 340.0 + 40.0 * r),
            Kind::Plunk => (0.001, 0.35, 700.0 + 200.0 * r),
            Kind::Tick => (0.001, 1.4, 1800.0),
            Kind::Call => (0.08, 1.2, 680.0),
            Kind::Grind => (0.05, 0.8, 260.0),
            Kind::Thunk => (0.001, 0.3, 120.0),
            Kind::Scrape => (0.01, 0.45, 1500.0),
            Kind::Whistle => (0.05, 1.8, 560.0),
        };
        self.shots[i] = Shot {
            kind,
            pan,
            pitch,
            ..Shot::default()
        };
        self.shots[i].env.start(a, d);
    }

    fn take_events(&mut self) {
        for k in 0..13 {
            let n = self.ears.counts[k].take();
            if n >= 1.0 {
                let p = self.ears.pans[k].get();
                let kind = [
                    Kind::Chirp,
                    Kind::Flush,
                    Kind::Rustle,
                    Kind::Olive,
                    Kind::Door,
                    Kind::Bleat,
                    Kind::Plunk,
                    Kind::Tick,
                    Kind::Call,
                    Kind::Grind,
                    Kind::Thunk,
                    Kind::Scrape,
                    Kind::Whistle,
                ][k];
                for _ in 0..(n as usize).min(3) {
                    self.start(kind, p);
                }
            }
        }
        if self.ears.dawn.take() >= 1.0 {
            self.reed = Reed {
                on: true,
                phrase: (self.ears.family.get() as usize) % 8,
                hz: self.reed.hz,
                ..Reed::default()
            };
        }
    }

    fn shot(&mut self, i: usize, sr: f32) -> f32 {
        let w = self.noise.white();
        let s = &mut self.shots[i];
        let age = s.env.age();
        let e = s.env.tick(sr);
        if e <= 0.0 {
            return 0.0;
        }
        let tau = std::f32::consts::TAU;
        match s.kind {
            Kind::Chirp | Kind::Flush | Kind::Bleat | Kind::Call | Kind::Whistle => {
                voiced(s, w, age, e, sr)
            }
            Kind::Rustle => s.f.tick(w, s.pitch, 0.5, sr).high * e * 0.35 * (0.6 + 0.4 * w.abs()),
            Kind::Olive => s.f.tick(w, s.pitch, 3.0, sr).band * e * 0.9,
            Kind::Door => {
                let k = s.f.tick(w * 0.3, s.pitch, 14.0, sr).band
                    + s.g.tick(w * 0.2, s.pitch * 1.45, 10.0, sr).band;
                k * e * 2.2
            }
            Kind::Plunk => {
                let f = s.pitch * (1.0 - 0.45 * (age / 0.2).min(1.0));
                (tau * phase_step(&mut s.phase, f, sr)).sin() * e * 0.3
            }
            Kind::Tick => {
                // eight notches, quicker as they climb
                let n = (age / 0.14).floor();
                let since = age - n * 0.14;
                if n < 8.0 && since < 0.006 {
                    s.f.tick(w, s.pitch + 150.0 * n, 6.0, sr).band * 0.9
                } else {
                    s.f.tick(0.0, s.pitch, 6.0, sr).band * 0.9
                }
            }
            Kind::Grind => {
                // the outlet's stone lifted: a grind, then the gush
                let grind = s.f.tick(w, s.pitch, 1.2, sr).band * if age < 0.3 { 1.0 } else { 0.2 };
                let gush = s.g.tick(w, 1100.0, 0.6, sr).band * (age / 0.4).min(1.0);
                (grind * 0.8 + gush * 0.6) * e
            }
            Kind::Thunk => s.f.tick(w, s.pitch, 5.0, sr).band * e * 1.4,
            Kind::Scrape => {
                let rough = 0.4 + 0.6 * (tau * phase_step(&mut s.phase, 37.0, sr)).sin().abs();
                s.f.tick(w, s.pitch, 1.5, sr).band * rough * e * 0.6
            }
        }
    }

    fn reed(&mut self, sr: f32) -> f32 {
        let r = &mut self.reed;
        if !r.on {
            return 0.0;
        }
        r.t += 1.0 / sr;
        let phrase = &PHRASES[r.phrase];
        let mut at = r.t / BEAT;
        let mut note = None;
        for &(deg, len) in phrase.iter() {
            if at < len {
                note = Some(deg);
                break;
            }
            at -= len;
        }
        let total: f32 = phrase.iter().map(|n| n.1).sum::<f32>() * BEAT;
        let breath = r.breath.to(
            if note.is_some() { 1.0 } else { 0.0 },
            Glide::rate(0.08, sr),
        );
        if r.t > total + 0.6 {
            r.on = false;
            r.breath.v = 0.0;
            return 0.0;
        }
        let target = semis(D4, BAYATI[note.unwrap_or(0)]);
        let hz = r.hz.to(target, Glide::rate(0.025, sr));
        // two pipes: the second some 7 cents sharp, so they beat; both bright, nasal reeds
        let a = phase_step(&mut r.phase[0], hz, sr);
        let b = phase_step(&mut r.phase[1], hz * 1.004, sr);
        let x = (a - 0.5) + (if b < 0.42 { 0.5 } else { -0.36 });
        let y = r.f1.tick(x, 1300.0, 1.4, sr).band + 0.6 * r.f2.tick(x, 2700.0, 2.0, sr).band;
        y * breath * 0.75
    }

    fn water(&mut self, sr: f32) -> f32 {
        let w = self.noise.white();
        let flow = self.levels[0].to(self.ears.flow.get().sqrt(), Glide::rate(0.2, sr));
        let out = self.levels[1].to(self.ears.pool_out.get(), Glide::rate(0.2, sr));
        let p = self.pink.tick(w);
        let run = self.water[0].tick(p, 750.0, 0.7, sr).band * flow * 1.1
            + self.water[1].tick(p, 2400.0, 1.0, sr).band * flow * 0.5;
        // the gurgle: the stones ringing as water drops over them, more often the more water
        if !self.gurgle_env.sounding() && self.noise.uniform() < (2.0 + 30.0 * flow) / sr {
            self.gurgle_hz = 350.0 + 900.0 * self.noise.uniform();
            self.gurgle_env
                .start(0.002, 0.05 + 0.06 * self.noise.uniform());
        }
        let ge = self.gurgle_env.tick(sr);
        let gurgle = self.gurgle.tick(w * ge, self.gurgle_hz, 18.0, sr).band * (0.3 + flow);
        // the springs into the pool, always: a thin trickle; louder at the outlet when it is open
        let trickle = self.trickle.tick(w, 3200.0, 1.5, sr).band * (0.05 + out * 0.6);
        run + gurgle * 0.7 + trickle
    }

    fn night(&mut self, sr: f32) -> f32 {
        let n = self.levels[2].to(self.ears.night.get(), Glide::rate(1.0, sr));
        if n < 0.02 {
            return 0.0;
        }
        self.crickets = (self.crickets + 1.0 / sr) % 1.4;
        // a cricket's chirps: three pulses, a pause
        let c = self.crickets;
        let on = c < 0.36 && (c * 14.0).fract() < 0.45;
        if on {
            (std::f32::consts::TAU * c * 4300.0).sin() * 0.05 * n
        } else {
            0.0
        }
    }

    fn train(&mut self, sr: f32) -> (f32, f32) {
        let t = self.levels[3].to(self.ears.train.get(), Glide::rate(2.0, sr));
        if t < 0.01 {
            return (0.0, 0.0);
        }
        self.chuff_t += 1.0 / sr;
        if self.chuff_t > 0.22 {
            self.chuff_t = 0.0;
            self.chuff.start(0.005, 0.18);
        }
        let e = self.chuff.tick(sr);
        let w = self.noise.white();
        (
            self.chuff_lp.low(w * e, 900.0, sr) * t * 0.8,
            self.ears.train_pan.get(),
        )
    }

    fn disc(&mut self, x: [f32; 2], sr: f32) -> [f32; 2] {
        let d = &mut self.disc;
        d.turn = (d.turn + 1.3 / sr).fract();
        let swish = 1.0 + 0.08 * (std::f32::consts::TAU * d.turn).sin();
        let hiss = self.noise.white() * 0.006 * swish;
        let crackle = if self.noise.uniform() < 7.0 / sr {
            (self.noise.uniform() - 0.5) * 0.25
        } else {
            0.0
        };
        d.crackle = rest(d.crackle * 0.6 + crackle);
        let mut out = [0.0; 2];
        for (c, o) in out.iter_mut().enumerate() {
            let y = x[c] + hiss + d.crackle;
            let lo = d.hp[c].low(y, 140.0, sr);
            let a = d.lp[c][0].low(y - lo, 4600.0, sr);
            *o = soft(d.lp[c][1].low(a, 5200.0, sr) * 1.4);
        }
        out
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.take_events();
        for frame in out.chunks_mut(channels.max(1)) {
            let mut l = 0.0;
            let mut r = 0.0;
            let reed = self.reed(sr);
            // the gramophone's player turns the water down under the reed, as a lanternist's
            // accompanist would play over the room
            let water = self.water(sr) * (1.0 - 0.5 * self.reed.breath.v);
            l += water;
            r += water;
            let (rl, rr) = pan(-0.2);
            l += reed * rl;
            r += reed * rr;
            let cr = self.night(sr);
            l += cr * 0.7;
            r += cr;
            let (tr, tp) = self.train(sr);
            let (tl, tr2) = pan(tp);
            l += tr * tl;
            r += tr * tr2;
            for i in 0..SHOTS {
                if self.shots[i].env.sounding() {
                    let x = self.shot(i, sr);
                    let (a, b) = pan(self.shots[i].pan);
                    l += x * a;
                    r += x * b;
                }
            }
            let [a, b] = self.disc([l, r], sr);
            put(frame, a, b);
        }
    }
}

/// The shots with a voice: birds, the covey, goats, the tower's call and the train's whistle.
fn voiced(s: &mut Shot, w: f32, age: f32, e: f32, sr: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    match s.kind {
        Kind::Chirp => {
            // two quick falling chirps
            let f = s.pitch * (1.0 - 0.35 * (age / 0.06).fract());
            (tau * phase_step(&mut s.phase, f, sr)).sin() * e * 0.25
        }
        Kind::Flush => {
            // the whirr of short wings, chopped, then the covey's "chuk" calls
            let chop = 0.5 + 0.5 * (tau * phase_step(&mut s.phase, s.pitch, sr)).sin();
            let whirr = s.f.tick(w, 900.0, 0.8, sr).band * chop * 1.6;
            let call = if (age * 6.0).fract() < 0.18 && age > 0.2 {
                (tau * phase_step(&mut s.phase2, 1150.0, sr)).sin() * 0.25
            } else {
                0.0
            };
            (whirr + call) * e
        }
        Kind::Bleat => {
            let vib = 1.0 + 0.04 * (tau * age * 7.0).sin();
            let saw = phase_step(&mut s.phase, s.pitch * vib, sr) * 2.0 - 1.0;
            s.f.tick(saw, 850.0, 2.5, sr).band * e * 0.4
        }
        Kind::Call => {
            // a shepherd's flute call from the tower: a held note with breath, falling at its end
            let f = s.pitch * if age > 0.8 { 0.89 } else { 1.0 };
            let tone = (tau * phase_step(&mut s.phase, f, sr)).sin();
            (tone * 0.6 + s.f.tick(w, f, 4.0, sr).band * 0.6) * e * 0.3
        }
        Kind::Whistle => {
            // two pipes together, a little breath; held, then let go
            let held: f32 = if age < 1.3 { 1.0 } else { 0.0 };
            let a = (tau * phase_step(&mut s.phase, s.pitch, sr)).sin();
            let b = (tau * phase_step(&mut s.phase2, s.pitch * 1.19, sr)).sin();
            let breath = s.f.tick(w, s.pitch * 2.0, 2.0, sr).band;
            (a * 0.5 + b * 0.4 + breath * 0.3) * held.max(e * 0.3) * 0.22
        }
        _ => 0.0,
    }
}
