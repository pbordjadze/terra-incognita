//! What must hold of the wings' Earths and the lights on them, whatever a reader does mid-change (fast taps along
//! the switch, a pinch, a card, a toy opened, the app away and back, a clock run back): checked every frame and
//! handed to the checks as `Toy::faults`, so the kit's chaos monkey fails a seed on any.
//!
//! - every light is somewhere on the Earth, and never jumps: it travels (Reduce Motion's changes are at once);
//! - once a change is over, every light stands at its place in the wing shown, the switch shows that wing, and
//!   that wing's Earth alone shows, whole;
//! - no Earth shows more or less than its dissolve says (each drawn between none and all of it);
//! - the Earth's hand holds only the fingers that are down on it, and, let go, rests no farther than it should.

use toy_kit::info::Kind;

use super::{wing, CHANGE};
use crate::{State, Terra};

/// Faster than this (degrees a second) a light is not travelling but jumping.
const FASTEST: f64 = 240.0;
/// The most an Earth may change in a frame past its dissolve: under taps faster than six dissolves, the one
/// showing least is let go (`MOST_LAYERS`), by at most this much.
const POP: f64 = 0.08;
/// Seconds with no finger down after which the Earth must be back at its resting size.
const RESTED: f64 = 2.5;

/// What the checks last saw.
#[derive(Default)]
pub struct Watch {
    t: Option<f64>,
    at: Vec<[f64; 2]>,
    reduce_motion: bool,
    /// How much of the picture each wing's Earth was.
    shares: [f64; 4],
    /// How many Earths were dissolving in over the oldest.
    coming: usize,
    /// Seconds of frames since anything last moved the Earth (a finger, a flight, a toy open).
    free: f64,
    pub faults: Vec<String>,
}

fn apart(a: [f64; 2], b: [f64; 2]) -> f64 {
    let xyz = |p: [f64; 2]| {
        let (lo, la) = (p[0].to_radians(), p[1].to_radians());
        [la.cos() * lo.sin(), la.sin(), la.cos() * lo.cos()]
    };
    let (p, q) = (xyz(a), xyz(b));
    (p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

impl Terra {
    /// The checks above, at the end of a frame's update.
    pub(crate) fn check_halls(&mut self) {
        let mut out = self.lights_faults();
        self.earths_faults(&mut out);
        let free = self.hand_faults(&mut out);
        let n = self.life.doors.len();
        self.watch = Watch {
            t: Some(self.t),
            at: (0..n).map(|i| self.life.at(i)).collect(),
            reduce_motion: self.reduce_motion,
            shares: self.life.halls.shares(self.t),
            coming: self.life.halls.coming(),
            free,
            faults: out,
        };
    }

    /// Every light somewhere, travelling not jumping, and at its place once a change is over.
    fn lights_faults(&self) -> Vec<String> {
        let mut out = Vec::new();
        let (t, life, h, w) = (self.t, &self.life, &self.life.halls, &self.watch);
        let n = life.doors.len();
        let elapsed = w.t.map_or(0.0, |l| (t - l).abs());
        let jumps_allowed = self.reduce_motion || w.reduce_motion || w.at.len() != n;
        for i in 0..n {
            let (p, id) = (life.at(i), life.doors[i].id);
            if !p[0].is_finite() || !p[1].is_finite() || p[1].abs() > 90.0 + 1e-6 {
                out.push(format!("{id}'s light is at {p:?}, nowhere on the Earth"));
                continue;
            }
            let d = if jumps_allowed {
                0.0
            } else {
                apart(w.at[i], p)
            };
            if d > FASTEST * elapsed + 0.5 {
                out.push(format!(
                    "{id}'s light jumped {d:.1}° in {elapsed:.3} s (in {:?})",
                    h.kind
                ));
            }
            let there = life.wings[i][wing(h.kind)];
            if !h.changing(t) && apart(there, p) > 1e-3 {
                out.push(format!(
                    "{id}'s light stopped at {p:?}, not at its place in {:?} ({there:?})",
                    h.kind
                ));
            }
        }
        out
    }

    /// Each Earth drawn between none and all of it, the wing shown alone once a change is over, and the switch
    /// showing it.
    fn earths_faults(&self, out: &mut Vec<String>) {
        let (t, h) = (self.t, &self.life.halls);
        let shown = h.alphas(t);
        if shown.iter().any(|(_, a)| !(0.0..=1.0).contains(a)) {
            out.push(format!("an Earth drawn at {shown:?}"));
        }
        let whole = if h.kind == Kind::Place {
            vec![]
        } else {
            vec![(h.kind, 1.0)]
        };
        // nothing pops: each Earth comes and goes no faster than the dissolves coming in over it, together
        // (Reduce Motion's are at once)
        let now = h.shares(t);
        let w = &self.watch;
        let elapsed = w.t.map_or(0.0, |l| (t - l).abs());
        let coming = w.coming.max(h.coming()).max(1) as f64;
        if w.t.is_some() && !self.reduce_motion && !w.reduce_motion {
            for (k, (a, b)) in Kind::ALL.iter().zip(w.shares.iter().zip(now)) {
                if (b - a).abs() > 1.6 / CHANGE * elapsed * coming + POP {
                    out.push(format!(
                        "{k:?}'s Earth went from {a:.2} to {b:.2} of the picture in {elapsed:.3} s"
                    ));
                }
            }
        }
        if !h.changing(t) && shown != whole {
            out.push(format!(
                "{:?} alone should show now, but {shown:?} do",
                h.kind
            ));
        }
        if let Some(o) = self.halls_offer().filter(|o| o.shown != h.kind) {
            out.push(format!("the switch shows {:?} in {:?}", o.shown, h.kind));
        }
    }

    /// The Earth's hand holds only the fingers down on it, and, let go, springs back. The seconds it has been left alone.
    fn hand_faults(&self, out: &mut Vec<String>) -> f64 {
        let t = self.t;
        let held = self.globe.hand.fingers();
        let atlas = matches!(self.state, State::Atlas);
        let down = if atlas { self.downs.len() } else { 0 };
        if held > down {
            out.push(format!(
                "the Earth's hand holds {held} fingers, {down} down on it ({:?})",
                self.state
            ));
        }
        // (from when nothing moves the Earth: no finger, no flight of Terra's or the hand's, no toy open)
        let moving = held > 0 || !atlas || self.flight.is_some() || self.globe.hand.busy();
        // (counted in the frames' own time: the app sent away and back is no time let go)
        let dt = self.watch.t.map_or(0.0, |l| (t - l).clamp(0.0, 0.05));
        let free = if moving { 0.0 } else { self.watch.free + dt };
        let (rest, zoom) = (self.globe.hand.rest_zoom, self.globe.camera.zoom);

        if atlas && free > RESTED && zoom < rest - 1e-3 {
            out.push(format!(
                "let go {:.1} s ago, the Earth stays at zoom {zoom:.3}, under its rest {rest:.3} (hand busy {}, spinning {:?}, card {}, auto {:?})",
                free,
                self.globe.hand.busy(),
                self.globe.hand.spinning(),
                self.card.is_some(),
                self.auto.map(|a| a.2),
            ));
        }
        free
    }
}
