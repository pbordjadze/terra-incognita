//! The sound, as a short made in Lima in the early 1980s carried it: everything on the 35 mm print's
//! optical track (its highs rolled off, the grain's hiss), the effects made by hand and the music a quena's.
//! Driven by the bridge:
//!   the cables creak: fibre slipping on fibre where they wrap the anchor stones and pass through the ties,
//!     a train of small slips through a resonance whose pitch is the cable's tension (as a string's is, by
//!     its square root: haul it in and it creaks higher), louder the more the bridge moves; hauling on a
//!     cable makes it creak at once
//!   the wind in the gorge, rising and whistling higher with its speed, so a gust is heard coming
//!   a cable near parting: fibres popping in the braid, faster and louder the nearer it is, and its creak
//!     drawn out into a groan
//!   a gust on its way: the rush of it coming up the gorge from the right, swelling until it arrives
//!   the river far below, a steady low roar thinned by the height
//!   his steps on the mat; a cable parting, a crack and the whip of its ends; the bundle's fall, the air
//!     past it, and a small splash long after; a quena's phrase when a crossing is made, and a slower,
//!     falling one when it is lost

use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::voice::optical::Track;
use toy_kit::voice::{fall, pan, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// What the bridge tells the sound.
#[derive(Default)]
pub struct Ears {
    /// the wind at the bridge, m/s
    pub wind: Ear,
    /// the floor's and the handrails' pull, kN
    pub floor_kn: Ear,
    pub rail_kn: Ear,
    /// how fast the bridge moves (m/s, the deck's), and a haul being made (0..1)
    pub motion: Ear,
    pub haul: Ear,
    /// how near the cables are to parting (0 an ordinary pull, 1 about to part), and a gust coming up the
    /// gorge (0 none, 1 strong and about to arrive)
    pub strain: Ear,
    pub coming: Ear,
    /// events: a step (its weight), a cable parting, the bundle going over, its splash, a crossing made,
    /// a crossing lost
    pub step: Ear,
    pub snap: Ear,
    pub drop: Ear,
    pub splash: Ear,
    pub made: Ear,
    pub lost: Ear,
    /// a finger came down off the stones (a pebble's knock: "not there") or took hold of one (its scrape on
    /// the earth)
    pub tap: Ear,
    pub grip: Ear,
    /// how much of the toy's sound plays (the shell's quiet)
    pub on: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A creaking cable: slips at random moments, each a click into two resonances.
#[derive(Default, Clone, Copy)]
struct Creak {
    next: f32,
    res: [Svf; 2],
    hz: Glide,
    pan: f32,
}

/// The quena: a breathy flute, its notes from a pentatonic phrase.
#[derive(Default, Clone, Copy)]
struct Quena {
    phase: f32,
    note: usize,
    t: f32,
    phrase: usize,
    playing: bool,
    breath: OnePole,
}

/// The whole mix's level into the soft limit, set for about -16 LUFS with the gorge at its usual wind.
const LEVEL: f32 = 3.0;

/// Two phrases in a pentatonic minor (A C D E G), as degrees above A4: inside a quena's range, which
/// starts at G4 (drawn: the phrases are made up, not any song).
const MADE: [(f32, f32); 6] = [
    (7.0, 0.22),
    (10.0, 0.22),
    (12.0, 0.45),
    (10.0, 0.22),
    (7.0, 0.22),
    (12.0, 0.9),
];
const LOST: [(f32, f32); 5] = [(12.0, 0.5), (10.0, 0.5), (7.0, 0.5), (5.0, 0.7), (0.0, 1.4)];

struct Voice {
    e: Arc<Ears>,
    n: Noise,
    pink: Pink,
    wind_bp: Svf,
    wind_lo: OnePole,
    gust: Glide,
    river: [OnePole; 2],
    creaks: [Creak; 3],
    step_t: f32,
    step_w: f32,
    step_lo: OnePole,
    snap_t: f32,
    drop_t: f32,
    splash_t: f32,
    splash_lo: OnePole,
    quena: Quena,
    track: Track,
    on: Glide,
    motion: Glide,
    haul: Glide,
    strain: Glide,
    coming: Glide,
    pop_next: f32,
    pop_t: f32,
    pop_bp: Svf,
    coming_bp: Svf,
    tap_t: f32,
    tap_res: [Svf; 2],
    grip_t: f32,
    grip_lo: OnePole,
}

impl Voice {
    fn new(e: Arc<Ears>) -> Voice {
        let mut creaks = [Creak::default(); 3];
        for (k, c) in creaks.iter_mut().enumerate() {
            c.pan = [-0.5, 0.1, 0.6][k];
            c.hz.v = 140.0;
        }
        Voice {
            e,
            n: Noise::new(0x0e5c),
            pink: Pink::default(),
            wind_bp: Svf::default(),
            wind_lo: OnePole::default(),
            gust: Glide::default(),
            river: [OnePole::default(); 2],
            creaks,
            step_t: 9.0,
            step_w: 0.0,
            step_lo: OnePole::default(),
            snap_t: 9.0,
            drop_t: 9.0,
            splash_t: 9.0,
            splash_lo: OnePole::default(),
            quena: Quena::default(),
            track: Track::new(6500.0, 0.004),
            on: Glide { v: 1.0 },
            motion: Glide::default(),
            haul: Glide::default(),
            strain: Glide::default(),
            coming: Glide::default(),
            pop_next: 0.0,
            pop_t: 9.0,
            pop_bp: Svf::default(),
            coming_bp: Svf::default(),
            tap_t: 9.0,
            tap_res: [Svf::default(); 2],
            grip_t: 9.0,
            grip_lo: OnePole::default(),
        }
    }

    /// Takes the events the bridge has sent since the last block.
    fn events(&mut self) {
        let s = self.e.step.take();
        if s > 0.0 {
            self.step_t = 0.0;
            self.step_w = (s / 100.0).min(1.5);
        }
        if self.e.tap.take() > 0.0 {
            self.tap_t = 0.0;
        }
        if self.e.grip.take() > 0.0 {
            self.grip_t = 0.0;
        }
        if self.e.snap.take() > 0.0 {
            self.snap_t = 0.0;
        }
        if self.e.drop.take() > 0.0 {
            self.drop_t = 0.0;
        }
        if self.e.splash.take() > 0.0 {
            self.splash_t = 0.0;
        }
        if self.e.made.take() > 0.0 {
            self.quena = Quena {
                phrase: 0,
                playing: true,
                ..Quena::default()
            };
        }
        if self.e.lost.take() > 0.0 {
            self.quena = Quena {
                phrase: 1,
                playing: true,
                ..Quena::default()
            };
        }
    }

    fn wind(&mut self, sr: f32) -> f32 {
        let v = self.gust.to(self.e.wind.get().abs(), Glide::rate(0.3, sr));
        let w = self.pink.tick(self.n.white());
        // the gorge's wind: a whistle that rises with its speed, over a broad rush
        let hz = 180.0 + 42.0 * v;
        let band = self.wind_bp.tick(w, hz, 0.35, sr).band;
        let rush = self.wind_lo.low(w, 300.0 + 30.0 * v, sr);
        let level = (v / 16.0).min(1.4);
        (band * 0.7 + rush * 0.5) * level * level * 0.5
    }

    fn river(&mut self, sr: f32) -> f32 {
        let w = self.n.white();
        let lo = self.river[0].low(w, 220.0, sr);
        let lo2 = self.river[1].low(lo, 120.0, sr);
        lo2 * 0.55 + w * 0.004
    }

    fn creaks(&mut self, sr: f32) -> (f32, f32) {
        let motion = self.motion.to(self.e.motion.get(), Glide::rate(0.2, sr));
        let haul = self.haul.to(self.e.haul.get(), Glide::rate(0.05, sr));
        let floor = self.e.floor_kn.get().max(0.05);
        let rail = self.e.rail_kn.get().max(0.05);
        // a string's pitch goes as the root of its pull: about 120 Hz at 2 kN (the scale drawn)
        let tones = [
            120.0 * (floor / 2.0).sqrt(),
            120.0 * (floor / 2.0).sqrt() * 1.06,
            160.0 * (rail / 2.0).sqrt(),
        ];
        // slips come faster the more the fibres move against each other
        let pull = self.strain.v;
        let rate = (motion * 18.0 + haul * 60.0 + pull * 50.0).min(110.0);
        let (mut l, mut r) = (0.0, 0.0);
        for (k, c) in self.creaks.iter_mut().enumerate() {
            let hz = c.hz.to(tones[k].clamp(40.0, 900.0), Glide::rate(0.05, sr));
            c.next -= 1.0 / sr;
            let mut x = 0.0;
            if rate > 0.5 && c.next <= 0.0 {
                x = 0.5 + self.n.uniform();
                c.next = (0.3 + self.n.uniform() * 1.4) / rate;
            }
            let a = c.res[0].tick(x, hz, 0.04, sr).band;
            let b = c.res[1].tick(x, hz * 2.31, 0.08, sr).band;
            let y = (a + 0.5 * b) * (0.25 + 0.5 * (motion * 2.0 + haul + pull).min(1.4));
            let (pl, pr) = pan(c.pan);
            l += y * pl;
            r += y * pr;
        }
        (l * 0.35, r * 0.35)
    }

    /// A cable near parting: single fibres giving in the braid, a dry tick each, coming faster the nearer
    /// it is (none at an ordinary pull).
    fn pops(&mut self, sr: f32) -> f32 {
        let k = self
            .strain
            .to(self.e.strain.get().clamp(0.0, 1.0), Glide::rate(0.05, sr));
        let rate = 45.0 * k * k;
        self.pop_next -= 1.0 / sr;
        if rate > 0.3 && self.pop_next <= 0.0 {
            self.pop_t = 0.0;
            self.pop_next = (0.2 + self.n.uniform() * 1.6) / rate;
        }
        let mut x = 0.0;
        if self.pop_t < 0.02 {
            x = self.n.white() * fall(self.pop_t, 0.003);
            self.pop_t += 1.0 / sr;
        }
        let y = self.pop_bp.tick(x, 2400.0, 0.5, sr).band;
        y * (0.4 + 0.8 * k)
    }

    /// A gust coming up the gorge: a rush from the right that swells as it nears.
    fn coming(&mut self, sr: f32) -> f32 {
        let c = self
            .coming
            .to(self.e.coming.get().clamp(0.0, 1.0), Glide::rate(0.2, sr));
        if c < 1e-4 {
            return 0.0;
        }
        let w = self.n.white();
        let y = self.coming_bp.tick(w, 500.0 + 500.0 * c, 0.5, sr).band;
        y * c * c * 0.22
    }

    fn hits(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let mut y = 0.0;
        // a step on the mat: a soft thump and the sticks' rattle
        if self.step_t < 0.4 {
            let th = (TAU * 70.0 * self.step_t).sin() * fall(self.step_t, 0.05);
            let rattle = self.n.white() * fall(self.step_t, 0.02);
            y += self.step_lo.low(th + rattle * 0.5, 900.0, sr) * 0.35 * self.step_w;
            self.step_t += dt;
        }
        // a cable parting: a crack, then the whip of its ends through the air
        if self.snap_t < 2.0 {
            let crack = self.n.white() * fall(self.snap_t, 0.03);
            let whip =
                self.n.white() * fall(self.snap_t, 0.5) * (1.0 - fall(self.snap_t, 0.05)) * 0.2;
            y += (crack + whip) * 0.7;
            self.snap_t += dt;
        }
        // the bundle's fall: the air past it, and its splash far below a while later
        if self.drop_t < 2.2 {
            let w = self.n.white() * (self.drop_t / 2.2) * 0.12;
            y += w * fall(self.drop_t, 3.0);
            self.drop_t += dt;
        }
        if self.splash_t < 1.5 {
            let s = self.n.white() * fall(self.splash_t, 0.25);
            y += self.splash_lo.low(s, 700.0, sr) * 0.5;
            self.splash_t += dt;
        }
        y
    }

    /// The answers to a finger: a pebble knocked on a pebble, twice, for a touch off the stones; the
    /// grate of a stone shifted on earth for one that takes hold.
    fn touches(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let mut y = 0.0;
        if self.tap_t < 0.3 {
            let t = self.tap_t;
            let click = |at: f32| {
                if (t - at) >= 0.0 && (t - at) < 0.002 {
                    1.0
                } else {
                    0.0
                }
            };
            let x = click(0.0) + 0.6 * click(0.07);
            let a = self.tap_res[0].tick(x, 1250.0, 0.03, sr).band;
            let b = self.tap_res[1].tick(x, 2900.0, 0.05, sr).band;
            y += (a + 0.5 * b) * 0.9;
            self.tap_t += dt;
        }
        if self.grip_t < 0.35 {
            let g = self.n.white() * fall(self.grip_t, 0.12) * (self.grip_t / 0.01).min(1.0);
            let grain = if self.n.uniform() < 0.02 { 1.0 } else { 0.0 };
            y += self.grip_lo.low(g + grain, 600.0, sr) * 0.9;
            self.grip_t += dt;
        }
        y
    }

    fn quena(&mut self, sr: f32) -> f32 {
        let q = &mut self.quena;
        if !q.playing {
            return 0.0;
        }
        let phrase: &[(f32, f32)] = if q.phrase == 0 { &MADE } else { &LOST };
        let Some(&(deg, len)) = phrase.get(q.note) else {
            q.playing = false;
            return 0.0;
        };
        let hz = 440.0 * 2f32.powf(deg / 12.0);
        let vib = 1.0 + 0.006 * (TAU * 5.5 * q.t).sin() * (q.t / 0.2).min(1.0);
        q.phase = settled((q.phase + hz * vib / sr).fract());
        let env =
            (q.t / 0.04).min(1.0) * (1.0 - ((q.t - len * 0.85) / (len * 0.15)).clamp(0.0, 1.0));
        let tone = (TAU * q.phase).sin() + 0.12 * (TAU * 2.0 * q.phase).sin();
        let breath = q.breath.low(self.n.white(), 2500.0, sr) * 0.35;
        q.t += 1.0 / sr;
        if q.t >= len {
            q.t = 0.0;
            q.note += 1;
        }
        (tone + breath) * env * 0.16
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr <= 0.0 {
            return;
        }
        self.events();
        for frame in out.chunks_mut(channels) {
            let on = self
                .on
                .to(self.e.on.get().clamp(0.0, 1.0), Glide::rate(0.1, sr));
            let wind = self.wind(sr);
            let river = self.river(sr) * 0.3;
            let (mut cl, mut cr) = self.creaks(sr);
            let pops = self.pops(sr);
            let coming = self.coming(sr);
            cl += pops * 0.6 + coming * 0.3;
            cr += pops * 0.6 + coming * 1.2;
            let hits = self.hits(sr) + self.touches(sr);
            let q = self.quena(sr);
            let mono = wind + river + hits + q;
            // all of it on one optical track (mono, as a 35 mm print's was), opened out a little for the
            // creaks' places
            let m = self.track.tick(mono + 0.5 * (cl + cr), sr);
            let l = soft(rest(m + 0.25 * (cl - cr)) * LEVEL) * on;
            let r = soft(rest(m - 0.25 * (cl - cr)) * LEVEL) * on;
            put(frame, l, r);
        }
    }
}
