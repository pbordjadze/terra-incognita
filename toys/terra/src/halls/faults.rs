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

use super::wing;
use crate::{State, Terra};

/// Faster than this (degrees a second) a light is not travelling but jumping.
const FASTEST: f64 = 240.0;
/// Seconds with no finger down after which the Earth must be back at its resting size.
const RESTED: f64 = 2.5;

/// What the checks last saw.
#[derive(Default)]
pub struct Watch {
    t: Option<f64>,
    at: Vec<[f64; 2]>,
    reduce_motion: bool,
    /// When the last finger lifted (or the Earth came back from a toy).
    free_since: f64,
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
        let mut out = Vec::new();
        let (t, life, h) = (self.t, &self.life, &self.life.halls);
        let n = life.doors.len();
        let w = &self.watch;
        let elapsed = w.t.map_or(0.0, |l| (t - l).abs());
        let jumps_allowed = self.reduce_motion || w.reduce_motion || w.at.len() != n;
        for i in 0..n {
            let (p, id) = (life.at(i), life.doors[i].id);
            if !p[0].is_finite() || !p[1].is_finite() || p[1].abs() > 90.0 + 1e-6 {
                out.push(format!("{id}'s light is at {p:?}, nowhere on the Earth"));
                continue;
            }
            if !jumps_allowed {
                let d = apart(w.at[i], p);
                if d > FASTEST * elapsed + 0.5 {
                    out.push(format!(
                        "{id}'s light jumped {d:.1}° in {elapsed:.3} s (in {:?})",
                        h.kind
                    ));
                }
            }
            if !h.changing(t) {
                let there = life.wings[i][wing(h.kind)];
                if apart(there, p) > 1e-3 {
                    out.push(format!(
                        "{id}'s light stopped at {p:?}, not at its place in {:?} ({there:?})",
                        h.kind
                    ));
                }
            }
        }
        let shown = h.alphas(t);
        if shown.iter().any(|(_, a)| !(0.0..=1.0).contains(a)) {
            out.push(format!("an Earth drawn at {shown:?}"));
        }
        if !h.changing(t) {
            let whole = if h.kind == Kind::Place {
                vec![]
            } else {
                vec![(h.kind, 1.0)]
            };
            if shown != whole {
                out.push(format!(
                    "{:?} alone should show now, but {shown:?} do",
                    h.kind
                ));
            }
        }
        if let Some(o) = self.halls_offer() {
            if o.shown != h.kind {
                out.push(format!("the switch shows {:?} in {:?}", o.shown, h.kind));
            }
        }
        // the Earth's hand: only the fingers down on it
        let held = self.globe.hand.fingers();
        let atlas = matches!(self.state, State::Atlas);
        let down = if atlas { self.downs.len() } else { 0 };
        if held > down {
            out.push(format!(
                "the Earth's hand holds {held} fingers, {down} down on it ({:?})",
                self.state
            ));
        }
        let free_since = if held > 0 || !atlas { t } else { w.free_since };
        let rest = self.globe.hand.rest_zoom;
        let zoom = self.globe.camera.zoom;
        if atlas && t - free_since > RESTED && self.flight.is_none() && zoom < rest - 1e-3 {
            out.push(format!(
                "let go {:.1} s ago, the Earth stays at zoom {zoom:.3}, under its rest {rest:.3}",
                t - free_since
            ));
        }
        self.watch = Watch {
            t: Some(t),
            at: (0..n).map(|i| life.at(i)).collect(),
            reduce_motion: self.reduce_motion,
            free_since,
            faults: out,
        };
    }
}
