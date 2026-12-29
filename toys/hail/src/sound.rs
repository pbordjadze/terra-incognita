//! The storm's sound, on a Kipsigis bowl lyre as Hugh Tracey recorded them round Kericho in 1950 (ILAM,
//! "Arap chemonget", Kapkatet, and "Arap Tapartele oleiy o laleiy o", Kericho): "The right hand strums
//! the strings and the left mutes or opens the six strings making it possible to play two or three
//! chords on the open unmuted strings", and "The player flips the body of his lyre on the 2nd and 4th
//! beats" (SOURCES.md). Six plucked strings (a delay line each, Karplus and Strong's), strummed in eighths
//! at a pace the updraft sets; the stone's growth is the left hand: freezing clear, the chord's strings
//! open and ring; freezing white, they are held and thud. Its height picks the chord. A new ring is a
//! strum on all six, a tilt or a touch strums at once, the body knocks on two and four, the updraft blows
//! under it, and a stone landing on the tea knocks and rattles as hail on leaves. Heard through the
//! band of a 1950 field reel. The tuning is drawn, not measured.

use std::sync::Arc;
use toy_kit::voice::{put, rest, settled, soft, Ear, Glide, Noise, OnePole, Strike, Svf};
use toy_kit::Synth;

/// What the sound hears from the storm.
#[derive(Default)]
pub struct Ears {
    /// The updraft at the stone, 0..1 of the strongest, and the storm's strength.
    pub wind: Ear,
    pub strength: Ear,
    /// 0 not growing, 1 growing white, 2 growing clear.
    pub growth: Ear,
    /// The stone's height, 0 at the tea .. 1 at the top.
    pub height: Ear,
    /// Counters: rings begun, stones landed, strums asked for (a tilt, a touch).
    pub rings: Ear,
    pub landed: Ear,
    pub strum: Ear,
    /// Counters: the stone leaving the updraft, the stone reaching the next size on the chart.
    pub fall: Ear,
    pub step: Ear,
}

/// The strings (Hz): an anhemitonic six, drawn (the records give no tuning).
const TUNING: [f32; 6] = [146.8, 164.8, 196.0, 220.0, 246.9, 293.7];
/// Which strings each chord leaves open (the rest the left hand holds).
const CHORDS: [[bool; 6]; 3] = [
    [true, false, true, true, false, true],
    [false, true, false, true, true, false],
    [true, false, true, false, true, true],
];
/// A delay line long enough for the lowest string at 192 kHz.
const LINE: usize = 1400;

struct Strand {
    line: [f32; LINE],
    n: usize,
    i: usize,
    damp: f32,
    lp: f32,
}

impl Strand {
    fn new() -> Strand {
        Strand {
            line: [0.0; LINE],
            n: 100,
            i: 0,
            damp: 0.996,
            lp: 0.5,
        }
    }
    /// Plucked: the line filled with a burst of noise, bright for a hard pluck.
    fn pluck(&mut self, hz: f32, sr: f32, open: bool, amp: f32, noise: &mut Noise) {
        self.n = ((sr / hz) as usize).clamp(8, LINE - 1);
        self.i = 0;
        self.damp = if open { 0.9965 } else { 0.86 };
        self.lp = if open { 0.5 } else { 0.25 };
        // a held string is plucked with the flesh of the thumb: a darker, softer burst, no click
        let (keep, amp) = if open { (0.35, amp) } else { (0.82, amp * 0.6) };
        let mut prev = 0.0;
        for k in 0..self.n {
            let v = noise.white() * amp;
            prev = prev * keep + v * (1.0 - keep);
            self.line[k] = prev;
        }
    }
    fn tick(&mut self) -> f32 {
        let n = self.n;
        let a = self.line[self.i];
        let b = self.line[(self.i + 1) % n];
        let y = a * (1.0 - self.lp) + b * self.lp;
        self.line[self.i] = settled(rest(y * self.damp));
        self.i = (self.i + 1) % n;
        a
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    strands: Vec<Strand>,
    /// The strum in progress: when each string is due (s), how hard, open or held.
    due: [f32; 6],
    hard: f32,
    open: [bool; 6],
    clock: f32,
    eighth: u32,
    seen: [f32; 5],
    knock: Strike,
    knock_f: Svf,
    knock_ph: f32,
    rattle: Strike,
    rattle_f: Svf,
    wind_f: Svf,
    reel: OnePole,
    lv: [Glide; 3],
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let seen = [
            ears.rings.get(),
            ears.landed.get(),
            ears.strum.get(),
            ears.fall.get(),
            ears.step.get(),
        ];
        Sound {
            ears,
            noise: Noise::new(0x4a11),
            strands: (0..6).map(|_| Strand::new()).collect(),
            due: [f32::INFINITY; 6],
            hard: 0.0,
            open: [true; 6],
            clock: 0.0,
            eighth: 0,
            seen,
            knock: Strike::default(),
            knock_f: Svf::default(),
            knock_ph: 0.0,
            rattle: Strike::default(),
            rattle_f: Svf::default(),
            wind_f: Svf::default(),
            reel: OnePole::default(),
            lv: [Glide::default(); 3],
        }
    }

    /// A strum begins: down (low to high) or up, each string `open` or held, `hard` 0..1.
    fn strum(&mut self, open: [bool; 6], hard: f32, up: bool) {
        self.strum_at(open, hard, up, 0.009);
    }

    /// A strum with `gap` seconds between its strings (a run, for a wide gap).
    fn strum_at(&mut self, open: [bool; 6], hard: f32, up: bool, gap: f32) {
        for k in 0..6 {
            let j = if up { 5 - k } else { k };
            self.due[j] = k as f32 * gap;
        }
        self.open = open;
        self.hard = hard;
    }

    fn chord(&self, height: f32) -> [bool; 6] {
        let c = if height < 0.35 {
            0
        } else if height < 0.62 {
            1
        } else {
            2
        };
        CHORDS[c]
    }

    /// The counters the storm turns: a ring, a landing, a strum asked for.
    fn events(&mut self, height: f32) {
        let e = &self.ears;
        let now = [
            e.rings.get(),
            e.landed.get(),
            e.strum.get(),
            e.fall.get(),
            e.step.get(),
        ];
        let seen = self.seen;
        let new = |i: usize| now[i] != seen[i];
        if new(4) {
            // as big as the next thing: every string open, struck hard, the top ones first
            self.strum_at([true; 6], 1.0, true, 0.03);
        } else if new(3) {
            // leaving the updraft: a run down the strings, slow
            self.strum_at([true; 6], 0.7, true, 0.075);
        } else if new(0) {
            let c = self.chord(height);
            self.strum(c, 0.9, false);
        } else if new(2) {
            let c = self.chord(height);
            self.strum(c, 0.8, false);
        }
        if new(1) {
            // hail on the tea: the only rattle
            self.knock.start(0.001, 0.25);
            self.rattle.start(0.01, 1.6);
        }
        self.seen = now;
    }

    /// The eighths: a strum on each while the stone grows (open or held as it freezes), every other one
    /// while it doesn't; the body's knock on two and four.
    fn beat(&mut self, sr: f32, strength: f32, growth: f32, height: f32) {
        let bpm = 88.0 + 44.0 * strength;
        self.clock += 1.0 / sr;
        let eighth = 30.0 / bpm;
        if self.clock < eighth {
            return;
        }
        self.clock -= eighth;
        self.eighth = self.eighth.wrapping_add(1);
        let e = self.eighth % 8;
        if e == 2 || e == 6 {
            self.knock.start(0.001, 0.12);
        }
        let up = e % 2 == 1;
        if growth > 1.5 {
            // freezing clear: the chord rings, strummed down and up
            let c = self.chord(height);
            self.strum(c, if up { 0.45 } else { 0.7 }, up);
        } else if growth > 0.5 {
            // freezing white: the left hand holds the strings, a soft muted beat on the quarters
            if !up {
                self.strum([false; 6], 0.4, false);
            }
        } else if e == 0 {
            // not growing: one open chord a bar, the lyre waiting
            let c = self.chord(height);
            self.strum(c, 0.3, false);
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if sr <= 0.0 || channels == 0 {
            return;
        }
        let g = Glide::rate(0.12, sr);
        let targets = [
            self.ears.wind.get().clamp(0.0, 1.0),
            self.ears.strength.get().clamp(0.0, 1.0),
            self.ears.height.get().clamp(0.0, 1.0),
        ];
        let growth = self.ears.growth.get();
        self.events(targets[2]);
        for frame in out.chunks_mut(channels) {
            for (k, t) in targets.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [wind, strength, height] = self.lv.map(|l| l.v);
            self.beat(sr, strength, growth, height);
            let mut lyre = 0.0;
            for k in 0..6 {
                if self.due[k].is_finite() {
                    self.due[k] -= 1.0 / sr;
                    if self.due[k] <= 0.0 {
                        self.due[k] = f32::INFINITY;
                        let (open, hard) = (self.open[k], self.hard);
                        let hz = TUNING[k];
                        self.strands[k].pluck(hz, sr, open, 0.5 * hard, &mut self.noise);
                    }
                }
                lyre += self.strands[k].tick();
            }
            // the body flipped: a wooden knock, the bowl's low thump under it
            let ke = self.knock.tick(sr);
            self.knock_ph = (self.knock_ph + 95.0 / sr).fract();
            let knock = (self.knock_f.tick(self.noise.white(), 420.0, 0.5, sr).band * 0.3
                + (self.knock_ph * std::f32::consts::TAU).sin() * 0.7)
                * ke;
            // hail on the tea: clicks, thinning
            let re = self.rattle.tick(sr);
            let click = if self.noise.uniform() < re * 0.02 {
                self.noise.white() * 3.0
            } else {
                0.0
            };
            let rattle = self.rattle_f.tick(click, 3200.0, 0.6, sr).band * re;
            // the updraft
            let air = self
                .wind_f
                .tick(self.noise.white(), 250.0 + 900.0 * wind, 0.9, sr)
                .band
                * (0.02 + 0.16 * wind * wind);
            let mix = lyre * 0.9 + knock * 0.35 + rattle * 0.7 + air;
            // the field reel's band, and its hiss
            let y = self.reel.low(mix, 6500.0, sr) + self.noise.white() * 0.0015;
            let y = soft(y * 1.4);
            put(frame, y, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_growing_stone_sounds_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.wind.set(0.7);
        ears.strength.set(0.8);
        ears.growth.set(2.0);
        ears.height.set(0.5);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        ears.landed.set(1.0);
        s.render(&mut out, 2, 44_100.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.05));
    }
}
