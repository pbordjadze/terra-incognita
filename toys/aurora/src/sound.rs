//! The machine behind the wall. Lumia was silent by its maker's wish ("Projected silently", SOURCES.md), so
//! the toy does not set the aurora to music: what is heard is the instrument working in its room, as a
//! visitor might catch it through the wall, every part of it driven by the sky:
//!
//! - the two shafts that turn the reflector strips, their gear whine a little apart because the shafts turn
//!   at slightly different speeds (as Op. 161's two sets of reflectors did), and both faster in a storm;
//! - the synchronous motors' and the lamp's hum on 60-cycle mains (Canada's), the filament's 120-cycle buzz
//!   swelling as the rheostat goes up at an onset;
//! - the actuator's mercury switches (Lumia Suite's), a wet click with a glass ring, at every change of
//!   stage and every tap;
//! - the colour record's ratchet as the storm turns it;
//! - a finger on a strip: the aluminium struck where it is touched (a plate's out-of-tune partials, higher
//!   up the screen, a strip under tension rings higher), its friction squeal and the slow wobble of a bent
//!   sheet (a thunder sheet's "wub") while it is pushed, and a lower ring as it springs back when let go;
//! - a gust: the shafts' motors spun up, a rising whine;
//! - the pulsating patches' cone shutter, a soft tick each time one opens;
//! - and at the height of a storm, faint and irregular, the crackle people have reported hearing under
//!   strong aurora (SOURCES.md: a judgement call, said there).

use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::voice::{pan, put, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

#[derive(Default)]
struct Shared {
    /// the shafts' speed (1 at rest)
    shafts: Ear,
    /// the lamp's rheostat (0..1.5)
    lamp: Ear,
    /// a finger bending a strip (0..1) and where (-1..1)
    strain: Ear,
    strain_pan: Ear,
    /// the reported crackle (0..1)
    crackle: Ear,
    /// counts not yet heard: mercury switches, ratchet turns, gusts, shutters
    clicks: Ear,
    click_pan: Ear,
    ratchets: Ear,
    gusts: Ear,
    shutters: Ear,
    /// a strip struck: how high it rings (0..1), how hard, where
    strikes: Ear,
    strike_pitch: Ear,
    strike_hard: Ear,
    strike_pan: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Shared>);

impl Sound {
    pub fn set(&self, shafts: f32, lamp: f32, crackle: f32) {
        self.0.shafts.set(shafts);
        self.0.lamp.set(lamp);
        self.0.crackle.set(crackle);
    }
    pub fn strain(&self, level: f32, at: f32) {
        self.0.strain.set(level);
        self.0.strain_pan.set(at);
    }
    pub fn click(&self, at: f32) {
        self.0.clicks.add(1.0);
        self.0.click_pan.set(at);
    }
    pub fn ratchet(&self) {
        self.0.ratchets.add(1.0);
    }
    pub fn gust(&self) {
        self.0.gusts.add(1.0);
    }
    pub fn shutter(&self) {
        self.0.shutters.add(1.0);
    }
    /// A finger strikes a strip (`pitch` 0..1, low to high; `hard` 0..1; `at` -1..1).
    pub fn strike(&self, pitch: f32, hard: f32, at: f32) {
        self.0.strike_pitch.set(pitch);
        self.0.strike_hard.set(hard);
        self.0.strike_pan.set(at);
        self.0.strikes.add(1.0);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

struct Voice {
    s: Arc<Shared>,
    noise: Noise,
    pink: Pink,
    room: OnePole,
    phase: [f32; 5],
    shafts: Glide,
    lamp: Glide,
    spin: Glide,
    strain: Glide,
    crackle: Glide,
    switch: Strike,
    glass: Svf,
    plop: Strike,
    plop_phase: f32,
    click_pan: f32,
    ratchet_left: u32,
    ratchet_clock: f32,
    tick: Strike,
    tick_f: Svf,
    shutter: Strike,
    squeal: Svf,
    crack: Strike,
    crack_pan: f32,
    crack_f: Svf,
    plate: Plate,
    plate_pan: f32,
    wub: f32,
}

/// A struck aluminium strip: the partials of a free bar (1, 2.76, 5.40, 8.93), each dying at its own
/// rate, the high ones first, with a little beating where the strip's two edges ring a hair apart.
#[derive(Default)]
struct Plate {
    phase: [f32; 5],
    amp: [f32; 5],
    hz: f32,
}

impl Plate {
    const RATIO: [f32; 5] = [1.0, 1.006, 2.76, 5.40, 8.93];
    const LEVEL: [f32; 5] = [0.5, 0.35, 0.4, 0.25, 0.14];
    const DECAY: [f32; 5] = [1.6, 1.4, 0.7, 0.3, 0.12];

    fn start(&mut self, hz: f32, hard: f32) {
        self.hz = hz;
        for (k, a) in self.amp.iter_mut().enumerate() {
            // a hard strike wakes the high partials more
            *a += Self::LEVEL[k] * hard * (1.0 + hard * k as f32 * 0.3);
            *a = a.min(1.5);
        }
    }

    fn tick(&mut self, sr: f32) -> f32 {
        let mut out = 0.0;
        for k in 0..5 {
            if self.amp[k] < 1e-5 {
                continue;
            }
            self.phase[k] = (self.phase[k] + self.hz * Self::RATIO[k] / sr).fract();
            out += (TAU * self.phase[k]).sin() * self.amp[k];
            self.amp[k] *= (-1.0 / (Self::DECAY[k] * sr)).exp();
        }
        out
    }
}

impl Voice {
    fn new(s: Arc<Shared>) -> Voice {
        Voice {
            s,
            noise: Noise::new(0xA0_0A_1A),
            pink: Pink::default(),
            room: OnePole::default(),
            phase: [0.0; 5],
            shafts: Glide { v: 1.0 },
            lamp: Glide { v: 1.0 },
            spin: Glide::default(),
            strain: Glide::default(),
            crackle: Glide::default(),
            switch: Strike::default(),
            glass: Svf::default(),
            plop: Strike::default(),
            plop_phase: 0.0,
            click_pan: 0.0,
            ratchet_left: 0,
            ratchet_clock: 0.0,
            tick: Strike::default(),
            tick_f: Svf::default(),
            shutter: Strike::default(),
            squeal: Svf::default(),
            crack: Strike::default(),
            crack_pan: 0.0,
            crack_f: Svf::default(),
            plate: Plate::default(),
            plate_pan: 0.0,
            wub: 0.0,
        }
    }

    /// What the simulation asked for since the last block.
    fn take(&mut self) {
        if self.s.clicks.take() > 0.0 {
            self.switch.start(0.0005, 0.09);
            self.plop.start(0.002, 0.05);
            self.click_pan = self.s.click_pan.get().clamp(-1.0, 1.0);
        }
        let r = self.s.ratchets.take();
        if r > 0.0 {
            self.ratchet_left = (self.ratchet_left + 9).min(30);
        }
        if self.s.gusts.take() > 0.0 {
            self.spin.v = 1.0;
        }
        if self.s.shutters.take() > 0.0 {
            self.shutter.start(0.001, 0.035);
        }
        if self.s.strikes.take() > 0.0 {
            let pitch = sanitize(self.s.strike_pitch.get(), 0.5, 0.0, 1.0);
            let hard = sanitize(self.s.strike_hard.get(), 0.5, 0.0, 1.0);
            // two octaves of strip, from a long slack one at 220 to a short taut one at 880
            self.plate.start(220.0 * 4f32.powf(pitch), hard);
            self.plate_pan = sanitize(self.s.strike_pan.get(), 0.0, -1.0, 1.0);
        }
    }

    fn osc(&mut self, i: usize, hz: f32, sr: f32) -> f32 {
        self.phase[i] = (self.phase[i] + hz / sr).fract();
        (TAU * self.phase[i]).sin()
    }

    /// The motors and the lamp on the mains: a hum, two gear whines and the filament's buzz.
    fn machine(&mut self, sr: f32) -> f32 {
        let slow = Glide::rate(0.6, sr);
        let speed = self
            .shafts
            .to(sanitize(self.s.shafts.get(), 1.0, 0.2, 4.0), slow);
        let lamp = self.lamp.to(
            sanitize(self.s.lamp.get(), 1.0, 0.0, 2.0),
            Glide::rate(0.25, sr),
        );
        let spin = self.spin.to(0.0, Glide::rate(1.6, sr));
        // gear teeth: the shaft's speed times its teeth; the second shaft 9% faster
        let whine_hz = 142.0 * speed * (1.0 + 1.4 * spin);
        let w1 = self.osc(0, whine_hz, sr);
        let w2 = self.osc(1, whine_hz * 1.09, sr);
        let hum = self.osc(2, 60.0, sr);
        let buzz_ph = self.osc(3, 120.0, sr);
        // the filament's buzz is rich: a half-wave of the 120-cycle swing, harder as the lamp goes up
        let buzz = (buzz_ph.max(0.0).powf(3.0) - 0.2) * (0.006 + 0.03 * lamp * lamp);
        let whine = (w1 + 0.8 * w2) * (0.012 + 0.03 * (speed - 1.0).max(0.0) + 0.05 * spin);
        hum * 0.02 + whine + buzz
    }

    /// The actuator's mercury switch: a tiny wet plop and a glass tube's ring.
    fn switch(&mut self, sr: f32) -> f32 {
        let e = self.switch.tick(sr);
        let p = self.plop.tick(sr);
        let n = self.noise.white();
        let ring = self.glass.tick(n * e, 2350.0, 0.04, sr).band;
        self.plop_phase = (self.plop_phase + (260.0 + 500.0 * p) / sr).fract();
        ring * 0.5 + (TAU * self.plop_phase).sin() * p * 0.08
    }

    /// The colour record's ratchet: ticks at 14 a second while it turns.
    fn ratchet(&mut self, sr: f32) -> f32 {
        if self.ratchet_left > 0 {
            self.ratchet_clock += 14.0 / sr;
            if self.ratchet_clock >= 1.0 {
                self.ratchet_clock -= 1.0;
                self.ratchet_left -= 1;
                self.tick.start(0.0003, 0.02);
            }
        }
        let e = self.tick.tick(sr);
        let n = self.noise.white();
        self.tick_f.tick(n * e, 3800.0, 0.3, sr).band * 0.25
    }

    /// A finger bending a strip, the shutter, and the sky's reported crackle.
    fn touches(&mut self, sr: f32) -> (f32, f32) {
        let strain = self.strain.to(
            sanitize(self.s.strain.get(), 0.0, 0.0, 1.0),
            Glide::rate(0.06, sr),
        );
        let n = self.noise.white();
        let squeal_hz = 900.0 + 700.0 * strain;
        let squeal = self.squeal.tick(n, squeal_hz, 0.06, sr).band * strain * 0.05;
        // the bent sheet's wobble: a low tone swung in pitch at a few cycles a second, faster as it is
        // pushed harder, as a thunder sheet does when it is flexed
        self.wub = (self.wub + (3.0 + 6.0 * strain) / sr).fract();
        let swing = (TAU * self.wub).sin();
        let wub_hz = (70.0 + 50.0 * strain) * (1.0 + 0.18 * swing);
        let wub = self.osc(4, wub_hz, sr) * strain * (0.5 + 0.5 * swing.abs()) * 0.09;
        let sh = self.shutter.tick(sr) * self.noise.white() * 0.08;
        let crackle = self.crackle.to(
            sanitize(self.s.crackle.get(), 0.0, 0.0, 1.0),
            Glide::rate(0.5, sr),
        );
        // a crack now and then: on average 6 a second at the storm's height, irregular
        if !self.crack.sounding() && self.noise.uniform() < crackle * 6.0 / sr {
            self.crack
                .start(0.0002, 0.006 + 0.01 * self.noise.uniform());
            self.crack_pan = self.noise.white();
        }
        let c = self.crack.tick(sr);
        let crack = self
            .crack_f
            .tick(self.noise.white() * c, 2600.0, 0.8, sr)
            .high
            * 0.06;
        (squeal + sh + wub, crack)
    }
}

/// A number from the simulation made safe: `fallback` if it isn't one, held within `lo..hi`.
fn sanitize(x: f32, fallback: f32, lo: f32, hi: f32) -> f32 {
    if x.is_finite() {
        x.clamp(lo, hi)
    } else {
        fallback
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).max(8000.0);
        let channels = channels.max(1);
        self.take();
        let sp = self.s.strain_pan.get();
        let strain_pan = if sp.is_finite() { sp } else { 0.0 };
        for frame in out.chunks_mut(channels) {
            let w = self.noise.white();
            let room = self.room.low(self.pink.tick(w), 420.0, sr) * 0.05;
            let machine = self.machine(sr);
            let sw = self.switch(sr);
            let rt = self.ratchet(sr);
            let (touch, crack) = self.touches(sr);
            let (cl, cr) = pan(self.click_pan);
            let (tl, tr) = pan(strain_pan);
            let (kl, kr) = pan(self.crack_pan);
            let plate = self.plate.tick(sr) * 0.05;
            let (pl, pr) = pan(self.plate_pan);
            let mid = room + machine + rt;
            let l = soft(mid + sw * cl + touch * tl + crack * kl + plate * pl);
            let r = soft(mid + sw * cr + touch * tr + crack * kr + plate * pr);
            put(frame, l, r);
        }
    }
}
