//! Everything heard comes as off Edison's tinfoil phonograph of 1877–78, Marey's own decade: the sound
//! gathered by a mouthpiece onto a diaphragm, its needle pressing a groove into tinfoil wrapped on a turning
//! cylinder, played back by a needle and diaphragm into a horn. So: the diaphragm's rings (two strong
//! resonances) and the horn's narrow band, nothing deep and nothing bright; the foil can take only so deep
//! a dent, so loud sounds flatten and grow overtones (which is how the ice's low notes still come through,
//! as their overtones); the hand on the crank is never steady, so the pitch wavers; and the foil's own
//! noise, its hiss, its crackle, and a soft thump once a turn where its two ends overlap. The resonances,
//! band, crank wobble and turn are drawn, not measured from a machine (SOURCES.md).
use toy_kit::voice::rest;

/// A two-pole resonator (band pass).
struct Reso {
    a1: f32,
    a2: f32,
    g: f32,
    y1: f32,
    y2: f32,
}

impl Reso {
    fn new(f: f32, q: f32, rate: f32) -> Reso {
        let w = std::f32::consts::TAU * f / rate;
        let r = (-w / (2.0 * q)).exp();
        Reso {
            a1: 2.0 * r * w.cos(),
            a2: -r * r,
            g: 1.0 - r,
            y1: 0.0,
            y2: 0.0,
        }
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = rest(self.g * x + self.a1 * self.y1 + self.a2 * self.y2);
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// A one-pole low pass, and its high pass as what it leaves.
struct Pole {
    k: f32,
    y: f32,
}

impl Pole {
    fn new(f: f32, rate: f32) -> Pole {
        Pole {
            k: 1.0 - (-std::f32::consts::TAU * f / rate).exp(),
            y: 0.0,
        }
    }
    fn low(&mut self, x: f32) -> f32 {
        self.y = rest(self.y + (x - self.y) * self.k);
        self.y
    }
    fn high(&mut self, x: f32) -> f32 {
        x - self.low(x)
    }
}

pub struct Phono {
    rate: f32,
    hp: [Pole; 3],
    lp: [Pole; 2],
    dia: Reso,
    horn: Reso,
    play_dia: Reso,
    ring: Vec<f32>,
    w: usize,
    t: f64,
    seed: u32,
    hiss: Reso,
    seam: f32,
    crackle: f32,
}

/// The crank's turn (s): about once a second (drawn).
const TURN_S: f64 = 0.95;

impl Phono {
    pub fn rate(&self) -> f32 {
        self.rate
    }

    pub fn new(rate: f32) -> Phono {
        Phono {
            rate,
            hp: [
                Pole::new(180.0, rate),
                Pole::new(180.0, rate),
                Pole::new(120.0, rate),
            ],
            lp: [Pole::new(3200.0, rate), Pole::new(3800.0, rate)],
            dia: Reso::new(950.0, 3.0, rate),
            horn: Reso::new(2300.0, 2.5, rate),
            play_dia: Reso::new(1250.0, 4.0, rate),
            ring: vec![0.0; 4096],
            w: 0,
            t: 0.0,
            seed: 0x7a3_1877,
            hiss: Reso::new(3000.0, 0.8, rate),
            seam: 0.0,
            crackle: 0.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 8_388_608.0 - 1.0
    }

    /// One sample of the air near the mouthpiece in, one sample of the horn out.
    pub fn run(&mut self, x: f32) -> f32 {
        self.t += 1.0 / self.rate as f64;
        // recording: the mouthpiece and diaphragm
        let mut s = x;
        for p in self.hp.iter_mut() {
            s = p.high(s);
        }
        let s = s * 0.6 + self.dia.run(s) * 0.5 + self.horn.run(s) * 0.25;
        // the needle in the foil: dents only so deep, more easily one way than the other
        let s = (1.7 * s + 0.22).tanh() - 0.2165;
        // playback: the hand on the crank wavers the speed (read from a short delay that breathes)
        self.ring[self.w] = s;
        self.w = (self.w + 1) & 4095;
        let wob = 0.0026 * (self.t * std::f64::consts::TAU / TURN_S).sin() as f32
            + 0.0011 * (self.t * 5.7).sin() as f32
            + 0.0006 * (self.t * 0.31).sin() as f32;
        let d = (0.012 + wob) * self.rate;
        let rp = self.w as f32 - d;
        let i = rp.floor();
        let a = rp - i;
        let i0 = (i as isize).rem_euclid(4096) as usize;
        let i1 = (i0 + 1) & 4095;
        let s = self.ring[i0] * (1.0 - a) + self.ring[i1] * a;
        // the foil's noise: hiss, crackle, the seam once a turn
        let n = self.noise();
        let hiss = self.hiss.run(n) * 0.006;
        if self.noise() > 0.9992 {
            self.crackle = 0.05 * self.noise().abs();
        }
        self.crackle = rest(self.crackle * 0.93);
        let crack = self.crackle * self.noise();
        let turn = (self.t / TURN_S).fract();
        if turn < 1.0 / self.rate as f64 * 1.5 {
            self.seam = 0.05;
        }
        self.seam = rest(self.seam * 0.996);
        let seam = self.seam * (self.t * 90.0 * std::f64::consts::TAU).sin() as f32;
        let mut y = s + hiss + crack + seam * 0.4;
        y = y * 0.7 + self.play_dia.run(y) * 0.35;
        for p in self.lp.iter_mut() {
            y = p.low(y);
        }
        y
    }
}
