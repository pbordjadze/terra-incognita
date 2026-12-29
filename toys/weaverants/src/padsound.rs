//! A phone's sound, for the evidence: the check records only the big screen's sound, so this plays one
//! pad's part of `plans/room.json` (phone 1: joins at 1.0 s, holds at 2.5 s, drags down by 3.4 s and pulls
//! until 54 s) against the screen's nest, the way `toy.rs` plays a pad (its desk bowed as hard as it pulls,
//! trembling when the leaf slips, a pluck for a woven seam, an arpeggio for the nest), and writes a mono
//! wav to mix under the room's film.
//!
//!     PADSOUND=/tmp/pad1.wav cargo test --release -p weaverants padsound -- --ignored
//!
//! The room's other two phones pull too, as in the plan, so the nest moves as it does there; the timings
//! are the plan's, the world is this run's (close to the check's, not the same frames).

#![cfg(test)]

use crate::music::{self, chord};
use crate::room::stage_of;
use crate::sim::{Nest, Stage, Who};
use crate::sound::{Bowed, Hit, Params, Sound, DESKS};
use toy_kit::Synth;

const RATE: f64 = 48_000.0;
const SECONDS: f64 = 56.0;

/// How hard each phone of the plan pulls at `t` (holding then dragging most of a quarter of the screen).
fn plan(pad: u8, t: f64) -> f32 {
    let held = |a: f64, b: f64| t >= a && t < b;
    let e = |a: f64| 0.4 + 0.6 * ((t - a) / 0.9).clamp(0.0, 1.0) as f32 * 0.94;
    match pad {
        0 if held(2.5, 54.0) => e(2.5),
        1 if held(3.0, 9.0) => e(3.0),
        1 if held(13.0, 54.0) => e(13.0),
        2 if held(3.5, 24.0) => e(3.5),
        _ => 0.0,
    }
}

#[test]
#[ignore]
fn padsound() {
    let Ok(out) = std::env::var("PADSOUND") else {
        return;
    };
    let mut nest = Nest::new(9, 0x00da_17ee);
    let sound = Sound::new();
    let mut synth = sound.synth();
    synth.prepare(RATE);
    let dt = 1.0 / 60.0;
    let block = (RATE * dt) as usize;
    let mut buf = vec![0.0f32; block];
    let mut wav: Vec<i16> = Vec::with_capacity((RATE * SECONDS) as usize);
    let mut was = 0u8;
    let mut pending: Vec<(f64, f32)> = Vec::new();
    let mut t = 0.0;
    while t < SECONDS {
        for (pad, join) in [(0u8, 1.0), (1, 1.4), (2, 1.8)] {
            if t >= join && !(pad == 2 && t >= 26.0) {
                nest.join(Who::Pad(pad));
                nest.want(Who::Pad(pad), plan(pad, t));
            } else if pad == 2 && t >= 26.0 {
                nest.leave(Who::Pad(pad));
            }
        }
        nest.step(dt as f32);
        nest.events.clear();
        let st = nest.stage.code();
        let e = if t >= 1.0 { plan(0, t) } else { 0.0 };
        if st == 2 && was != 2 {
            let (midi, _) = music::desk(7, 1);
            sound.hit(Hit::Pizz {
                midi,
                vel: 0.6,
                pan: 0.0,
            });
        }
        if st == 3 && was != 3 {
            let c = music::CHORDS[7];
            for (k, m) in [c[1], c[2], c[3], c[1] + 12.0].iter().enumerate() {
                pending.push((t + 0.12 * k as f64 + 0.03, m + 12.0));
            }
        }
        was = st;
        while let Some(i) = pending.iter().position(|p| p.0 <= t) {
            let (_, midi) = pending.swap_remove(i);
            sound.hit(Hit::Pizz {
                midi,
                vel: 0.55,
                pan: 0.0,
            });
        }
        let (midi, body) = music::desk(chord(nest.progress(), nest.stage), 1);
        let pulling = matches!(stage_of(st), Stage::Pull | Stage::Weave);
        let mut desks = [Bowed::default(); DESKS];
        desks[0] = Bowed {
            midi,
            level: if pulling {
                e * (0.55 + 0.45 * nest.tension.min(1.0))
            } else {
                0.0
            },
            agitato: if nest.moving() > 0 { 1.0 } else { 0.0 },
            pan: 0.0,
            body,
        };
        sound.set(Params { desks, rain: 0.0 });
        synth.render(&mut buf, 1, RATE);
        wav.extend(buf.iter().map(|s| (s.clamp(-1.0, 1.0) * 32_000.0) as i16));
        t += dt;
    }
    let mut bytes = Vec::with_capacity(44 + 2 * wav.len());
    let n = (2 * wav.len()) as u32;
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + n).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&(RATE as u32).to_le_bytes());
    bytes.extend_from_slice(&(2 * RATE as u32).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&n.to_le_bytes());
    for s in wav {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(&out, bytes).expect("write the wav");
}
