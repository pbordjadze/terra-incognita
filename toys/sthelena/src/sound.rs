//! The sound, as a panorama's hall carried it in the 1840s: a narrator spoke and music played while the
//! cloth was wound past, with sound effects made by hand. Here, with no narrator: a square piano at the
//! side of the stage, vamping slow chords that fill out as more sharks gather, a rising figure for each
//! spawning of the tuna and a low note for each shark that opens its mouth to feed; the stagehands' sea
//! machine (dried peas rolled in a drum: the wash of the water), a splash for each tuna breaking the
//! surface, a deep gulp for each mouth; and the spools' wooden ratchet and creak while the cloth is cranked.
//! All in one wooden hall, with its short echo.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, settled, soft, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

/// G major, as a parlour pianist of the 1840s would vamp in it: G, Em, C, D, (root, third, fifth) in Hz
/// from G2.
const CHORDS: [[f32; 3]; 4] = [
    [98.0, 123.47, 146.83],
    [82.41, 98.0, 123.47],
    [65.41, 82.41, 98.0],
    [73.42, 92.5, 110.0],
];
/// The tune's notes, up from G4: G A B D E G (a pentatonic run the right hand plays).
const TUNE: [f32; 6] = [392.0, 440.0, 493.9, 587.3, 659.3, 784.0];
const VOICES: usize = 12;
const PARTIALS: usize = 6;

#[derive(Default, Clone, Copy)]
struct Levels {
    crank: f32,
    crank_dist: f32,
    boil: f32,
    feeding: f32,
    near: f32,
    spawns: u32,
    spawn_pan: f32,
    gulps: u32,
    gulp_pan: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    pub fn set(&self, crank: f32, boil: f32, feeding: f32, near: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.crank = crank;
            l.boil = boil;
            l.feeding = feeding;
            l.near = near;
        }
    }
    /// The cloth moved this far (cloth heights): the ratchet clicks as it goes.
    pub fn cranked(&self, d: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.crank_dist += d.abs();
        }
    }
    /// The tuna spawned (pan -1..1 across the screen).
    pub fn spawned(&self, pan: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.spawns = l.spawns.wrapping_add(1);
            l.spawn_pan = pan;
        }
    }
    pub fn gulped(&self, n: u32, pan: f32) {
        if n == 0 {
            return;
        }
        if let Ok(mut l) = self.0.lock() {
            l.gulps = l.gulps.wrapping_add(n);
            l.gulp_pan = pan;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall {
            shared: self.0.clone(),
            now: Levels::default(),
            heard_spawns: 0,
            heard_gulps: 0,
            clicked: 0.0,
            noise: Noise::new(0x05EA_1848),
            pink: Pink::default(),
            piano: [Key::default(); VOICES],
            next: 0,
            queue: [(f32::INFINITY, 0.0, 0.0, 0.0); 8],
            bar: 0.0,
            chord: 0,
            peas: Svf::default(),
            body: OnePole::default(),
            splash: (Strike::default(), Svf::default(), 0.0),
            click: (Strike::default(), Svf::default()),
            creak: (0.0, Svf::default()),
            gulp: (Strike::default(), 0.0, 0.0),
            tone: OnePole::default(),
            echo: Echo::new(),
            t: 0.0,
        })
    }
}

/// One string of the square piano: its partials, a little sharp as a real string's are, each dying
/// faster than the one below, and the hammer's knock.
#[derive(Clone, Copy, Default)]
struct Key {
    hz: f32,
    pan: f32,
    ph: [f32; PARTIALS],
    amp: [f32; PARTIALS],
    fall: [f32; PARTIALS],
    knock: Strike,
}

impl Key {
    fn strike(&mut self, hz: f32, vel: f32, pan: f32, sr: f32) {
        self.hz = hz;
        self.pan = pan;
        let low = (220.0 / hz).powf(0.35);
        for n in 0..PARTIALS {
            let k = (n + 1) as f32;
            self.amp[n] = vel / k.powf(1.15) * if n == 0 { 1.0 } else { 0.8 };
            let secs = 3.2 * low / (1.0 + 0.7 * k);
            self.fall[n] = (-6.9 / (secs * sr)).exp();
            self.ph[n] = 0.0;
        }
        self.knock.start(0.001, 0.03);
    }
    fn tick(&mut self, sr: f32, noise: f32) -> f32 {
        let mut s = 0.0;
        for n in 0..PARTIALS {
            if self.amp[n] < 1e-5 {
                continue;
            }
            let k = (n + 1) as f32;
            let f = self.hz * k * (1.0 + 0.0004 * k * k).sqrt();
            self.ph[n] = (self.ph[n] + f / sr).fract();
            s += (self.ph[n] * std::f32::consts::TAU).sin() * self.amp[n];
            self.amp[n] *= self.fall[n];
        }
        s + noise * self.knock.tick(sr) * 0.25 * self.amp[0].min(1.0)
    }
}

/// The hall's short echo: two delay lines a side, fed back through a dull wall.
struct Echo {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    damp: [f32; 4],
}

impl Echo {
    fn new() -> Echo {
        let lens = [1777, 2399, 1999, 2711];
        Echo {
            lines: lens.map(|n| vec![0.0; n]),
            at: [0; 4],
            damp: [0.0; 4],
        }
    }
    fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        let mut out = [0.0f32; 4];
        for i in 0..4 {
            let n = self.lines[i].len();
            let y = self.lines[i][self.at[i]];
            self.damp[i] = settled(self.damp[i] + (y - self.damp[i]) * 0.35);
            let x = if i < 2 { l } else { r };
            self.lines[i][self.at[i]] = x + self.damp[i] * 0.48;
            self.at[i] = (self.at[i] + 1) % n;
            out[i] = y;
        }
        (out[0] + out[1], out[2] + out[3])
    }
}

/// The hall's ceiling: untouched up to a knee, then bent softly toward a peak of 0.45 (about -7 dBFS,
/// so that even an encoder's overshoot stays under -3).
fn limit(x: f32) -> f32 {
    const KNEE: f32 = 0.3;
    const CEIL: f32 = 0.45;
    let a = soft(x).abs();
    let y = if a < KNEE {
        a
    } else {
        KNEE + (CEIL - KNEE) * soft((a - KNEE) / (CEIL - KNEE))
    };
    y.copysign(x)
}

struct Hall {
    shared: Arc<Mutex<Levels>>,
    now: Levels,
    heard_spawns: u32,
    heard_gulps: u32,
    clicked: f32,
    noise: Noise,
    pink: Pink,
    piano: [Key; VOICES],
    next: usize,
    /// notes waiting: (seconds until, Hz, velocity, pan)
    queue: [(f32, f32, f32, f32); 8],
    bar: f32,
    chord: usize,
    peas: Svf,
    body: OnePole,
    splash: (Strike, Svf, f32),
    click: (Strike, Svf),
    creak: (f32, Svf),
    gulp: (Strike, f32, f32),
    tone: OnePole,
    echo: Echo,
    t: f32,
}

impl Hall {
    fn play(&mut self, hz: f32, vel: f32, pan: f32, sr: f32) {
        self.piano[self.next].strike(hz, vel, pan, sr);
        self.next = (self.next + 1) % VOICES;
    }
    fn later(&mut self, after: f32, hz: f32, vel: f32, pan: f32) {
        if let Some(q) = self.queue.iter_mut().find(|q| !q.0.is_finite()) {
            *q = (after, hz, vel, pan);
        }
    }

    /// Once a block: what the toy did, as notes and strikes.
    fn listen(&mut self, sr: f32) {
        if let Ok(l) = self.shared.try_lock() {
            self.now = *l;
        }
        if self.now.spawns != self.heard_spawns {
            self.heard_spawns = self.now.spawns;
            let p = self.now.spawn_pan;
            let base = (self.t * 1.7) as usize % 3;
            self.play(TUNE[base], 0.5, p, sr);
            self.later(0.12, TUNE[base + 1], 0.42, p);
            self.later(0.24, TUNE[base + 3], 0.4, p);
            self.splash.0.start(0.002, 0.5);
        }
        if self.now.gulps != self.heard_gulps {
            self.heard_gulps = self.now.gulps;
            let p = self.now.gulp_pan;
            let c = CHORDS[self.chord];
            self.play(c[0] * 0.5, 0.75, p, sr);
            self.gulp.0.start(0.02, 0.9);
            self.gulp.1 = 0.0;
        }
        let dist = self.now.crank_dist - self.clicked;
        if dist > 0.006 || dist < 0.0 {
            self.clicked = self.now.crank_dist;
            self.click.0.start(0.0005, 0.04);
        }
    }

    /// The pianist's left hand: a chord every bar, fuller as sharks gather; the right hand's tune
    /// comes in while they feed.
    fn vamp(&mut self, dt: f32, sr: f32) {
        self.bar += dt;
        let len = 2.8 - 0.8 * self.now.feeding;
        if self.bar < len {
            return;
        }
        self.bar = 0.0;
        self.chord = (self.chord + 1) % CHORDS.len();
        let c = CHORDS[self.chord];
        let soft_vel = 0.22 + 0.12 * self.now.near;
        self.play(c[0], soft_vel, -0.4, sr);
        self.later(0.35, c[1] * 2.0, soft_vel * 0.8, -0.2);
        if self.now.near > 0.4 {
            self.later(0.55, c[2] * 2.0, soft_vel * 0.7, 0.0);
        }
        if self.now.feeding > 0.2 {
            let n = TUNE[(self.t * 3.3) as usize % TUNE.len()];
            self.later(0.9, n, 0.3 * self.now.feeding, 0.3);
        }
    }

    fn effects(&mut self, sr: f32) -> (f32, f32) {
        let w = self.noise.white();
        // the sea machine: peas rolled one way then back in a drum, a granular wash
        let roll = 0.5 + 0.5 * (self.t * 0.9).sin() * (self.t * 0.23).sin();
        // (a soft rustle, not a hiss: sparse grains, low in the drum's band)
        let rate = (80.0 + 420.0 * roll + 700.0 * self.now.boil) / sr;
        let grain = if self.noise.uniform() < rate {
            self.noise.white()
        } else {
            0.0
        };
        let peas = self.peas.tick(grain, 1500.0, 1.0, sr).band;
        let body = self.body.low(self.pink.tick(w), 380.0, sr);
        let sea = peas * (0.11 + 0.15 * self.now.boil) + body * (0.05 + 0.04 * roll);
        // tuna breaking the surface
        if self.noise.uniform() < self.now.boil * 4.0 / sr {
            self.splash
                .0
                .start(0.002, 0.18 + 0.2 * self.noise.uniform());
            self.splash.2 = 900.0 + 900.0 * self.noise.uniform();
        }
        let splash = self
            .splash
            .1
            .tick(
                w * self.splash.0.tick(sr),
                self.splash.2.max(600.0),
                0.9,
                sr,
            )
            .band
            * 0.5;
        // a mouth gulping: a falling low thud and a suck of water
        let g = self.gulp.0.tick(sr);
        self.gulp.2 += 1.0 / sr;
        let hz = 95.0 * (-self.gulp.2 * 2.0).exp() + 38.0;
        self.gulp.1 = (self.gulp.1 + hz / sr).fract();
        let gulp = ((self.gulp.1 * std::f32::consts::TAU).sin() * 0.55 + body * 3.0) * g;
        // the spools: a ratchet's tick and the creak of the crank's wood
        let tick = self
            .click
            .1
            .tick(w * self.click.0.tick(sr), 1100.0, 5.0, sr)
            .band
            * 0.6;
        self.creak.0 = (self.creak.0 + (52.0 + 9.0 * w) / sr).fract();
        let creak = self.creak.1.tick(self.creak.0 - 0.5, 420.0, 3.0, sr).band
            * self.now.crank.min(1.0)
            * 0.12;
        let mid = sea + gulp + tick + creak;
        let (pl, pr) = pan(self.now.spawn_pan * 0.6);
        (mid + splash * pl, mid + splash * pr)
    }
}

impl Synth for Hall {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.max(8000.0) as f32;
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let dt = frames as f32 / sr;
        self.listen(sr);
        self.vamp(dt, sr);
        for i in 0..self.queue.len() {
            let q = self.queue[i];
            if q.0.is_finite() {
                if q.0 <= dt {
                    self.queue[i].0 = f32::INFINITY;
                    self.play(q.1, q.2, q.3, sr);
                } else {
                    self.queue[i].0 -= dt;
                }
            }
        }
        for f in 0..frames {
            self.t += 1.0 / sr;
            let knock = self.noise.white();
            let (mut l, mut r) = (0.0, 0.0);
            for k in &mut self.piano {
                let s = k.tick(sr, knock);
                let (a, b) = pan(k.pan);
                l += s * a;
                r += s * b;
            }
            // the square piano's dull, small-hammered tone
            let m = self.tone.low(0.5 * (l + r), 2800.0, sr);
            let side = 0.3 * (l - r);
            l = m + side;
            r = m - side;
            let (el, er) = self.effects(sr);
            l += el;
            r += er;
            let (wl, wr) = self.echo.tick(l, r);
            let gain = 0.9;
            let fl = settled(limit((l + 0.16 * wl) * gain));
            let fr = settled(limit((r + 0.16 * wr) * gain));
            put(&mut out[f * ch..f * ch + ch], fl, fr);
        }
    }
}
