//! The sound: the court as a field recordist of the 1950s would have taken it down, on a portable tape
//! recorder with a clockwork motor and valve electronics (the Nagra II of 1953 is the pattern), one track,
//! a microphone at the edge of the court. The display itself is silent (Frith & Frith 1981: performing
//! male parotias are silent), so what the tape hears is the dance's own noise: his quick steps on the swept
//! earth, the skirt opening with a soft rush of feathers, the wing-flick, the six wires' spatules ticking as
//! he waggles his head, the bill at the earth and a leaf thrown off; the females' wings and their small
//! calls; his call between displays and the other males of the lek answering from their own courts, far
//! off in the forest; drips and insects. The machine is heard too: the clockwork's slow wow and quick
//! flutter, a valve's soft overload, the tape's narrow band and hiss. Mono, as the machine was.

use crate::court::Ev;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

const MAX_QUEUE: usize = 64;
const VOICES: usize = 40;

#[derive(Default)]
struct Shared {
    queue: Vec<Ev>,
}

/// The queue of what happened on the court, and how hard his head is waggling now (0..1: the wires' ticks).
#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>, Arc<AtomicU32>);

impl Sound {
    pub fn hear(&self, evs: &[Ev]) {
        if evs.is_empty() {
            return;
        }
        if let Ok(mut s) = self.0.lock() {
            for e in evs {
                if s.queue.len() < MAX_QUEUE {
                    s.queue.push(*e);
                }
            }
        }
    }
    pub fn waggle(&self, w: f32) {
        self.1.store(w.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Tape::new(self.0.clone(), self.1.clone()))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Thump,
    Rush,
    Whirr,
    Click,
    Crackle,
    Beats,
    Call,
    Chuck,
    Drip,
}

/// One sounding thing: what it is, its age (s), how long it lasts, how loud, how near (1 at the court,
/// toward 0 far off), and its own pitch.
#[derive(Clone, Copy)]
struct Voice {
    kind: Kind,
    age: f32,
    len: f32,
    amp: f32,
    near: f32,
    hz: f32,
    count: u8,
    f1: Svf,
    f2: Svf,
    lp: OnePole,
    ph: f32,
}

impl Voice {
    fn new(kind: Kind, len: f32, amp: f32, near: f32, hz: f32) -> Voice {
        Voice {
            kind,
            age: 0.0,
            len,
            amp,
            near,
            hz,
            count: 0,
            f1: Svf::default(),
            f2: Svf::default(),
            lp: OnePole::default(),
            ph: 0.0,
        }
    }

    fn tick(&mut self, n: &mut Noise, sr: f32) -> f32 {
        let t = self.age;
        self.age += 1.0 / sr;
        let k = t / self.len.max(1e-3);
        let w = n.white();
        let x = match self.kind {
            // a foot on packed earth: a soft low knock with a grain of grit
            Kind::Thump => {
                let env = (-t / 0.018).exp();
                let low = self.f1.tick(w, self.hz, 0.5, sr).band * 3.0;
                low * env + w * 0.08 * (-t / 0.006).exp()
            }
            // the skirt's feathers rushing open (rising) or closing (shorter)
            Kind::Rush => {
                let env = (k * std::f32::consts::PI).sin().max(0.0).powf(0.7);
                let hz = self.hz * (0.8 + 0.5 * k);
                self.f1.tick(w, hz, 1.1, sr).band * env * 0.9
            }
            // wings: a burst of beats, noise chopped at the wingbeat
            Kind::Whirr => {
                let env = (1.0 - k).max(0.0);
                let beat = 0.5 + 0.5 * (TAU * 28.0 * t).sin();
                self.f1.tick(w, 900.0, 0.9, sr).band * env * beat * beat * 1.4
            }
            // a hard little tick (the bill on the earth, a spatule against a spatule)
            Kind::Click => {
                let env = (-t / 0.004).exp();
                self.f1.tick(w, self.hz, 0.12, sr).band * env * 1.3
            }
            // a dry leaf: sparse crackles through a papery band
            Kind::Crackle => {
                let env = (1.0 - k).max(0.0);
                let spark = if n.uniform() < 0.012 {
                    n.white() * 4.0
                } else {
                    0.0
                };
                self.f1.tick(spark + w * 0.2, self.hz, 0.7, sr).band * env
            }
            // a female's wingbeats arriving or leaving: `count` beats
            Kind::Beats => {
                let period = 1.0 / 9.0;
                let b = (t / period).floor();
                if b >= self.count as f32 {
                    0.0
                } else {
                    let tb = t - b * period;
                    let env = (-tb / 0.03).exp() * (1.0 - b / self.count as f32 * 0.6);
                    self.f1.tick(w, 650.0, 1.0, sr).band * env * 2.2
                }
            }
            // his call: a harsh nasal note gliding down, twice (the timbre is ours: SOURCES.md)
            Kind::Call => {
                let note = (t / 0.42).floor();
                let tn = t - note * 0.42;
                if note >= 2.0 || tn > 0.3 {
                    0.0
                } else {
                    let hz = self.hz * (1.0 - 0.28 * tn / 0.3);
                    self.ph = (self.ph + hz / sr).fract();
                    let saw = 2.0 * self.ph - 1.0 + w * 0.08;
                    let env = (tn / 0.02).min(1.0) * (1.0 - tn / 0.3).max(0.0);
                    let a = self.f1.tick(saw, 1250.0, 0.35, sr).band;
                    let b = self.f2.tick(saw, 2600.0, 0.45, sr).band;
                    (a + 0.35 * b) * env * 1.0
                }
            }
            // a female's short "chk"
            Kind::Chuck => {
                let env = (-t / 0.012).exp()
                    + 0.6 * (-(t - 0.05).max(0.0) / 0.01).exp() * f32::from(t > 0.05);
                self.f1.tick(w, 2300.0, 0.3, sr).band * env * 1.6
            }
            // water off the moss: a drop's ping
            Kind::Drip => {
                let hz = self.hz * (1.0 + 0.6 * (-t / 0.01).exp());
                self.ph = (self.ph + hz / sr).fract();
                (TAU * self.ph).sin() * (-t / 0.03).exp() * 0.5
            }
        };
        // far things lose their highs and their level
        let far = self.lp.low(x, 1200.0 + 9000.0 * self.near, sr);
        far * self.amp * (0.25 + 0.75 * self.near)
    }

    fn done(&self) -> bool {
        self.age > self.len + 0.05
    }
}

/// The recorder: the sounding things into one track, through its valves, motor and tape.
struct Tape {
    shared: Arc<Mutex<Shared>>,
    waggle: Arc<AtomicU32>,
    voices: Vec<Voice>,
    noise: Noise,
    pink: Pink,
    wind: OnePole,
    insects: Svf,
    hp: OnePole,
    band: [OnePole; 2],
    hiss: Svf,
    /// the tape's delay line, read at a wandering speed (wow and flutter)
    line: Vec<f32>,
    w: usize,
    t: f64,
    next_drip: f32,
    tick_ph: f32,
}

const LINE: usize = 2048;

impl Tape {
    fn new(shared: Arc<Mutex<Shared>>, waggle: Arc<AtomicU32>) -> Tape {
        Tape {
            shared,
            waggle,
            voices: Vec::with_capacity(VOICES),
            noise: Noise::new(0x5EED),
            pink: Pink::default(),
            wind: OnePole::default(),
            insects: Svf::default(),
            hp: OnePole::default(),
            band: [OnePole::default(); 2],
            hiss: Svf::default(),
            line: vec![0.0; LINE],
            w: 0,
            t: 0.0,
            next_drip: 0.7,
            tick_ph: 0.0,
        }
    }

    fn start(&mut self, v: Voice) {
        if self.voices.len() < VOICES {
            self.voices.push(v);
        }
    }

    fn take(&mut self) {
        let evs: Vec<Ev> = match self.shared.try_lock() {
            Ok(mut s) if !s.queue.is_empty() => std::mem::take(&mut s.queue),
            _ => return,
        };
        for e in &evs {
            self.event(*e);
        }
        // give the queue its room back (no allocation next time)
        if let Ok(mut s) = self.shared.try_lock() {
            if s.queue.capacity() == 0 {
                let mut back = evs;
                back.clear();
                s.queue = back;
            }
        }
    }

    fn event(&mut self, e: Ev) {
        let jitter = 0.9 + 0.2 * self.noise.uniform();
        match e {
            Ev::Step { vel, .. } => self.start(Voice::new(
                Kind::Thump,
                0.06,
                0.55 * vel,
                1.0,
                180.0 * jitter,
            )),
            Ev::Skirt { open, .. } => {
                let (len, amp) = if open { (0.42, 0.55) } else { (0.22, 0.35) };
                self.start(Voice::new(Kind::Rush, len, amp, 1.0, 1100.0 * jitter));
            }
            Ev::Flick { .. } => self.start(Voice::new(Kind::Whirr, 0.22, 0.6, 1.0, 0.0)),
            Ev::Peck { .. } => {
                self.start(Voice::new(Kind::Click, 0.03, 0.5, 1.0, 1700.0 * jitter));
                self.start(Voice::new(Kind::Thump, 0.05, 0.25, 1.0, 260.0));
            }
            Ev::Toss { .. } => {
                self.start(Voice::new(Kind::Crackle, 0.25, 0.7, 1.0, 3200.0));
                self.start(Voice::new(Kind::Rush, 0.18, 0.3, 1.0, 1800.0));
            }
            Ev::Land { .. } => {
                self.start(Voice::new(Kind::Crackle, 0.1, 0.45, 1.0, 2800.0 * jitter))
            }
            Ev::Rustle { .. } => self.start(Voice::new(Kind::Crackle, 0.45, 0.35, 0.5, 3600.0)),
            Ev::Wings { beats, .. } => {
                let mut v = Voice::new(Kind::Beats, beats as f32 / 9.0, 0.6, 0.9, 0.0);
                v.count = beats;
                self.start(v);
            }
            Ev::Call { pan } => {
                // |pan| past 1: another male, far off in the forest
                let near = if pan.abs() > 1.0 { 0.12 } else { 1.0 };
                let amp = if pan.abs() > 1.0 { 0.25 } else { 0.5 };
                self.start(Voice::new(Kind::Call, 0.85, amp, near, 560.0 * jitter));
            }
            Ev::Chuck { .. } => self.start(Voice::new(Kind::Chuck, 0.09, 0.45, 0.9, 0.0)),
            Ev::Lunge { .. } => self.start(Voice::new(Kind::Rush, 0.3, 0.4, 1.0, 700.0)),
        }
    }
}

impl Synth for Tape {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr <= 0.0 {
            return;
        }
        self.take();
        let waggle = f32::from_bits(self.waggle.load(Ordering::Relaxed)).clamp(0.0, 1.0);
        let dt = 1.0 / sr;
        for frame in out.chunks_mut(channels) {
            self.t += dt as f64;
            let t = self.t as f32;
            let mut x = 0.0;
            for v in &mut self.voices {
                x += v.tick(&mut self.noise, sr);
            }
            // the wires' spatules ticking as he waggles: twice each swing of the head
            if waggle > 0.01 {
                self.tick_ph += 6.4 * dt;
                if self.tick_ph >= 1.0 {
                    self.tick_ph -= 1.0;
                    let hz = 3000.0 + 1500.0 * self.noise.uniform();
                    self.start(Voice::new(Kind::Click, 0.02, 0.15 * waggle, 1.0, hz));
                }
            }
            // the forest: drips off the moss, insects in the band of their song, air in the leaves
            self.next_drip -= dt;
            if self.next_drip <= 0.0 {
                self.next_drip = 0.4 + 2.5 * self.noise.uniform();
                let hz = 1400.0 + 1800.0 * self.noise.uniform();
                let near = 0.3 + 0.6 * self.noise.uniform();
                self.start(Voice::new(Kind::Drip, 0.09, 0.18, near, hz));
            }
            let wn = self.noise.white();
            let air = self.wind.low(self.pink.tick(wn), 380.0, sr) * 0.5;
            let swell = 0.5 + 0.5 * (t * 0.13).sin() * (t * 0.071).sin();
            let ins = self.insects.tick(wn, 4600.0, 0.25, sr).band
                * (0.6 + 0.4 * (TAU * 37.0 * t).sin())
                * swell
                * 0.025;
            x += air * 0.09 + ins;
            // the valves: a soft overload on loud things
            let y = (x * 2.6).tanh() / 1.5;
            // the tape, read at a wandering speed: the clockwork's slow wow and its flutter
            self.line[self.w] = y;
            let wow = 0.0025 * (TAU * 0.55 * t).sin() + 0.0008 * (TAU * 8.7 * t).sin();
            let lag = (24.0 + 20.0 * wow / 0.0033) * sr / 44100.0;
            let rp = self.w as f32 + LINE as f32 - lag.clamp(2.0, (LINE - 2) as f32);
            let i = rp.floor() as usize;
            let f = rp - rp.floor();
            let a = self.line[i % LINE];
            let b = self.line[(i + 1) % LINE];
            self.w = (self.w + 1) % LINE;
            let mut s = a + (b - a) * f;
            // its narrow band: the low rumble cut, the top rolled off near 7 kHz
            let lowcut = self.hp.low(s, 70.0, sr);
            s -= lowcut;
            s = self.band[0].low(s, 7000.0, sr);
            s = self.band[1].low(s, 9000.0, sr);
            // and the tape's hiss
            s += self.hiss.tick(self.noise.white(), 6000.0, 1.2, sr).band * 0.0035;
            let s = toy_kit::voice::settled(s) * 1.65;
            // the record level's knee: a pile of sounds at once never reaches full scale
            let s = if s.abs() > 0.3 {
                s.signum() * (0.3 + 0.24 * ((s.abs() - 0.3) / 0.24).tanh())
            } else {
                s
            };
            toy_kit::voice::put(frame, s, s);
        }
        self.voices.retain(|v| !v.done());
    }
}
