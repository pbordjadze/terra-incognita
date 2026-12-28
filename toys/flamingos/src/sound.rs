//! The sound, as an NFB short of 1968 carried it: on the print's optical track (its highs gone soft past
//! about 7 kHz, a faint hiss of grain), mixed from a few close-miked parts. The flock is the band:
//! - every turn of a flagging head is a call, a nasal goose-like honk (formants on a buzzing reed), and
//!   and the whole lake chatters with honks from everywhere, the far flocks a murmur like surf;
//! - a finger wading in splashes, and the birds it parts honk as they go;
//! - the marchers' feet slosh in the shallows, as one when they are in step, a scatter when not;
//! - a plucked string walks with them, a note on each stride while the group marches (Karplus and
//!   Strong's string: a burst of noise in a short delay that loses its highs each time round);
//! - the springs bubble, and roar and hiss when they spout.
//!
//! What the simulation tells the sound goes through `Ear`s (lock-free), counted or set each frame.

use std::sync::Arc;
use toy_kit::voice::{
    optical::Track, pan, put, rest, settled, soft, Ear, Noise, OnePole, Pink, Svf,
};
use toy_kit::Synth;

#[derive(Default)]
pub struct Ears {
    pub calls: Ear,
    pub steps: Ear,
    pub startles: Ear,
    pub bubbles: Ear,
    pub spouts: Ear,
    /// 0..1: the spouts' roar, how in step, how many march, how much flagging, the group going
    pub roar: Ear,
    pub order: Ear,
    pub marching: Ear,
    pub flagging: Ear,
    pub going: Ear,
    /// where the group is across the screen (-1..1)
    pub across: Ear,
    /// 1 while a finger wades among the birds, 0 not
    pub wading: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

#[derive(Clone, Copy, Default)]
struct Honk {
    t: f32,
    len: f32,
    hz: f32,
    phase: f32,
    amp: f32,
    pan: f32,
    f: [Svf; 2],
}

#[derive(Clone, Copy, Default)]
struct Burst {
    t: f32,
    len: f32,
    amp: f32,
    pan: f32,
    hz: f32,
    f: Svf,
}

/// A plucked string (Karplus-Strong).
struct String {
    line: [f32; 1024],
    n: usize,
    i: usize,
    last: f32,
}

impl String {
    fn new() -> String {
        String {
            line: [0.0; 1024],
            n: 400,
            i: 0,
            last: 0.0,
        }
    }
    fn pluck(&mut self, hz: f32, rate: f32, noise: &mut Noise, amp: f32) {
        self.n = ((rate / hz.max(30.0)) as usize).clamp(8, 1023);
        let mut lp = 0.0;
        for k in 0..self.n {
            lp += (noise.white() - lp) * 0.5;
            self.line[k] = lp * amp;
        }
        self.i = 0;
    }
    fn tick(&mut self) -> f32 {
        let a = self.line[self.i];
        let j = (self.i + 1) % self.n;
        let b = self.line[j];
        let y = rest(0.4985 * (a + b));
        self.line[self.i] = y;
        self.i = j;
        self.last = y;
        a
    }
}

/// D major pentatonic, walking: the notes the string takes, stride after stride.
const WALK: [f32; 8] = [0.0, 4.0, 7.0, 9.0, 12.0, 9.0, 7.0, 4.0];
/// When the group halts it settles on the minor (a held, sadder fall).
const HALT: [f32; 4] = [0.0, 3.0, 7.0, 3.0];

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    honks: [Honk; 12],
    bursts: [Burst; 10],
    strings: [String; 2],
    pick: usize,
    stride: usize,
    murmur: [Svf; 2],
    swell: [f32; 3],
    swell_to: [f32; 3],
    roar_lp: OnePole,
    patter: Svf,
    bubble: [(f32, f32); 4],
    track: Track,
    dc: [OnePole; 1],
    pending: [f32; 4],
}

impl Voice {
    fn new(ears: Arc<Ears>) -> Voice {
        Voice {
            ears,
            noise: Noise::new(0xf1a_6060),
            pink: Pink::default(),
            honks: [Honk::default(); 12],
            bursts: [Burst::default(); 10],
            strings: [String::new(), String::new()],
            pick: 0,
            stride: 0,
            murmur: [Svf::default(); 2],
            swell: [0.0; 3],
            swell_to: [0.5; 3],
            roar_lp: OnePole::default(),
            patter: Svf::default(),
            bubble: [(f32::INFINITY, 0.0); 4],
            track: Track::new(7000.0, 0.0015),
            dc: [OnePole::default(); 1],
            pending: [0.0; 4],
        }
    }

    fn honk(&mut self, loud: f32, across: f32) {
        let i = self
            .honks
            .iter()
            .position(|h| h.t >= h.len)
            .unwrap_or((self.noise.uniform() * 12.0) as usize % 12);
        let n = &mut self.noise;
        self.honks[i] = Honk {
            t: 0.0,
            len: 0.12 + 0.12 * n.uniform(),
            hz: 520.0 + 300.0 * n.uniform(),
            phase: 0.0,
            amp: loud * (0.5 + 0.5 * n.uniform()),
            pan: (across + n.white() * 0.5).clamp(-1.0, 1.0),
            f: [Svf::default(); 2],
        };
    }

    fn burst(&mut self, len: f32, amp: f32, hz: f32, pan: f32) {
        let i = self.bursts.iter().position(|b| b.t >= b.len).unwrap_or(0);
        self.bursts[i] = Burst {
            t: 0.0,
            len,
            amp,
            pan,
            hz,
            f: Svf::default(),
        };
    }

    /// Takes what the simulation counted since the last block and starts the sounds it asks for.
    fn hear(&mut self, rate: f32, secs: f32) {
        let e = self.ears.clone();
        let across = e.across.get();
        let flag = e.flagging.get();
        // calls: one honk a head turn, but a block plays no more than a few (the rest join the murmur)
        self.pending[0] += e.calls.take();
        let mut n = 0;
        while self.pending[0] >= 1.0 && n < 3 {
            self.pending[0] -= 1.0;
            if self.noise.uniform() < 0.7 {
                self.honk(0.22 + 0.25 * flag, across);
            }
            n += 1;
        }
        self.pending[0] = self.pending[0].min(6.0);
        // the chatter of the whole lake: honks from everywhere, more while the group flags
        self.pending[1] += secs * (5.0 + 9.0 * flag) * 2.0 * self.noise.uniform();
        while self.pending[1] >= 1.0 {
            self.pending[1] -= 1.0;
            let pan = self.noise.white().clamp(-1.0, 1.0);
            let loud = 0.1 + 0.14 * self.noise.uniform();
            self.honk(loud, pan);
        }
        let startles = e.startles.take();
        if startles > 0.0 {
            for _ in 0..(startles as usize).clamp(3, 6) {
                self.honk(0.55, across);
            }
            for k in 0..3 {
                self.burst(0.09, 0.25, 900.0 + 300.0 * k as f32, across);
            }
            // the splash of someone wading in
            self.burst(0.35, 1.0, 1100.0, across);
        }
        // while the finger wades: the water splashing round it, the nearest birds honking as they part
        self.pending[2] += secs * 9.0 * e.wading.get().clamp(0.0, 1.0);
        while self.pending[2] >= 1.0 {
            self.pending[2] -= 1.0;
            let loud = 0.8 + 0.2 * self.noise.uniform();
            self.honk(loud, across);
            let hz = 1300.0 + 600.0 * self.noise.uniform();
            self.burst(0.1, 0.8, hz, across);
            self.burst(0.16, 0.9, 520.0, across);
        }
        let steps = e.steps.take();
        let order = e.order.get();
        let marching = e.marching.get();
        let going = e.going.get();
        if steps > 0.0 {
            // a footfall: the slosh of the shallows, as loud as the feet are together
            self.burst(0.07, 0.35 * order * order * marching, 2200.0, across * 0.6);
            self.stride += 1;
            if self.stride.is_multiple_of(2) && marching > 0.1 {
                let semis = if going > 0.5 {
                    WALK[(self.stride / 2) % WALK.len()]
                } else {
                    HALT[(self.stride / 2) % HALT.len()]
                };
                let hz = 146.83 * 2f32.powf(semis / 12.0);
                let s = self.pick;
                self.pick = (self.pick + 1) % 2;
                let amp = 0.45 * (0.4 + 0.6 * order) * marching.sqrt();
                self.strings[s].pluck(hz, rate, &mut self.noise, amp);
            }
        }
        let bubbles = e.bubbles.take();
        for _ in 0..(bubbles as usize).min(2) {
            if let Some(b) = self.bubble.iter_mut().find(|b| !b.0.is_finite()) {
                *b = (0.0, 260.0 + 300.0 * self.noise.uniform());
            }
        }
        if e.spouts.take() > 0.0 {
            self.burst(0.5, 0.35, 500.0, -0.4);
        }
        // the murmur's swell wanders
        for k in 0..3 {
            if self.noise.uniform() < 0.02 {
                self.swell_to[k] = self.noise.uniform();
            }
        }
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr <= 0.0 {
            return;
        }
        self.hear(sr, (out.len() / channels) as f32 / sr);
        let e = self.ears.clone();
        let roar = e.roar.get().clamp(0.0, 1.0);
        let order = e.order.get().clamp(0.0, 1.0);
        let marching = e.marching.get().clamp(0.0, 1.0);
        let flag = e.flagging.get().clamp(0.0, 1.0);
        let dt = 1.0 / sr;
        for frame in out.chunks_mut(channels) {
            let w = self.noise.white();
            let p = self.pink.tick(w);
            let (mut l, mut r) = (0.0, 0.0);
            // the far flocks: a murmur like surf, swelling
            for k in 0..3 {
                self.swell[k] += (self.swell_to[k] - self.swell[k]) * 0.00003;
            }
            let m1 = self.murmur[0].tick(p, 650.0, 0.9, sr).band;
            let m2 = self.murmur[1].tick(p, 1300.0, 1.4, sr).band;
            let level = 0.05 + 0.06 * flag + 0.03 * self.swell[0];
            l += (m1 * (0.6 + 0.4 * self.swell[1]) + m2 * 0.4) * level;
            r += (m1 * (0.6 + 0.4 * self.swell[2]) + m2 * 0.4) * level;
            // feet out of step: a patter
            let pat = self.patter.tick(w, 2400.0, 1.2, sr).band * 0.06 * (1.0 - order) * marching;
            l += pat;
            r += pat;
            for h in &mut self.honks {
                if h.t >= h.len {
                    continue;
                }
                let u = h.t / h.len;
                // ka-ronk: a lift, then a fall
                let bend = 1.0 + 0.12 * (u * 3.0).min(1.0) - 0.28 * u * u;
                h.phase = (h.phase + h.hz * bend * dt).fract();
                let reed = 2.0 * h.phase - 1.0;
                let a = h.f[0].tick(reed, 1150.0, 5.0, sr).band;
                let b = h.f[1].tick(reed, 2700.0, 7.0, sr).band;
                let env = (u * 14.0).min(1.0) * (1.0 - u).powf(1.4);
                let s = (a + 0.6 * b) * env * h.amp;
                let (pl, pr) = pan(h.pan);
                l += s * pl;
                r += s * pr;
                h.t += dt;
            }
            for b in &mut self.bursts {
                if b.t >= b.len {
                    continue;
                }
                let u = b.t / b.len;
                let s = b.f.tick(w, b.hz, 1.5, sr).band * (1.0 - u).powi(3) * b.amp;
                let (pl, pr) = pan(b.pan);
                l += s * pl;
                r += s * pr;
                b.t += dt;
            }
            let mut st = 0.0;
            for s in &mut self.strings {
                st += s.tick();
            }
            l += st * 0.8;
            r += st * 0.7;
            for b in &mut self.bubble {
                if !b.0.is_finite() {
                    continue;
                }
                let hz = b.1 * (1.0 + 6.0 * b.0);
                let s = (std::f32::consts::TAU * hz * b.0).sin() * (-b.0 * 40.0).exp() * 0.08;
                l += s * 0.8;
                r += s * 0.3;
                b.0 += dt;
                if b.0 > 0.12 {
                    b.0 = f32::INFINITY;
                }
            }
            // a spout: the roar of the column and the hiss of its steam
            let low = self.roar_lp.low(w, 380.0, sr);
            let gush = (low * 1.6 + w * 0.06) * roar * 0.5;
            l += gush;
            r += gush * 0.6;
            // one optical track: the print's sound is mono
            let m = settled(soft(self.track.tick(0.7 * (l + r), sr)));
            let m = m - self.dc[0].low(m, 20.0, sr);
            put(frame, m, m);
        }
    }
}
