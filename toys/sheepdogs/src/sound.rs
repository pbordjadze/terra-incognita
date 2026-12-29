//! The sound: the cinema's organ, as an organist at a picture house of 1925 played to the cartoon in the
//! Pathé Pictorial. Jerry's films were silent; the Capitol in Cardiff, where Griffiths and Bilby were
//! projectionists, had an organ by S. Dalladay of Hastings. The organist follows the screen (`SOURCES.md`
//! says what is attested and what is ours): an underscore of hymn-tune chords on the flutes that hurries
//! when the dogs run, the handlers' whistles played on the piccolo (each its own, the commands real ones:
//! a rise for "walk up", a falling note "lie down", the two flanks' calls), every frightened sheep a bleat
//! on the vox humana with the tremulant on and shaken, a soft note on the
//! diapason for every sheep penned, climbing; the count-in on the pedal, a cadence for a round, a fanfare
//! for the match. Under it the hall's air and the projector running.
//!
//! The pipes are wavetables (one a rank, made once), a fixed pool of notes, and the hall a few combs and
//! all-passes made for the device's rate in `prepare`: nothing is allocated on the audio thread.

use crate::game::Cue;
use std::sync::{Arc, Mutex};
use toy_kit::rounds::{Event, Outcome};
use toy_kit::voice::{fall, pan, rest, settled, soft, Noise, OnePole};
use toy_kit::Synth;

/// What the toy hands the organist.
#[derive(Clone, Copy, Debug)]
enum Hit {
    /// a handler's whistle: seat, and which call (0 walk up, 1 lie down, 2 come bye, 3 away)
    Whistle(usize, u8),
    Bleat {
        hard: f32,
        pan: f32,
    },
    Penned {
        seat: usize,
        count: usize,
    },
    Beat(u32),
    Go,
    Point(Option<usize>),
    Won(Option<usize>),
}

const MAX_HITS: usize = 48;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    run: [f32; 2],
    fright: f32,
    playing: bool,
}

/// The toy's side: cues in, the synth out.
#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    /// when each seat last whistled, and its last flank (the toy's clock is not needed: counted in cues)
    last: [f32; 2],
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                hits: Vec::with_capacity(MAX_HITS),
                ..Default::default()
            })),
            last: [0.0; 2],
        }
    }
}

impl Sound {
    fn push(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }

    pub fn hear(&mut self, c: &Cue) {
        match *c {
            Cue::Took(k) => self.push(Hit::Whistle(k, 0)),
            Cue::Lie(k) => self.push(Hit::Whistle(k, 1)),
            Cue::Flock(crate::flock::Event::Bleat { hard, x, .. }) => self.push(Hit::Bleat {
                hard: hard as f32,
                pan: x as f32 * 0.7,
            }),
            Cue::Flock(crate::flock::Event::Penned { seat, count }) => {
                self.push(Hit::Penned { seat, count })
            }
            Cue::Match(Event::Beat(b)) => self.push(Hit::Beat(b)),
            Cue::Match(Event::Go) | Cue::Sudden => self.push(Hit::Go),
            Cue::Match(Event::Point(o)) => self.push(Hit::Point(seat_of(o))),
            Cue::Match(Event::Won(o)) => self.push(Hit::Won(seat_of(o))),
            _ => {}
        }
    }

    /// The dogs' speeds (m/s) and flanks (-1..1), the flock's fright, whose dogs are players', whether a
    /// round is on. A dog swinging hard round the flock under its player's finger gets its flank's whistle.
    pub fn set(&mut self, run: [f32; 2], flank: [f32; 2], fright: f32, mine: [bool; 2], on: bool) {
        for k in 0..2 {
            self.last[k] = (self.last[k] - 1.0 / 60.0).max(0.0);
            if mine[k] && on && flank[k].abs() > 0.8 && run[k] > 6.0 && self.last[k] <= 0.0 {
                // (a swing counter-clockwise round the flock is "away", clockwise "come bye")
                self.push(Hit::Whistle(k, if flank[k] > 0.0 { 3 } else { 2 }));
                self.last[k] = 1.6;
            }
        }
        if let Ok(mut s) = self.shared.lock() {
            s.run = run;
            s.fright = fright;
            s.playing = on;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Organ::new(self.shared.clone()))
    }
}

fn seat_of(o: Outcome) -> Option<usize> {
    match o {
        Outcome::Seat(k) => Some(k),
        _ => None,
    }
}

/// The ranks: 0 tibia (the cinema organ's big flute), 1 diapason, 2 vox humana, 3 piccolo, 4 bourdon.
const RANKS: usize = 5;
const TABLE: usize = 2048;

fn table(harm: &[f32]) -> Vec<f32> {
    let mut t: Vec<f32> = (0..=TABLE)
        .map(|i| {
            let x = i as f32 / TABLE as f32 * std::f32::consts::TAU;
            harm.iter()
                .enumerate()
                .map(|(h, a)| a * ((h + 1) as f32 * x).sin())
                .sum()
        })
        .collect();
    let peak = t.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-6);
    t.iter_mut().for_each(|v| *v /= peak);
    t
}

#[derive(Clone, Copy, Default)]
struct Note {
    on: bool,
    rank: usize,
    hz: f32,
    /// where the pitch glides to, and how fast (a whistle's slur)
    to: f32,
    glide: f32,
    gain: f32,
    pan: f32,
    age: f32,
    /// how long it is held before the release (s)
    hold: f32,
    phase: f32,
    /// a bleat's shake: its rate (Hz) and depth
    shake: f32,
    level: f32,
}

const NOTES: usize = 28;

struct Comb {
    buf: Vec<f32>,
    i: usize,
    fb: f32,
    damp: OnePole,
}

impl Comb {
    fn tick(&mut self, x: f32, sr: f32) -> f32 {
        let y = self.buf[self.i];
        let d = self.damp.low(y, 3200.0, sr);
        self.buf[self.i] = rest(settled(x + d * self.fb));
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}

struct Allpass {
    buf: Vec<f32>,
    i: usize,
}

impl Allpass {
    fn tick(&mut self, x: f32) -> f32 {
        let b = self.buf[self.i];
        let y = -x * 0.5 + b;
        self.buf[self.i] = rest(settled(x + b * 0.5));
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}

/// The organist's underscore: a hymn tune's chords in G, a bar each, a melody note a beat.
const CHORDS: [[f32; 3]; 8] = [
    [0.0, 4.0, 7.0],
    [5.0, 9.0, 12.0],
    [7.0, 11.0, 14.0],
    [0.0, 4.0, 7.0],
    [-3.0, 0.0, 4.0],
    [5.0, 9.0, 12.0],
    [2.0, 7.0, 11.0],
    [7.0, 11.0, 14.0],
];
const G: f32 = 196.0;

fn semi(hz: f32, s: f32) -> f32 {
    hz * (s / 12.0).exp2()
}

struct Organ {
    shared: Arc<Mutex<Shared>>,
    ranks: [Vec<f32>; RANKS],
    notes: [Note; NOTES],
    combs: Vec<Comb>,
    alls: Vec<Allpass>,
    rate: f32,
    noise: Noise,
    air: OnePole,
    clatter: OnePole,
    trem: f32,
    /// the underscore: where in its bar, which bar, the melody's last step
    beat: f32,
    bar: usize,
    step: usize,
    mel: f32,
    run: f32,
    fright: f32,
    playing: bool,
    proj: f32,
    hits: Vec<Hit>,
}

impl Organ {
    fn new(shared: Arc<Mutex<Shared>>) -> Organ {
        let mut o = Organ {
            shared,
            ranks: [
                table(&[1.0, 0.08, 0.12, 0.02]),
                table(&[1.0, 0.55, 0.35, 0.22, 0.14, 0.09, 0.06, 0.04]),
                table(&[0.5, 0.7, 0.9, 0.6, 0.5, 0.35, 0.3, 0.2, 0.15, 0.1]),
                table(&[1.0, 0.04, 0.03]),
                table(&[1.0, 0.0, 0.25, 0.0, 0.08]),
            ],
            notes: [Note::default(); NOTES],
            combs: Vec::new(),
            alls: Vec::new(),
            rate: 0.0,
            noise: Noise::new(1873),
            air: OnePole::default(),
            clatter: OnePole::default(),
            trem: 0.0,
            beat: 0.0,
            bar: 0,
            step: 0,
            mel: 7.0,
            run: 0.0,
            fright: 0.0,
            playing: false,
            proj: 0.0,
            hits: Vec::with_capacity(MAX_HITS),
        };
        o.prepare(48_000.0);
        o
    }

    #[allow(clippy::too_many_arguments)] // a note is all of these, as the organist draws a stop and plays
    fn play(&mut self, rank: usize, hz: f32, to: f32, glide: f32, gain: f32, pan: f32, hold: f32) {
        // a free note, or the quietest
        let i = (0..NOTES).find(|&i| !self.notes[i].on).unwrap_or_else(|| {
            (0..NOTES)
                .min_by(|&a, &b| self.notes[a].level.total_cmp(&self.notes[b].level))
                .unwrap_or(0)
        });
        self.notes[i] = Note {
            on: true,
            rank,
            hz,
            to,
            glide,
            gain,
            pan,
            age: 0.0,
            hold,
            phase: self.noise.uniform(),
            shake: 0.0,
            level: 0.0,
        };
    }

    fn whistle(&mut self, k: usize, call: u8) {
        // each handler's own whistle: the bottom one higher, a little left; the top one lower, right
        let base = if k == 0 { 2300.0 } else { 1750.0 };
        let p = if k == 0 { -0.35 } else { 0.35 };
        match call {
            // walk up: a quick rise
            0 => self.play(3, base * 0.8, base * 1.15, 18.0, 0.16, p, 0.18),
            // lie down: one long note, falling away
            1 => self.play(3, base * 1.05, base * 0.86, 3.0, 0.15, p, 0.55),
            // come bye: two notes, low then high
            2 => {
                self.play(3, base * 0.9, base * 0.9, 0.0, 0.14, p, 0.1);
                self.play(3, base * 1.2, base * 1.25, 6.0, 0.14, p, 0.16);
            }
            // away: high, then a fall
            _ => {
                self.play(3, base * 1.2, base * 1.2, 0.0, 0.14, p, 0.1);
                self.play(3, base * 1.05, base * 0.8, 7.0, 0.14, p, 0.2);
            }
        }
    }

    fn hit(&mut self, h: Hit) {
        match h {
            Hit::Whistle(k, c) => self.whistle(k, c),
            Hit::Bleat { hard, pan } => {
                let hz = 300.0 + 60.0 * self.noise.uniform();
                self.play(2, hz, hz * 0.86, 2.0, 0.08 + 0.07 * hard, pan, 0.38);
                if let Some(n) = self.notes.iter_mut().rev().find(|n| n.on && n.rank == 2) {
                    n.shake = 7.5 + 2.0 * hard;
                }
            }
            Hit::Penned { seat, count } => {
                // climbing the scale toward the round, in the seat's own octave
                let deg = [
                    0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0, 14.0, 16.0, 17.0, 19.0,
                ];
                let s = deg[count.min(deg.len() - 1)];
                let base = if seat == 0 { G * 2.0 } else { G };
                let hz = semi(base, s);
                self.play(
                    1,
                    hz,
                    hz,
                    0.0,
                    0.1,
                    if seat == 0 { -0.3 } else { 0.3 },
                    0.35,
                );
            }
            Hit::Beat(b) => {
                let hz = semi(G * 0.25, if b == 1 { 7.0 } else { 0.0 });
                self.play(4, hz, hz, 0.0, 0.32, 0.0, 0.45);
                self.play(1, hz * 4.0, hz * 4.0, 0.0, 0.06, 0.0, 0.3);
            }
            Hit::Go => {
                for s in [0.0, 4.0, 7.0, 12.0] {
                    let hz = semi(G, s);
                    self.play(1, hz, hz, 0.0, 0.07, 0.0, 0.5);
                }
                self.play(3, 1900.0, 2600.0, 20.0, 0.12, 0.0, 0.25);
                self.bar = 0;
                self.beat = 0.0;
            }
            Hit::Point(w) => self.cadence(w, false),
            Hit::Won(w) => self.cadence(w, true),
        }
    }

    /// A round's end: the dominant to the tonic (a match's, the whole tune's last line, louder and longer);
    /// a draw hangs on the dominant.
    fn cadence(&mut self, w: Option<usize>, whole: bool) {
        let hold = if whole { 1.8 } else { 0.9 };
        let g = if whole { 0.075 } else { 0.06 };
        let top = match w {
            Some(0) => 12.0,
            Some(_) => 0.0,
            None => 7.0,
        };
        for s in [0.0, 4.0, 7.0] {
            let hz = semi(G, s + top);
            self.play(1, hz, hz, 0.0, g, 0.0, hold);
            self.play(0, hz * 0.5, hz * 0.5, 0.0, g, 0.0, hold);
        }
        if w.is_some() {
            self.play(4, G * 0.25, G * 0.25, 0.0, 0.3, 0.0, hold);
        }
        if whole {
            // the winner's handler whistles his dog in
            if let Some(k) = w {
                self.whistle(k, 0);
            }
        }
        self.beat = -hold;
    }

    /// The underscore moves on a beat: the melody a step along the chord, the bass at each bar.
    fn underscore(&mut self, dt: f32) {
        // the organist's tempo follows the dogs: an andante while they watch, a gallop when they run
        let bps = 1.25 + (self.run / 12.0).min(1.0) * 2.2;
        self.beat += dt * bps;
        if self.beat < 1.0 {
            return;
        }
        self.beat -= 1.0;
        self.step += 1;
        if self.step.is_multiple_of(4) {
            self.bar = (self.bar + 1) % CHORDS.len();
            let c = CHORDS[self.bar];
            let bass = semi(G * 0.5, c[0] - 12.0 * f32::from(c[0] > 5.0));
            self.play(4, bass, bass, 0.0, 0.16, 0.0, 3.6 / bps);
            for s in c {
                let hz = semi(G, s);
                self.play(0, hz, hz, 0.0, 0.035, 0.0, 3.6 / bps);
            }
        }
        // the melody steps to the nearest chord tone above or below, now and then a leap
        let c = CHORDS[self.bar];
        let up = self.noise.uniform() > 0.5 || self.mel < 4.0;
        let mut best = self.mel;
        for o in [0.0, 12.0, 24.0] {
            for s in c {
                let n = s + o;
                let ok = if up { n > self.mel } else { n < self.mel };
                if ok && (best == self.mel || (n - self.mel).abs() < (best - self.mel).abs()) {
                    best = n;
                }
            }
        }
        self.mel = best.clamp(2.0, 21.0);
        let hz = semi(G, self.mel);
        let g = if self.playing { 0.07 } else { 0.05 };
        self.play(0, hz, hz, 0.0, g, 0.0, 0.8 / bps);
    }
}

impl Synth for Organ {
    fn prepare(&mut self, rate: f64) {
        let sr = rate.clamp(8_000.0, 192_000.0) as f32;
        if (sr - self.rate).abs() < 1.0 {
            return;
        }
        self.rate = sr;
        // the hall: 3,158 seats under one roof, a long warm tail
        let ms = |m: f32| ((m * 0.001 * sr) as usize).max(1);
        self.combs = [37.1, 41.1, 43.7, 47.9]
            .iter()
            .map(|&m| Comb {
                buf: vec![0.0; ms(m * 1.6)],
                i: 0,
                fb: 0.83,
                damp: OnePole::default(),
            })
            .collect();
        self.alls = [5.0, 1.7]
            .iter()
            .map(|&m| Allpass {
                buf: vec![0.0; ms(m)],
                i: 0,
            })
            .collect();
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = self.rate.max(8000.0);
        let _ = rate;
        if let Ok(mut s) = self.shared.try_lock() {
            self.hits.clear();
            self.hits.append(&mut s.hits);
            self.run = s.run[0].max(s.run[1]);
            self.fright = s.fright;
            self.playing = s.playing;
        }
        for i in 0..self.hits.len() {
            let h = self.hits[i];
            self.hit(h);
        }
        self.hits.clear();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        self.underscore(frames as f32 / sr);
        let dt = 1.0 / sr;
        for f in 0..frames {
            self.trem += 6.4 * dt;
            if self.trem >= 1.0 {
                self.trem -= 1.0;
            }
            let tr = toy_kit::voice::sine(self.trem);
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for n in self.notes.iter_mut().filter(|n| n.on) {
                n.age += dt;
                if n.glide > 0.0 {
                    n.hz += (n.to - n.hz) * (n.glide * dt).min(1.0);
                }
                // a pipe speaks over some tens of ms and stops as its pallet closes
                let speak = if n.rank == 3 { 0.012 } else { 0.035 };
                let env = (n.age / speak).min(1.0)
                    * if n.age > n.hold {
                        fall(n.age - n.hold, 0.07)
                    } else {
                        1.0
                    };
                if n.age > n.hold + 1.0 {
                    n.on = false;
                    continue;
                }
                let tremd = match n.rank {
                    0 | 2 => 1.0 + 0.12 * tr,
                    _ => 1.0,
                };
                let shake = if n.shake > 0.0 {
                    0.55 + 0.45 * toy_kit::voice::sine(n.age * n.shake)
                } else {
                    1.0
                };
                let hz = n.hz * (1.0 + 0.004 * tr * f32::from(n.rank == 0 || n.rank == 2));
                n.phase += hz * dt;
                n.phase -= n.phase.floor();
                let t = &self.ranks[n.rank];
                let x = n.phase * TABLE as f32;
                let j = (x as usize).min(TABLE - 1);
                let w = t[j] + (t[j + 1] - t[j]) * (x - j as f32);
                n.level = env;
                let v = w * n.gain * env * tremd * shake;
                let (pl, pr) = pan(n.pan);
                l += v * pl;
                r += v * pr;
            }
            // the organ's wind, a breath under it; and the projector in its box at the back
            let wind = self.air.low(self.noise.white(), 900.0, sr) * 0.012;
            self.proj += 24.0 * dt;
            let click = if self.proj >= 1.0 {
                self.proj -= 1.0;
                1.0
            } else {
                0.0
            };
            let clatter = self
                .clatter
                .low(click * 0.6 + self.noise.white() * 0.02, 1800.0, sr)
                * 0.05;
            let dry = 0.5 * (l + r);
            let mut wet = 0.0;
            for c in self.combs.iter_mut() {
                wet += c.tick(dry * 0.25, sr);
            }
            for a in self.alls.iter_mut() {
                wet = a.tick(wet);
            }
            let lo = soft(settled((l + wind + clatter + wet * 0.35) * 1.4));
            let ro = soft(settled((r + wind + clatter * 0.8 + wet * 0.33) * 1.4));
            toy_kit::voice::put(&mut out[f * ch..(f + 1) * ch], lo, ro);
        }
    }
}
