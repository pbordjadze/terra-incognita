//! The sound, in the manner of Arthur Cantrill's soundtracks for the three-colour films: environmental sound
//! recorded on site, close-miked small sounds and bowed glass laid over it on tape, made to fit the
//! pictures. All of it is made here, live from the beach (nothing recorded, nothing borrowed):
//! - the mud: the crackle of snapping shrimp in the wet mud and pools (more as the water comes back), a dry
//!   wind, and the tide's wash at the end;
//! - each seat's claw going up: a glass touched with the bow, the seat's own note of one pentatonic scale,
//!   from its own side, so every player hears their crab answer at once (a claw waved too soon after its last
//!   only ticks); the beach's own crabs a soft low murmur of glass and small ticks;
//! - a seat's crab waving too soon (the female turning away): a dull thud in the mud, from its side;
//! - a wave a female answers: the seat's glass bowed long and full, its fifth over it, so a burst led well
//!   rings out in the leader's note;
//! - a female going down a burrow: a wooden bar struck, the seat's note an octave down, the visit's tally;
//! - the seat ahead: its note an octave down, bowed on quietly under everything, passing to whoever leads;
//! - the round won: the winner's notes climbing, a bar and a glass for each visit as they gather round him;
//!   the pair sealed in: the bar and three glasses together;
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
    /// The round won: by which seat, and with how many visits (added once).
    pub won_seat: Ear,
    pub won: Ear,
    /// Waves no one heeded (fidgets), by seat.
    pub fidgets: [Ear; SEATS],
    /// Waves out of step that turned a female away, by seat.
    pub early: [Ear; SEATS],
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

/// A dull thud in the mud: a low knock falling in pitch, and the mud's own short scuff under it.
#[derive(Clone, Copy, Default)]
struct Thud {
    t: f32,
    pan: f32,
    ph: f32,
    on: bool,
}

/// The bowed drone of the seat ahead.
#[derive(Clone, Copy, Default)]
struct Drone {
    hz: f32,
    amp: f32,
    goal: f32,
    pan: f32,
    ph: [f32; 2],
}

/// The winner's climb: notes left to play, the next's time and step, the seat's note and side.
#[derive(Clone, Copy, Default)]
struct Climb {
    left: u32,
    wait: f32,
    step: usize,
    hz: f32,
    pan: f32,
}

/// The pentatonic steps above a note, for the climb.
const CLIMB: [f32; 10] = [1.0, 1.125, 1.25, 1.5, 1.667, 2.0, 2.25, 2.5, 3.0, 3.333];

pub struct Sound {
    ears: Arc<Ears>,
    drone: Drone,
    climb: Climb,
    sr: f32,
    noise: Noise,
    pink: Pink,
    ticks: [Tick; 16],
    glass: [Glass; 16],
    wood: [Wood; 6],
    thud: [Thud; SEATS],
    scuff: OnePole,
    next_tick: usize,
    next_glass: usize,
    next_wood: usize,
    shrimp: [Svf; 2],
    shrimp_env: [f32; 2],
    wind: OnePole,
    wind_lo: OnePole,
    wash: Svf,
    hiss: OnePole,
    /// The bow's friction: noise kept low (under 200 Hz), so it roughens a note without a hiss over it.
    bow: OnePole,
    rough: f32,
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
            drone: Drone::default(),
            climb: Climb::default(),
            sr: 48_000.0,
            noise: Noise::new(0xF1DD_1E55),
            pink: Pink::default(),
            ticks: [Tick::default(); 16],
            glass: [Glass::default(); 16],
            wood: [Wood::default(); 6],
            thud: [Thud::default(); SEATS],
            scuff: OnePole::default(),
            next_tick: 0,
            next_glass: 0,
            next_wood: 0,
            shrimp: [Svf::default(); 2],
            shrimp_env: [0.0; 2],
            wind: OnePole::default(),
            wind_lo: OnePole::default(),
            wash: Svf::default(),
            hiss: OnePole::default(),
            bow: OnePole::default(),
            rough: 0.0,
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
            let fidgets = e.fidgets[s].take().min(4.0) as usize;
            let lead = e.leads[s].take() > 0.0;
            for _ in 0..n.saturating_sub(fidgets) {
                // the seat's glass touched with the bow: its answer to the tap
                if !lead {
                    self.glass(GLASS[s], p, 0.2, 0.7);
                }
                let j = self.noise.uniform();
                self.tick(GLASS[s] * 4.0 * (1.0 + 0.02 * j), p, 0.12);
            }
            for _ in 0..fidgets {
                let j = self.noise.uniform();
                self.tick(GLASS[s] * 4.0 * (1.0 + 0.02 * j), p, 0.1);
            }
            if lead {
                self.glass(GLASS[s], p, 0.34, 2.8);
                self.glass(GLASS[s] * 1.5, p, 0.12, 2.2);
            }
            if e.visits[s].take() > 0.0 {
                self.wood(GLASS[s] * 0.5, p, 0.6);
            }
            if e.early[s].take() > 0.0 {
                self.thud[s] = Thud {
                    t: 0.0,
                    pan: p,
                    ph: 0.0,
                    on: true,
                };
            }
        }
        self.listen_beach(&e);
        self.listen_end(&e);
        self.tide = settled(e.tide.get()).clamp(0.0, 1.0);
    }

    /// The beach's own crabs.
    fn listen_beach(&mut self, e: &Ears) {
        let n = e.beach_waves.take().min(8.0) as usize;
        for _ in 0..n {
            let j = self.noise.uniform();
            let p = self.noise.white() * 0.8;
            self.tick(1200.0 + 700.0 * j, p, 0.03);
        }
        if n > 0 {
            let j = (self.noise.uniform() * 3.0) as usize;
            let p = self.noise.white() * 0.6;
            self.glass(BEACH_GLASS[j.min(2)] * 0.5, p, 0.05, 1.0);
        }
        let n = e.beach_leads.take().min(2.0) as usize;
        for _ in 0..n {
            let j = (self.noise.uniform() * 3.0) as usize;
            let p = self.noise.white() * 0.7;
            self.glass(BEACH_GLASS[j.min(2)], p, 0.1, 1.8);
        }
        if e.beach_visits.take() > 0.0 {
            let p = self.noise.white() * 0.6;
            self.wood(196.0, p, 0.22);
        }
    }

    /// The pair sealed in, the round won, the seat ahead.
    fn listen_end(&mut self, e: &Ears) {
        if e.sealed.take() > 0.0 {
            let s = e.sealed_seat.get();
            let (hz, p) = if s >= 0.0 && (s as usize) < SEATS {
                (GLASS[s as usize], e.pans[s as usize].get())
            } else {
                (BEACH_GLASS[0], 0.0)
            };
            self.wood(hz * 0.5, p, 0.6);
            self.glass(hz, p, 0.24, 4.0);
            self.glass(hz * 1.5, p, 0.14, 4.0);
            self.glass(hz * 2.0, p, 0.1, 4.0);
        }
        let won = e.won.take();
        let ws = e.won_seat.get();
        if won > 0.0 && ws >= 0.0 && (ws as usize) < SEATS {
            let s = ws as usize;
            self.climb = Climb {
                left: (won as u32).clamp(3, 10),
                wait: 1.8,
                step: 0,
                hz: GLASS[s],
                pan: e.pans[s].get(),
            };
        }
        let lead = e.leader.get();
        match lead {
            l if l >= 0.0 && (l as usize) < SEATS => {
                let s = l as usize;
                self.drone.goal = 0.05;
                if (self.drone.hz - GLASS[s] * 0.5).abs() > 1.0 {
                    // the bow lifts off one glass and onto the next
                    self.drone.goal = 0.0;
                    if self.drone.amp < 0.004 {
                        self.drone.hz = GLASS[s] * 0.5;
                        self.drone.pan = e.pans[s].get();
                    }
                }
            }
            _ => self.drone.goal = 0.0,
        }
    }

    /// The winner's climb, a note at a time (called every 64 samples).
    fn climbing(&mut self, dt: f32) {
        if self.climb.left == 0 {
            return;
        }
        self.climb.wait -= dt;
        if self.climb.wait > 0.0 {
            return;
        }
        let c = self.climb;
        let hz = c.hz * CLIMB[c.step.min(CLIMB.len() - 1)];
        self.glass(hz, c.pan, 0.26, 2.4);
        self.wood(hz * 0.5, c.pan, 0.35);
        self.climb.step += 1;
        self.climb.left -= 1;
        self.climb.wait = 0.24;
    }

    /// The seat ahead's note, bowed on under everything.
    fn drone(&mut self, speed: f32) -> (f32, f32) {
        let d = &mut self.drone;
        d.amp += (d.goal - d.amp) * (3.0 / self.sr);
        d.amp = rest(d.amp);
        if d.amp < 1e-5 {
            return (0.0, 0.0);
        }
        let mut y = 0.0;
        for (k, ph) in d.ph.iter_mut().enumerate() {
            let r = [1.0, 2.003][k];
            *ph = settled((*ph + d.hz * r * speed / self.sr).fract());
            y += sine(*ph) * [0.7, 0.3][k];
        }
        let y = y * d.amp * (1.0 + 0.1 * self.rough);
        let (gl, gr) = pan(d.pan);
        (y * gl, y * gr)
    }

    fn sample(&mut self) -> (f32, f32) {
        let sr = self.sr;
        // the tape's wow and flutter, on every pitch
        self.wow = (self.wow + 0.55 / sr).fract();
        self.flutter = (self.flutter + 8.7 / sr).fract();
        let speed = 1.0 + 0.0028 * sine(self.wow) + 0.0007 * sine(self.flutter);
        self.rough = self.bow.low(self.noise.white(), 180.0, sr) * 5.0;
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
                l += y * 0.04;
                r += y * 0.015;
            } else {
                r += y * 0.04;
                l += y * 0.015;
            }
        }
        // the wind, slow gusts
        self.gust = (self.gust + 0.07 / sr).fract();
        let w = self.pink.tick(self.noise.white());
        let gust = 0.5 + 0.5 * sine(self.gust);
        let wind = self.wind.low(w, 300.0 + 500.0 * gust, sr) - self.wind_lo.low(w, 60.0, sr) * 0.5;
        l += wind * (0.035 + 0.035 * gust);
        r += wind * (0.035 + 0.03 * (1.0 - gust));
        let (dl, dr) = self.drone(speed);
        l += dl;
        r += dr;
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
            let rough = 1.0 + 0.08 * self.rough;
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
        let (tl, tr) = self.thuds();
        l += tl;
        r += tr;
        // the tape: its hiss and its soft top
        let hiss = self.hiss.low(self.noise.white(), 3000.0, sr) * 0.0012;
        (soft(l * 2.8) * 0.9 + hiss, soft(r * 2.8) * 0.9 + hiss)
    }
}

impl Sound {
    /// The thuds of crabs waved too soon.
    fn thuds(&mut self) -> (f32, f32) {
        let sr = self.sr;
        let (mut l, mut r) = (0.0, 0.0);
        let mut scuff = 0.0;
        for th in &mut self.thud {
            if !th.on {
                continue;
            }
            // from a knock at 130 Hz down to 55 in a few hundredths of a second, gone in a quarter
            let hz = 55.0 + 75.0 * fall(th.t, 0.03);
            th.ph = settled((th.ph + hz / sr).fract());
            let body = sine(th.ph) * fall(th.t, 0.08) * (1.0 - fall(th.t, 0.002));
            scuff += fall(th.t, 0.015);
            th.t += 1.0 / sr;
            if th.t > 0.6 {
                th.on = false;
            }
            let y = body * 0.55;
            let (gl, gr) = pan(th.pan);
            l += y * gl;
            r += y * gr;
        }
        let mud = self.scuff.low(self.noise.white() * scuff, 260.0, sr) * 0.6;
        (rest(l + mud), rest(r + mud))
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
                self.climbing(64.0 / self.sr);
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
