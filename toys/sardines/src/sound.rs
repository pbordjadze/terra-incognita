//! What you hear, as Prince Achmed was heard in 1926: the film was silent, and a theatre's orchestra played
//! Wolfgang Zeller's score live beside it, Zeller conducting, from a score with small pictures of the film
//! pasted in so he knew where to place each effect (SOURCES.md, *The sound*). So the sea is a small pit
//! orchestra in a hall, playing the bait ball as it happens. Muted strings are the ball: a slow figure in
//! six-eight going round under a held drone, their bows trembling and their mutes coming off as fear runs
//! through the shoal. A dolphin's whistle is the flute sliding up; a dolphin charging through, the clarinet
//! running up the scale. Each gannet's hit is the timpani under cloth sticks, as hard as it went in, the
//! reader's own with a touch of cymbal; the shark coming up is the basses' tremolo and the bass drum's roll.
//! A finger in the sky strikes the glockenspiel at once (Zeller's score had one "executed to measure"); a
//! finger in the water is the clarinet, held, its note as deep as the finger. All of it players, never quite
//! together or in tune, heard in the room, not off any record: there was none.

use std::sync::Arc;
use toy_kit::voice::analog::{Ladder, Vco, Wave};
use toy_kit::voice::{pan, semis, sine, soft, Ear, Glide, Noise, OnePole, Strike};
use toy_kit::Synth;

/// What the sound hears from the sea, set each frame.
#[derive(Default)]
pub struct Ears {
    /// How much of the shoal is frightened (0..1), and the shark's rise (0 cruising .. 1 in the ball).
    pub busy: Ear,
    pub deep: Ear,
    /// Counts since the sound last looked: gannets in (and the hardest of them, 0..1), the reader's own
    /// gannet in, dolphins' whistles and charges, fingers put down in the sky, shakes.
    pub hits: Ear,
    pub hard: Ear,
    pub mine: Ear,
    pub whistles: Ear,
    pub charges: Ear,
    pub sky: Ear,
    pub shakes: Ear,
    /// Where the finger in the sky went down (-1 left .. 1 right).
    pub sky_x: Ear,
    /// The finger in the water: how deep (0 at the surface .. 1 at the reef), below 0 when none.
    pub water: Ear,
}

impl Ears {
    /// Nothing heard yet, and no finger in the water.
    pub fn new() -> Ears {
        let e = Ears::default();
        e.water.set(-1.0);
        e
    }
}

/// The mode: D with a flat second and a raised third (Hijaz), the 1920s stage's shorthand for the East
/// (our choice: Zeller's own keys are not in the sources).
const MODE: [i32; 7] = [0, 1, 4, 5, 7, 8, 10];
const D4: f32 = 293.66;
/// The strings' figure, in steps of the mode, an eighth each: round and back, as the ball mills.
const FIGURE: [i32; 12] = [0, 2, 4, 2, 1, 0, -1, 0, 1, 2, 1, -2];
/// An eighth of a slow six-eight (s).
const EIGHTH: f32 = 0.27;

fn degree(step: i32) -> f32 {
    let o = step.div_euclid(7);
    semis(D4, (MODE[step.rem_euclid(7) as usize] + 12 * o) as f32)
}

/// A died-away level made exactly zero (wasm has no flush-to-zero for subnormal numbers).
fn fade(v: &mut f32, k: f32) {
    *v *= k;
    if *v < 1e-5 {
        *v = 0.0;
    }
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// The muted strings and the drone: three desks a little apart in tune, each its own bow.
#[derive(Default)]
struct Strings {
    desks: [Vco; 3],
    drone: [Vco; 2],
    bows: [f32; 3],
    lp: Ladder,
    step: usize,
    into: f32,
    hz: Glide,
}

impl Strings {
    fn tick(&mut self, busy: f32, sr: f32) -> f32 {
        self.into += 1.0 / sr;
        if self.into >= EIGHTH {
            self.into -= EIGHTH;
            self.step = (self.step + 1) % FIGURE.len();
        }
        // a player slides a little into each note
        let hz = self
            .hz
            .to(degree(FIGURE[self.step]) * 0.5, Glide::rate(0.03, sr));
        let mut s = 0.0;
        for (k, d) in self.desks.iter_mut().enumerate() {
            // tremolo bowing as the shoal takes fright: each desk at its own speed, never together
            self.bows[k] = (self.bows[k] + (5.0 + 1.3 * k as f32) / sr).fract();
            let trem = 1.0 - busy * 0.7 * (0.5 + 0.5 * sine(self.bows[k]));
            let cents = [-6.0, 0.0, 7.0][k];
            s += d.tick(Wave::Saw, hz * 2f32.powf(cents / 1200.0), sr) * trem;
        }
        let drone =
            self.drone[0].tick(Wave::Saw, 73.42, sr) + self.drone[1].tick(Wave::Saw, 110.3, sr);
        // the mutes on: a dark, close sound that opens as the ball is harried
        self.lp.tick(
            (s * 0.33 + drone * 0.3) * (0.35 + 0.65 * busy),
            700.0 + 2200.0 * busy,
            0.15,
            sr,
        ) * 0.13
    }
}

/// A wind player: the flute's slide or the clarinet's notes, breath and all.
#[derive(Default)]
struct Wind {
    vco: Vco,
    lp: Ladder,
    breath: OnePole,
    hz: Glide,
    amp: Glide,
    want: f32,
    target: f32,
    vib: f32,
    /// how long a slide to a new note takes (s)
    slide: f32,
}

impl Wind {
    /// `reed`: the clarinet's hollow square, else the flute's near-sine.
    fn tick(&mut self, reed: bool, noise: f32, sr: f32) -> f32 {
        let amp = self.amp.to(self.target, Glide::rate(0.04, sr));
        if amp == 0.0 {
            return 0.0;
        }
        let hz = self.hz.to(self.want, Glide::rate(self.slide.max(0.03), sr));
        self.vib = (self.vib + 5.2 / sr).fract();
        let hz = hz * (1.0 + 0.005 * sine(self.vib) * amp);
        let tone = if reed {
            self.lp
                .tick(self.vco.tick(Wave::Pulse(50), hz, sr), hz * 4.0, 0.1, sr)
        } else {
            self.vco.tick(Wave::Triangle, hz, sr)
        };
        // the breath across the mouthpiece, loudest as a note begins
        let air = noise - self.breath.low(noise, 2500.0, sr);
        (tone + air * 0.25) * amp
    }
}

/// A run up the mode, a note each `gap` seconds: notes left, the step it is on, seconds to the next.
#[derive(Default)]
struct Run {
    left: u32,
    step: i32,
    next: f32,
}

/// A struck instrument with a few partials (ratios to the fundamental and their levels).
struct Struck {
    env: Strike,
    phases: [f32; 3],
    hz: f32,
    level: f32,
}

impl Struck {
    fn new() -> Struck {
        Struck {
            env: Strike::default(),
            phases: [0.0; 3],
            hz: 0.0,
            level: 0.0,
        }
    }
    fn hit(&mut self, hz: f32, level: f32, decay: f32) {
        self.hz = hz;
        self.level = level;
        self.env.start(0.003, decay);
    }
    fn tick(&mut self, ratios: [f32; 3], amps: [f32; 3], sr: f32) -> f32 {
        if !self.env.sounding() {
            return 0.0;
        }
        let e = self.env.tick(sr) * self.level;
        let mut s = 0.0;
        for k in 0..3 {
            self.phases[k] = (self.phases[k] + self.hz * ratios[k] / sr).fract();
            s += sine(self.phases[k]) * amps[k];
        }
        s * e
    }
}

/// A glockenspiel bar's partials (a free bar: 1, 2.76, 5.40), and the timpani's (its tuned modes).
const BAR: ([f32; 3], [f32; 3]) = ([1.0, 2.756, 5.404], [1.0, 0.35, 0.12]);
const DRUM: ([f32; 3], [f32; 3]) = ([1.0, 1.504, 1.742], [1.0, 0.5, 0.3]);

/// The hall: four combs and two all-passes (Schroeder's form), a theatre's few hundred seats.
struct Hall {
    buf: Vec<f32>,
    /// each line's start in `buf`, its length, where it is, and its damping filter
    lines: [(usize, usize, usize, f32); 6],
}

const LINES: [f32; 6] = [0.0297, 0.0371, 0.0411, 0.0437, 0.005, 0.0017];

impl Hall {
    fn new() -> Hall {
        // room for each line at 96 kHz; the lengths are set for the rate in use
        let max: Vec<usize> = LINES.iter().map(|s| (s * 96_000.0) as usize + 1).collect();
        let mut lines = [(0, 1, 0, 0.0); 6];
        let mut at = 0;
        for (k, m) in max.iter().enumerate() {
            lines[k] = (at, *m, 0, 0.0);
            at += m;
        }
        Hall {
            buf: vec![0.0; at],
            lines,
        }
    }
    fn tick(&mut self, x: f32, sr: f32) -> f32 {
        let mut wet = 0.0;
        for (k, l) in self.lines.iter_mut().enumerate() {
            let len = ((LINES[k] * sr) as usize).clamp(1, l.1);
            l.2 %= len;
            let i = l.0 + l.2;
            let y = self.buf[i];
            if k < 4 {
                // a comb: its echo darkened as a hall's walls and seats take the highs
                l.3 += (y - l.3) * 0.45;
                self.buf[i] = x + l.3 * 0.78;
                wet += y;
            } else {
                let v = wet + y * 0.7;
                self.buf[i] = v;
                wet = y - v * 0.7;
            }
            if self.buf[i].abs() < 1e-12 {
                self.buf[i] = 0.0;
            }
            l.2 += 1;
        }
        wet * 0.25
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    busy: Glide,
    deep: Glide,
    strings: Strings,
    flute: Wind,
    clarinet: Wind,
    finger: Wind,
    run: Run,
    glock: [Struck; 3],
    glock_next: usize,
    timp: [Struck; 2],
    timp_next: usize,
    /// the cymbal's and the bass drum's levels, their filters, and the basses' bows
    cymbal: f32,
    cymbal_hp: OnePole,
    roll: f32,
    roll_lp: [OnePole; 2],
    basses: [Vco; 2],
    bass_bow: f32,
    hall: Hall,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Sound {
            ears,
            noise: Noise::new(0x051A_D1E5),
            busy: Glide::default(),
            deep: Glide::default(),
            strings: Strings::default(),
            flute: Wind::default(),
            clarinet: Wind::default(),
            finger: Wind::default(),
            run: Run::default(),
            glock: [Struck::new(), Struck::new(), Struck::new()],
            glock_next: 0,
            timp: [Struck::new(), Struck::new()],
            timp_next: 0,
            cymbal: 0.0,
            cymbal_hp: OnePole::default(),
            roll: 0.0,
            roll_lp: [OnePole::default(); 2],
            basses: [Vco::default(); 2],
            bass_bow: 0.0,
            hall: Hall::new(),
        }
    }

    /// What has happened since the last buffer, each cued at once.
    fn listen(&mut self) {
        let e = self.ears.clone();
        if e.sky.take() >= 1.0 {
            // the glockenspiel, high in the mode, by where the finger went down
            let x = clean(e.sky_x.get()).clamp(-1.0, 1.0);
            let step = 7 + ((x + 1.0) * 3.0).round() as i32;
            self.glock[self.glock_next].hit(degree(step) * 2.0, 0.5, 1.6);
            self.glock_next = (self.glock_next + 1) % self.glock.len();
        }
        let hits = e.hits.take();
        let hard = clean(e.hard.get()).clamp(0.0, 1.0);
        if hits >= 1.0 {
            // the timpani on D, or A when one is still ringing
            let hz = if self.timp_next == 0 { 73.42 } else { 110.0 };
            self.timp[self.timp_next].hit(hz, 0.35 + 0.55 * hard, 1.4);
            self.timp_next = (self.timp_next + 1) % 2;
        }
        if e.mine.take() >= 1.0 {
            self.cymbal = 0.35;
        }
        if e.whistles.take() >= 1.0 {
            // the flute slides up from the fifth to the octave and on
            self.flute.hz.v = degree(4);
            self.flute.want = degree(9);
            self.flute.slide = 0.25;
            self.flute.target = 0.55;
        }
        if e.charges.take() >= 1.0 && self.run.left == 0 {
            self.run = Run {
                left: 9,
                step: -3,
                next: 0.0,
            };
        }
        if e.shakes.take() >= 1.0 {
            self.roll = self.roll.max(0.6);
        }
        let water = clean(e.water.get());
        if water >= 0.0 {
            let step = 7 - (water.clamp(0.0, 1.0) * 9.0).round() as i32;
            if self.finger.target == 0.0 {
                // put down: speaks at once, on its note
                self.finger.hz.v = degree(step);
            }
            self.finger.want = degree(step);
            self.finger.target = 0.45;
        } else {
            self.finger.target = 0.0;
        }
    }

    /// The clarinet's run up the mode, a note each sixteenth.
    fn run(&mut self, sr: f32) {
        if self.run.left == 0 {
            return;
        }
        self.run.next -= 1.0 / sr;
        if self.run.next <= 0.0 {
            self.run.next = EIGHTH * 0.5;
            self.clarinet.want = degree(self.run.step);
            if self.clarinet.target == 0.0 {
                self.clarinet.hz.v = self.clarinet.want;
            }
            self.clarinet.target = 0.4;
            self.run.step += 1;
            self.run.left -= 1;
            if self.run.left == 0 {
                self.clarinet.target = 0.0;
            }
        }
    }

    /// The percussion and the basses, one sample.
    fn below(&mut self, n: f32, sr: f32) -> f32 {
        let mut s = 0.0;
        for t in &mut self.timp {
            // cloth sticks: a dull thud before the drum's note
            let thud = if t.env.age() < 0.02 { n * 0.3 } else { 0.0 };
            s += t.tick(DRUM.0, DRUM.1, sr) * 0.55 + thud * t.level;
        }
        if self.cymbal > 0.0 {
            s += (n - self.cymbal_hp.low(n, 4000.0, sr)) * self.cymbal;
            fade(&mut self.cymbal, (-1.0 / (0.3 * sr)).exp());
        }
        let deep = self.deep.v;
        let roll = self.roll.max(deep * 0.5);
        if roll > 0.0 {
            let r = self.roll_lp[0].low(n, 120.0, sr);
            s += self.roll_lp[1].low(r, 120.0, sr) * roll * 3.0;
            fade(&mut self.roll, (-1.0 / (1.2 * sr)).exp());
        }
        if deep > 0.01 {
            self.bass_bow = (self.bass_bow + 7.0 / sr).fract();
            let b = self.basses[0].tick(Wave::Saw, 36.71, sr)
                + self.basses[1].tick(Wave::Saw, 73.6, sr) * 0.6;
            s += b * deep * 0.12 * (0.6 + 0.4 * sine(self.bass_bow));
        }
        s
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.listen();
        let busy = clean(self.ears.busy.get()).clamp(0.0, 1.0);
        let deep = clean(self.ears.deep.get()).clamp(0.0, 1.0);
        let follow = Glide::rate(0.4, sr);
        // the pit's seating: violins to the left, winds in the middle, basses and drums to the right
        let (vl, vr) = pan(-0.5);
        let (pl, pr) = pan(0.4);
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let busy = self.busy.to(busy, follow);
            self.deep.to(deep, follow);
            let n = self.noise.white();
            let strings = self.strings.tick(busy, sr);
            self.run(sr);
            if self.flute.amp.v > 0.5 {
                self.flute.target = 0.0;
            }
            let winds = self.flute.tick(false, n, sr) * 0.08
                + self.clarinet.tick(true, n, sr) * 0.07
                + self.finger.tick(true, n, sr) * 0.06;
            let mut glock = 0.0;
            for g in &mut self.glock {
                glock += g.tick(BAR.0, BAR.1, sr) * 0.22;
            }
            let below = self.below(n, sr);
            let dry_l = strings * vl + winds * 0.7 + glock * 0.6 + below * pl;
            let dry_r = strings * vr + winds * 0.7 + glock * 0.8 + below * pr;
            let room = self.hall.tick((dry_l + dry_r) * 0.5, sr);
            let (l, r) = (soft((dry_l + room) * 1.2), soft((dry_r + room) * 1.2));
            toy_kit::voice::put(&mut out[f * channels..(f + 1) * channels], l, r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(buf: &[f32]) -> f32 {
        (buf.iter().map(|v| v * v).sum::<f32>() / buf.len() as f32).sqrt()
    }

    #[test]
    fn a_finger_in_the_sky_is_heard_in_the_next_buffer() {
        let run = |touch: bool| {
            let ears = Arc::new(Ears::default());
            ears.water.set(-1.0);
            let mut s = Sound::new(ears.clone());
            let mut buf = vec![0.0f32; 2 * 1024];
            s.render(&mut buf, 2, 48_000.0);
            if touch {
                ears.sky.add(1.0);
            }
            s.render(&mut buf, 2, 48_000.0);
            assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            rms(&buf)
        };
        let (with, without) = (run(true), run(false));
        assert!(with > 1.5 * without, "{with} {without}");
    }

    #[test]
    fn the_mode_is_hijaz_on_d() {
        assert!((degree(0) - D4).abs() < 1e-3);
        assert!((degree(7) - 2.0 * D4).abs() < 1e-2);
        assert!((degree(1) - semis(D4, 1.0)).abs() < 1e-3);
    }
}
