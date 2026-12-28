//! The sound of a nature film in a picture palace, about 1910: there was no soundtrack; the hall
//! accompanied the picture live. A pianist played from stock moods and a drummer (or a photoplayer's
//! pull cords) caught what happened on the screen with his "traps" (piano.rs, traps.rs). So here every
//! sound is the hall's answer to the film: a trigger hair touched is a wood block's tock and a high note;
//! while a trap holds a count the drummer rolls and the pianist leaves the waltz for an agitato tremolo;
//! the snap is the slapstick, a cymbal and a crashing chord; each struggle a snare tap and a step up; the
//! seal a chime; an insect slipping out the bird whistle; a finger on the sand the sand blocks. The flies
//! buzz through a comb and paper. All of it a little small and dry, in a hall with a short echo.

use crate::piano::{Pianist, Piano};
use crate::traps::{Hit, Rack};
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
enum Cue {
    Touch { count: u32, pan: f32, open: bool },
    Snap { closing: u32, pan: f32 },
    Seal { pan: f32 },
    Reopen { fed: bool, pan: f32 },
    Slip { pan: f32 },
    Miss { pan: f32 },
}

/// At most this many cues wait between callbacks, and this many notes are held for later.
const CUES: usize = 32;
const PENDING: usize = 64;

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
    flies: [(f32, f32); 3],
    tension: f32,
}

/// The toy's end of the hall: it says what happened, the hall plays it.
#[derive(Clone, Default)]
pub struct Pit(Arc<Mutex<Shared>>);

impl Pit {
    pub fn new() -> Pit {
        Pit::default()
    }

    fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < CUES {
                s.cues.reserve(CUES);
                s.cues.push(c);
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall::new(self.0.clone()))
    }
    /// A hair touched: the touches counted now; whether the trap is open.
    pub fn touch(&self, count: u32, pan: f32, open: bool) {
        self.cue(Cue::Touch { count, pan, open });
    }
    pub fn snap(&self, closing: u32, pan: f32) {
        self.cue(Cue::Snap { closing, pan });
    }
    pub fn seal(&self, pan: f32) {
        self.cue(Cue::Seal { pan });
    }
    pub fn reopen(&self, fed: bool, pan: f32) {
        self.cue(Cue::Reopen { fed, pan });
    }
    pub fn slip(&self, pan: f32) {
        self.cue(Cue::Slip { pan });
    }
    pub fn miss(&self, pan: f32) {
        self.cue(Cue::Miss { pan });
    }
    /// The flies in the air (pan, nearness) and the highest count's calcium on any open trap.
    pub fn set(&self, flies: &[(f32, f32)], tension: f32, _t: f32) {
        if let Ok(mut s) = self.0.lock() {
            let mut f = [(0.0, 0.0); 3];
            for (o, i) in f.iter_mut().zip(flies) {
                *o = *i;
            }
            s.flies = f;
            s.tension = tension;
        }
    }
}

/// A note the pianist has still to play, `delay` samples from now.
struct Pending {
    delay: u32,
    midi: i32,
    vel: f32,
    dur: f32,
    pan: f32,
}

struct Hall {
    shared: Arc<Mutex<Shared>>,
    rate: f32,
    piano: Piano,
    pianist: Pianist,
    rack: Rack,
    pending: Vec<Pending>,
    /// The cues taken from the toy this callback (kept, so the audio thread never allocates).
    cues: Vec<Cue>,
    verb: Verb,
    tension: f32,
    flies: [(f32, f32); 3],
    gain: f32,
}

impl Hall {
    fn new(shared: Arc<Mutex<Shared>>) -> Hall {
        let rate = 48_000.0;
        Hall {
            shared,
            rate,
            piano: Piano::new(rate),
            pianist: Pianist::new(rate),
            rack: Rack::new(rate),
            pending: Vec::with_capacity(PENDING),
            cues: Vec::with_capacity(CUES),
            verb: Verb::new(rate),
            tension: 0.0,
            flies: [(0.0, 0.0); 3],
            gain: 0.0,
        }
    }

    fn at_rate(&mut self, rate: f32) {
        if (rate - self.rate).abs() > 1.0 {
            self.rate = rate;
            self.piano = Piano::new(rate);
            self.pianist = Pianist::new(rate);
            self.rack = Rack::new(rate);
            self.verb = Verb::new(rate);
        }
    }

    fn later(&mut self, secs: f32, midi: i32, vel: f32, dur: f32, pan: f32) {
        if self.pending.len() >= PENDING {
            return;
        }
        self.pending.push(Pending {
            delay: (secs * self.rate) as u32,
            midi,
            vel,
            dur,
            pan,
        });
    }

    fn play(&mut self, c: Cue) {
        match c {
            Cue::Touch { count, pan, open } => {
                if open {
                    // the count's first: a tock and one high note, held
                    self.rack.hit(Hit::Block { f: 1150.0 }, 0.55, pan);
                    if count == 1 {
                        self.piano.note(81, 0.55, 0.6, pan);
                    }
                } else {
                    // a struggle inside the shut trap: a snare tap, the note a step higher each time
                    self.rack.hit(Hit::Snare, 0.5, pan);
                    self.rack.hit(
                        Hit::Block {
                            f: 900.0 + 120.0 * count as f32,
                        },
                        0.35,
                        pan,
                    );
                    let n = [76, 79, 83, 86, 88][(count as usize).saturating_sub(3).min(4)];
                    self.piano.note(n, 0.5, 0.25, pan);
                }
            }
            Cue::Snap { closing, pan } => {
                // the slapstick's crack, the cymbal, the crashing chord; slower traps a duller crash
                let k = 1.0 / (1.0 + 0.25 * closing.saturating_sub(1) as f32);
                self.rack.hit(Hit::Slap, 0.95 * k, pan);
                self.rack.hit(Hit::Crash, 0.32 * k, -pan * 0.5);
                for (i, &n) in [41, 53, 60, 63, 66, 69].iter().enumerate() {
                    self.piano
                        .note(n, 0.85 * k, 1.1, pan * 0.4 + 0.1 * i as f32 - 0.25);
                }
                self.pianist.rest();
            }
            Cue::Seal { pan } => {
                self.rack.hit(Hit::Chime { f: 349.2 }, 0.45, pan);
                for (i, &n) in [41, 48, 53, 57, 60, 65].iter().enumerate() {
                    self.later(0.11 * i as f32, n, 0.36, 2.2, pan * 0.3);
                }
            }
            Cue::Reopen { fed, pan } => {
                // growth: a slow arpeggio falling, softer after a meal
                let v = if fed { 0.16 } else { 0.22 };
                for (i, &n) in [84, 81, 77, 72, 69, 65].iter().enumerate() {
                    self.later(0.16 * i as f32, n, v, 0.5, pan);
                }
            }
            Cue::Slip { pan } => {
                self.rack.hit(Hit::Whistle, 0.42, pan);
                for (i, &n) in [65, 67, 69, 70, 72, 74, 76, 77, 79, 81, 84]
                    .iter()
                    .enumerate()
                {
                    self.later(0.035 * i as f32, n, 0.26, 0.12, pan);
                }
            }
            Cue::Miss { pan } => {
                self.rack.hit(Hit::Sand, 0.55, pan);
            }
        }
    }
}

impl Synth for Hall {
    fn prepare(&mut self, rate: f64) {
        self.at_rate(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.at_rate(rate as f32);
        let mut cues = std::mem::take(&mut self.cues);
        cues.clear();
        if let Ok(mut s) = self.shared.try_lock() {
            cues.append(&mut s.cues);
            self.tension = s.tension;
            self.flies = s.flies;
        }
        for &c in &cues {
            self.play(c);
        }
        self.cues = cues;
        self.rack.flies = self.flies;
        let roll_to = ((self.tension - 0.45) * 0.35).clamp(0.0, 0.2);
        for frame in out.chunks_mut(channels.max(1)) {
            // fade in at the start, so the first frame isn't a click
            self.gain = (self.gain + 1.0 / (0.3 * self.rate)).min(1.0);
            let mut i = 0;
            while i < self.pending.len() {
                if self.pending[i].delay == 0 {
                    let p = self.pending.swap_remove(i);
                    self.piano.note(p.midi, p.vel, p.dur, p.pan);
                } else {
                    self.pending[i].delay -= 1;
                    i += 1;
                }
            }
            self.rack.roll += (roll_to - self.rack.roll) * 0.0002;
            self.pianist.tick(&mut self.piano, self.tension);
            let (mut l, mut r) = (0.0, 0.0);
            self.piano.render(&mut l, &mut r);
            self.rack.render(&mut l, &mut r);
            let (wl, wr) = self.verb.run(0.5 * (l + r));
            let l = soft((l + 0.22 * wl) * self.gain * 0.75);
            let r = soft((r + 0.22 * wr) * self.gain * 0.75);
            frame[0] = l;
            if channels > 1 {
                frame[1] = r;
            }
        }
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

/// The hall's short, dry echo: four combs and two all-passes (Schroeder's), a little different each side.
struct Verb {
    combs: Vec<(Vec<f32>, usize, f32)>,
    alls: Vec<(Vec<f32>, usize)>,
}

impl Verb {
    fn new(rate: f32) -> Verb {
        let k = rate / 44_100.0;
        let combs = [1116, 1188, 1277, 1356, 1139, 1211, 1300, 1379]
            .iter()
            .map(|&n| (vec![0.0; ((n as f32 * k * 0.7) as usize).max(1)], 0, 0.0))
            .collect();
        let alls = [556, 441, 579, 464]
            .iter()
            .map(|&n| (vec![0.0; ((n as f32 * k) as usize).max(1)], 0))
            .collect();
        Verb { combs, alls }
    }

    fn run(&mut self, x: f32) -> (f32, f32) {
        let mut out = [0.0f32; 2];
        for (i, (buf, at, lp)) in self.combs.iter_mut().enumerate() {
            let y = buf[*at];
            *lp = y * 0.6 + *lp * 0.4;
            buf[*at] = x + *lp * 0.72;
            *at = (*at + 1) % buf.len();
            out[i / 4] += y * 0.25;
        }
        for (i, (buf, at)) in self.alls.iter_mut().enumerate() {
            let side = i / 2;
            let b = buf[*at];
            let y = -out[side] + b;
            buf[*at] = out[side] + b * 0.5;
            *at = (*at + 1) % buf.len();
            out[side] = y;
        }
        (out[0], out[1])
    }
}
