//! The sound, in the manner of Arthur Cantrill's soundtracks for the three-colour films: environmental sound
//! recorded on site, close-miked small sounds and bowed glass laid over it on tape, made to fit the
//! pictures. All of it is made here, live from the beach (nothing recorded, nothing borrowed):
//! - the mud: the crackle of snapping shrimp in the wet mud and pools (more as the water comes back), a dry
//!   wind, and the tide's wash at the end;
//! - each claw going up: a close-miked tick, each seat's at its own pitch and from its own side, the beach's
//!   own crabs' quieter and scattered;
//! - a wave a female answers: a bowed glass, each seat's its own note of one pentatonic scale (the beach's
//!   own lower and softer), so a burst led well rings;
//! - a female going down a burrow: a wooden bar struck, the seat's note an octave down; the pair sealed in at
//!   the end: the bar and the glass together;
//! - all of it through quarter-inch tape: wow, flutter, hiss and the tape's soft saturation.

use std::sync::Arc;
use toy_kit::voice::{
    fall, pan, put, rest, settled, sine, soft, Ear, Noise, OnePole, Pink, Strike, Svf,
};
use toy_kit::Synth;

pub const SEATS: usize = 6;
/// Each seat's glass (Hz): C, D, E, G, A, C of the octave above middle C's.
const GLASS: [f32; SEATS] = [523.25, 587.33, 659.25, 783.99, 880.0, 1046.5];
const BEACH_GLASS: [f32; 3] = [392.0, 440.0, 329.63];

/// What the beach tells the sound (the simulation writes, the audio thread reads).
#[derive(Default)]
pub struct Ears {
    pub waves: [Ear; SEATS],
    pub leads: [Ear; SEATS],
    pub visits: [Ear; SEATS],
    pub pans: [Ear; SEATS],
    pub beach_waves: Ear,
    pub beach_leads: Ear,
    pub beach_visits: Ear,
    pub sealed: Ear,
    /// Which seat sealed in (or -1 the beach's own), the water's level, and the round's end (0..1).
    pub sealed_seat: Ear,
    pub tide: Ear,
    /// The seat ahead this low tide (or -1 none).
    pub leader: Ear,
}

#[derive(Clone, Copy, Default)]
struct Tick {
    env: Strike,
    hz: f32,
    pan: f32,
    amp: f32,
    filt: Svf,
}

#[derive(Clone, Copy, Default)]
struct Glass {
    env: Strike,
    hz: f32,
    pan: f32,
    amp: f32,
    ph: [f32; 3],
}

#[derive(Clone, Copy, Default)]
struct Wood {
    t: f32,
    hz: f32,
    pan: f32,
    amp: f32,
    ph: [f32; 3],
    on: bool,
}

pub struct Sound {
    ears: Arc<Ears>,
    sr: f32,
    noise: Noise,
    pink: Pink,
    ticks: [Tick; 16],
    glass: [Glass; 10],
    wood: [Wood; 6],
    next_tick: usize,
    next_glass: usize,
    next_wood: usize,
    shrimp: [Svf; 2],
    shrimp_env: [f32; 2],
    wind: OnePole,
    wind_lo: OnePole,
    wash: Svf,
    hiss: OnePole,
    wow: f32,
    flutter: f32,
    gust: f32,
    tide: f32,
    /// Samples until the next look at the ears.
    poll: u32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        // the sine table, before the audio thread needs it
        let _ = sine(0.25);
        Sound {
            ears,
            sr: 48_000.0,
            noise: Noise::new(0xF1DD_1E55),
            pink: Pink::default(),
            ticks: [Tick::default(); 16],
            glass: [Glass::default(); 10],
            wood: [Wood::default(); 6],
            next_tick: 0,
            next_glass: 0,
            next_wood: 0,
            shrimp: [Svf::default(); 2],
            shrimp_env: [0.0; 2],
            wind: OnePole::default(),
            wind_lo: OnePole::default(),
            wash: Svf::default(),
            hiss: OnePole::default(),
            wow: 0.0,
            flutter: 0.0,
            gust: 0.0,
            tide: 0.0,
            poll: 0,
        }
    }

    fn tick(&mut self, hz: f32, pan: f32, amp: f32) {
        let k = self.next_tick;
        self.next_tick = (k + 1) % self.ticks.len();
        let t = &mut self.ticks[k];
        t.env.start(0.0008, 0.05);
        (t.hz, t.pan, t.amp) = (hz, pan, amp);
    }

    fn glass(&mut self, hz: f32, pan: f32, amp: f32, long: f32) {
        let k = self.next_glass;
        self.next_glass = (k + 1) % self.glass.len();
        let g = &mut self.glass[k];
        g.env.start(0.05, long);
        (g.hz, g.pan, g.amp) = (hz, pan, amp);
    }

    fn wood(&mut self, hz: f32, pan: f32, amp: f32) {
        let k = self.next_wood;
        self.next_wood = (k + 1) % self.wood.len();
        self.wood[k] = Wood {
            t: 0.0,
            hz,
            pan,
            amp,
            ph: [0.0; 3],
            on: true,
        };
    }

    /// What happened on the beach since the last look.
    fn listen(&mut self) {
        let e = self.ears.clone();
        for s in 0..SEATS {
            let p = e.pans[s].get().clamp(-1.0, 1.0);
            let n = e.waves[s].take().min(4.0) as usize;
            for _ in 0..n {
                let j = self.noise.uniform();
                self.tick(GLASS[s] * 3.0 * (1.0 + 0.02 * j), p, 0.5);
            }
            if e.leads[s].take() > 0.0 {
                self.glass(GLASS[s], p, 0.2, 2.2);
            }
            if e.visits[s].take() > 0.0 {
                self.wood(GLASS[s] * 0.5, p, 0.45);
            }
        }
        let n = e.beach_waves.take().min(8.0) as usize;
        for _ in 0..n {
            let j = self.noise.uniform();
            let p = self.noise.white() * 0.8;
            self.tick(1500.0 + 900.0 * j, p, 0.16);
        }
        let n = e.beach_leads.take().min(2.0) as usize;
        for _ in 0..n {
            let j = (self.noise.uniform() * 3.0) as usize;
            let p = self.noise.white() * 0.7;
            self.glass(BEACH_GLASS[j.min(2)], p, 0.07, 1.6);
        }
        if e.beach_visits.take() > 0.0 {
            let p = self.noise.white() * 0.6;
            self.wood(196.0, p, 0.18);
        }
        if e.sealed.take() > 0.0 {
            let s = e.sealed_seat.get();
            let (hz, p) = if s >= 0.0 && (s as usize) < SEATS {
                (GLASS[s as usize], e.pans[s as usize].get())
            } else {
                (BEACH_GLASS[0], 0.0)
            };
            self.wood(hz * 0.5, p, 0.5);
            self.glass(hz, p, 0.2, 4.0);
            self.glass(hz * 1.5, p, 0.12, 4.0);
            self.glass(hz * 2.0, p, 0.08, 4.0);
        }
        self.tide = settled(e.tide.get()).clamp(0.0, 1.0);
    }

    fn sample(&mut self) -> (f32, f32) {
        let sr = self.sr;
        // the tape's wow and flutter, on every pitch
        self.wow = (self.wow + 0.55 / sr).fract();
        self.flutter = (self.flutter + 8.7 / sr).fract();
        let speed = 1.0 + 0.0028 * sine(self.wow) + 0.0007 * sine(self.flutter);
        let (mut l, mut r) = (0.0f32, 0.0f32);
        // snapping shrimp: sparse sharp cracks, more under water
        let rate = 26.0 + 120.0 * self.tide;
        for k in 0..2 {
            if self.noise.uniform() < rate / sr * 0.5 {
                self.shrimp_env[k] = 0.3 + 0.7 * self.noise.uniform();
            }
            self.shrimp_env[k] = rest(self.shrimp_env[k] * (1.0 - 900.0 / sr));
            let x = self.noise.white() * self.shrimp_env[k];
            let y = self.shrimp[k]
                .tick(x, 4200.0 + 1800.0 * k as f32, 0.5, sr)
                .band;
            if k == 0 {
                l += y * 0.22;
                r += y * 0.08;
            } else {
                r += y * 0.22;
                l += y * 0.08;
            }
        }
        // the wind, slow gusts
        self.gust = (self.gust + 0.07 / sr).fract();
        let w = self.pink.tick(self.noise.white());
        let gust = 0.5 + 0.5 * sine(self.gust);
        let wind = self.wind.low(w, 300.0 + 500.0 * gust, sr) - self.wind_lo.low(w, 60.0, sr) * 0.5;
        l += wind * (0.05 + 0.05 * gust);
        r += wind * (0.05 + 0.04 * (1.0 - gust));
        // the tide's wash
        if self.tide > 0.001 {
            let x = self.noise.white();
            let y = self.wash.tick(x, 500.0 + 300.0 * gust, 1.2, sr).low;
            l += y * 0.12 * self.tide;
            r += y * 0.12 * self.tide;
        }
        for t in &mut self.ticks {
            if !t.env.sounding() {
                continue;
            }
            let e = t.env.tick(sr);
            let x = self.noise.white() * e;
            let y = t.filt.tick(x, t.hz * speed, 0.25, sr).band * t.amp;
            let (gl, gr) = pan(t.pan);
            l += y * gl;
            r += y * gr;
        }
        for g in &mut self.glass {
            if !g.env.sounding() {
                continue;
            }
            let e = g.env.tick(sr);
            let hz = g.hz * speed;
            // a glass's partials, a hair apart so they beat, and the bow's friction as a slight roughness
            let ratios = [1.0, 1.0035, 2.32];
            let mut y = 0.0;
            for (k, ph) in g.ph.iter_mut().enumerate() {
                *ph = settled((*ph + hz * ratios[k] / sr).fract());
                y += sine(*ph) * [0.6, 0.4, 0.18][k];
            }
            let rough = 1.0 + 0.08 * self.noise.white();
            let y = y * e * g.amp * rough;
            let (gl, gr) = pan(g.pan);
            l += y * gl;
            r += y * gr;
        }
        for w in &mut self.wood {
            if !w.on {
                continue;
            }
            let hz = w.hz * speed;
            let ratios = [1.0, 3.93, 9.2];
            let taus = [0.28, 0.06, 0.02];
            let mut y = 0.0;
            for k in 0..3 {
                w.ph[k] = settled((w.ph[k] + hz * ratios[k] / sr).fract());
                y += sine(w.ph[k]) * fall(w.t, taus[k]) * [1.0, 0.45, 0.2][k];
            }
            w.t += 1.0 / sr;
            if w.t > 2.0 {
                w.on = false;
            }
            let y = y * w.amp * (1.0 - (-w.t * 3000.0).exp());
            let (gl, gr) = pan(w.pan);
            l += y * gl;
            r += y * gr;
        }
        // the tape: its hiss and its soft top
        let hiss = self.hiss.low(self.noise.white(), 7000.0, sr) * 0.006;
        (soft(l * 2.8) * 0.9 + hiss, soft(r * 2.8) * 0.9 + hiss)
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.sr = rate as f32;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.sr = rate as f32;
        }
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            if self.poll == 0 {
                self.listen();
                self.poll = 64;
            }
            self.poll -= 1;
            let (l, r) = self.sample();
            put(
                frame,
                settled(l).clamp(-1.0, 1.0),
                settled(r).clamp(-1.0, 1.0),
            );
        }
    }
}
