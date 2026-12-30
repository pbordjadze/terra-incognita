//! The sound, made as Miailhe's films carry theirs: the place's own sounds (her ball was heard from the
//! sounds of real village balls) under a clarinet, Denis Colin's instrument in *Au premier dimanche d'août*
//! (2000). Here the place is the bay: the wind over the flats, the sea's edge hissing in as it fills the
//! channels and spreads (louder the more of it moves), the walkers' footfalls, soft on dry sand and
//! slapping in water, a gulp when the sand takes someone, and the Mount's bell for each walker who reaches
//! it. A finger leading plays the clarinet at once, higher the further out it leads; a friend's lead is
//! heard as a lower clarinet, to the other side. Nothing recorded: all of it made here from the bay.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, rest, settled, sine, soft, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

/// The clarinet's notes: D dorian over two octaves (Hz).
const MODE: [f32; 10] = [
    293.7, 329.6, 349.2, 392.0, 440.0, 493.9, 523.3, 587.3, 659.3, 698.5,
];
/// The Mount's bell: its partials (a church bell's hum, prime, tierce, quint, nominal) and their decays (s).
const BELL: [(f32, f32, f32); 5] = [
    (0.5, 0.35, 5.0),
    (1.0, 0.5, 3.2),
    (1.2, 0.3, 2.2),
    (1.5, 0.18, 1.6),
    (2.0, 0.22, 1.2),
];
const BELL_HZ: f32 = 392.0;
const BELLS: usize = 4;

#[derive(Default, Clone, Copy)]
struct Levels {
    /// the sea's edge moving (0 to 1), the wind (0 to 1)
    sea: f32,
    wind: f32,
    /// counts that only grow: footfalls, splashes, gulps, bells, my notes, a friend's notes
    steps: u32,
    splashes: u32,
    gulps: u32,
    bells: u32,
    notes: u32,
    friend_notes: u32,
    /// the note asked for (an index into MODE), mine and the friend's
    note: u32,
    friend_note: u32,
    /// how long my last note is held (1 a full breath)
    blow: f32,
    /// a bell's pitch (semitones from the bell's own)
    bell_semis: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    fn with(&self, f: impl FnOnce(&mut Levels)) {
        if let Ok(mut l) = self.0.lock() {
            f(&mut l);
        }
    }
    pub fn set(&self, sea: f32, wind: f32) {
        self.with(|l| {
            l.sea = sea.clamp(0.0, 1.0);
            l.wind = wind.clamp(0.0, 1.0);
        });
    }
    pub fn steps(&self, steps: u32, splashes: u32) {
        self.with(|l| {
            l.steps = l.steps.wrapping_add(steps);
            l.splashes = l.splashes.wrapping_add(splashes);
        });
    }
    pub fn gulp(&self) {
        self.with(|l| l.gulps = l.gulps.wrapping_add(1));
    }
    pub fn bell(&self, semis: f32) {
        self.with(|l| {
            l.bells = l.bells.wrapping_add(1);
            l.bell_semis = semis;
        });
    }
    /// A clarinet note at once, `high` 0 to 1 up the mode (`friend`: the lower one).
    pub fn note(&self, high: f32, friend: bool) {
        let i = (high.clamp(0.0, 0.999) * MODE.len() as f32) as u32;
        self.with(|l| {
            if friend {
                l.friend_notes = l.friend_notes.wrapping_add(1);
                l.friend_note = i;
            } else {
                l.notes = l.notes.wrapping_add(1);
                l.note = i;
                l.blow = 1.0;
            }
        });
    }
    /// A short note of mine (a walker pulled out): half a breath.
    pub fn short(&self, high: f32) {
        self.note(high, false);
        self.with(|l| l.blow = 0.45);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            now: Levels::default(),
            heard: Levels::default(),
            noise: Noise::new(0x007A_1DE5),
            pink: Pink::default(),
            sea: [Svf::default(), Svf::default()],
            wind: Svf::default(),
            foot: [Strike::default(); 2],
            foot_wet: [false; 2],
            foot_f: [Svf::default(), Svf::default()],
            next_foot: 0,
            queued: 0,
            queued_wet: 0,
            gap: 0.0,
            gulp: Strike::default(),
            gulp_ph: 0.0,
            bells: [Bell::default(); BELLS],
            next_bell: 0,
            bells_due: 0,
            bell_gap: 0.0,
            clar: [Clarinet::default(), Clarinet::default()],
            lp: [OnePole::default(); 4],
            sea_lvl: 0.0,
            wind_lvl: 0.0,
            t: 0.0,
        })
    }
}

#[derive(Default, Clone, Copy)]
struct Bell {
    ph: [f32; 5],
    strike: Strike,
    hz: f32,
}

/// A clarinet, roughly: a reed tone of odd harmonics (a square through a filter that opens as it is blown
/// harder), breath noise and a little vibrato; it speaks in a few tens of milliseconds and fades.
#[derive(Default, Clone, Copy)]
struct Clarinet {
    ph: f32,
    hz: f32,
    target: f32,
    env: f32,
    blow: f32,
    f: Svf,
    vib: f32,
    /// how fast it is let go (a short note's quicker, so a run of them is heard as notes, not one long tone)
    release: f32,
}

impl Clarinet {
    fn start(&mut self, hz: f32, blow: f32) {
        self.target = hz;
        if self.env < 0.02 {
            self.hz = hz;
        }
        self.blow = blow.clamp(0.4, 1.0);
        self.release = if blow < 0.9 { 12.0 } else { 3.0 };
    }
    fn tick(&mut self, n: f32, sr: f32) -> f32 {
        // the note held for about a second and a half, then let go
        self.blow = rest(self.blow * (1.0 - 1.0 / (1.6 * sr)));
        let want = if self.blow > 0.35 { 1.0 } else { 0.0 };
        let k = if want > self.env {
            25.0
        } else {
            self.release.max(3.0)
        };
        self.env = settled(rest(self.env + (want - self.env) * k / sr));
        if self.env < 1e-5 {
            self.env = 0.0;
        }
        self.hz += (self.target - self.hz) * 30.0 / sr;
        self.vib = (self.vib + 5.2 / sr).fract();
        let hz = self.hz * (1.0 + 0.004 * sine(self.vib) * self.env);
        self.ph = (self.ph + hz / sr).fract();
        let sq = if self.ph < 0.5 { 1.0 } else { -1.0 };
        let tone = self.f.tick(sq, hz * (2.0 + 4.0 * self.env), 0.7, sr).low;
        (tone * 0.8 + n * 0.08) * self.env
    }
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    now: Levels,
    heard: Levels,
    noise: Noise,
    pink: Pink,
    sea: [Svf; 2],
    wind: Svf,
    foot: [Strike; 2],
    foot_wet: [bool; 2],
    foot_f: [Svf; 2],
    next_foot: usize,
    /// footfalls waiting their turn (a party's steps land a little apart), dry and in water
    queued: u32,
    queued_wet: u32,
    gap: f32,
    gulp: Strike,
    gulp_ph: f32,
    bells: [Bell; BELLS],
    next_bell: usize,
    bells_due: u32,
    bell_gap: f32,
    clar: [Clarinet; 2],
    lp: [OnePole; 4],
    sea_lvl: f32,
    wind_lvl: f32,
    t: f64,
}

impl Voice {
    /// What is new since the last block: footfalls queued, bells due, notes started.
    fn take(&mut self, l: Levels) {
        let dry = l.steps.wrapping_sub(self.heard.steps);
        let wet = l.splashes.wrapping_sub(self.heard.splashes);
        self.queued = (self.queued + dry.saturating_sub(wet)).min(6);
        self.queued_wet = (self.queued_wet + wet).min(6);
        if l.gulps != self.heard.gulps {
            self.gulp.start(0.01, 0.5);
            self.gulp_ph = 0.0;
        }
        self.bells_due = (self.bells_due + l.bells.wrapping_sub(self.heard.bells)).min(6);
        if l.notes != self.heard.notes {
            let i = (l.note as usize).min(MODE.len() - 1);
            self.clar[0].start(MODE[i], l.blow);
        }
        if l.friend_notes != self.heard.friend_notes {
            let i = (l.friend_note as usize).min(MODE.len() - 1);
            self.clar[1].start(MODE[i] * 0.5, 1.0);
        }
        self.heard = l;
        self.now = l;
    }

    fn bell(&mut self, sr: f32) -> f32 {
        let mut out = 0.0;
        // every voice computed every sample, sounding or not, so the sound costs the same quiet as busy
        for b in &mut self.bells {
            let age = if b.strike.sounding() {
                b.strike.age()
            } else {
                60.0
            };
            b.strike.tick(sr);
            let mut s = 0.0;
            for (k, (ratio, amp, decay)) in BELL.iter().enumerate() {
                b.ph[k] = (b.ph[k] + b.hz * ratio / sr).fract();
                s += sine(b.ph[k]) * amp * fall(age, decay / 3.0);
            }
            out += s * (age / 0.003).min(1.0);
        }
        out
    }

    fn feet(&mut self, n: f32, sr: f32) -> f32 {
        self.gap -= 1.0 / sr;
        if self.gap <= 0.0 && (self.queued > 0 || self.queued_wet > 0) {
            let wet = self.queued_wet > 0;
            if wet {
                self.queued_wet -= 1;
            } else {
                self.queued -= 1;
            }
            let k = self.next_foot;
            self.foot[k].start(0.002, if wet { 0.16 } else { 0.07 });
            self.foot_wet[k] = wet;
            self.next_foot = (k + 1) % 2;
            self.gap = 0.07 + 0.05 * self.noise.uniform();
        }
        let mut out = 0.0;
        for k in 0..2 {
            let e = self.foot[k].tick(sr);
            let (hz, q, a) = if self.foot_wet[k] {
                (1400.0, 0.5, 0.5)
            } else {
                (260.0, 0.9, 0.7)
            };
            out += self.foot_f[k].tick(n, hz, q, sr).band * e * a;
        }
        out
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        let n = self.noise.white();
        let p = self.pink.tick(n);
        self.sea_lvl += (self.now.sea - self.sea_lvl) * 2.0 / sr;
        self.wind_lvl += (self.now.wind - self.wind_lvl) * 0.5 / sr;
        self.sea_lvl = rest(self.sea_lvl);
        self.wind_lvl = rest(self.wind_lvl);
        // the sea's edge: a hiss and its wash, swelling slowly
        let swell = 0.75 + 0.25 * sine((self.t as f32 * 0.11).fract());
        let hiss = self.sea[0].tick(p, 2400.0, 0.9, sr).band * 0.22;
        let wash = self.sea[1].tick(p, 380.0, 1.2, sr).band * 0.35;
        let sea = (hiss + wash) * self.sea_lvl * swell;
        // the wind over the flats
        let gust = 0.6 + 0.4 * sine((self.t as f32 * 0.07).fract());
        let wind =
            self.wind.tick(p, 600.0 + 300.0 * gust, 1.5, sr).band * 0.12 * self.wind_lvl * gust;
        let feet = self.feet(n, sr);
        // the gulp: a low falling note in wet sand
        let g = self.gulp.tick(sr);
        self.gulp_ph = (self.gulp_ph + (60.0 + 130.0 * g) / sr).fract();
        let gulp = sine(self.gulp_ph) * g * 0.45;
        // the bell, struck in turn when several reach the Mount at once
        self.bell_gap -= 1.0 / sr;
        if self.bells_due > 0 && self.bell_gap <= 0.0 {
            self.bells_due -= 1;
            let b = &mut self.bells[self.next_bell];
            b.hz = BELL_HZ * 2f32.powf(self.now.bell_semis.clamp(-24.0, 12.0) / 12.0);
            b.strike.start(0.002, 6.0);
            b.ph = [0.0; 5];
            self.next_bell = (self.next_bell + 1) % BELLS;
            self.bell_gap = 0.45;
        }
        let bell = self.bell(sr) * 0.15;
        let mine = self.clar[0].tick(n, sr) * 0.32;
        let theirs = self.clar[1].tick(n, sr) * 0.3;
        let (ml, mr) = pan(-0.25);
        let (tl, tr) = pan(0.45);
        let mid = sea + wind + feet + gulp + bell;
        (
            mid * 0.9 + mine * ml + theirs * tl + sea * 0.1,
            mid * 0.9 + mine * mr + theirs * tr,
        )
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let l = self.shared.lock().map(|l| *l).unwrap_or(self.now);
        self.take(l);
        let sr = rate as f32;
        if !(sr.is_finite() && sr > 1000.0) {
            out.fill(0.0);
            return;
        }
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (a, b) = self.sample(sr);
            let a = self.lp[0].low(a, 9000.0, sr);
            let b = self.lp[1].low(b, 9000.0, sr);
            toy_kit::voice::put(frame, soft(a * 1.3), soft(b * 1.3));
            self.t += 1.0 / rate;
        }
    }
}
