//! The sound, as a Spanish cartoon of 1945 carried it on its optical track (a narrow band, its hiss):
//! Garbancito de la Mancha's score, by the zarzuela composer Jacinto Guerrero, was wrapped round Spanish
//! folk tunes. Here a guitar plays the harvest. Every olive that lands on the net plucks a string, the
//! black ones low and the green ones high, on the chords of the Andalusian cadence (A minor, G, F, E) going
//! round at a slow walk, so a tree shaken hard plays a run and a gentle shake a few notes; olives on bare
//! earth only thud. The crown rustles as hard as it is shaken, the pole clacks on the branches, the olives
//! rattle down the tipped net into the crate, and a player's full crate set down is a strum on E.

use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, put, rest, settled, soft, Ear, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

/// What the harvest tells the sound.
#[derive(Clone, Copy, Debug)]
pub enum Ev {
    /// an olive landing on the net (its ripeness 0 green .. 2 black, where along the row -1..1)
    Land { ripe: u8, x: f32 },
    /// one on the bare ground
    Thud { x: f32 },
    /// the pole on the crown
    Clack { x: f32 },
    /// olives tumbling into the crate
    Crate { n: f32 },
    /// a player's crate set down on the cart
    Strum,
    /// a stroke of chalk on its board, a kilo
    Chalk,
    /// the sprig laid on the fullest crate
    Best,
    /// the next tree reached: the next player's turn
    Turn,
}

const MAX_EVS: usize = 48;

#[derive(Default)]
pub struct Ears {
    /// how hard the crown is shaken (g)
    pub shaking: Ear,
    /// how much is rolling on the net (m/s, summed)
    pub rolling: Ear,
    evs: Mutex<Vec<Ev>>,
}

impl Ears {
    pub fn new() -> Ears {
        Ears {
            evs: Mutex::new(Vec::with_capacity(MAX_EVS)),
            ..Default::default()
        }
    }
    pub fn send(&self, e: Ev) {
        if let Ok(mut v) = self.evs.lock() {
            if v.len() < MAX_EVS {
                v.push(e);
            }
        }
    }
}

/// A plucked string (Karplus and Strong): a delay line a period long, its loop averaged and damped.
struct Gut {
    line: Vec<f32>,
    len: usize,
    at: usize,
    damp: f32,
    pan: f32,
    lp: f32,
}

/// The longest string's delay (the low E at the highest rate a device asks for).
const LINE: usize = 4096;
const STRINGS: usize = 12;
const THUMPS: usize = 16;

#[derive(Default, Clone, Copy)]
struct Thump {
    env: Strike,
    f: Svf,
    hz: f32,
    gain: f32,
    pan: f32,
}

/// A, G, F and E: the notes of each chord a string may take (Hz, low to high).
const CHORDS: [[f32; 5]; 4] = [
    [110.0, 164.81, 220.0, 261.63, 329.63],
    [98.0, 146.83, 196.0, 246.94, 293.66],
    [87.31, 130.81, 174.61, 220.0, 261.63],
    [82.41, 123.47, 164.81, 207.65, 246.94],
];
/// A chord's length (s): the cadence goes round once in about seven seconds.
const BAR: f32 = 1.8;

pub struct Sound {
    ears: Arc<Ears>,
    rate: f32,
    guts: Vec<Gut>,
    next_gut: usize,
    thumps: [Thump; THUMPS],
    next_thump: usize,
    noise: Noise,
    pink: Pink,
    rustle: Svf,
    rumble: OnePole,
    rustle_lvl: f32,
    roll_lvl: f32,
    clack: [Thump; 2],
    rattle: f32,
    rattle_f: Svf,
    track: [Track; 2],
    /// the last string plucked (seconds ago), so a shower of olives is a run, not a chord at once
    since: f32,
    pending: u32,
    pending_hi: u8,
    pending_x: f32,
    /// the strum going on: its clock, the strings struck so far, how many strums are left after it
    strum: Option<(f32, usize, u8)>,
    evs: Vec<Ev>,
    step: usize,
    /// the guitarist's own slow arpeggio under it all: the next note's time and its place in the bar
    arp_at: f32,
    arp: usize,
    /// the bandurria's tremolo calling the next player (its clock), the castanets for the sprig
    trem: Option<f32>,
    cast: Option<(f32, usize)>,
    /// the theatre's sound: the projector's wow (a delay line swayed), the speaker's horn and its low cut,
    /// the dust on the track
    wow: Vec<f32>,
    wow_at: usize,
    wow_ph: f32,
    horn: [Svf; 2],
    low: [OnePole; 2],
    dust: Svf,
    dust_hz: f32,
}

/// The wow's delay line (samples), its sway (Hz) and depth (samples at 48 kHz).
const WOW: usize = 512;
const WOW_HZ: f32 = 0.7;
const WOW_DEPTH: f32 = 22.0;
/// The bandurria's call, E, G sharp, A: each note's length (s), and its tremolo's strokes (s apart).
const CALL: [f32; 3] = [329.63, 415.30, 440.0];
const CALL_NOTE: f32 = 0.3;
const TREMOLO: f32 = 0.05;
/// The castanets' roll for the sprig (s): a carretilla of four, then the strike.
const CASTANETS: [f32; 6] = [0.0, 0.05, 0.1, 0.15, 0.2, 0.36];

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let guts = (0..STRINGS)
            .map(|_| Gut {
                line: vec![0.0; LINE],
                len: 100,
                at: 0,
                damp: 0.996,
                pan: 0.0,
                lp: 0.0,
            })
            .collect();
        Sound {
            ears,
            rate: 48_000.0,
            guts,
            next_gut: 0,
            thumps: [Thump::default(); THUMPS],
            next_thump: 0,
            noise: Noise::new(0x011E),
            pink: Pink::default(),
            rustle: Svf::default(),
            rumble: OnePole::default(),
            rustle_lvl: 0.0,
            roll_lvl: 0.0,
            clack: [Thump::default(); 2],
            rattle: 0.0,
            rattle_f: Svf::default(),
            track: [Track::new(5200.0, 0.005), Track::new(5200.0, 0.005)],
            since: 1.0,
            pending: 0,
            pending_hi: 0,
            pending_x: 0.0,
            strum: None,
            evs: Vec::with_capacity(MAX_EVS),
            step: 0,
            arp_at: 0.0,
            arp: 0,
            trem: None,
            cast: None,
            wow: vec![0.0; WOW],
            wow_at: 0,
            wow_ph: 0.0,
            horn: [Svf::default(); 2],
            low: [OnePole::default(); 2],
            dust: Svf::default(),
            dust_hz: 2000.0,
        }
    }

    fn pluck(&mut self, hz: f32, vel: f32, x: f32) {
        let rate = self.rate;
        let g = &mut self.guts[self.next_gut];
        self.next_gut = (self.next_gut + 1) % STRINGS;
        let len = ((rate / hz.max(40.0)) as usize).clamp(8, LINE - 1);
        g.len = len;
        g.at = 0;
        g.pan = x.clamp(-0.8, 0.8);
        // a nylon string's ring: about two seconds low, less high
        let t60 = 2.4 - (hz / 330.0).min(1.0) * 1.2;
        g.damp = (-6.9 / (t60 * hz)).exp().min(0.9995);
        g.lp = 0.0;
        // plucked by the thumb's flesh: a soft, rounded burst
        let mut lp = 0.0;
        for i in 0..len {
            let w = self.noise.white();
            lp += (w - lp) * 0.5;
            g.line[i] = lp * vel;
        }
        for v in g.line.iter_mut().skip(len) {
            *v = 0.0;
        }
    }

    fn thump(&mut self, hz: f32, gain: f32, x: f32, decay: f32) {
        let t = &mut self.thumps[self.next_thump];
        self.next_thump = (self.next_thump + 1) % THUMPS;
        t.env.start(0.001, decay);
        t.hz = hz;
        t.gain = gain;
        t.pan = x;
    }

    fn take(&mut self) {
        self.evs.clear();
        if let Ok(mut v) = self.ears.evs.try_lock() {
            self.evs.extend(v.drain(..));
        }
        for i in 0..self.evs.len() {
            match self.evs[i] {
                Ev::Land { ripe, x } => {
                    // the cloth takes it softly
                    let hz = 170.0 + 40.0 * ripe as f32 + self.noise.uniform() * 30.0;
                    self.thump(hz, 0.5, x, 0.09);
                    self.pending += 1;
                    self.pending_hi = self.pending_hi.max(2 - ripe.min(2));
                    self.pending_x = x;
                }
                Ev::Thud { x } => {
                    let hz = 85.0 + self.noise.uniform() * 20.0;
                    self.thump(hz, 0.7, x, 0.12);
                }
                Ev::Clack { x } => {
                    for (k, hz) in [(0, 620.0), (1, 1340.0)] {
                        self.clack[k].env.start(0.0005, 0.08 + 0.04 * k as f32);
                        self.clack[k].hz = hz + self.noise.uniform() * 60.0;
                        self.clack[k].gain = 1.0;
                        self.clack[k].pan = x;
                    }
                    self.rustle_lvl = self.rustle_lvl.max(1.2);
                }
                Ev::Crate { n } => self.rattle = (self.rattle + 0.25 * n).min(1.5),
                Ev::Strum => self.strum = Some((0.0, 0, 0)),
                Ev::Chalk => {
                    // chalk on rough pine: a short dry scratch
                    let hz = 3200.0 + self.noise.uniform() * 900.0;
                    self.thump(hz, 0.22, -0.2, 0.035);
                }
                // a rasgueado on E, four strums: the cadence home
                Ev::Best => {
                    self.strum = Some((0.0, 0, 3));
                    self.cast = Some((0.0, 0));
                }
                Ev::Turn => self.trem = Some(0.0),
            }
        }
    }

    /// The olives' notes: one string at a time, a little apart, so a shower is a run.
    fn play_notes(&mut self, dt: f32) {
        self.since += dt;
        if self.pending > 0 && self.since > 0.085 {
            let chord = CHORDS[(self.arp / 6) % 4];
            // black low (the first notes), green high
            let base = self.pending_hi as usize;
            let k = (base + self.step % 3).min(4);
            self.step += 1;
            let x = self.pending_x;
            self.pluck(chord[k], 0.55, x);
            self.pending = self.pending.saturating_sub(1).min(6);
            if self.pending == 0 {
                self.pending_hi = 0;
            }
            self.since = 0.0;
        }
        if let Some((t, n, more)) = self.strum {
            // a strum across six strings on E, down then up
            const E: [f32; 6] = [82.41, 123.47, 164.81, 207.65, 246.94, 329.63];
            if t >= n as f32 * 0.024 {
                if n < 6 {
                    let s = if more % 2 == 1 { 5 - n } else { n };
                    self.pluck(E[s], 0.7, (s as f32 - 2.5) * 0.1);
                    self.strum = Some((t + dt, n + 1, more));
                } else if more > 0 && t >= 0.2 {
                    self.strum = Some((0.0, 0, more - 1));
                } else if more == 0 {
                    self.strum = None;
                } else {
                    self.strum = Some((t + dt, n, more));
                }
            } else {
                self.strum = Some((t + dt, n, more));
            }
        }
        self.call(dt);
        // under it all, the guitarist picks the cadence softly, bass then the chord's notes
        self.arp_at -= dt;
        if self.arp_at <= 0.0 {
            const PICK: [usize; 6] = [0, 2, 3, 4, 3, 2];
            let chord = CHORDS[(self.arp / 6) % 4];
            let k = PICK[self.arp % 6];
            let vel = if k == 0 { 0.2 } else { 0.12 };
            self.pluck(chord[k], vel, -0.3 + 0.12 * k as f32);
            self.arp += 1;
            self.arp_at += BAR / 6.0;
        }
    }

    /// The bandurria's tremolo call and the castanets, as their clocks come round.
    fn call(&mut self, dt: f32) {
        if let Some(t) = self.trem {
            let note = (t / CALL_NOTE) as usize;
            let next = t + dt;
            if note >= CALL.len() + 1 {
                self.trem = None;
            } else {
                // a stroke of the plectrum each time the tremolo comes round; the last note held longer
                let n = note.min(CALL.len() - 1);
                if (next / TREMOLO).floor() > (t / TREMOLO).floor() || t == 0.0 {
                    let vel = if note >= CALL.len() { 0.12 } else { 0.2 };
                    self.pluck(CALL[n] * 2.0, vel, 0.35);
                }
                self.trem = Some(next);
            }
        }
        if let Some((t, k)) = self.cast {
            if k >= CASTANETS.len() {
                self.cast = None;
            } else {
                if t >= CASTANETS[k] {
                    let last = k + 1 == CASTANETS.len();
                    let hz = if last { 2300.0 } else { 2800.0 } + self.noise.uniform() * 300.0;
                    self.thump(hz, if last { 0.9 } else { 0.55 }, 0.4, 0.03);
                    self.cast = Some((t + dt, k + 1));
                } else {
                    self.cast = Some((t + dt, k));
                }
            }
        }
    }

    /// The film's sound in a hall of 1945: the projector's wow, the dust's crackle, a horn speaker's
    /// narrow voice (no deep bass, a forward middle).
    fn theatre(&mut self, l: f32, r: f32, sr: f32) -> (f32, f32) {
        self.wow[self.wow_at] = 0.5 * (l + r);
        let side = 0.5 * (l - r);
        self.wow_ph = (self.wow_ph + WOW_HZ / sr).fract();
        let d = 4.0 + WOW_DEPTH * (sr / 48_000.0) * (1.0 + toy_kit::voice::sine(self.wow_ph));
        let pos = (self.wow_at as f32 - d).rem_euclid(WOW as f32);
        let i = (pos as usize).min(WOW - 1);
        let f = pos - i as f32;
        let m = self.wow[i] * (1.0 - f) + self.wow[(i + 1) % WOW] * f;
        self.wow_at = (self.wow_at + 1) % WOW;
        // a speck of dust on the track now and then: a click, coloured
        let pop = if self.noise.uniform() < 2.5 / sr {
            self.dust_hz = 900.0 + self.noise.uniform() * 2500.0;
            (self.noise.uniform() - 0.5) * 6.0
        } else {
            0.0
        };
        let crackle = settled(self.dust.tick(pop, self.dust_hz, 2.0, sr).band) * 0.25;
        let mut out = [m + side + crackle, m - side + crackle];
        for (k, x) in out.iter_mut().enumerate() {
            let cut = *x - self.low[k].low(*x, 120.0, sr);
            let honk = settled(self.horn[k].tick(cut, 1900.0, 0.9, sr).band);
            *x = cut + honk * 0.45;
        }
        (out[0], out[1])
    }

    fn strings(&mut self) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for g in self.guts.iter_mut() {
            let a = g.line[g.at];
            let nx = (g.at + 1) % g.len;
            let b = g.line[nx];
            let y = rest(0.5 * (a + b) * g.damp);
            g.line[g.at] = y;
            g.at = nx;
            g.lp = rest(g.lp + (a - g.lp) * 0.6);
            let (pl, pr) = pan(g.pan);
            l += g.lp * pl;
            r += g.lp * pr;
        }
        (l, r)
    }

    fn noises(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for t in self.thumps.iter_mut().chain(self.clack.iter_mut()) {
            if !t.env.sounding() {
                continue;
            }
            let e = t.env.tick(sr);
            let n = self.noise.white();
            let y = settled(t.f.tick(n, t.hz, 4.0, sr).band) * e * t.gain;
            let (pl, pr) = pan(t.pan);
            l += y * pl;
            r += y * pr;
        }
        // the crown's leaves, as hard as it is shaken
        let w = self.noise.white();
        let p = self.pink.tick(w);
        let rus = settled(self.rustle.tick(p, 2600.0, 0.7, sr).band) * self.rustle_lvl * 0.5;
        // the olives rolling down the cloth, and clattering into the crate
        let rum = settled(self.rumble.low(w, 260.0, sr)) * self.roll_lvl * 1.4;
        let click = if self.noise.uniform() < self.rattle * 0.004 {
            1.0
        } else {
            0.0
        };
        let rat = settled(self.rattle_f.tick(click, 1900.0, 6.0, sr).band) * 2.0;
        (l + rus * 0.9 + rum + rat * 0.7, r + rus + rum + rat)
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        for g in self.guts.iter_mut() {
            g.line.iter_mut().for_each(|v| *v = 0.0);
            g.len = g.len.clamp(8, LINE - 1);
            g.at = 0;
        }
        self.wow.iter_mut().for_each(|v| *v = 0.0);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 1.0 {
            self.prepare(rate);
        }
        let sr = self.rate;
        self.take();
        let shake = self.ears.shaking.get().clamp(0.0, 4.0);
        let roll = (self.ears.rolling.get() * 0.05).clamp(0.0, 1.0);
        for frame in out.chunks_mut(channels.max(1)) {
            self.play_notes(1.0 / sr);
            self.rustle_lvl = rest(self.rustle_lvl + (shake * 0.4 - self.rustle_lvl) * 0.0005);
            self.roll_lvl = rest(self.roll_lvl + (roll - self.roll_lvl) * 0.001);
            self.rattle = rest(self.rattle * 0.99993);
            let (sl, sr2) = self.strings();
            let (nl, nr) = self.noises(sr);
            let l = self.track[0].tick(sl * 0.9 + nl * 0.5, sr);
            let r = self.track[1].tick(sr2 * 0.9 + nr * 0.5, sr);
            let (l, r) = self.theatre(l, r, sr);
            put(frame, soft(l * 2.4), soft(r * 2.4));
        }
    }
}
