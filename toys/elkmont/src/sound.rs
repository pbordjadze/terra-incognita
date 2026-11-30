//! Elkmont's sound, made as its style's maker made his: Norman McLaren drew and scratched sound
//! straight onto the film's optical track, "a small orchestra of clicking, thudding, buzzing and
//! drumlike timbres", hard-edged stripes for a square tone, soft swelling ones for a saw, the number of
//! marks in a frame its pitch, their thickness its loudness (`docs/voices.md`; Blinkity Blank's own
//! track joined Maurice Blackburn's jazz to such marks). Here each flash of the synchronous fireflies is
//! a burst of marks on one mono track: as many fireflies as flash together, that thick; each flash of a
//! train the next card up a blues scale; your lamp's flash a thud. The woods are otherwise silent, as
//! the film's track was blank between marks.

use std::sync::Arc;
use toy_kit::voice::optical::{Drawn, Track};
use toy_kit::voice::{put, semis, soft, Ear, Strike};
use toy_kit::Synth;

/// What the sound hears: flashes not yet heard (fireflies, and your lamp's: `Ear::take`), and how many
/// fireflies are out.
#[derive(Default)]
pub struct Ears {
    pub flashes: Ear,
    pub lamp: Ear,
    pub out: Ear,
}

struct Mark {
    /// The hard-edged card and the swelling one; which is played.
    card: Drawn,
    soft_card: Drawn,
    hard: bool,
    env: Strike,
    hz: f32,
    amp: f32,
}

pub struct Sound {
    ears: Arc<Ears>,
    marks: Vec<Mark>,
    thud: Mark,
    next: usize,
    track: Track,
    /// Seconds since the last burst began, which flash of a train this is, and the fireflies heard in
    /// this burst so far.
    since: f32,
    step: usize,
    gathered: f32,
}

/// A swarm's one flash is spread over a few tenths of a second (its stragglers): flashes this soon after
/// a burst began belong to it, thickening its mark rather than starting the next. Below the
/// interflash, so the next flash is always past it.
const BURST_S: f32 = 0.35;
const _: () = assert!((BURST_S as f64) < crate::swarm::INTERFLASH_S);

/// The blues scale over C: the cards a train climbs.
const BLUES: [f32; 6] = [0.0, 3.0, 5.0, 6.0, 7.0, 10.0];
const C4: f32 = 261.63;

/// A hard-edged stripe card: a square wave with a scratch's ragged corner.
fn square_card() -> Drawn {
    Drawn::shape(48, |x| {
        if x < 0.5 {
            1.0 - 0.3 * (x * 40.0).fract()
        } else {
            -1.0
        }
    })
}

/// A soft swelling stripe: roughly a saw (Neighbours' cards).
fn saw_card() -> Drawn {
    Drawn::shape(48, |x| (1.0 - 2.0 * x) * (1.0 - (x - 0.5).abs()))
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let mark = |_| Mark {
            card: square_card(),
            soft_card: saw_card(),
            hard: true,
            env: Strike::default(),
            hz: C4,
            amp: 0.0,
        };
        Sound {
            ears,
            marks: (0..8).map(mark).collect(),
            thud: Mark {
                card: Drawn::shape(32, |x| if x < 0.15 { 1.0 } else { -0.18 }),
                soft_card: Drawn::shape(1, |_| 0.0),
                hard: true,
                env: Strike::default(),
                hz: 55.0,
                amp: 0.0,
            },
            next: 0,
            track: Track::new(7000.0, 0.004),
            since: 9.0,
            step: 0,
            gathered: 0.0,
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let dur = out.len() as f32 / channels.max(1) as f32 / sr;
        let new = self.ears.flashes.take().max(0.0);
        self.since += dur;
        let out_now = self.ears.out.get().max(1.0);
        let thick = |n: f32| (0.25 + 0.75 * (n / out_now * 4.0).min(1.0)) * 0.7;
        if new > 0.0 && self.since <= BURST_S {
            // a straggler of the burst sounding now: its mark thickens
            self.gathered += new;
            let last = (self.next + self.marks.len() - 1) % self.marks.len();
            self.marks[last].amp = thick(self.gathered);
        } else if new > 0.0 {
            // a pause of a few seconds ends a train: the next starts at the bottom again
            if self.since > 2.0 {
                self.step = 0;
            }
            self.gathered = new;
            let m = &mut self.marks[self.next];
            m.hz = semis(
                C4,
                BLUES[self.step % BLUES.len()] + 12.0 * (self.step / BLUES.len()) as f32,
            );
            m.amp = thick(new);
            // many fireflies at once draw a hard stripe; a few, a soft swelling one
            m.hard = new / out_now > 0.1;
            m.env.start(0.002, 0.35);
            self.next = (self.next + 1) % self.marks.len();
            self.step += 1;
            self.since = 0.0;
        }
        if self.ears.lamp.take() > 0.0 {
            self.thud.amp = 0.6;
            self.thud.env.start(0.001, 0.25);
        }
        for frame in out.chunks_mut(channels) {
            let mut s = 0.0;
            for m in self.marks.iter_mut().chain(std::iter::once(&mut self.thud)) {
                if m.env.sounding() {
                    let e = m.env.tick(sr);
                    let card = if m.hard {
                        &mut m.card
                    } else {
                        &mut m.soft_card
                    };
                    s += card.tick(m.hz, sr) * e * m.amp;
                }
            }
            let y = soft(self.track.tick(s, sr) * 2.4);
            put(frame, y, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flash_is_a_burst_and_a_train_climbs() {
        let ears = Arc::new(Ears::default());
        ears.out.set(100.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 19_200];
        for k in 1..=3 {
            ears.flashes.add(40.0);
            s.render(&mut out, 2, 48_000.0);
            assert!(out.iter().any(|v| v.abs() > 0.05), "flash {k}");
        }
        assert_eq!(s.step, 3);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }

    #[test]
    fn a_flash_s_stragglers_thicken_it_rather_than_climb() {
        let ears = Arc::new(Ears::default());
        ears.out.set(100.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 512];
        // one flash spread over 0.3 s, in 512-frame buffers
        for k in 0..28 {
            ears.flashes.add(if k == 0 { 30.0 } else { 1.0 });
            s.render(&mut out, 2, 48_000.0);
        }
        assert_eq!(s.step, 1);
    }
}
