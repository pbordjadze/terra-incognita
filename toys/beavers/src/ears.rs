//! What the sound hears of the stream: the loudest leaks as trickles (their bubbles' size from their
//! flow, their rate and loudness from how far they fall), the rush over the crest, the inflow; the
//! knocks, squelches, splashes and slaps of the go's events; and the score, a note each time the pond
//! rises past a mark, a chord when the door goes under, and the ending's own.

use crate::go::{End, Go};
use crate::sim::{Cell, Event, Leak, ROWS};
use crate::sound::{Hit, Sound, Trickle, VOICES};

/// The Lydian mode on D (Hz), our choice: D E F♯ G♯ A B C♯.
const SCALE: [f32; 7] = [293.66, 329.63, 369.99, 415.30, 440.0, 493.88, 554.37];
/// The pond's marks: a note each time it rises past one (m).
const MARK: f64 = 0.06;

pub struct Ears {
    /// the last mark the pond passed, the ice's last tick, whether the ending has sounded
    mark: i64,
    ice: f64,
    ended: bool,
    /// the ending's notes still to play: (when, Hz, how hard), in go time
    due: [(f64, f32, f32); 8],
}

/// The note `k` steps up the scale from the bottom D.
fn step(k: i64) -> f32 {
    let k = k.clamp(0, 20);
    SCALE[(k % 7) as usize] * 2f32.powi((k / 7) as i32 - 1)
}

/// A leak as heard: its bubbles' rate and loudness from how far it falls, their size from its flow.
pub fn trickle(l: &Leak) -> Trickle {
    if l.loud <= 0.0 {
        return Trickle::default();
    }
    Trickle {
        rate: (l.loud * 12000.0).min(80.0) as f32,
        radius: (1.2 + 40.0 * l.q.sqrt()) as f32,
        level: (0.1 + 0.45 * l.fall.sqrt()).min(0.55) as f32,
    }
}

impl Ears {
    pub fn new(go: &Go) -> Ears {
        Ears {
            mark: (go.stream.level / MARK).floor() as i64,
            ice: go.ice,
            ended: false,
            due: [(f64::INFINITY, 0.0, 0.0); 8],
        }
    }

    pub fn reset(&mut self, go: &Go) {
        *self = Ears::new(go);
    }

    fn after(&mut self, t: f64, notes: &[(f64, f32, f32)]) {
        for (slot, &(dt, f, v)) in self.due.iter_mut().zip(notes) {
            *slot = (t + dt, f, v);
        }
    }

    pub fn hear(&mut self, go: &Go, sound: &Sound) {
        self.events(go, sound);
        self.score(go, sound);
        self.stream(go, sound);
    }

    fn events(&mut self, go: &Go, sound: &Sound) {
        for e in &go.stream.events {
            sound.hit(match *e {
                Event::Laid { mud: false, .. } => Hit::Knock(0.8),
                Event::Laid { mud: true, .. } => Hit::Squelch(0.9),
                Event::Torn { .. } => Hit::Tumble(0.9),
                // the spate coming: a beaver slaps the alarm
                Event::Spate => Hit::Slap(1.0),
            });
        }
        for &(_, _, k) in &go.colony.splashes {
            sound.hit(Hit::Splash(k as f32));
        }
        if go.ice > self.ice + 0.07 && go.ice < 1.0 {
            self.ice = go.ice;
            sound.hit(Hit::Ice(0.4));
        }
    }

    fn score(&mut self, go: &Go, sound: &Sound) {
        let mark = (go.stream.level / MARK).floor() as i64;
        if go.end.is_none() && mark > self.mark {
            sound.hit(Hit::Note(step(mark - 2), 0.7));
        }
        if mark != self.mark {
            self.mark = mark;
        }
        if let (Some((end, _)), false) = (go.end, self.ended) {
            self.ended = true;
            let t = go.t;
            match end {
                End::Won => {
                    sound.hit(Hit::Slap(0.9));
                    sound.hit(Hit::Ice(1.0));
                    // a chord rolled up from the bottom D
                    self.after(
                        t,
                        &[
                            (0.3, step(0), 0.8),
                            (0.42, step(4), 0.7),
                            (0.54, step(8), 0.7),
                            (0.66, step(9), 0.6),
                            (0.9, step(14), 0.5),
                        ],
                    );
                }
                End::Froze => {
                    sound.hit(Hit::Ice(1.0));
                    sound.hit(Hit::Crack(1.0));
                    self.after(
                        t,
                        &[
                            (0.6, step(13), 0.3),
                            (0.7, step(12), 0.3),
                            (1.6, step(10), 0.25),
                        ],
                    );
                }
                End::Broke => self.after(
                    t,
                    &[
                        (0.2, step(11), 0.6),
                        (0.38, step(9), 0.55),
                        (0.56, step(7), 0.5),
                        (0.74, step(5), 0.45),
                        (0.92, step(3), 0.4),
                        (1.1, step(1), 0.4),
                        (1.5, step(0), 0.5),
                    ],
                ),
                End::Passed => self.after(t, &[(0.4, step(4), 0.4), (0.9, step(2), 0.35)]),
            }
        }
        for d in &mut self.due {
            if d.0 <= go.t {
                sound.hit(Hit::Note(d.1, d.2));
                d.0 = f64::INFINITY;
            }
        }
    }

    /// The loudest leaks, the rush over the crest, the inflow, for the sound to play continuously.
    fn stream(&self, go: &Go, sound: &Sound) {
        let s = &go.stream;
        let mut heard = [Trickle::default(); VOICES];
        let mut rush = 0.0;
        for c in 0..s.cols {
            let crest = s.crest_row(c);
            for r in 0..ROWS {
                let l = s.leaks[c][r];
                if l.loud <= 0.0 {
                    continue;
                }
                if s.cells[c][r] == Cell::Open && r >= crest {
                    rush += l.q * (l.fall + 0.05);
                    continue;
                }
                let t = trickle(&l);
                // keep the loudest
                if let Some(slot) = heard
                    .iter_mut()
                    .min_by(|a, b| (a.rate * a.level).total_cmp(&(b.rate * b.level)))
                {
                    if t.rate * t.level > slot.rate * slot.level {
                        *slot = t;
                    }
                }
            }
        }
        let inflow = (s.inflow / s.base.max(1e-6)) as f32;
        sound.set(&heard, (rush * 90.0).min(1.2) as f32, inflow);
    }
}
