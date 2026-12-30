//! The score: what the moss does, played on the hall's one piano (piano.rs) as a two-piano part squeezed onto
//! one, in the octatonic scale (whole and half steps by turns) that Stravinsky's *Rite* and the two-piano
//! modernists of the 1920s leaned on. Each bear has its own note: its front feet play it, softly and short,
//! the others only knock their keys on the bed, so a field of walking bears is an uneven patter of little
//! ostinatos. A cell pierced is a string plucked high inside the case, its sucking a soft repeated note that
//! sinks as the cell empties; a bear curling into its tun runs down the keys into a low cluster; waking, it
//! climbs back. A drop is a high note; the carnivore swallowing a rotifer, a forearm on the bass. The sustain
//! pedal is the water: wet moss rings, dry moss is dead and short.

use crate::event::Event;
use crate::piano::{How, Piano, Strike};
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The octatonic scale, from C: a degree to a MIDI key (degree 0 is C2).
pub fn degree(d: i32) -> f32 {
    const STEPS: [i32; 8] = [0, 1, 3, 4, 6, 7, 9, 10];
    let (o, i) = (d.div_euclid(8), d.rem_euclid(8) as usize);
    (36 + 12 * o + STEPS[i]) as f32
}

fn pan(x: f32) -> f32 {
    (x * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.75
}

fn note(key: f32, vel: f32, hold: f32, x: f32, delay: f32) -> Strike {
    Strike {
        key,
        vel,
        hold,
        pan: pan(x),
        delay,
        how: How::Hammer,
    }
}

/// The strikes an event asks for (appended to `out`).
pub fn score(e: &Event, out: &mut Vec<Strike>, salt: u32) {
    let jit = (salt % 7) as f32 * 0.004;
    match e {
        Event::Step { .. } | Event::Pierce { .. } | Event::Pump { .. } => walking(e, out, jit),
        Event::Curl { .. } | Event::Swell { .. } | Event::Wake { .. } | Event::Die { .. } => {
            drying(e, out)
        }
        _ => others(e, out, salt),
    }
}

/// A bear walking and eating: its feet, its stylets, its pharynx.
fn walking(e: &Event, out: &mut Vec<Strike>, jit: f32) {
    match *e {
        Event::Step {
            x,
            voice,
            pair,
            side,
            big,
        } => {
            let v = voice as i32;
            if big {
                let k = degree(v + if pair == 0 { 2 } else { 0 });
                out.push(note(k, 0.3 - 0.07 * pair as f32, 0.14, x, jit));
            } else if pair == 0 {
                let k = degree(9 + v + side as i32 * 2);
                out.push(note(k, 0.2 - 0.05 * side as f32, 0.07, x, jit));
            } else {
                out.push(Strike {
                    how: How::Thump,
                    ..note(40.0, 0.12, 0.05, x, jit)
                });
            }
        }
        Event::Pierce { x, voice } => {
            let k = degree(33 + voice as i32);
            out.push(note(k - 1.0, 0.3, 0.05, x, 0.0));
            out.push(Strike {
                how: How::Pluck,
                ..note(k, 0.75, 0.7, x, 0.035)
            });
        }
        Event::Pump { x, voice, left } => {
            let k = degree(25 + voice as i32 + (left * 4.0).round() as i32);
            out.push(note(k, 0.1 + 0.12 * left, 0.06, x, 0.0));
        }
        _ => {}
    }
}

/// A bear drying into a tun, swelling, waking, dying.
fn drying(e: &Event, out: &mut Vec<Strike>) {
    match *e {
        Event::Curl { x, voice } => {
            let top = 17 + voice as i32;
            for i in 0..6 {
                out.push(note(
                    degree(top - i),
                    0.42 - 0.04 * i as f32,
                    0.08,
                    x,
                    0.085 * i as f32,
                ));
            }
            let low = degree(3 + voice as i32);
            for s in 0..3 {
                out.push(note(low + s as f32, 0.26, 1.2, x, 0.56));
            }
        }
        Event::Swell { x, voice } => {
            for i in 0..4 {
                let k = degree(12 + voice as i32 + (i % 2));
                out.push(note(k, 0.08 + 0.03 * i as f32, 0.08, x, 0.12 * i as f32));
            }
        }
        Event::Wake { x, voice } => {
            for i in 0..5 {
                let hold = if i == 4 { 0.5 } else { 0.07 };
                out.push(note(
                    degree(9 + voice as i32 + i),
                    0.26,
                    hold,
                    x,
                    0.07 * i as f32,
                ));
            }
        }
        Event::Die { x, voice } => {
            out.push(note(degree(voice as i32 % 3) - 12.0, 0.55, 2.0, x, 0.0));
            out.push(note(degree(voice as i32 % 3 + 1) - 12.0, 0.45, 2.0, x, 0.0));
            out.push(Strike {
                how: How::Thump,
                ..note(30.0, 0.6, 0.1, x, 0.0)
            });
        }
        _ => {}
    }
}

/// Touch, moults and eggs, the water, the rotifers and the worms.
fn others(e: &Event, out: &mut Vec<Strike>, salt: u32) {
    match *e {
        Event::Nudge { x, voice } => {
            let k = degree(16 + voice as i32);
            for s in 0..3 {
                out.push(note(k + s as f32, 0.36, 0.1, x, 0.0));
            }
        }
        Event::Moult { x, voice, eggs } => {
            for i in 0..3 {
                out.push(note(
                    degree(20 + voice as i32 + 2 * i),
                    0.22,
                    0.12,
                    x,
                    0.11 * i as f32,
                ));
            }
            for i in 0..eggs.min(7) as i32 {
                out.push(note(degree(38 + i), 0.18, 0.08, x, 0.4 + 0.09 * i as f32));
            }
        }
        Event::Hatch { x } => {
            for i in 0..5 {
                out.push(note(degree(39 + (i % 2)), 0.12, 0.05, x, 0.06 * i as f32));
            }
        }
        Event::Drop { x, size } => {
            let k = degree(29 + (salt % 9) as i32);
            out.push(note(k, 0.32 + 0.35 * size, 0.6, x, 0.0));
            out.push(note(k - 12.0, 0.15 + 0.2 * size, 0.6, x, 0.004));
        }
        Event::Swallow { x } => {
            for s in 0..7 {
                out.push(note(31.0 + s as f32, 0.5, 0.9, x, 0.004 * s as f32));
            }
        }
        Event::Wheels { x, on } => {
            if on {
                for i in 0..8 {
                    out.push(note(degree(41 + (i % 2)), 0.07, 0.04, x, 0.055 * i as f32));
                }
            } else {
                out.push(note(degree(40), 0.08, 0.05, x, 0.0));
                out.push(note(degree(38), 0.08, 0.05, x, 0.08));
            }
        }
        Event::Lash { x } => {
            for i in 0..8 {
                out.push(note(degree(18 + i), 0.18, 0.03, x, 0.028 * i as f32));
            }
        }
        _ => {}
    }
}

#[derive(Default)]
struct Shared {
    queue: Vec<Strike>,
    pedal: f32,
}

/// The toy's end: send strikes, set the pedal.
#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn send(&self, strikes: &[Strike], pedal: f32) {
        if let Ok(mut s) = self.0.lock() {
            let room = 256usize.saturating_sub(s.queue.len());
            s.queue.extend(strikes.iter().take(room));
            s.pedal = pedal;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Player {
            shared: self.0.clone(),
            piano: Piano::new(),
            waiting: Vec::with_capacity(512),
            clock: 0.0,
            pedal: 1.0,
        })
    }
}

struct Player {
    shared: Arc<Mutex<Shared>>,
    piano: Piano,
    waiting: Vec<(f64, Strike)>,
    clock: f64,
    pedal: f32,
}

/// The whole piano's level into the shell.
const GAIN: f32 = 0.5;

impl Synth for Player {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        // never wait on the main thread: a busy lock leaves the queue for the next buffer
        if let Ok(mut s) = self.shared.try_lock() {
            for k in s.queue.drain(..) {
                if self.waiting.len() < self.waiting.capacity() {
                    self.waiting.push((self.clock + k.delay as f64, k));
                }
            }
            self.pedal = s.pedal;
        }
        let r = rate as f32;
        // (comes to rest at zero: a pedal gliding up to nothing would sit in subnormal numbers for good)
        // (comes to rest at zero: a pedal gliding up to nothing would sit in subnormal numbers for good)
        self.piano.pedal =
            toy_kit::voice::rest(self.piano.pedal + (self.pedal - self.piano.pedal) * 0.2);
        self.piano.begin(r);
        let dt = 1.0 / rate;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let mut i = 0;
            while i < self.waiting.len() {
                if self.waiting[i].0 <= self.clock {
                    let (_, k) = self.waiting.swap_remove(i);
                    self.piano.play(&k, r);
                } else {
                    i += 1;
                }
            }
            let (l, rr) = self.piano.frame(r, dt as f32);
            let (l, rr) = (soft(l * GAIN), soft(rr * GAIN));
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = rr;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (l + rr) * 0.5;
            }
            self.clock += dt;
        }
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_climbs_and_every_event_scores_notes_on_the_keyboard() {
        assert_eq!(degree(0), 36.0);
        assert_eq!(degree(8), 48.0);
        assert!(degree(9) > degree(8));
        let mut out = Vec::new();
        for e in [
            Event::Step {
                x: 0.5,
                voice: 7,
                pair: 0,
                side: 1,
                big: false,
            },
            Event::Curl { x: 0.1, voice: 7 },
            Event::Swallow { x: 0.9 },
            Event::Drop { x: 0.4, size: 1.0 },
        ] {
            score(&e, &mut out, 3);
        }
        assert!(out
            .iter()
            .all(|s| (21.0..=108.0).contains(&s.key) || s.how == How::Thump));
    }

    #[test]
    fn a_note_through_the_player_rings_on_after_its_knock() {
        let sound = Sound::default();
        let mut player = sound.synth();
        let rate = 48_000.0;
        let mut buf = vec![0.0f32; 512 * 2];
        // one buffer first, so the note arrives in a buffer whose `begin` has already run
        player.render(&mut buf, 2, rate);
        sound.send(&[note(60.0, 0.8, 1.0, 0.5, 0.0)], 1.0);
        let mut late = 0.0f64;
        for b in 0..(48_000 / 512) {
            player.render(&mut buf, 2, rate);
            // from 0.1 s on, past the hammer's knock: only the strings are left
            if b * 512 > 4_800 {
                late += buf.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
            }
        }
        assert!(late > 10.0, "the strings are silent: {late}");
    }

    /// The pedal let up glides to exactly nothing, never a subnormal number every frame is slow with.
    #[test]
    fn the_pedal_let_up_comes_to_rest_at_zero() {
        let sound = Sound::default();
        let mut player = Player {
            shared: sound.0.clone(),
            piano: Piano::new(),
            waiting: Vec::with_capacity(512),
            clock: 0.0,
            pedal: 1.0,
        };
        sound.send(&[], 0.0);
        let mut buf = vec![0.0f32; 256 * 2];
        for _ in 0..2000 {
            player.render(&mut buf, 2, 48_000.0);
        }
        assert_eq!(player.piano.pedal, 0.0);
    }
}
