//! The sound, as a Gazir pat was heard: the gayen singing the story as the scroll is unrolled, the dohar
//! beside him on the dhol and the judi (Banglapedia: "judi, dhol and chati"). Everything the forest does
//! is played by them, live from the go: the dhol's bass head keeps the oars' stroke and its treble head
//! answers a touch; the judi's small cymbals ring when a comb is cut and when the boat comes home; the
//! gayen sings a line as each panel opens, a falling one when the boat sits on the mud, a rising one when
//! it is home, and hums the bees. Between them the water: the flood's wash, the ebb's trickle off the
//! mud, the mudskippers' plips, a kingfisher's whistle; and, far off once on the mud, a low groan on the
//! dhol for a tiger somewhere in the forest.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, soft, Noise, Svf};
use toy_kit::Synth;

/// The gayen's notes, semitones above D3 (146.8 Hz), and how long each is held (s).
type Phrase = &'static [(f32, f32)];
const OPENING: Phrase = &[
    (7.0, 0.5),
    (9.0, 0.35),
    (12.0, 1.2),
    (10.0, 0.3),
    (9.0, 0.45),
    (7.0, 0.4),
    (5.0, 1.4),
];
const CUT: Phrase = &[(12.0, 0.25), (14.0, 0.25), (16.0, 0.9)];
const STRANDED: Phrase = &[
    (12.0, 0.6),
    (10.0, 0.5),
    (9.0, 0.5),
    (7.0, 0.6),
    (5.0, 0.7),
    (4.0, 0.5),
    (0.0, 2.2),
];
const HOME: Phrase = &[
    (5.0, 0.35),
    (7.0, 0.35),
    (9.0, 0.35),
    (12.0, 0.5),
    (14.0, 0.4),
    (12.0, 1.6),
];
const LIFTED: Phrase = &[(0.0, 0.5), (5.0, 0.5), (7.0, 1.5)];
/// High water: the gayen's call that the tide has turned, over a roll on the dhol.
const TURN: Phrase = &[
    (14.0, 0.28),
    (14.0, 0.28),
    (12.0, 0.3),
    (9.0, 0.3),
    (7.0, 1.3),
];
const PHRASES: [Phrase; 6] = [OPENING, CUT, STRANDED, HOME, LIFTED, TURN];
const SA: f32 = 146.8;

/// What the go tells the sound: levels, and counts of things that happened (each new one plays once).
#[derive(Default, Clone, Copy)]
struct Levels {
    pull: f32,
    bees: f32,
    drain: f32,
    flood: f32,
    strokes: u32,
    touches: u32,
    cuts: u32,
    plops: u32,
    scrapes: u32,
    tigers: u32,
    kingfishers: u32,
    rolls: u32,
    /// the last phrase asked for and how many have been
    phrase: u32,
    sung: u32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

pub enum Line {
    Opening,
    Cut,
    Stranded,
    Home,
    Lifted,
    Turn,
}

impl Sound {
    pub fn set(&self, pull: f32, bees: f32, drain: f32, flood: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.pull = pull;
            l.bees = bees;
            l.drain = drain;
            l.flood = flood;
        }
    }
    fn bump(&self, f: impl FnOnce(&mut Levels)) {
        if let Ok(mut l) = self.0.lock() {
            f(&mut l);
        }
    }
    pub fn stroke(&self) {
        self.bump(|l| l.strokes = l.strokes.wrapping_add(1));
    }
    pub fn touch(&self) {
        self.bump(|l| l.touches = l.touches.wrapping_add(1));
    }
    pub fn cut(&self) {
        self.bump(|l| l.cuts = l.cuts.wrapping_add(1));
    }
    pub fn plop(&self) {
        self.bump(|l| l.plops = l.plops.wrapping_add(1));
    }
    pub fn scrape(&self) {
        self.bump(|l| l.scrapes = l.scrapes.wrapping_add(1));
    }
    pub fn tiger(&self) {
        self.bump(|l| l.tigers = l.tigers.wrapping_add(1));
    }
    pub fn kingfisher(&self) {
        self.bump(|l| l.kingfishers = l.kingfishers.wrapping_add(1));
    }
    /// A roll of strokes on the dhol's bass head.
    pub fn roll(&self) {
        self.bump(|l| l.rolls = l.rolls.wrapping_add(1));
    }
    pub fn sing(&self, line: Line) {
        let i = match line {
            Line::Opening => 0,
            Line::Cut => 1,
            Line::Stranded => 2,
            Line::Home => 3,
            Line::Lifted => 4,
            Line::Turn => 5,
        };
        self.bump(|l| {
            l.phrase = i;
            l.sung = l.sung.wrapping_add(1);
        });
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A struck sound's envelope: its level and how fast it falls (per second).
#[derive(Default, Clone, Copy)]
struct Hit {
    level: f32,
    fall: f32,
    age: f32,
}

impl Hit {
    fn start(&mut self, fall: f32) {
        self.level = 1.0;
        self.fall = fall;
        self.age = 0.0;
    }
    fn tick(&mut self, dt: f32) -> f32 {
        let v = self.level;
        self.level = rest(self.level * (1.0 - self.fall * dt));
        self.age += dt;
        v
    }
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    heard: Levels,
    now: Levels,
    noise: Noise,
    // the dhol's two heads and its rim, the judi, the plips, the scrape, the kingfisher, the groan
    dhum: Hit,
    ta: Hit,
    judi: Hit,
    plip: Hit,
    scrape: Hit,
    bird: Hit,
    groan: Hit,
    /// strokes left in a roll, and the time to the next
    roll: (u32, f32),
    ph: [f32; 10],
    svf: [Svf; 8],
    lp: [f32; 4],
    /// the gayen: which phrase, where in it (s), the pitch sliding to the note, the voice's loudness
    phrase: Option<usize>,
    at: f32,
    pitch: f32,
    sing: f32,
    t: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Levels>>) -> Voice {
        Voice {
            shared,
            heard: Levels::default(),
            now: Levels::default(),
            noise: Noise::new(0x5A_1DA7),
            dhum: Hit::default(),
            ta: Hit::default(),
            judi: Hit::default(),
            plip: Hit::default(),
            scrape: Hit::default(),
            bird: Hit::default(),
            groan: Hit::default(),
            roll: (0, 0.0),
            ph: [0.0; 10],
            svf: Default::default(),
            lp: [0.0; 4],
            phrase: None,
            at: 0.0,
            pitch: SA * 1.5,
            sing: 0.0,
            t: 0.0,
        }
    }

    fn hear(&mut self, l: Levels) {
        let h = self.heard;
        if l.strokes != h.strokes {
            self.dhum.start(7.0);
        }
        if l.touches != h.touches {
            self.ta.start(22.0);
        }
        if l.cuts != h.cuts {
            self.judi.start(2.2);
        }
        if l.plops != h.plops {
            self.plip.start(30.0);
        }
        if l.scrapes != h.scrapes {
            self.scrape.start(9.0);
        }
        if l.tigers != h.tigers {
            self.groan.start(1.1);
        }
        if l.rolls != h.rolls {
            self.roll = (6, 0.0);
        }
        if l.kingfishers != h.kingfishers {
            self.bird.start(2.5);
        }
        if l.sung != h.sung {
            self.phrase = Some((l.phrase as usize).min(PHRASES.len() - 1));
            self.at = 0.0;
        }
        self.heard = l;
    }

    fn osc(&mut self, i: usize, hz: f32, rate: f32) -> f32 {
        self.ph[i] = (self.ph[i] + hz / rate).fract();
        (self.ph[i] * std::f32::consts::TAU).sin()
    }

    fn saw(&mut self, i: usize, hz: f32, rate: f32) -> f32 {
        self.ph[i] = (self.ph[i] + hz / rate).fract();
        2.0 * self.ph[i] - 1.0
    }

    /// The gayen's note now: the phrase's step, slid into as a voice slides, or None between lines.
    fn note(&mut self, dt: f32) -> Option<f32> {
        let p = PHRASES[self.phrase?];
        self.at += dt;
        let mut t = self.at;
        for &(semi, dur) in p {
            if t < dur {
                return Some(SA * (semi / 12.0).exp2());
            }
            t -= dur;
        }
        self.phrase = None;
        None
    }

    fn gayen(&mut self, rate: f32, dt: f32) -> f32 {
        let aim = self.note(dt);
        let loud = if aim.is_some() { 1.0 } else { 0.0 };
        self.sing = rest(
            self.sing
                + (loud - self.sing) * (dt * if loud > self.sing { 12.0 } else { 3.0 }).min(1.0),
        );
        if let Some(a) = aim {
            self.pitch += (a - self.pitch) * (dt * 9.0).min(1.0);
        }
        if self.sing == 0.0 && self.now.bees < 1e-3 {
            return 0.0;
        }
        let vib = 1.0 + 0.012 * (self.t * 5.6).sin() * self.sing;
        let src = self.saw(0, self.pitch * vib, rate);
        self.lp[0] += 0.2 * (src - self.lp[0]);
        let breath = self.noise.white() * 0.08;
        let g = self.lp[0] + breath;
        // the vowel, open "a" turning to "o" through each held note
        let o = 0.5 + 0.5 * (self.at * 1.7).sin();
        let f1 = 730.0 - 160.0 * o;
        let f2 = 1090.0 - 250.0 * o;
        let a = self.svf[0].tick(g, f1, 0.12, rate).band;
        let b = self.svf[1].tick(g, f2, 0.1, rate).band;
        let c = self.svf[2].tick(g, 2440.0, 0.08, rate).band;
        let sung = (a * 1.0 + b * 0.6 + c * 0.25) * 0.5 * self.sing;
        // the bees, hummed through closed lips: two voices a little apart, the nasal "m"
        let bees = self.now.bees;
        let hum = if bees > 1e-3 {
            let wob = 1.0 + 0.03 * (self.t * 13.0).sin() + 0.02 * (self.t * 31.0).sin();
            let h1 = self.saw(1, 220.0 * wob, rate) + self.saw(2, 223.0 * wob, rate);
            self.svf[3].tick(h1, 260.0, 0.3, rate).band * 0.25 * bees
        } else {
            0.0
        };
        sung + hum
    }

    fn dhol(&mut self, rate: f32, dt: f32) -> f32 {
        let mut s = 0.0;
        if self.roll.0 > 0 {
            self.roll.1 -= dt;
            if self.roll.1 <= 0.0 {
                self.dhum.start(7.0);
                self.roll = (self.roll.0 - 1, 0.13);
            }
        }
        if self.dhum.level > 0.0 {
            let age = self.dhum.age;
            let e = self.dhum.tick(dt);
            let hz = 68.0 + 50.0 * (-age * 30.0).exp();
            s += self.osc(3, hz, rate) * e * 0.55 * (0.5 + 0.5 * self.now.pull);
        }
        if self.ta.level > 0.0 {
            let e = self.ta.tick(dt);
            let n = self.noise.white();
            let crack = self.svf[4].tick(n, 950.0, 0.25, rate).band;
            s += (self.osc(4, 385.0, rate) * 0.6 + crack * 0.9) * e * 0.4;
        }
        if self.groan.level > 0.0 {
            let age = self.groan.age;
            let e = self.groan.tick(dt) * (age * 4.0).min(1.0);
            let src = self.saw(5, 92.0 - 14.0 * age.min(1.5), rate);
            self.lp[1] += 0.02 * (src - self.lp[1]);
            s += self.lp[1] * e * 0.5;
        }
        s
    }

    fn judi(&mut self, rate: f32, dt: f32) -> f32 {
        if self.judi.level <= 0.0 {
            return 0.0;
        }
        let e = self.judi.tick(dt);
        let p = [2930.0, 4170.0, 5320.0, 6710.0];
        let mut s = 0.0;
        for (i, &hz) in p.iter().enumerate() {
            s += self.osc(6 + i.min(3), hz * (1.0 + 0.002 * i as f32), rate)
                * (1.0 - 0.18 * i as f32);
        }
        s * e * e * 0.07
    }

    fn water(&mut self, rate: f32, dt: f32) -> f32 {
        let n = self.noise.white();
        let mut s = 0.0;
        let flood = self.now.flood;
        if flood > 1e-3 {
            self.lp[2] += 0.03 * (n - self.lp[2]);
            s += self.lp[2] * 0.5 * flood;
        }
        let drain = self.now.drain;
        if drain > 1e-3 {
            // the ebb leaving the mud: a trickle, in bursts
            let gate = (self.noise.uniform() < 0.002 * drain) as u32 as f32;
            if gate > 0.0 && self.plip.level < 0.2 {
                self.plip.start(45.0);
            }
            s += self.svf[5].tick(n, 2600.0, 0.5, rate).band * 0.05 * drain;
        }
        if self.plip.level > 0.0 {
            let age = self.plip.age;
            let e = self.plip.tick(dt);
            s += self.osc(9, 600.0 + 9000.0 * age, rate) * e * 0.18;
        }
        if self.scrape.level > 0.0 {
            let e = self.scrape.tick(dt);
            s += self.svf[6].tick(n, 320.0, 0.6, rate).band * e * 0.6;
        }
        if self.bird.level > 0.0 {
            let age = self.bird.age;
            let e = self.bird.tick(dt) * ((age * 26.0).sin() * 0.5 + 0.5);
            s += self.svf[7]
                .tick(n, 4200.0 + 300.0 * (age * 8.0).sin(), 0.02, rate)
                .band
                * e
                * 0.4;
        }
        s
    }

    fn follow(&mut self, aim: Levels, dt: f32) {
        let k = (dt * 6.0).min(1.0);
        self.now.pull = rest(self.now.pull + (aim.pull - self.now.pull) * k);
        self.now.bees = rest(self.now.bees + (aim.bees - self.now.bees) * k * 0.5);
        self.now.drain = rest(self.now.drain + (aim.drain - self.now.drain) * k * 0.3);
        self.now.flood = rest(self.now.flood + (aim.flood - self.now.flood) * k * 0.3);
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let aim = self.shared.try_lock().map(|l| *l).unwrap_or(self.heard);
        self.hear(aim);
        let r = rate as f32;
        let dt = 1.0 / r;
        let frames = out.len() / channels.max(1);
        for fr in 0..frames {
            self.follow(aim, dt);
            let v = self.gayen(r, dt);
            let d = self.dhol(r, dt);
            let j = self.judi(r, dt);
            let w = self.water(r, dt);
            self.lp[3] = rest(self.lp[3] + 0.5 * (v - self.lp[3]));
            let l = soft((v * 0.9 + d * 1.0 + j * 0.6 + w * 0.8) * 0.38);
            let rr = soft((v * 0.9 + d * 0.7 + j * 1.0 + w * 0.9) * 0.38);
            if channels >= 2 {
                out[fr * channels] = l;
                out[fr * channels + 1] = rr;
                for c in 2..channels {
                    out[fr * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[fr] = 0.5 * (l + rr);
            }
            self.t += dt;
            if self.t > 3600.0 {
                self.t -= 3600.0;
            }
        }
    }
}
