//! The sound: the flight itself, with the Montagne Noire's bagpipe. No recording of an Épinal sheet's day exists (prints
//! were sold silent, sung by the pedlars who carried them), so this is the place's own noise, as a lock
//! keeper of the 1800s heard it, and the pipes of the hills its water comes from:
//!
//! - a tap winds a gate's paddle gear: the pawl clicking over the rack's teeth, then, when the levels
//!   meet, the paddle let fall with a clatter and a thud;
//! - the water through the paddles roars, higher and harder the greater the head behind it, a hiss
//!   where it shoots out over the lower water; water run over a chamber's walls is a falling rush;
//! - a gate's leaves creak as they swing (stick and slip in the oak);
//! - the plane trees are full of cicadas in the heat of the day, quiet at dusk, a scops owl after;
//! - the bodega, the goatskin bagpipe of the Montagne Noire, where the canal's water comes from: a piper
//!   plays while boats are hauled, a note of the chanter for each step a boat climbs (up the scale) or
//!   comes down (down it), a dance tune of our own when the day's boats are all through; when the pound
//!   sits in its mud the bag is let go and the pipe falls away, and a heron croaks.
//!
//! Everything the audio thread needs is made before it plays: a fixed ring of events and fixed voices,
//! nothing taken from the heap while it runs.

use crate::boats::Boats;
use crate::flight::{Event, Flight, GATES, STEP};
use crate::go::{End, Game, Phase};
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;
use toy_kit::voice::{pan, put, rest, settled, soft, Ear, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

const RING: usize = 64;

/// What the simulation tells the sound, lock-free.
struct Shared {
    /// each gate's flow and head
    flow: [Ear; GATES],
    head: [Ear; GATES],
    /// the water over the walls, the cicadas' heat, the night
    spill: Ear,
    heat: Ear,
    night: Ear,
    /// a boat being hauled (the wheel turns)
    hauled: Ear,
    ring: [AtomicU32; RING],
    written: AtomicUsize,
}

impl Default for Shared {
    fn default() -> Self {
        Shared {
            flow: Default::default(),
            head: Default::default(),
            spill: Ear::default(),
            heat: Ear::default(),
            night: Ear::default(),
            hauled: Ear::default(),
            ring: std::array::from_fn(|_| AtomicU32::new(0)),
            written: AtomicUsize::new(0),
        }
    }
}

/// One event: what (low byte) and a number (the rest).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cue {
    WindUp(u32),
    Drop(u32),
    Creak(u32),
    Note(i32),
    Won,
    Mud,
    Dusk,
    Splash,
    /// a finger where no gate is: a drop into the water
    Plip,
}

impl Cue {
    fn code(self) -> u32 {
        match self {
            Cue::WindUp(g) => 1 | (g << 8),
            Cue::Drop(g) => 2 | (g << 8),
            Cue::Creak(g) => 3 | (g << 8),
            Cue::Note(n) => 4 | (((n + 64) as u32) << 8),
            Cue::Won => 5,
            Cue::Mud => 6,
            Cue::Dusk => 7,
            Cue::Splash => 8,
            Cue::Plip => 9,
        }
    }
    fn of(c: u32) -> Option<Cue> {
        let v = c >> 8;
        Some(match c & 0xff {
            1 => Cue::WindUp(v),
            2 => Cue::Drop(v),
            3 => Cue::Creak(v),
            4 => Cue::Note(v as i32 - 64),
            5 => Cue::Won,
            6 => Cue::Mud,
            7 => Cue::Dusk,
            8 => Cue::Splash,
            9 => Cue::Plip,
            _ => return None,
        })
    }
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Shared>,
    /// the phase last heard, to catch an end once
    ended: Arc<AtomicU32>,
}

impl Sound {
    fn cue(&self, c: Cue) {
        let s = &self.shared;
        let w = s.written.load(Ordering::Relaxed);
        s.ring[w % RING].store(c.code(), Ordering::Relaxed);
        s.written.store(w + 1, Ordering::Release);
    }

    /// A finger that met no gate: answered at once with a drop into the water.
    pub fn plip(&self) {
        self.cue(Cue::Plip);
    }

    /// The frame's news, from the simulation.
    pub fn hear(&self, f: &Flight, boats: &Boats, game: &Game, _since_touch: f64) {
        let s = &self.shared;
        for (g, gate) in f.gates.iter().enumerate() {
            s.flow[g].set(gate.q.abs() as f32);
            s.head[g].set(f.head(g).abs() as f32);
        }
        s.spill.set(f.spill.iter().sum::<f64>() as f32);
        let sun = game.sun();
        let heat = (std::f64::consts::PI * sun.clamp(0.0, 1.0)).sin().max(0.0);
        s.heat
            .set((heat * (1.0 - game.night()) * if game.dry { 1.3 } else { 1.0 }) as f32);
        s.night.set(game.night() as f32);
        let hauled = boats
            .live()
            .filter(|b| matches!(b.state, crate::boats::State::Moving { .. }))
            .count();
        s.hauled.set(hauled as f32);
        for e in &f.events {
            match *e {
                Event::Paddles { gate, up: true } => self.cue(Cue::WindUp(gate as u32)),
                Event::Paddles { gate, up: false } => self.cue(Cue::Drop(gate as u32)),
                Event::Leaves { gate, .. } => self.cue(Cue::Creak(gate as u32)),
                Event::Stepped { dir, region } => {
                    // the melody string: up the scale as a boat climbs, down as one comes down
                    let n = if dir > 0 {
                        region as i32
                    } else {
                        9 - region as i32
                    };
                    self.cue(Cue::Note(n * dir as i32));
                }
                Event::Spilled { .. } => self.cue(Cue::Splash),
                Event::Away { .. } => {}
            }
        }
        let code = match game.phase {
            Phase::Ending { end: End::Won, .. } => 1,
            Phase::Ending { end: End::Mud, .. } => 2,
            Phase::Ending { end: End::Dusk, .. } => 3,
            _ => 0,
        };
        let was = self.ended.swap(code, Ordering::Relaxed);
        if code != was {
            match code {
                1 => self.cue(Cue::Won),
                2 => self.cue(Cue::Mud),
                3 => self.cue(Cue::Dusk),
                _ => {}
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone()))
    }
}

/// The paddle gear: clicks of the pawl over the rack, then (dropping) a clatter and a thud.
#[derive(Clone, Copy, Default)]
struct Gear {
    left: u32,
    next: f32,
    gap: f32,
    click: f32,
    thud: f32,
    thud_phase: f32,
    pitch: f32,
    pan: f32,
    bp: Svf,
}

/// A gate's leaves creaking: a stick-slip train through two wooden resonances.
#[derive(Clone, Copy, Default)]
struct Creak {
    t: f32,
    next: f32,
    pulse: f32,
    lo: Svf,
    hi: Svf,
    pitch: f32,
}

/// The bodega, the Montagne Noire's goatskin bagpipe: its drone and its chanter, and the bag's pressure
/// (`wheel`, kept from the first draft's name), filled while the piper plays.
#[derive(Clone, Copy, Default)]
struct Gurdy {
    wheel: f32,
    ph: [f32; 2],
    melody_hz: f32,
    melody_amp: f32,
    melody_to: f32,
    hold: f32,
    body: [Svf; 2],
    /// a new note's grace
    chien: f32,
    tune: [i8; 16],
    tune_at: usize,
    tune_len: usize,
    tune_t: f32,
    sag: f32,
}

/// The chanter's degrees, semitones over the drone's G (a mixolydian scale of our own: the bodega's
/// tuning isn't in the sources fetched).
const SCALE: [f32; 15] = [
    -12.0, -10.0, -8.0, -7.0, -5.0, -3.0, -2.0, 0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 10.0, 12.0,
];
const DRONE: f32 = 98.0;
/// A dance tune of our own (scale degrees from the drone's G), for a day's boats all through.
const BOURREE: [i8; 16] = [7, 9, 10, 9, 7, 9, 11, 10, 9, 7, 6, 7, 9, 7, 6, 7];

struct Voice {
    shared: Arc<Shared>,
    read: usize,
    noise: Noise,
    pink: Pink,
    roar: [Svf; GATES],
    roar_amp: [f32; GATES],
    hiss: Svf,
    fall: OnePole,
    fall_amp: f32,
    gears: [Gear; 4],
    gear_next: usize,
    creaks: [Creak; 3],
    creak_next: usize,
    gurdy: Gurdy,
    cicada: [Svf; 3],
    cicada_ph: [f32; 3],
    heat: f32,
    owl_t: f32,
    owl: f32,
    heron_t: f32,
    splash: f32,
    /// the drop: seconds since it fell (past 0.3, silent), and its phase
    plip_t: f32,
    plip_ph: f32,
    rate: f32,
}

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        let read = shared.written.load(Ordering::Acquire);
        Voice {
            shared,
            read,
            noise: Noise::new(0x10C5),
            pink: Pink::default(),
            roar: [Svf::default(); GATES],
            roar_amp: [0.0; GATES],
            hiss: Svf::default(),
            fall: OnePole::default(),
            fall_amp: 0.0,
            gears: [Gear::default(); 4],
            gear_next: 0,
            creaks: [Creak::default(); 3],
            creak_next: 0,
            gurdy: Gurdy {
                tune: [0; 16],
                ..Default::default()
            },
            cicada: [Svf::default(); 3],
            cicada_ph: [0.0, 0.31, 0.67],
            heat: 0.0,
            owl_t: 10.0,
            owl: 0.0,
            heron_t: 10.0,
            splash: 0.0,
            plip_t: 1.0,
            plip_ph: 0.0,
            rate: 48_000.0,
        }
    }

    fn take(&mut self) {
        let w = self.shared.written.load(Ordering::Acquire);
        if w.wrapping_sub(self.read) > RING {
            self.read = w - RING;
        }
        while self.read != w {
            let c = self.shared.ring[self.read % RING].load(Ordering::Relaxed);
            self.read = self.read.wrapping_add(1);
            if let Some(c) = Cue::of(c) {
                self.start(c);
            }
        }
    }

    fn start(&mut self, c: Cue) {
        match c {
            Cue::WindUp(g) | Cue::Drop(g) => {
                let up = matches!(c, Cue::WindUp(_));
                let i = self.gear_next;
                self.gear_next = (i + 1) % self.gears.len();
                let gear = &mut self.gears[i];
                *gear = Gear {
                    left: if up { 7 } else { 9 },
                    next: 0.0,
                    gap: if up { 0.085 } else { 0.022 },
                    pitch: 2300.0 + 130.0 * g as f32,
                    pan: if g % 2 == 0 { -0.25 } else { 0.25 },
                    thud: if up { 0.0 } else { -1.0 },
                    ..Default::default()
                };
            }
            Cue::Creak(g) => {
                let i = self.creak_next;
                self.creak_next = (i + 1) % self.creaks.len();
                let k = &mut self.creaks[i];
                *k = Creak {
                    t: 0.0,
                    pitch: 0.85 + 0.04 * (g % 4) as f32,
                    ..Default::default()
                };
            }
            Cue::Note(n) => {
                let i = (n.unsigned_abs() as usize).min(8);
                let deg = if n >= 0 { 7 + i - 1 } else { 7 + 8 - i };
                let g = &mut self.gurdy;
                g.melody_hz = DRONE * 2.0 * 2f32.powf(SCALE[deg.min(14)] / 12.0);
                g.melody_to = 1.0;
                g.hold = 0.9;
                g.chien = 1.0;
            }
            Cue::Won => {
                let g = &mut self.gurdy;
                g.tune = BOURREE;
                g.tune_len = BOURREE.len();
                g.tune_at = 0;
                g.tune_t = 0.0;
                g.sag = 0.0;
            }
            Cue::Mud => {
                self.gurdy.sag = 1.0;
                self.gurdy.tune_len = 0;
                self.heron_t = 0.0;
            }
            Cue::Dusk => {
                self.gurdy.tune_len = 0;
                self.owl_t = 1.5;
            }
            Cue::Splash => self.splash = 1.0,
            Cue::Plip => {
                self.plip_t = 0.0;
                self.plip_ph = 0.0;
            }
        }
    }

    fn water(&mut self, sr: f32) -> (f32, f32) {
        let w = self.noise.white();
        let p = self.pink.tick(w);
        let s = &self.shared;
        let mut roar = 0.0;
        let mut jets = 0.0;
        for g in 0..GATES {
            let q = s.flow[g].get().min(3.0);
            let head = s.head[g].get().min(2.0 * STEP as f32);
            let to = (q.sqrt() * 0.32).min(0.6);
            self.roar_amp[g] = rest(self.roar_amp[g] + (to - self.roar_amp[g]) * 0.0015);
            if self.roar_amp[g] > 1e-4 {
                // the deeper the water behind the paddle, the higher and harder it rushes
                let hz = 180.0 + 520.0 * (head / (2.0 * STEP as f32)).sqrt();
                roar += self.roar[g].tick(p, hz, 0.9, sr).band * self.roar_amp[g];
                jets += self.roar_amp[g] * head.min(3.0) / 3.0;
            }
        }
        let hiss = self.hiss.tick(w, 3600.0, 1.2, sr).band * jets.min(1.0) * 0.18;
        let spill = s.spill.get().min(3.0);
        self.fall_amp = rest(self.fall_amp + ((spill * 0.3).min(0.25) - self.fall_amp) * 0.0008);
        self.splash = rest(self.splash * (1.0 - 2.0 / sr));
        let fall = self.fall.low(p, 1400.0, sr) * (self.fall_amp + self.splash * 0.2) * 1.2;
        let l = roar * 0.9 + hiss + fall;
        let r = roar * 0.9 - hiss * 0.6 + fall * 0.9;
        (l, r)
    }

    fn gear(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for k in 0..self.gears.len() {
            let w = self.noise.white();
            let gear = &mut self.gears[k];
            if gear.left > 0 {
                gear.next -= 1.0 / sr;
                if gear.next <= 0.0 {
                    gear.left -= 1;
                    gear.click = 1.0;
                    // the keeper's crank isn't even: each tooth a little early or late
                    gear.next = gear.gap * (0.8 + 0.4 * (0.5 + 0.5 * w));
                    if gear.left == 0 && gear.thud < 0.0 {
                        gear.thud = 1.0;
                    }
                }
            }
            if gear.click > 1e-4 || gear.thud > 1e-4 {
                let c = gear.bp.tick(w * gear.click, gear.pitch, 0.12, sr).band * 1.4;
                gear.click = rest(gear.click * (1.0 - 260.0 / sr));
                gear.thud_phase = (gear.thud_phase + 95.0 / sr).fract();
                let th = (gear.thud_phase * TAU).sin() * gear.thud.max(0.0) * 0.5;
                if gear.thud > 0.0 {
                    gear.thud = rest(gear.thud * (1.0 - 22.0 / sr));
                }
                let (gl, gr) = pan(gear.pan);
                l += (c + th) * gl;
                r += (c + th) * gr;
            }
        }
        (l, r)
    }

    fn creak(&mut self, sr: f32) -> f32 {
        let mut out = 0.0;
        for k in 0..self.creaks.len() {
            let w = self.noise.uniform();
            let c = &mut self.creaks[k];
            if c.t > 1.9 {
                continue;
            }
            c.t += 1.0 / sr;
            let env = (c.t / 0.08).min(1.0) * (1.0 - c.t / 1.9).max(0.0);
            c.next -= 1.0 / sr;
            // slip: a pulse, then it sticks again a while (quicker as the leaf gets going)
            if c.next <= 0.0 {
                c.pulse = 1.0;
                let rate = 28.0 + 50.0 * (c.t * 2.3).sin().abs();
                c.next = (1.0 + 0.5 * w) / rate;
            }
            let x = c.pulse;
            c.pulse = rest(c.pulse * 0.6);
            out += (c.lo.tick(x, 340.0 * c.pitch, 0.08, sr).band * 0.6
                + c.hi.tick(x, 1150.0 * c.pitch, 0.1, sr).band * 0.35)
                * env;
        }
        out * 0.9
    }

    fn gurdy(&mut self, sr: f32) -> (f32, f32) {
        let hauled = self.shared.hauled.get();
        let g = &mut self.gurdy;
        // the tune's next note
        if g.tune_len > 0 {
            g.tune_t -= 1.0 / sr;
            if g.tune_t <= 0.0 {
                if g.tune_at < g.tune_len {
                    let d = g.tune[g.tune_at] as usize;
                    g.melody_hz = DRONE * 2.0 * 2f32.powf(SCALE[d.min(14)] / 12.0);
                    g.melody_to = 1.0;
                    g.chien = 1.0;
                    g.tune_at += 1;
                    g.tune_t = if g.tune_at.is_multiple_of(4) {
                        0.42
                    } else {
                        0.21
                    };
                    g.hold = 0.3;
                } else {
                    g.tune_len = 0;
                    g.melody_to = 0.0;
                }
            }
        }
        g.hold -= 1.0 / sr;
        if g.hold <= 0.0 && g.tune_len == 0 {
            g.melody_to = 0.0;
        }
        // the bag: filled while the piper plays (a boat hauled, a note, the tune), slowly emptied after
        let playing: f32 = if hauled > 0.0 || g.tune_len > 0 || g.hold > 0.0 {
            1.0
        } else {
            0.0
        };
        let fill = if playing > g.wheel { 3.0 } else { 0.8 };
        g.wheel = rest(g.wheel + (playing - g.wheel) * (fill / sr));
        g.melody_amp = rest(g.melody_amp + (g.melody_to - g.melody_amp) * (60.0 / sr));
        g.sag = rest(g.sag * (1.0 - 0.25 / sr));
        if g.wheel < 1e-4 && g.melody_amp < 1e-4 {
            return (0.0, 0.0);
        }
        // a pipe's pitch follows the bag's pressure: flat as it fills, a falling wail as it empties, and
        // the long fall when the piper lets it go over the mud
        let press = g.wheel.min(1.0);
        let bend = (0.94 + 0.06 * press) * (1.0 - 0.28 * (1.0 - g.sag) * f32::from(g.sag > 0.01));
        // a grace note above each new note, as pipes articulate
        let grace = if g.chien > 0.8 { 1.5 } else { 1.0 };
        g.chien = rest(g.chien * (1.0 - 60.0 / sr));
        let hz = [DRONE * bend, g.melody_hz * bend * grace];
        let mut v = [0.0f32; 2];
        for i in 0..2 {
            g.ph[i] = (g.ph[i] + hz[i] / sr).fract();
        }
        // the drone's single reed in its cylindrical bore: odd harmonics, a hollow square
        v[0] = soft(3.0 * (g.ph[0] * TAU).sin());
        // the chanter's double reed: a narrow, bright pulse
        v[1] = if g.ph[1] < 0.28 { 1.0 } else { -0.39 };
        let drone = g.body[0].tick(v[0], 900.0, 1.2, sr).low * 0.5 * press;
        let reed = g.body[1].tick(v[1], 1500.0, 0.9, sr).band * g.melody_amp * press.max(0.3);
        let y = (drone + reed * 0.9) * 0.34;
        (y * 0.95, y)
    }

    fn nature(&mut self, sr: f32) -> f32 {
        let s = &self.shared;
        self.heat = rest(self.heat + (s.heat.get() - self.heat) * (0.6 / sr));
        let night = s.night.get();
        let mut out = 0.0;
        if self.heat > 0.01 {
            for i in 0..3 {
                let w = self.noise.white();
                let rate = [21.0, 26.0, 18.5][i];
                self.cicada_ph[i] = (self.cicada_ph[i] + rate / sr).fract();
                // a song in phrases: on for some seconds, a breath, on again
                let phrase = (0.5 + 0.5 * (self.cicada_ph[i] * 0.0 + (i as f32 * 1.7))).sin();
                let pulse = if self.cicada_ph[i] < 0.42 { 1.0 } else { 0.0 };
                let c = self.cicada[i]
                    .tick(w, [4700.0, 5600.0, 4200.0][i], 0.2, sr)
                    .band;
                out += c * pulse * (0.5 + 0.5 * phrase.abs()) * 0.06 * self.heat;
            }
        }
        // a drop into the water where a finger met no gate: the bubble's ring rising in pitch as it closes
        if self.plip_t < 0.3 {
            self.plip_t += 1.0 / sr;
            let a = self.plip_t;
            let hz = 900.0 + 1600.0 * (a / 0.05).min(1.0);
            self.plip_ph = (self.plip_ph + hz / sr).fract();
            let env = (a / 0.002).min(1.0) * (-a / 0.045).exp();
            out += (self.plip_ph * TAU).sin() * env * 0.35;
        }
        // a scops owl's one note at night
        if night > 0.6 {
            self.owl_t -= 1.0 / sr;
            if self.owl_t <= 0.0 {
                self.owl_t = 2.6;
                self.owl = 1.0;
            }
        }
        if self.owl > 1e-4 {
            let age = 1.0 - self.owl;
            let env = (age * 30.0).min(1.0) * self.owl;
            out += (TAU * 1220.0 * (2.6 - self.owl_t)).sin() * env * 0.09;
            self.owl = rest(self.owl * (1.0 - 5.0 / sr));
        }
        // the heron's croak over the mud
        if self.heron_t < 1.2 {
            self.heron_t += 1.0 / sr;
            let on = (self.heron_t > 0.5 && self.heron_t < 0.72)
                || self.heron_t > 0.95 && self.heron_t < 1.12;
            if on {
                let w = self.noise.white();
                let saw = ((self.heron_t * 310.0).fract() * 2.0 - 1.0) * 0.5 + w * 0.3;
                out += soft(saw * 2.0) * 0.12;
            }
        }
        out
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = if rate.is_finite() && rate > 1000.0 {
            rate as f32
        } else {
            self.rate
        };
        self.take();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (wl, wr) = self.water(sr);
            let (gl, gr) = self.gear(sr);
            let k = self.creak(sr);
            let (hl, hr) = self.gurdy(sr);
            let n = self.nature(sr);
            let l = settled(wl + gl + k + hl + n);
            let r = settled(wr + gr + k * 0.9 + hr + n * 0.8);
            // a ceiling of -2.6 dB: the loudest roar and the bag together are rounded off below it
            put(frame, soft(l * 1.95) * 0.74, soft(r * 1.95) * 0.74);
        }
    }
}
