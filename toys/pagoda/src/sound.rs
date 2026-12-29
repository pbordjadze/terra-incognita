//! The sound. Katsudō Shashin was a silent loop for a home projector, so the sound is the projector's and
//! the temple's: the hand-cranked mechanism's claw clicking the strip on at sixteen frames a second, the
//! ground's roar under a quake, and the pagoda's own instruments: the bronze bells (fūtaku) hung at its
//! eaves' tips, ringing as each storey swings, each storey's pair pitched its own; a storey knocking on the
//! pillar, a hollow wooden tock like a temple's wooden fish (mokugyo); tiles off the eaves clinking on
//! stone; a small bowl bell (rin) as the scale's needle passes one of Japan's quakes; and the temple's great
//! bell (bonshō), struck with its hanging beam, for the payoff: a low rumble rich in harmonics, its two
//! nearly equal partials beating (the "unari"), for up to ten seconds. All made live from the
//! simulation; nothing recorded.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{
    pan as pan_of, put, rest, settled, soft, Ear, Noise, OnePole, Pink, Strike, Svf,
};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Ev {
    /// a storey knocking on the pillar: which, how fast (m/s)
    Knock {
        storey: u8,
        speed: f32,
    },
    Tile,
    Crack,
    /// the needle past one of Japan's quakes (its place on the scale, low 0)
    Notch {
        rank: u8,
    },
    Felled,
    /// the payoff: the great bell, twice for the best
    Payoff {
        best: bool,
        felled: bool,
    },
    /// a storey set back up
    Set,
    Jolt,
}

const MAX_EVS: usize = 48;

#[derive(Default)]
pub struct Ears {
    /// how hard the ground moves (m/s², the envelope)
    pub ground: Ear,
    /// each storey's swing (m/s²)
    pub swing: [Ear; 5],
    /// the joints' strain (m/s²)
    pub strain: Ear,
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
        if let Ok(mut v) = self.evs.try_lock() {
            if v.len() < MAX_EVS {
                v.push(e);
            }
        }
    }
}

/// One partial of a struck metal: a phasor turning at its frequency, falling away.
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    k: f32,
    /// its place between the ears: the gains, worked out once at the strike
    gl: f32,
    gr: f32,
}

impl Mode {
    fn strike(&mut self, hz: f32, decay: f32, amp: f32, pan: f32, sr: f32) {
        let w = std::f32::consts::TAU * hz.min(sr * 0.45) / sr;
        self.c = w.cos();
        self.s = w.sin();
        self.k = (-6.9 / (decay.max(0.01) * sr)).exp();
        self.re += amp;
        (self.gl, self.gr) = pan_of(pan);
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = (self.re * self.c - self.im * self.s) * self.k;
        let im = (self.re * self.s + self.im * self.c) * self.k;
        self.re = rest(settled(re));
        self.im = rest(settled(im));
        self.im
    }
}

/// A hollow wooden tock: a click through a ringing band.
#[derive(Clone, Copy, Default)]
struct Wood {
    env: Strike,
    f: Svf,
    f2: Svf,
    hz: f32,
    gain: f32,
    gl: f32,
    gr: f32,
}

const MODES: usize = 48;
const WOODS: usize = 12;

/// A bell's partials (as ratios of its lowest) and how long each rings (as a share of the bell's decay).
const FUTAKU: [(f32, f32); 4] = [(1.0, 1.0), (2.32, 0.6), (4.25, 0.35), (6.63, 0.2)];
const RIN: [(f32, f32); 3] = [(1.0, 1.0), (2.71, 0.5), (5.12, 0.25)];
/// The great bell: its hum and fundamental, each a pair a hair apart (the beating), and upper partials.
const BONSHO: [(f32, f32, f32); 7] = [
    (0.5, 1.0, 0.9),
    (0.503, 1.0, 0.7),
    (1.0, 0.8, 1.0),
    (1.006, 0.8, 0.8),
    (1.83, 0.45, 0.45),
    (2.74, 0.3, 0.3),
    (3.9, 0.18, 0.2),
];

pub struct Sound {
    ears: Arc<Ears>,
    rate: f32,
    modes: [Mode; MODES],
    next_mode: usize,
    woods: [Wood; WOODS],
    next_wood: usize,
    noise: Noise,
    pink: Pink,
    rumble: [OnePole; 2],
    roar: Svf,
    creak: Svf,
    clatter: Svf,
    clink: f32,
    crash: f32,
    /// the projector: its claw's phase (frames), the crank's slow wander
    claw: f32,
    crank: f32,
    click: Strike,
    click_f: Svf,
    /// the great bell's second stroke, when due (s)
    second: f32,
    /// timbers still to knock as the pagoda comes down (s to the next, how many)
    tumble: (f32, u8),
    evs: Vec<Ev>,
    ground: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            rate: 48_000.0,
            modes: [Mode::default(); MODES],
            next_mode: 0,
            woods: [Wood::default(); WOODS],
            next_wood: 0,
            noise: Noise::new(0x9A60),
            pink: Pink::default(),
            rumble: [OnePole::default(); 2],
            roar: Svf::default(),
            creak: Svf::default(),
            clatter: Svf::default(),
            clink: 0.0,
            crash: 0.0,
            claw: 0.0,
            crank: 0.0,
            click: Strike::default(),
            click_f: Svf::default(),
            second: -1.0,
            tumble: (0.0, 0),
            evs: Vec::with_capacity(MAX_EVS),
            ground: 0.0,
        }
    }

    fn partial(&mut self, hz: f32, decay: f32, amp: f32, pan: f32) {
        let sr = self.rate;
        let m = &mut self.modes[self.next_mode];
        self.next_mode = (self.next_mode + 1) % MODES;
        m.re = 0.0;
        m.im = 0.0;
        m.strike(hz, decay, amp, pan, sr);
    }

    fn bell(&mut self, storey: usize, side: f32, amp: f32) {
        let base = 640.0 * 2f32.powf(storey as f32 * 0.19) * if side > 0.0 { 1.035 } else { 1.0 };
        let pan = side * (0.25 + 0.1 * storey as f32);
        for (r, d) in FUTAKU {
            self.partial(base * r, 2.6 * d, amp / r.sqrt(), pan);
        }
    }

    fn wood(&mut self, hz: f32, gain: f32, pan: f32, decay: f32) {
        let w = &mut self.woods[self.next_wood];
        self.next_wood = (self.next_wood + 1) % WOODS;
        w.env.start(0.0008, decay);
        w.hz = hz;
        w.gain = gain;
        (w.gl, w.gr) = pan_of(pan);
    }

    fn great_bell(&mut self, amp: f32) {
        let f = 128.0;
        for (r, d, a) in BONSHO {
            self.partial(f * r, 9.0 * d, amp * a, (r - 1.5) * 0.1);
        }
        self.wood(90.0, 0.9 * amp, 0.0, 0.25);
    }

    fn take(&mut self) {
        self.evs.clear();
        if let Ok(mut v) = self.ears.evs.try_lock() {
            self.evs.extend(v.drain(..));
        }
        for i in 0..self.evs.len() {
            match self.evs[i] {
                Ev::Knock { storey, speed } => {
                    let s = storey as f32;
                    let hz = 420.0 - s * 38.0 + self.noise.uniform() * 12.0;
                    let g = (0.25 + speed * 0.5).min(1.1);
                    self.wood(hz, g, (s - 2.0) * 0.15, 0.16);
                }
                Ev::Tile => self.clink = (self.clink + 0.7).min(2.0),
                Ev::Crack => {
                    self.crash = self.crash.max(0.6);
                    self.wood(140.0, 1.0, -0.2, 0.2);
                }
                Ev::Notch { rank } => {
                    let base = 1180.0 * 2f32.powf(rank as f32 / 12.0 * 2.0);
                    for (r, d) in RIN {
                        self.partial(base * r, 3.2 * d, 0.16 / r, 0.35);
                    }
                }
                Ev::Felled => {
                    self.crash = 1.6;
                    self.tumble = (0.0, 9);
                }
                Ev::Payoff { best, felled } => {
                    self.great_bell(if felled { 0.35 } else { 0.55 });
                    self.second = if best { 2.2 } else { -1.0 };
                }
                Ev::Set => {
                    let hz = 190.0 + self.noise.uniform() * 30.0;
                    self.wood(hz, 0.8, 0.0, 0.22);
                }
                Ev::Jolt => {
                    self.ground = self.ground.max(6.0);
                    self.wood(110.0, 0.7, 0.0, 0.18);
                }
            }
        }
    }

    /// Per block: bells struck as their storeys swing, the bell's second stroke, the timbers coming down.
    fn per_block(&mut self, dt: f32) {
        for i in 0..5 {
            let a = self.ears.swing[i].get().abs();
            // a bell's clapper meets its rim more often the harder its storey swings
            let p = ((a - 1.2) * 0.012 * dt * 60.0).clamp(0.0, 0.5);
            if self.noise.uniform() < p {
                let side = if self.noise.uniform() < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                let amp = (0.04 + a * 0.006).min(0.12);
                self.bell(i, side, amp);
            }
        }
        if self.second >= 0.0 {
            self.second -= dt;
            if self.second < 0.0 {
                self.great_bell(0.5);
                self.second = -1.0;
            }
        }
        if self.tumble.1 > 0 {
            self.tumble.0 -= dt;
            if self.tumble.0 <= 0.0 {
                let hz = 120.0 + self.noise.uniform() * 220.0;
                let x = self.noise.uniform() - 0.5;
                self.wood(hz, 1.0, x, 0.25);
                self.clink = (self.clink + 0.5).min(2.0);
                self.tumble = (0.06 + self.noise.uniform() * 0.14, self.tumble.1 - 1);
            }
        }
    }

    /// The projector's claw: a click as each frame is pulled down, sixteen a second, the crank never
    /// quite steady.
    fn projector(&mut self, sr: f32) -> f32 {
        let wander = 1.0 + 0.04 * (self.crank * 0.7).sin() + 0.02 * (self.crank * 2.3).sin();
        self.crank += 1.0 / sr;
        if self.crank > 1000.0 {
            self.crank -= 1000.0;
        }
        self.claw += 16.0 * wander / sr;
        if self.claw >= 1.0 {
            self.claw -= 1.0;
            self.click.start(0.0003, 0.02);
        }
        let e = self.click.tick(sr);
        let n = self.noise.white();
        settled(self.click_f.tick(n * e, 2600.0, 0.9, sr).band) * 0.12
    }

    fn woods(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for w in self.woods.iter_mut() {
            if !w.env.sounding() {
                continue;
            }
            let e = w.env.tick(sr);
            let x = if w.env.age() < 1.5 / sr { 1.0 } else { 0.0 } + self.noise.white() * 0.02 * e;
            let a = settled(w.f.tick(x, w.hz, 0.06, sr).band);
            let b = settled(w.f2.tick(x, w.hz * 2.7, 0.12, sr).band);
            let y = (a * 2.4 + b * 0.8) * e * w.gain;
            l += y * w.gl;
            r += y * w.gr;
        }
        (l, r)
    }

    fn modes(&mut self) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for m in self.modes.iter_mut() {
            if m.re == 0.0 && m.im == 0.0 {
                continue;
            }
            let y = m.tick();
            l += y * m.gl;
            r += y * m.gr;
        }
        (l, r)
    }

    /// The ground's roar, the timbers' creak under strain, tiles clinking, the crash.
    fn earth(&mut self, sr: f32, ground: f32, strain: f32) -> f32 {
        self.ground = rest(self.ground + (ground - self.ground) * 0.0004);
        let w = self.noise.white();
        let p = self.pink.tick(w);
        // the ground's roar from about 35 Hz up to 90: below that a phone's speaker gives nothing
        let lo = settled(self.rumble[0].low(p, 90.0, sr));
        let lo = lo - settled(self.rumble[1].low(lo, 35.0, sr));
        let roar = settled(self.roar.tick(p, 160.0, 0.8, sr).band);
        let g = (self.ground / 10.0).clamp(0.0, 1.5);
        let mut y = lo * g * 1.4 + roar * g * g * 0.08;
        let c = ((strain - 34.0) / 14.0).clamp(0.0, 1.0);
        if c > 0.0 {
            // dry timber groaning: a narrow band wandering low
            let hz = 210.0 + 60.0 * (self.crank * 3.1).sin();
            y += settled(self.creak.tick(w, hz, 0.05, sr).band) * c * 0.25;
        }
        self.clink = rest(self.clink * 0.99985);
        if self.noise.uniform() < self.clink * 0.002 {
            y += settled(self.clatter.tick(1.0, 3100.0, 0.15, sr).band) * 0.5;
        } else {
            y += settled(self.clatter.tick(0.0, 3100.0, 0.15, sr).band) * 0.5;
        }
        self.crash = rest(self.crash * 0.99992);
        y + lo * self.crash * 4.0 + w * self.crash * 0.05
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        self.rate = (rate as f32).max(8000.0);
        self.modes = [Mode::default(); MODES];
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 1.0 {
            self.prepare(rate);
        }
        let sr = self.rate;
        self.take();
        let frames = out.len() / channels.max(1);
        self.per_block(frames as f32 / sr);
        let ground = self.ears.ground.get().clamp(0.0, 30.0);
        let strain = self.ears.strain.get().clamp(0.0, 60.0);
        for frame in out.chunks_mut(channels.max(1)) {
            let pr = self.projector(sr);
            let e = self.earth(sr, ground, strain);
            let (wl, wr) = self.woods(sr);
            let (ml, mr) = self.modes();
            let l = pr + e + wl + ml;
            let r = pr * 0.9 + e + wr + mr;
            put(frame, soft(l * 0.55), soft(r * 0.55));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_great_bell_dies_away() {
        let ears = Arc::new(Ears::new());
        let mut s = Sound::new(ears.clone());
        s.prepare(48_000.0);
        ears.send(Ev::Payoff {
            best: true,
            felled: false,
        });
        let mut buf = vec![0.0f32; 960];
        for sec in 0..16 {
            let (mut m, mut w, mut e, mut p) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for _ in 0..50 {
                s.take();
                s.per_block(0.02);
                for _ in 0..480 {
                    p += s.projector(48_000.0).powi(2);
                    e += s.earth(48_000.0, 0.0, 0.0).powi(2);
                    w += s.woods(48_000.0).0.powi(2);
                    m += s.modes().0.powi(2);
                }
            }
            let n = 48_000.0;
            println!(
                "{sec}: modes {:.4} woods {:.4} earth {:.4} projector {:.4}",
                (m / n).sqrt(),
                (w / n).sqrt(),
                (e / n).sqrt(),
                (p / n).sqrt()
            );
        }
        let _ = &mut buf;
    }

    #[test]
    fn rendered_with_bells_the_great_bell_dies_away() {
        let ears = Arc::new(Ears::new());
        let mut s = Sound::new(ears.clone());
        ears.send(Ev::Payoff {
            best: false,
            felled: false,
        });
        let mut buf = vec![0.0f32; 1024];
        for sec in 0..20 {
            for i in 0..5 {
                ears.swing[i].set(if sec > 8 { 30.0 } else { 0.0 });
            }
            ears.ground.set(if sec > 8 { 12.0 } else { 0.0 });
            let mut e = 0.0f32;
            for _ in 0..(48_000 / 512) {
                s.render(&mut buf, 2, 48_000.0);
                e += buf.iter().map(|x| x * x).sum::<f32>();
            }
            println!("render {sec}: {:.4}", (e / 96_000.0).sqrt());
        }
    }
}
