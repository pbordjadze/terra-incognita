//! The sound, as the film's sound version of 1931 carried its own: on an optical track beside the
//! picture, its band narrow and its grain hissing. What it carries is the herd's: the clicking of the
//! reindeer's knees as they walk (a tendon in the knee, heard hundreds of metres off), thick as rain when
//! a group trots down; their grunts at their own pitches (cows near 75 Hz, calves 100, bulls 55: SOURCES.md),
//! noisy rather than tuned; the water lapping round the swimmers and splashing as each steps in
//! and out; under it the river. A finger taking a leader makes her grunt at once.

use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, rest, settled, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Default, Clone, Copy)]
struct Levels {
    /// clicks a second, far (the slope) and near (the bank under the camera)
    far: f32,
    near: f32,
    /// swimmers' lapping, 0..1, and where the herd is across the glass (-1..1)
    lap: f32,
    pan: f32,
    /// a grunt asked for: its count and kind (0 cow, 1 calf, 2 bull), and how near (0..1)
    grunts: u32,
    kind: u32,
    close: f32,
    /// splashes asked for, and how big the last
    splashes: u32,
    splash: f32,
    /// grunts a second, by themselves
    talk: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    pub fn set(&self, far: f32, near: f32, lap: f32, pan: f32, talk: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.far = far;
            l.near = near;
            l.lap = lap;
            l.pan = pan;
            l.talk = talk;
        }
    }
    /// A grunt now: `kind` 0 cow, 1 calf, 2 bull; `close` 0..1.
    pub fn grunt(&self, kind: u32, close: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.grunts = l.grunts.wrapping_add(1);
            l.kind = kind;
            l.close = close;
        }
    }
    pub fn splash(&self, big: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.splashes = l.splashes.wrapping_add(1);
            l.splash = big;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        toy_kit::voice::sine(0.0);
        Box::new(Voice {
            shared: self.0.clone(),
            now: Levels::default(),
            heard_g: 0,
            heard_s: 0,
            n: Noise::new(0x7A1_3EE5),
            pink: Pink::default(),
            track: Track::new(4800.0, 0.006),
            hp: OnePole::default(),
            river: OnePole::default(),
            lapf: Svf::default(),
            lapenv: OnePole::default(),
            click: [Svf::default(), Svf::default()],
            click_hz: [2200.0, 2900.0],
            click_kick: [0.0; 2],
            click_pan: [0.0; 2],
            gr: Grunt::default(),
            sp: Splash::default(),
            t: 0.0,
        })
    }
}

/// A grunt: a rough pulse at its pitch, wavering, with breath, through two formants, rising and dying.
#[derive(Default)]
struct Grunt {
    hz: f32,
    phase: f32,
    env: f32,
    age: f32,
    len: f32,
    loud: f32,
    pan: f32,
    f: [Svf; 2],
}

/// A splash: a burst of water noise and a low thump.
#[derive(Default)]
struct Splash {
    env: f32,
    thump: f32,
    tph: f32,
    loud: f32,
    f: Svf,
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    now: Levels,
    heard_g: u32,
    heard_s: u32,
    n: Noise,
    pink: Pink,
    track: Track,
    hp: OnePole,
    river: OnePole,
    lapf: Svf,
    lapenv: OnePole,
    click: [Svf; 2],
    click_hz: [f32; 2],
    click_kick: [f32; 2],
    click_pan: [f32; 2],
    gr: Grunt,
    sp: Splash,
    t: f64,
}

impl Voice {
    fn start_grunt(&mut self, kind: u32, close: f32, pan_at: f32) {
        let base = match kind {
            1 => 100.0,
            2 => 55.0,
            _ => 75.0,
        };
        let g = &mut self.gr;
        g.hz = base * (0.85 + 0.3 * self.n.uniform());
        g.age = 0.0;
        g.len = 0.22 + 0.28 * self.n.uniform();
        g.loud = 0.55 + 0.45 * close.clamp(0.0, 1.0);
        g.pan = pan_at;
    }

    fn grunt(&mut self, sr: f32) -> f32 {
        let g = &mut self.gr;
        if g.age > g.len + 0.2 {
            return 0.0;
        }
        g.age += 1.0 / sr;
        let a = (g.age / 0.04).min(1.0);
        let d = (1.0 - (g.age - g.len).max(0.0) / 0.2).max(0.0);
        g.env = a * d * g.loud;
        let waver = 1.0 + 0.08 * (g.age * 23.0).sin() - 0.12 * g.age / g.len.max(0.1);
        g.phase = settled((g.phase + g.hz * waver / sr).fract());
        // a narrow glottal pulse, jittered, and breath through the same throat
        let pulse = if g.phase < 0.12 {
            1.0 - g.phase / 0.12
        } else {
            0.0
        };
        let src = pulse * 1.4 + self.n.white() * 0.5;
        let f1 = g.f[0].tick(src, 380.0, 0.35, sr).band;
        let f2 = g.f[1].tick(src, 1150.0, 0.45, sr).band;
        (f1 * 0.9 + f2 * 0.8) * g.env * 5.0
    }

    fn splash(&mut self, sr: f32) -> f32 {
        let s = &mut self.sp;
        s.env = rest(s.env * (-1.0 / (0.18 * sr)).exp());
        s.thump = rest(s.thump * (-1.0 / (0.09 * sr)).exp());
        s.tph = settled((s.tph + 58.0 / sr).fract());
        let water = s.f.tick(self.n.white(), 900.0, 0.8, sr).band * s.env;
        (water * 0.9 + toy_kit::voice::sine(s.tph) * s.thump * 0.7) * s.loud
    }

    /// The knees: each click a short knock ringing a small resonance, two voices taking turns.
    fn clicks(&mut self, sr: f32) -> (f32, f32) {
        let far = self.now.far / sr;
        let near = self.now.near / sr;
        for (i, (rate, loud)) in [(far, 1.5f32), (near, 3.5)].into_iter().enumerate() {
            if self.n.uniform() < rate {
                self.click_kick[i] = loud * (0.6 + 0.4 * self.n.uniform());
                self.click_hz[i] = 1700.0 + 1600.0 * self.n.uniform();
                self.click_pan[i] =
                    (self.now.pan + (self.n.uniform() - 0.5) * 0.8).clamp(-1.0, 1.0);
            }
        }
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..2 {
            let k = self.click_kick[i];
            self.click_kick[i] = rest(k * 0.55);
            let y = self.click[i].tick(k, self.click_hz[i], 0.08, sr).band;
            let (pl, pr) = pan(self.click_pan[i]);
            l += y * pl;
            r += y * pr;
        }
        (l, r)
    }

    fn follow(&mut self, target: Levels) {
        let k = 0.0008;
        self.now.far += (target.far - self.now.far) * k;
        self.now.near += (target.near - self.now.near) * k;
        self.now.lap += (target.lap - self.now.lap) * k;
        self.now.pan += (target.pan - self.now.pan) * k;
        self.now.talk = target.talk;
        if target.grunts != self.heard_g {
            self.heard_g = target.grunts;
            self.start_grunt(target.kind, target.close, target.pan);
        }
        if target.splashes != self.heard_s {
            self.heard_s = target.splashes;
            self.sp.env = 1.0;
            self.sp.thump = 1.0;
            self.sp.loud = target.splash.clamp(0.1, 1.0);
        }
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        // grunts by themselves now and then, from somewhere in the herd
        if self.gr.age > self.gr.len + 0.2 && self.n.uniform() < self.now.talk / sr {
            let kind = (self.n.uniform() * 2.99) as u32;
            let close = self.n.uniform() * 0.5;
            let p = self.now.pan + (self.n.uniform() - 0.5);
            self.start_grunt(kind, close, p);
        }
        let w = self.n.white();
        let river = self.river.low(self.pink.tick(w), 260.0, sr) * 0.11;
        // the lapping: water noise, its loudness wandering as strokes come and go
        let wob = self.lapenv.low(self.n.white().abs(), 6.0, sr);
        let lap = self.lapf.tick(w, 650.0 + 500.0 * wob, 0.9, sr).band
            * self.now.lap
            * (0.15 + 0.8 * wob);
        let (cl, cr) = self.clicks(sr);
        let g = self.grunt(sr);
        let (gl, gr) = pan(self.gr.pan.clamp(-1.0, 1.0));
        let s = self.splash(sr);
        let mid = river + lap + s;
        (mid + cl + g * gl, mid + cr + g * gr)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let target = self.shared.try_lock().map(|l| *l).unwrap_or(self.now);
        let frames = out.len() / channels.max(1);
        let sr = rate as f32;
        for fr in 0..frames {
            self.follow(target);
            let (l, r) = self.sample(sr);
            // the track: one band for both (the film's track is one), the pan kept only a little
            let m = 0.5 * (l + r);
            let y = self.track.tick(m, sr);
            let y = y - self.hp.low(y, 70.0, sr);
            let side = (l - r) * 0.3;
            let (left, right) = (soft((y + side) * 0.66), soft((y - side) * 0.66));
            if channels >= 2 {
                out[fr * channels] = left;
                out[fr * channels + 1] = right;
                for c in 2..channels {
                    out[fr * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[fr] = 0.5 * (left + right);
            }
            self.t += 1.0 / rate;
        }
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}
