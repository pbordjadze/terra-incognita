//! The sound, as the Service de la Recherche's studio of 1968 made it for a two-minute cartoon: musique
//! concrète on quarter-inch tape, "bloops and gurgles, shimmers and swirls", and a flute (the studio's
//! composer's brother played one). Driven by the sea: the current is a tape loop of filtered noise whose
//! splice comes round every few seconds, louder the more the water moves; each patch of plankton greening
//! is a bloop, falling in pitch, into a tape echo, more of them the faster the bloom grows; the eddies are a
//! struck glass on a loop through a varispeed machine (the phonogène), coming round every second or two, its
//! pitch sliding as they turn, never held; a tap is a flute's
//! note and the plop of the iron going in; a stroke is tape spooled fast past the heads. All of it through
//! the tape's wow, hiss and soft saturation.

use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::voice::{pan, rest, settled, Ear, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

/// The flute's notes (Hz): a D major pentatonic over two octaves, as a cartoon's tune might take.
const FLUTE: [f32; 10] = [
    587.3, 659.3, 740.0, 880.0, 987.8, 1174.7, 1318.5, 1480.0, 1760.0, 1975.5,
];
/// The bloops' notes: the same mode, two octaves down.
const BLOOP: [f32; 6] = [146.8, 164.8, 185.0, 220.0, 246.9, 293.7];

#[derive(Default)]
pub struct Ears {
    /// the current (0..1), the bloom's growth (0..1), how much is in bloom (0..1), the eddies' swirl (0..1)
    pub flow: Ear,
    pub growth: Ear,
    pub bloom: Ear,
    pub swirl: Ear,
    /// taps not yet heard, and where the last one fell (0..1 across, 0..1 down)
    pub taps: Ear,
    /// a held finger's drops not yet heard
    pub drops: Ear,
    pub tap_x: Ear,
    pub tap_y: Ear,
    /// a stroke's speed now (0..1)
    pub stroke: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

const BLOOPS: usize = 6;
const ECHO: usize = 48_000;

#[derive(Default, Clone, Copy)]
struct Bloop {
    env: Strike,
    hz: f32,
    ph: f32,
    pan: f32,
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    sea_bp: Svf,
    flow: Glide,
    growth: Glide,
    swirl: Glide,
    stroke: Glide,
    loop_ph: f32,
    bloops: [Bloop; BLOOPS],
    next: usize,
    due: f32,
    glass_ph: [f32; 2],
    glass_speed: f32,
    glass: Strike,
    glass_due: f32,
    flute: Strike,
    flute_hz: f32,
    flute_ph: [f32; 2],
    flute_bp: Svf,
    plop: Strike,
    plop_ph: f32,
    spool: Svf,
    spool_ph: f32,
    wow_ph: f32,
    flutter_ph: f32,
    echo: Vec<[f32; 2]>,
    at: usize,
    echo_lp: [OnePole; 2],
    tape_lp: [OnePole; 2],
    hiss_lp: OnePole,
}

impl Voice {
    fn new(ears: Arc<Ears>) -> Voice {
        Voice {
            ears,
            noise: Noise::new(0x5AD0_C511),
            pink: Pink::default(),
            sea_bp: Svf::default(),
            flow: Glide::default(),
            growth: Glide::default(),
            swirl: Glide::default(),
            stroke: Glide::default(),
            loop_ph: 0.0,
            bloops: [Bloop::default(); BLOOPS],
            next: 0,
            due: 0.0,
            glass_ph: [0.0; 2],
            glass_speed: 1.0,
            glass: Strike::default(),
            glass_due: 0.5,
            flute: Strike::default(),
            flute_hz: FLUTE[0],
            flute_ph: [0.0; 2],
            flute_bp: Svf::default(),
            plop: Strike::default(),
            plop_ph: 0.0,
            spool: Svf::default(),
            spool_ph: 0.0,
            wow_ph: 0.0,
            flutter_ph: 0.0,
            echo: vec![[0.0; 2]; ECHO],
            at: 0,
            echo_lp: [OnePole::default(); 2],
            tape_lp: [OnePole::default(); 2],
            hiss_lp: OnePole::default(),
        }
    }

    /// A tap heard: a flute note for where it fell, and the plop of the iron.
    fn tap(&mut self) {
        let x = self.ears.tap_x.get().clamp(0.0, 1.0);
        let y = self.ears.tap_y.get().clamp(0.0, 1.0);
        let i = ((x * 0.6 + (1.0 - y) * 0.4) * (FLUTE.len() - 1) as f32).round() as usize;
        self.flute_hz = FLUTE[i.min(FLUTE.len() - 1)];
        self.flute.start(0.035, 1.6);
        self.plop.start(0.002, 0.35);
        self.plop_ph = 0.0;
    }

    fn bloop(&mut self) {
        let r = self.noise.uniform();
        let b = &mut self.bloops[self.next];
        self.next = (self.next + 1) % BLOOPS;
        b.hz = BLOOP[((r * BLOOP.len() as f32) as usize).min(BLOOP.len() - 1)]
            * if r > 0.7 { 2.0 } else { 1.0 };
        b.ph = 0.0;
        b.pan = (r * 7.31).fract() * 1.4 - 0.7;
        b.env.start(0.004, 0.45);
    }

    fn sample(&mut self, sr: f32, rates: (f32, f32)) -> (f32, f32) {
        let (slow, fast) = rates;
        let flow = self.flow.to(self.ears.flow.get().clamp(0.0, 1.0), slow);
        let growth = self.growth.to(self.ears.growth.get().clamp(0.0, 1.0), slow);
        let swirl = self.swirl.to(self.ears.swirl.get().clamp(0.0, 1.0), slow);
        let stroke = self.stroke.to(self.ears.stroke.get().clamp(0.0, 1.0), fast);
        // the tape's wow and flutter, on every pitch
        self.wow_ph = (self.wow_ph + 0.55 / sr).fract();
        self.flutter_ph = (self.flutter_ph + 7.3 / sr).fract();
        let speed =
            1.0 + 0.0035 * (self.wow_ph * TAU).sin() + 0.0008 * (self.flutter_ph * TAU).sin();

        // the current: a loop of filtered noise, its splice coming round every 3.7 s
        self.loop_ph = (self.loop_ph + speed / (3.7 * sr)).fract();
        let splice = 0.75 + 0.25 * (self.loop_ph * TAU).cos();
        let w = self.noise.white();
        let p = self.pink.tick(w);
        let centre = 260.0 + 420.0 * (0.5 + 0.5 * (self.loop_ph * TAU * 2.0).sin()) * (0.4 + flow);
        let sea = self.sea_bp.tick(p, centre * speed, 0.7, sr).band * (0.05 + 0.32 * flow) * splice;

        // the bloom's bloops, at a rate its growth gives
        self.due -= (0.4 + 9.0 * growth) / sr;
        if self.due <= 0.0 {
            self.due = 0.3 + self.noise.uniform();
            self.bloop();
        }
        let (mut bl, mut br) = (0.0, 0.0);
        for b in &mut self.bloops {
            if !b.env.sounding() {
                continue;
            }
            let fall = 1.0 - 0.55 * (b.env.age() / 0.14).min(1.0);
            let e = b.env.tick(sr);
            b.ph = (b.ph + b.hz * fall * speed / sr).fract();
            let s = (b.ph * TAU).sin() * e * 0.34;
            let (l, r) = pan(b.pan);
            bl += s * l;
            br += s * r;
        }

        // the eddies' glass, struck on its loop and played back on the varispeed machine: it comes round
        // every second or two and dies away, so it never stands as a held tone
        self.glass_due -= 1.0 / sr;
        if self.glass_due <= 0.0 {
            self.glass_due = 1.1 + 1.4 * self.noise.uniform();
            if swirl > 0.05 {
                self.glass.start(0.006, 0.9);
            }
        }
        let want = 0.75 + 0.45 * swirl + 0.08 * (self.loop_ph * TAU * 3.0).sin();
        self.glass_speed += (want - self.glass_speed) * 0.00004;
        let ge = self.glass.tick(sr);
        let mut glass = 0.0;
        for (i, r) in [1.0, 2.76].iter().enumerate() {
            self.glass_ph[i] =
                (self.glass_ph[i] + 311.0 * r * self.glass_speed * speed / sr).fract();
            glass += (self.glass_ph[i] * TAU).sin() / (1.0 + i as f32 * 2.5);
        }
        let glass = glass * swirl * 0.05 * ge;

        // the flute and the plop
        let fa = if self.flute.sounding() {
            self.flute.age()
        } else {
            0.0
        };
        let fe = self.flute.tick(sr);
        let vib = 1.0 + 0.006 * (fa * TAU * 5.2).sin() * (fa * 2.0).min(1.0);
        self.flute_ph[0] = (self.flute_ph[0] + self.flute_hz * vib * speed / sr).fract();
        self.flute_ph[1] = (self.flute_ph[1] + 2.0 * self.flute_hz * vib * speed / sr).fract();
        let breath = self.flute_bp.tick(w, self.flute_hz, 0.25, sr).band;
        let flute = fe
            * ((self.flute_ph[0] * TAU).sin() * 0.8
                + (self.flute_ph[1] * TAU).sin() * 0.12
                + breath * 0.5)
            * 0.3;
        let pe = self.plop.tick(sr);
        let pa = if self.plop.sounding() {
            self.plop.age()
        } else {
            1.0
        };
        let ph = 170.0 * (1.0 - 0.6 * (pa / 0.15).min(1.0));
        self.plop_ph = (self.plop_ph + ph / sr).fract();
        let plop = (self.plop_ph * TAU).sin() * pe * 0.35;

        // tape spooled past the heads under a stroke
        self.spool_ph = (self.spool_ph + (60.0 + 260.0 * stroke) / sr).fract();
        let chirp = 400.0 + 2600.0 * stroke * (0.7 + 0.3 * (self.spool_ph * TAU).sin());
        let spool = self.spool.tick(w, chirp, 0.35, sr).band * stroke * 0.5;

        // the echo: a second tape machine's heads, a third of a second on, darkened each time round
        let back = (self.at + ECHO - (sr * 0.33) as usize % ECHO) % ECHO;
        let e = self.echo[back];
        let el = self.echo_lp[0].low(e[0], 2400.0, sr);
        let er = self.echo_lp[1].low(e[1], 2400.0, sr);
        let dry_l = sea + bl + glass + flute + plop + spool;
        let dry_r = sea + br + glass * 0.9 + flute * 0.9 + plop + spool * 0.8;
        self.echo[self.at] = [
            settled(bl * 0.9 + flute * 0.4 + er * 0.42),
            settled(br * 0.9 + flute * 0.4 + el * 0.42),
        ];
        self.at = (self.at + 1) % ECHO;
        let hiss = self.hiss_lp.low(w, 6000.0, sr) * 0.006;
        let l = self.tape_lp[0].low(dry_l + el * 0.55 + hiss, 9000.0, sr);
        let r = self.tape_lp[1].low(dry_r + er * 0.55 + hiss, 9000.0, sr);
        (rest((l * 0.9).tanh() * 1.05), rest((r * 0.9).tanh() * 1.05))
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if self.ears.taps.take() > 0.0 {
            self.tap();
        } else if self.ears.drops.take() > 0.0 {
            // a drop: the plop alone, smaller
            self.plop.start(0.002, 0.2);
            self.plop_ph = 0.0;
        }
        let rates = (Glide::rate(0.6, sr), Glide::rate(0.05, sr));
        for frame in out.chunks_mut(channels.max(1)) {
            let (l, r) = self.sample(sr, rates);
            toy_kit::voice::put(frame, l, r);
        }
    }
}
