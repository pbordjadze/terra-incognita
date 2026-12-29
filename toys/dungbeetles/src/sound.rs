//! The sound: the observatory's machines of the plates' years, and the veld at night. The plates were
//! silent, so the toy is heard as the astrograph was while it took one: its weight-driven driving clock
//! turning the telescope with the sky (a governor's whirr and a train's ticking, running while the round's
//! exposure runs, run down when a round is won), a seconds pendulum beating (the count-in's beats are its
//! beats), and the lens cap off and on. Under them the veld: crickets, and a breeze that rises with the
//! cloud. Over them the beetles, each its own pitch: the dung's crumbling scrape as a ball rolls (as fast as
//! it rolls), the legs' clicks as one dances, a chitin clack for every tap in a wrestle, a thump as the loser
//! is thrown, a soft fall as a ball goes down its burrow.
//!
//! Driven by `Ear`s the game writes; everything made in `synth()` and kept, nothing asked of the heap here.

use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::voice::{fall, rest, soft, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the game tells the sound.
#[derive(Default)]
pub struct Ears {
    /// each ball's rolling speed (0..1) and each beetle dancing (0..1)
    pub roll: [Ear; 2],
    pub dance: [Ear; 2],
    /// the driving clock running (0..1) and the cloud's cover (0..1)
    pub clock: Ear,
    pub cloud: Ear,
    /// events (counts)
    pub beat: Ear,
    pub cap: Ear,
    /// a match won: the pendulum's case struck three times
    pub won: Ear,
    pub clack: [Ear; 2],
    pub flung: Ear,
    pub knock: Ear,
    pub home: Ear,
    pub took: Ear,
    pub pat: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            noise: Noise::new(0xD0_5EED),
            t: 0.0,
            pend: 0.5,
            beat: Hit::default(),
            cap: Hit::default(),
            knocks: 0,
            knock_t: 0.0,
            hum: 0.0,
            clack: [Hit::default(), Hit::default()],
            flung: Hit::default(),
            home: Hit::default(),
            took: Hit::default(),
            roll: [Glide::default(), Glide::default()],
            dance: [Glide::default(), Glide::default()],
            clock: Glide::default(),
            cloud: Glide::default(),
            grit: [Svf::default(), Svf::default()],
            dull: [OnePole::default(), OnePole::default()],
            ratchet: Svf::default(),
            crumb: [0.0; 2],
            click: [0.0; 2],
            legs: [Svf::default(), Svf::default()],
            whirr: Svf::default(),
            train: 0.0,
            tick: Svf::default(),
            wood: Svf::default(),
            breeze: OnePole::default(),
            breeze2: OnePole::default(),
            cr: [0.0; 2],
            crph: [0.0; 2],
            chit: [Svf::default(), Svf::default()],
            thump: 0.0,
            dc: [0.0; 2],
        })
    }
}

/// A struck event: its age (seconds) and strength.
#[derive(Default, Clone, Copy)]
struct Hit {
    age: f32,
    amp: f32,
}

impl Hit {
    fn strike(&mut self, n: f32, amp: f32) {
        if n > 0.0 {
            self.age = 0.0;
            self.amp = amp;
        }
    }
    fn env(&mut self, tau: f32, dt: f32) -> f32 {
        let e = self.amp * fall(self.age, tau);
        self.age = (self.age + dt).min(100.0);
        if self.age > 46.0 * tau {
            self.amp = 0.0;
        }
        e
    }
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    t: f64,
    /// the pendulum's phase (a beat each second)
    pend: f32,
    beat: Hit,
    cap: Hit,
    /// the won knocks still to strike, and seconds to the next
    knocks: u8,
    knock_t: f32,
    /// the governor's phase
    hum: f32,
    clack: [Hit; 2],
    flung: Hit,
    home: Hit,
    took: Hit,
    roll: [Glide; 2],
    dance: [Glide; 2],
    clock: Glide,
    cloud: Glide,
    grit: [Svf; 2],
    /// the scrape dulled: dung crumbles soft, with little above a few kHz
    dull: [OnePole; 2],
    /// the train's tick, rung through its brass
    ratchet: Svf,
    crumb: [f32; 2],
    click: [f32; 2],
    legs: [Svf; 2],
    whirr: Svf,
    train: f32,
    tick: Svf,
    wood: Svf,
    breeze: OnePole,
    breeze2: OnePole,
    cr: [f32; 2],
    crph: [f32; 2],
    chit: [Svf; 2],
    thump: f32,
    dc: [f32; 2],
}

/// Each beetle's pitch: the bottom's lower, the top's higher.
const PITCH: [f32; 2] = [1.0, 1.36];

impl Voice {
    fn take_events(&mut self) {
        let e = &self.ears;
        let beat = e.beat.take();
        let cap = e.cap.take();
        let cl = [e.clack[0].take(), e.clack[1].take()];
        let fl = e.flung.take() + e.knock.take() * 0.5;
        let home = e.home.take();
        let took = e.took.take() + e.pat.take();
        if e.won.take() > 0.0 {
            self.knocks = 3;
            self.knock_t = 0.25;
        }
        self.beat.strike(beat, 1.0);
        self.cap.strike(cap, 1.0);
        for i in 0..2 {
            self.clack[i].strike(cl[i], 1.0);
        }
        self.flung.strike(fl, 1.0);
        self.home.strike(home, 1.0);
        self.took.strike(took, 0.7);
    }

    /// The observatory: the pendulum's tick, the driving clock's whirr and train, the lens cap.
    fn machine(&mut self, dt: f32, sr: f32, white: f32) -> f32 {
        let running = self.clock.to(
            rest(self.ears.clock.get().clamp(0.0, 1.0)),
            Glide::rate(0.6, sr),
        );
        // the seconds pendulum: a tick each half swing, the beat's strike louder
        self.pend += dt;
        let mut tick = 0.0;
        if self.pend >= 1.0 {
            self.pend -= 1.0;
            tick = 1.0;
        }
        let swing = self.tick.tick(white * tick * 0.9, 2300.0, 0.08, sr).band;
        if self.knocks > 0 {
            self.knock_t -= dt;
            if self.knock_t <= 0.0 {
                self.knocks -= 1;
                self.knock_t = 0.2;
                self.beat.strike(1.0, 1.0);
            }
        }
        let b = self.beat.env(0.09, dt);
        let wood = self.wood.tick(white * b * 0.5, 820.0, 0.05, sr).band;
        // the governor's vanes: a whirr whose pitch sags a little as the weight's pull wavers
        let wob = 1.0 + 0.02 * (TAU * 0.7 * self.t as f32).sin();
        // (a hum more than a hiss: the vanes' tone, a little of their air)
        self.hum = (self.hum + dt * 160.0 * wob).fract();
        let air = self.whirr.tick(white, 160.0 * wob, 0.12, sr).band;
        let tone = (TAU * self.hum).sin() + 0.3 * (TAU * 2.0 * self.hum).sin();
        let whirr = (tone * 0.05 + air * 0.08) * running;
        // the train's ticking, eight a second
        self.train = (self.train + dt * 8.0 * wob).fract();
        let tr = if self.train < dt * 8.0 { 1.0 } else { 0.0 };
        let cap = self.cap.env(0.05, dt);
        let thud = (TAU * 70.0 * self.cap.age).sin() * cap;
        // (a click rung through the train's brass, not a bare impulse, which is all hiss)
        let tick = self
            .ratchet
            .tick(white * tr * running * 2.0, 1800.0, 0.15, sr)
            .band;
        swing * 0.55 + wood * 1.6 + whirr + tick * 0.05 + thud * 0.5
    }

    /// The veld: two crickets (each chirp three pulses near 4.6 kHz) and the cloud's breeze.
    fn veld(&mut self, dt: f32, sr: f32, white: f32) -> f32 {
        let cover = self.cloud.to(
            rest(self.ears.cloud.get().clamp(0.0, 1.0)),
            Glide::rate(1.5, sr),
        );
        let mut s = 0.0;
        for (c, rate) in [(0usize, 1.9f32), (1, 2.6)] {
            self.cr[c] = (self.cr[c] + dt * rate).fract();
            let x = self.cr[c] * 6.0;
            let pulse = if x < 1.0 {
                (x * 3.0 * std::f32::consts::PI).sin().max(0.0)
            } else {
                0.0
            };
            self.crph[c] = (self.crph[c] + dt * (4600.0 + 260.0 * c as f32)).fract();
            s += (TAU * self.crph[c]).sin() * pulse * 0.02;
        }
        // the breeze under a cloud: low, and only a little louder than the still night
        let low = self.breeze.low(white, 220.0, sr);
        let br = self.breeze2.low(low, 500.0, sr) * (0.02 + 0.1 * cover);
        s * (1.0 - 0.4 * cover) + br
    }

    /// Beetle `i`: its ball's crumbling scrape, its dancing legs, its clacks in a wrestle.
    fn beetle(&mut self, i: usize, dt: f32, sr: f32) -> f32 {
        let p = PITCH[i];
        let roll = self.roll[i].to(
            rest(self.ears.roll[i].get().clamp(0.0, 1.0)),
            Glide::rate(0.05, sr),
        );
        let dance = self.dance[i].to(
            rest(self.ears.dance[i].get().clamp(0.0, 1.0)),
            Glide::rate(0.05, sr),
        );
        // crumbs: a grain's crack at random, as many as the ball turns over
        let u = self.noise.uniform();
        if u < roll * 45.0 * dt {
            self.crumb[i] = 0.6 + 0.4 * self.noise.uniform();
        }
        self.crumb[i] = rest(self.crumb[i] * (-dt / 0.004).exp());
        let w = self.noise.white();
        let grit = self.grit[i]
            .tick(w * (self.crumb[i] + roll * 0.015), 700.0 * p, 0.5, sr)
            .band;
        let scrape = self.dull[i].low(grit, 1800.0, sr);
        // the dance's legs clicking
        if self.noise.uniform() < dance * 34.0 * dt {
            self.click[i] = 1.0;
        }
        self.click[i] = rest(self.click[i] * (-dt / 0.0015).exp());
        let legs = self.legs[i]
            .tick(w * self.click[i], 3200.0 * p, 0.05, sr)
            .band;
        let c = self.clack[i].env(0.018, dt);
        let chit = self.chit[i].tick(w * c, 2100.0 * p, 0.03, sr).band;
        scrape * 1.1 + legs * 0.3 + chit * 0.3
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let sr = rate.max(8000.0) as f32;
        let dt = 1.0 / sr;
        self.take_events();
        for frame in out.chunks_mut(ch) {
            let white = self.noise.white();
            let m = self.machine(dt, sr, white);
            let v = self.veld(dt, sr, white);
            let b0 = self.beetle(0, dt, sr);
            let b1 = self.beetle(1, dt, sr);
            let f = self.flung.env(0.12, dt);
            self.thump = rest(self.thump * 0.995 + f * 0.005);
            let thump = (TAU * 85.0 * self.flung.age).sin() * f * 0.9;
            let hm = self.home.env(0.2, dt);
            let home =
                (TAU * 55.0 * self.home.age).sin() * hm * 0.8 + self.noise.white() * hm * 0.05;
            let tk = self.took.env(0.03, dt);
            let took = (TAU * 140.0 * self.took.age).sin() * tk * 0.5;
            let mix = (m + v + b0 + b1 + thump + home + took) * 1.3;
            let l = soft(mix + b0 * 0.08 - b1 * 0.08);
            let r = soft(mix - b0 * 0.08 + b1 * 0.08);
            // (no DC kept: a slow high-pass)
            self.dc[0] = rest(self.dc[0] + (l - self.dc[0]) * 0.0008);
            self.dc[1] = rest(self.dc[1] + (r - self.dc[1]) * 0.0008);
            let (l, r) = (l - self.dc[0], r - self.dc[1]);
            if ch == 1 {
                frame[0] = (l + r) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = r;
                for x in frame.iter_mut().skip(2) {
                    *x = 0.0;
                }
            }
            self.t += dt as f64;
        }
    }
}
