//! The sound, as a field phonograph of 1913 would have taken it down: one horn, a wax cylinder, mono.
//! That year Karl Tirén carried a phonograph and wax cylinders, bought in Berlin, through Sápmi, the
//! first to record there (Statens musikverk). Here the horn hears only the herd and the sound, never a
//! song: the knees' clicking (tendons slipping over the bones of the feet, a herd's own sound), hooves on
//! the stony shore, the does' grunting as they swim (AFP, 2023), the splash as each goes in and the
//! snorting of the swimmers, the tide running, the boat's small outboard and its bell. And the board's
//! own sounds, for the film was a blackboard: the chalk tapping and squeaking as a go is drawn, the cloth.
//!
//! The cylinder's marks are kept: the horn's narrow band and its resonances, the stylus giving up on
//! loud sounds, the wax's hiss and crackle, and the cylinder turning at 160 a minute, a little off true,
//! so pitch wavers at 2.7 Hz and a soft thump comes round with each turn.

use std::sync::Arc;
use toy_kit::voice::{rest, settled, soft, Ear, Glide, Noise, Pink, Svf};
use toy_kit::Synth;

/// What the world tells the horn: levels it sets each frame and events it counts.
#[derive(Default)]
pub struct Ears {
    /// animals walking on land, and milling (counts)
    pub walking: Ear,
    pub milling: Ear,
    /// animals swimming (count)
    pub swimming: Ear,
    /// the current against its greatest (0..1)
    pub tide: Ear,
    /// the boat's speed against its greatest (0..1); and whether it is out at all
    pub boat: Ear,
    pub afloat: Ear,
    /// the board: chalk being drawn (0..1), the cloth wiping (0..1)
    pub chalk: Ear,
    pub cloth: Ear,
    /// events: into the water, out of it, startled, the bell
    pub splash: Ear,
    pub landed: Ear,
    pub startled: Ear,
    pub bell: Ear,
    /// a finger touched the board
    pub touch: Ear,
    /// a go's ending: the herd over, or the go lost
    pub won: Ear,
    pub lost: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Horn::new(self.0.clone()))
    }
}

/// A short noisy burst through a band (a splash, a snort, a hoof), its envelope and filter.
#[derive(Clone, Copy, Default)]
struct Burst {
    left: f32,
    len: f32,
    hz: f32,
    q: f32,
    amp: f32,
    f: Svf,
}

/// A grunt: a low pulse train through two formants, falling a little.
#[derive(Clone, Copy, Default)]
struct Grunt {
    left: f32,
    len: f32,
    f0: f32,
    phase: f32,
    amp: f32,
    a: Svf,
    b: Svf,
}

/// A struck partial (the bell).
#[derive(Clone, Copy, Default)]
struct Partial {
    hz: f32,
    phase: f32,
    amp: f32,
    tau: f32,
}

const BURSTS: usize = 24;
const GRUNTS: usize = 6;
const BELL: [(f32, f32, f32); 5] = [
    (1.0, 1.0, 1.3),
    (2.42, 0.5, 0.8),
    (3.9, 0.3, 0.5),
    (5.6, 0.18, 0.35),
    (7.7, 0.1, 0.22),
];

struct Horn {
    ears: Arc<Ears>,
    rate: f32,
    n: Noise,
    pink: Pink,
    bursts: [Burst; BURSTS],
    grunts: [Grunt; GRUNTS],
    bell: [Partial; 5],
    /// the knees' clicks and the hooves: an impulse into two ringing bands
    click: [Svf; 2],
    water: [Svf; 2],
    motor: f32,
    motor_f: Svf,
    chalk_f: Svf,
    squeak: f32,
    squeak_left: f32,
    cloth_f: Svf,
    cloth_ph: f32,
    lv: [Glide; 6],
    /// the ending's bells still to strike (seconds to go, and how: bright or held)
    strikes: [(f32, bool); 3],
    /// the water's swell at a go lost to it
    swell: f32,
    /// the cylinder: its turn, the wow's delay line, the horn's band, the stylus
    turn: f32,
    line: [f32; 2048],
    write: usize,
    horn: [Svf; 4],
    crackle: f32,
}

impl Horn {
    fn new(ears: Arc<Ears>) -> Horn {
        Horn {
            ears,
            rate: 48_000.0,
            n: Noise::new(0x7EED),
            pink: Pink::default(),
            bursts: [Burst::default(); BURSTS],
            grunts: [Grunt::default(); GRUNTS],
            bell: [Partial::default(); 5],
            click: [Svf::default(); 2],
            water: [Svf::default(); 2],
            motor: 0.0,
            motor_f: Svf::default(),
            chalk_f: Svf::default(),
            squeak: 0.0,
            squeak_left: 0.0,
            cloth_f: Svf::default(),
            cloth_ph: 0.0,
            lv: [Glide::default(); 6],
            strikes: [(-1.0, false); 3],
            swell: 0.0,
            turn: 0.0,
            line: [0.0; 2048],
            write: 0,
            horn: [Svf::default(); 4],
            crackle: 0.0,
        }
    }

    fn burst(&mut self, len: f32, hz: f32, q: f32, amp: f32) {
        if let Some(b) = self.bursts.iter_mut().find(|b| b.left <= 0.0) {
            *b = Burst {
                left: len,
                len,
                hz,
                q,
                amp,
                f: Svf::default(),
            };
        }
    }

    fn grunt(&mut self, amp: f32) {
        let f0 = 70.0 + 45.0 * self.n.uniform();
        let len = 0.25 + 0.25 * self.n.uniform();
        if let Some(g) = self.grunts.iter_mut().find(|g| g.left <= 0.0) {
            *g = Grunt {
                left: len,
                len,
                f0,
                phase: 0.0,
                amp,
                a: Svf::default(),
                b: Svf::default(),
            };
        }
    }

    fn ring(&mut self) {
        self.strike(1.0, 0.22, 1.0);
    }

    /// The bell struck at `pitch` of its own, `amp` loud, ringing `tau` of its own length (a hand held
    /// on it damps it short).
    fn strike(&mut self, pitch: f32, amp: f32, tau: f32) {
        for (p, &(r, a, t)) in self.bell.iter_mut().zip(&BELL) {
            *p = Partial {
                hz: 1180.0 * pitch * r,
                phase: 0.0,
                amp: a * amp,
                tau: t * tau,
            };
        }
    }

    /// The endings: the herd over, the bell rung three times and the herd's grunting on the beach; a go
    /// lost, the bell struck twice and held, low, and the water rising over it.
    fn endings(&mut self, won: f32, lost: f32, dt: f32) {
        if won > 0.0 {
            self.strikes = [(0.0, true), (0.32, true), (0.64, true)];
            for _ in 0..4 {
                self.grunt(0.7);
            }
        }
        if lost > 0.0 {
            self.strikes = [(0.0, false), (0.9, false), (-1.0, false)];
            self.swell = 1.0;
        }
        for i in 0..3 {
            let (left, bright) = self.strikes[i];
            if left < 0.0 {
                continue;
            }
            let left = left - dt;
            if left < 0.0 {
                if bright {
                    self.strike(1.0, 0.24, 1.0);
                } else {
                    self.strike(0.8, 0.26, 0.25);
                }
            }
            self.strikes[i].0 = left;
        }
        self.swell = rest(self.swell * (1.0 - dt / 1.6));
    }

    /// Takes the world's events once a block and starts their sounds.
    fn events(&mut self) {
        let e = &self.ears;
        let (splash, landed, startled, bell) = (
            e.splash.take(),
            e.landed.take(),
            e.startled.take(),
            e.bell.take(),
        );
        let (won, lost) = (e.won.take(), e.lost.take());
        if e.touch.take() > 0.0 {
            // the water slapped where the finger touched: a small bright plash
            self.burst(0.14, 2100.0, 0.9, 0.55);
            self.burst(0.08, 3300.0, 1.4, 0.3);
        }
        for _ in 0..(splash as usize).min(4) {
            let hz = 700.0 + 900.0 * self.n.uniform();
            self.burst(0.32, hz, 0.9, 0.5);
        }
        for _ in 0..(landed as usize).min(3) {
            let hz = 500.0 + 500.0 * self.n.uniform();
            self.burst(0.5, hz, 1.2, 0.35);
            self.grunt(0.5);
        }
        for _ in 0..(startled as usize).min(3) {
            self.burst(0.22, 1600.0, 0.7, 0.45);
            self.grunt(0.8);
        }
        if bell > 0.0 {
            self.ring();
        }
        if won + lost > 0.0 {
            self.endings(won, lost, 0.0);
        }
    }

    /// The world's own sounds for one sample, before the horn.
    fn world(&mut self, dt: f32) -> f32 {
        let e = &self.ears;
        let walking = e.walking.get().clamp(0.0, 80.0);
        let milling = e.milling.get().clamp(0.0, 80.0);
        let swimming = e.swimming.get().clamp(0.0, 80.0);
        let (tide, boat, afloat) = (e.tide.get(), e.boat.get(), e.afloat.get());
        let (chalk, cloth) = (e.chalk.get(), e.cloth.get());
        // the knees: each walking animal clicks twice a stride, about twice a second; milling, faster
        let clicks = walking * 2.2 + milling * 4.5;
        let mut x = 0.0;
        if self.n.uniform() < clicks * dt {
            let a = 0.4 + 0.6 * self.n.uniform();
            x = a;
            if self.n.uniform() < 0.5 {
                self.hoof_hit(a);
            }
        }
        let c0 = self.click[0].tick(x, 2900.0, 0.12, self.rate).band;
        let c1 = self.click[1].tick(x, 1700.0, 0.2, self.rate).band;
        let mut s = (c0 + 0.6 * c1) * 0.55;
        // grunts, more the more of them move; snorts from the swimmers
        if self.n.uniform() < (0.12 * (walking + milling) + 0.3 * swimming).powf(0.8) * dt {
            let a = 0.35 + 0.35 * self.n.uniform();
            self.grunt(a);
        }
        if self.n.uniform() < 0.35 * swimming.powf(0.8) * dt {
            let hz = 1500.0 + 900.0 * self.n.uniform();
            self.burst(0.16, hz, 1.1, 0.22);
        }
        s += self.voices(dt);
        // the tide running, and the lap of the swimmers in it
        let w = self.n.white();
        let p = self.pink.tick(w);
        self.endings(0.0, 0.0, dt);
        let lw = self.lv[0].to(
            0.05 + 0.25 * tide + 0.006 * swimming + 0.35 * self.swell,
            Glide::rate(0.5, self.rate),
        );
        let r = self.water[0].tick(p, 520.0, 0.9, self.rate).band;
        let lap = self.water[1].tick(w, 1100.0, 1.4, self.rate).band;
        s += (r * 0.8 + lap * 0.15) * lw;
        s += self.motor(boat, afloat, dt);
        s += self.board(chalk, cloth, dt);
        s
    }

    fn hoof_hit(&mut self, a: f32) {
        // a hoof knocks a stone: a short, duller burst
        let hz = 600.0 + 500.0 * self.n.uniform();
        self.burst(0.03, hz, 0.8, 0.3 * a);
    }

    /// The bursts, grunts and the bell sounding now.
    fn voices(&mut self, dt: f32) -> f32 {
        let mut s = 0.0;
        for i in 0..BURSTS {
            if self.bursts[i].left <= 0.0 {
                continue;
            }
            let w = self.n.white();
            let b = &mut self.bursts[i];
            b.left -= dt;
            let u = 1.0 - b.left / b.len;
            let env = (u * 30.0).min(1.0) * (1.0 - u).max(0.0).powi(2);
            let hz = b.hz * (1.0 - 0.4 * u);
            s += b.f.tick(w, hz, b.q, self.rate).band * env * b.amp;
        }
        for g in self.grunts.iter_mut().filter(|g| g.left > 0.0) {
            g.left -= dt;
            let u = 1.0 - g.left / g.len;
            g.phase += g.f0 * (1.0 - 0.25 * u) * dt;
            let pulse = if g.phase.fract() < 0.18 { 1.0 } else { -0.2 };
            g.phase = g.phase.fract();
            let env = (u * 12.0).min(1.0) * (1.0 - u);
            let a = g.a.tick(pulse, 480.0, 0.25, self.rate).band;
            let b = g.b.tick(pulse, 1250.0, 0.3, self.rate).band;
            s += (a + 0.6 * b) * env * g.amp * 0.5;
        }
        for p in self.bell.iter_mut().filter(|p| p.amp > 0.0) {
            p.phase = (p.phase + p.hz * dt).fract();
            s += toy_kit::voice::sine(p.phase) * p.amp;
            p.amp = rest(p.amp * (1.0 - dt / p.tau));
        }
        s
    }

    /// The outboard: a two-stroke's firing, faster as the boat goes.
    fn motor(&mut self, boat: f32, afloat: f32, dt: f32) -> f32 {
        let level = self.lv[1].to(afloat * (0.05 + 0.3 * boat), Glide::rate(0.08, self.rate));
        let hz = 16.0 + 34.0 * boat.clamp(0.0, 1.0);
        self.motor = (self.motor + hz * dt).fract();
        let fire = if self.motor < 0.12 { 1.0 } else { 0.0 } + 0.2 * self.n.white();
        self.motor_f.tick(fire, 380.0, 0.6, self.rate).band * level
    }

    /// The board: the chalk's taps and squeaks while a go is drawn, the cloth's rub while it is wiped.
    fn board(&mut self, chalk: f32, cloth: f32, dt: f32) -> f32 {
        let mut x = 0.0;
        if self.n.uniform() < chalk * 26.0 * dt {
            x = 0.8;
        }
        if chalk > 0.0 && self.squeak_left <= 0.0 && self.n.uniform() < chalk * 0.6 * dt {
            self.squeak_left = 0.08 + 0.1 * self.n.uniform();
        }
        let mut s = self.chalk_f.tick(x, 3400.0, 0.3, self.rate).band * 0.5;
        if self.squeak_left > 0.0 {
            self.squeak_left -= dt;
            self.squeak = (self.squeak + (2300.0 + 400.0 * self.squeak_left) * dt).fract();
            s += toy_kit::voice::sine(self.squeak) * 0.05;
        }
        let lc = self.lv[2].to(cloth, Glide::rate(0.1, self.rate));
        self.cloth_ph = (self.cloth_ph + 2.6 * dt).fract();
        let stroke = (self.cloth_ph * std::f32::consts::PI).sin();
        let w = self.n.white();
        s + self.cloth_f.tick(w, 900.0, 1.6, self.rate).band * lc * stroke * 0.9
    }

    /// The horn and the cylinder: wow, band, resonances, the stylus's limit, the wax's noise.
    fn cylinder(&mut self, x: f32, dt: f32) -> f32 {
        self.turn = (self.turn + 2.6667 * dt).fract();
        let len = self.line.len();
        self.line[self.write] = settled(x);
        let lag = 240.0 + 70.0 * (self.turn * std::f32::consts::TAU).sin();
        let pos = self.write as f32 - lag;
        let i0 = pos.floor();
        let fr = pos - i0;
        let a = self.line[(i0 as isize).rem_euclid(len as isize) as usize];
        let b = self.line[(i0 as isize + 1).rem_euclid(len as isize) as usize];
        self.write = (self.write + 1) % len;
        let y = a + (b - a) * fr;
        // the horn: no lows, no highs, two broad resonances of its own
        let hp = self.horn[0].tick(y, 260.0, 0.9, self.rate).high;
        let lp = self.horn[1].tick(hp, 3300.0, 1.0, self.rate).low;
        let r1 = self.horn[2].tick(lp, 880.0, 0.5, self.rate).band;
        let r2 = self.horn[3].tick(lp, 2250.0, 0.6, self.rate).band;
        let shaped = lp + 0.5 * r1 + 0.35 * r2;
        // the stylus gives up on loud sounds
        let cut = soft(shaped * 1.9) * 0.72;
        // the wax: hiss, crackle, and a soft thump once a turn
        let w = self.n.white();
        self.crackle = rest(self.crackle * 0.85);
        if self.n.uniform() < 4.0 * dt {
            self.crackle = 0.06 * w.signum();
        }
        let thump = if self.turn < 0.01 { 0.012 } else { 0.0 };
        cut + w * 0.006 + self.crackle + thump
    }
}

impl Synth for Horn {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.rate = rate as f32;
        }
        self.events();
        let dt = 1.0 / self.rate;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let x = self.world(dt);
            let y = self.cylinder(x, dt);
            // one horn, one track: the same in both ears
            toy_kit::voice::put(frame, y, y);
        }
    }
}
