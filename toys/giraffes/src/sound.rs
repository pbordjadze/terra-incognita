//! The sound: a Dar es Salaam dance band of Tingatinga's years (muziki wa dansi, electric guitars and
//! bass, as Radio Tanzania recorded the city's bands on tape), playing the fight. Each bull is a guitar
//! (the band's solo and second guitars, which answer each other): its neck swinging through the air
//! plays a run up or down the scale, a step a note, so the swing is heard as it happens. A blow is the
//! bass and the drum, harder for a harder blow, with the horns stabbing a good one; two heads meeting are
//! the claves. Under it the rhythm guitar keeps a two-chord vamp, busier as the fight is; the count-in is
//! the drummer's sticks, a round won the band's turnaround, the match a horn cadence. All of it through a
//! mono tape's narrow band and hiss, and a valve amplifier's soft edge.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, soft, Noise, OnePole, Strike, Svf};
use toy_kit::Synth;

/// A major (the band's key), two octaves and a bit, Hz from A3.
const SCALE: [f32; 17] = [
    220.0, 246.9, 277.2, 293.7, 329.6, 370.0, 415.3, 440.0, 493.9, 554.4, 587.3, 659.3, 740.0,
    830.6, 880.0, 987.8, 1108.7,
];
/// The vamp's two chords (A and E7), each three notes, Hz.
const CHORDS: [[f32; 3]; 2] = [[220.0, 277.2, 329.6], [246.9, 293.7, 415.3]];
/// The vamp's tempo, beats a second (126 a minute).
const BEAT_HZ: f32 = 2.1;
/// The longest string the guitars need (at the lowest note and the highest rate).
const MOST_LEN: usize = 192_000 / 55;
const EVENTS: usize = 32;

/// What the fight sends the band.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Cue {
    #[default]
    None,
    /// a bull's neck through a step of its run: the bull, the step (- leaning away, + toward)
    Step(usize, i32),
    /// a blow landed, its power (1 good)
    Blow(f32),
    /// two heads met
    Clash(f32),
    /// a beat of the count-in, and go
    Beat,
    Go,
    /// a round won, the match won, and the match's last beat: the winner's medallions one by one
    Point,
    Won,
    Mark(usize),
}

#[derive(Default)]
struct Shared {
    cues: [Cue; EVENTS],
    written: u32,
    /// how loud the vamp plays (0 rests the band)
    band: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            let i = s.written as usize % EVENTS;
            s.cues[i] = c;
            s.written = s.written.wrapping_add(1);
        }
    }
    pub fn set(&self, band: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.band = if band.is_finite() {
                band.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.0.clone()))
    }
}

/// A plucked string (Karplus and Strong's): a delay line of noise, averaged as it goes round.
struct Str {
    buf: Vec<f32>,
    len: usize,
    pos: usize,
    keep: f32,
    gain: f32,
}

impl Str {
    fn new() -> Str {
        Str {
            buf: vec![0.0; MOST_LEN + 2],
            len: 2,
            pos: 0,
            keep: 0.99,
            gain: 0.0,
        }
    }
    /// `bright` 0..1 the pick's edge; `ring` seconds for the note to fall 60 dB.
    fn pluck(&mut self, hz: f32, rate: f32, gain: f32, bright: f32, ring: f32, n: &mut Noise) {
        let len = ((rate / hz.max(40.0)) as usize).clamp(2, self.buf.len());
        self.len = len;
        self.pos = 0;
        let mut lp = 0.0;
        for x in self.buf.iter_mut().take(len) {
            let w = n.white();
            lp += (w - lp) * (0.2 + 0.8 * bright);
            *x = lp;
        }
        // the fall a trip round the string, for a 60 dB fall in `ring` seconds at this pitch
        self.keep = (-6.9 / (ring.max(0.05) * hz.max(40.0))).exp();
        self.gain = gain;
    }
    fn tick(&mut self) -> f32 {
        if self.gain == 0.0 {
            return 0.0;
        }
        let a = self.buf[self.pos];
        let next = (self.pos + 1) % self.len;
        let b = self.buf[next];
        self.buf[self.pos] = rest(self.keep * 0.5 * (a + b));
        self.pos = next;
        a * self.gain
    }
}

struct Band {
    shared: Arc<Mutex<Shared>>,
    heard: u32,
    rate: f32,
    noise: Noise,
    /// the two guitars, four strings each so a run rings over itself; the rhythm guitar's three; the bass
    lead: [[Str; 4]; 2],
    next: [usize; 2],
    rhythm: [Str; 3],
    bass: Str,
    /// the drum: its strike and its pitch's fall; the claves; the sticks; the horns
    drum: Strike,
    drum_ph: f32,
    drum_gain: f32,
    clave: Strike,
    clave_ph: f32,
    sticks: Strike,
    sticks_f: Svf,
    horn: Strike,
    horn_ph: [f32; 3],
    horn_hz: [f32; 3],
    horn_f: OnePole,
    /// the fanfare's notes still to come, and seconds to the next
    fanfare: [f32; 4],
    fanfare_at: usize,
    fanfare_wait: f32,
    /// the vamp's clock (beats) and how loud it is
    beat: f32,
    vamp: f32,
    band: f32,
    /// the tape: its band, its hiss, the amplifier's edge
    hp: OnePole,
    lp: OnePole,
    lp2: OnePole,
}

fn strings<const N: usize>() -> [Str; N] {
    std::array::from_fn(|_| Str::new())
}

impl Band {
    fn new(shared: Arc<Mutex<Shared>>) -> Band {
        Band {
            shared,
            heard: 0,
            rate: 48_000.0,
            noise: Noise::new(0x7A7A_1968),
            lead: [strings(), strings()],
            next: [0, 0],
            rhythm: strings(),
            bass: Str::new(),
            drum: Strike::default(),
            drum_ph: 0.0,
            drum_gain: 0.0,
            clave: Strike::default(),
            clave_ph: 0.0,
            sticks: Strike::default(),
            sticks_f: Svf::default(),
            horn: Strike::default(),
            horn_ph: [0.0; 3],
            horn_hz: [440.0, 554.4, 659.3],
            horn_f: OnePole::default(),
            fanfare: [0.0; 4],
            fanfare_at: 4,
            fanfare_wait: 0.0,
            beat: 0.0,
            vamp: 0.0,
            band: 0.0,
            hp: OnePole::default(),
            lp: OnePole::default(),
            lp2: OnePole::default(),
        }
    }

    fn take(&mut self) {
        let Ok(s) = self.shared.try_lock() else {
            return;
        };
        let (band, written, cues) = (s.band, s.written, s.cues);
        drop(s);
        self.band = band;
        let behind = written.wrapping_sub(self.heard).min(EVENTS as u32);
        let from = written.wrapping_sub(behind);
        for k in 0..behind {
            let c = cues[from.wrapping_add(k) as usize % EVENTS];
            self.play(c);
        }
        self.heard = written;
    }

    fn play(&mut self, c: Cue) {
        let rate = self.rate;
        match c {
            Cue::None => {}
            Cue::Step(who, step) => {
                let who = who.min(1);
                // the solo guitar high, the second a third under it
                let base = if who == 0 { 7 } else { 5 };
                let i = (base + step).clamp(0, SCALE.len() as i32 - 1) as usize;
                let k = self.next[who];
                self.next[who] = (k + 1) % 4;
                let gain = 0.30 - 0.02 * step.unsigned_abs().min(6) as f32;
                self.lead[who][k].pluck(SCALE[i], rate, gain, 0.9, 1.1, &mut self.noise);
            }
            Cue::Blow(p) => {
                let p = p.clamp(0.0, 2.0);
                self.drum.start(0.002, 0.25 + 0.25 * p.min(1.0));
                self.drum_ph = 0.0;
                self.drum_gain = 0.35 + 0.45 * p.min(1.2);
                self.bass.pluck(
                    55.0,
                    rate,
                    0.6 + 0.4 * p.min(1.0),
                    0.35,
                    1.2,
                    &mut self.noise,
                );
                if p >= 1.0 {
                    self.horn_hz = [440.0, 554.4, 659.3];
                    self.horn.start(0.02, 0.45);
                }
            }
            Cue::Clash(p) => {
                self.clave.start(0.0005, 0.09 + 0.05 * p.clamp(0.0, 1.0));
                self.clave_ph = 0.0;
            }
            Cue::Beat => self.sticks.start(0.0005, 0.06),
            Cue::Go => self.strum(0, 0.32, 0.6),
            Cue::Point => {
                self.strum(1, 0.3, 0.5);
                self.fanfare = [329.6, 440.0, 0.0, 0.0];
                self.fanfare_at = 0;
                self.fanfare_wait = 0.24;
            }
            Cue::Won => {
                self.fanfare = [329.6, 415.3, 493.9, 440.0];
                self.fanfare_at = 0;
                self.fanfare_wait = 0.05;
            }
            Cue::Mark(j) => {
                // the band's last chord, a step higher with each medallion, the drum under it
                self.horn_hz = [
                    [440.0, 554.4, 659.3],
                    [493.9, 622.3, 740.0],
                    [554.4, 698.5, 830.6],
                ][j.min(2)];
                self.horn.start(0.02, if j >= 2 { 1.4 } else { 0.5 });
                self.drum.start(0.002, 0.35);
                self.drum_ph = 0.0;
                self.drum_gain = 0.5;
                self.strum(j % 2, 0.3, 0.6);
            }
        }
    }

    /// The rhythm guitar's chord `c`, all three strings.
    fn strum(&mut self, c: usize, gain: f32, ring: f32) {
        let rate = self.rate;
        for (s, hz) in self.rhythm.iter_mut().zip(CHORDS[c % 2]) {
            s.pluck(hz, rate, gain, 0.7, ring, &mut self.noise);
        }
    }

    fn tick(&mut self) -> f32 {
        let sr = self.rate;
        let dt = 1.0 / sr;
        // the vamp: off-beat chops, the chord changing each bar, louder as the fight is busier
        // it swells in slowly and stops within a beat, so the rests between rounds are heard
        let aim = self.band;
        let rate = if aim < self.vamp { 6.0 } else { 0.5 };
        self.vamp += (aim - self.vamp) * rate * dt;
        let before = self.beat;
        self.beat += BEAT_HZ * dt;
        if self.beat >= 8.0 {
            self.beat -= 8.0;
        }
        if (before * 2.0).floor() != (self.beat * 2.0).floor() {
            let half_beat = (self.beat * 2.0).floor() as i32;
            let chord = ((self.beat / 4.0) as usize) % 2;
            if half_beat % 2 == 1 {
                // the off-beat chop, damped short
                self.strum(chord, 0.14 * self.vamp, 0.12);
            } else if half_beat % 4 == 0 {
                let root = if chord == 0 { 55.0 } else { 61.7 };
                self.bass
                    .pluck(root * 2.0, sr, 0.25 * self.vamp, 0.25, 0.5, &mut self.noise);
            }
        }
        // the fanfare's notes, one after another
        if self.fanfare_at < 4 {
            self.fanfare_wait -= dt;
            if self.fanfare_wait <= 0.0 {
                let hz = self.fanfare[self.fanfare_at];
                if hz > 0.0 {
                    self.horn_hz = [hz, hz * 1.26, hz * 1.5];
                    self.horn
                        .start(0.03, if self.fanfare_at == 3 { 1.2 } else { 0.4 });
                }
                self.fanfare_at += 1;
                self.fanfare_wait = 0.22;
            }
        }
        let mut lead = 0.0;
        for g in &mut self.lead {
            for s in g.iter_mut() {
                lead += s.tick();
            }
        }
        let mut rhythm = 0.0;
        for s in &mut self.rhythm {
            rhythm += s.tick();
        }
        let bass = self.bass.tick();
        // the drum: a tumba's pitch falling under the stick
        let mut drum = 0.0;
        if self.drum.sounding() {
            let e = self.drum.tick(sr);
            let age = self.drum.age().min(1.0);
            let hz = 70.0 + 70.0 * (-age * 30.0).exp();
            self.drum_ph = (self.drum_ph + hz * dt).fract();
            drum = (self.drum_ph * std::f32::consts::TAU).sin() * e * self.drum_gain;
            drum += self.noise.white() * e * (-age * 60.0).exp() * 0.3 * self.drum_gain;
        }
        let mut clave = 0.0;
        if self.clave.sounding() {
            let e = self.clave.tick(sr);
            self.clave_ph = (self.clave_ph + 2350.0 * dt).fract();
            clave = (self.clave_ph * std::f32::consts::TAU).sin() * e * 0.45;
        }
        let mut sticks = 0.0;
        if self.sticks.sounding() {
            let e = self.sticks.tick(sr);
            let w = self.noise.white();
            sticks = self.sticks_f.tick(w, 3200.0, 0.3, sr).band * e * 0.9;
        }
        let mut horn = 0.0;
        if self.horn.sounding() {
            let e = self.horn.tick(sr);
            for (ph, hz) in self.horn_ph.iter_mut().zip(self.horn_hz) {
                *ph = (*ph + hz * dt).fract();
                horn += 2.0 * *ph - 1.0;
            }
            horn = self.horn_f.low(horn * e, 700.0 + 2600.0 * e, sr) * 0.16;
        } else {
            self.horn_f.0 = rest(self.horn_f.0 * 0.99);
        }
        // the valve amplifier's soft edge on the guitars
        let guitars = soft(lead * 1.6) * 0.55 + soft(rhythm * 1.4) * 0.45;
        let mix = guitars + bass * 0.8 + drum + clave + sticks + horn;
        // the tape: its narrow band and its hiss
        let hiss = self.noise.white() * 0.004;
        let x = mix + hiss;
        let lowcut = x - self.hp.low(x, 90.0, sr);
        let band = self.lp2.low(self.lp.low(lowcut, 6500.0, sr), 7000.0, sr);
        soft(band * 2.0) * 0.95
    }
}

impl Synth for Band {
    fn prepare(&mut self, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.rate = rate.min(192_000.0) as f32;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.rate = rate.min(192_000.0) as f32;
        }
        self.take();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let s = self.tick();
            let s = if s.is_finite() { s } else { 0.0 };
            for x in frame.iter_mut() {
                *x = s;
            }
        }
    }
}
