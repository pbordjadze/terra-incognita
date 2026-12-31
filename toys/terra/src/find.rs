//! Finding a toy among many (Dec 28 2026: Terra going from 50 toys to about 160), on the Earth itself:
//!
//! - **Spin it, stop it.** A hard fling spins the Earth on as a desk globe does (`Hand::free_spin`); a finger
//!   put down on it while it spins stops it dead, and the light nearest that finger raises its card, as a
//!   child stops a spinning globe to see where they'll go. Two fingers put down together (two people) pick
//!   the nearest toy for company (`doors/play.rs`).
//! - **The lights say who they're for**: a toy for company wears a hairline orbit, two beads on it for two, five
//!   for a group (`doors/play.rs`).
//! - **Every toy for a screen reader**: every toy A to Z, each at its light when in view; pressing one turns
//!   the Earth to it and raises its card.
//!
//! Until the reader has stopped a spin once, and once they have opened a few toys, the Earth left alone
//! sometimes says how, in place of a tagline (`SPIN_HINT`).

use toy_kit::{Ctx, Haptic, Phase, PointerEvent};

use crate::Terra;

/// The fling (points a second) a finger must find the Earth spinning at to stop it and pick.
const CATCH_AT: f64 = 160.0;
/// A second finger this soon after the first (seconds) stops it with it: two people.
const TOGETHER: f64 = 0.22;
/// A stopping finger that slides this far (points) before the pick is grabbing the Earth again, not stopping it.
const SLIDE: f64 = 22.0;
/// Opened this many toys, and never yet stopped a spin: the hint may come up.
const HINT_AFTER: usize = 1;
pub const SPIN_HINT: &str = "Spin the Earth hard. Stop it with a finger.";
/// While the Earth spins free and no one has yet stopped one: what to do now.
pub const STOP_HINT: &str = "Put a finger down to stop it.";

/// A spin being stopped: when the first finger landed, and every finger that stopped it (id, where).
type Stopping = (f64, Vec<(u64, [f64; 2])>);

#[derive(Clone, Debug, Default)]
pub struct Catch {
    pending: Option<Stopping>,
    /// The reader has stopped a spin to pick a toy (kept: the hint goes for good).
    pub spun: bool,
}

impl Terra {
    /// A finger down on the Earth (before the hand stops the spin): whether it stops a free spin, or joins
    /// the finger that just did. The finger then never taps.
    pub(crate) fn catch_down(&mut self, ctx: &mut Ctx, e: &PointerEvent) -> bool {
        if let Some((t0, fingers)) = self.catch.pending.as_mut() {
            if e.t - *t0 <= TOGETHER {
                fingers.push((e.id, [e.x, e.y]));
                ctx.feel(Haptic::Firm);
                if let Some(ll) = self.globe.unproject(e.x, e.y) {
                    self.life.ring(ll, e.t);
                }
                return true;
            }
            return false;
        }
        let (v, free) = self.globe.hand.spinning();
        if !free || v < CATCH_AT || !self.downs.is_empty() {
            return false;
        }
        self.catch.pending = Some((e.t, vec![(e.id, [e.x, e.y])]));
        // stopped dead: a low knock and a thud under the finger, a ring of ink where it landed
        ctx.feel(Haptic::Thud);
        let pan = ((e.x / ctx.points()[0]) * 2.0 - 1.0) as f32;
        self.strike(-5, 0.3, pan * 0.5);
        if let Some(ll) = self.globe.unproject(e.x, e.y) {
            self.life.ring(ll, e.t);
        }
        true
    }

    /// A stopping finger that slides away is grabbing the Earth to turn it again: no pick.
    pub(crate) fn catch_move(&mut self, e: &PointerEvent) {
        let Some((_, fingers)) = self.catch.pending.as_ref() else {
            return;
        };
        let slid = fingers
            .iter()
            .any(|(id, at)| *id == e.id && (e.x - at[0]).hypot(e.y - at[1]) > SLIDE);
        if slid || (e.phase == Phase::Cancel && fingers.iter().any(|f| f.0 == e.id)) {
            self.catch.pending = None;
        }
    }

    /// Each frame on the Earth: a stopped spin picks once the second finger has had its moment.
    pub(crate) fn catch_step(&mut self, ctx: &mut Ctx, t: f64) {
        let Some((t0, fingers)) = self.catch.pending.as_ref() else {
            return;
        };
        if t - *t0 < TOGETHER {
            return;
        }
        // (one left over from before a toy was opened, its finger's place under another camera: dropped)
        if t - *t0 > TOGETHER + 0.5 {
            self.catch.pending = None;
            return;
        }
        let n = fingers.len() as f64;
        let at = fingers
            .iter()
            .fold([0.0, 0.0], |m, f| [m[0] + f.1[0] / n, m[1] + f.1[1] / n]);
        let together = fingers.len() > 1;
        let froms: Vec<_> = fingers
            .iter()
            .filter_map(|f| self.globe.unproject(f.1[0], f.1[1]))
            .collect();
        self.catch.pending = None;
        if let Some(i) = self.pick(at, together) {
            self.catch.spun = true;
            self.life.thread = Some((froms, i, t));
            self.raise_card(ctx, i, t);
        }
    }

    /// The toy whose light is nearest `at` (points) among all facing the reader (lights, not pinpricks), each gathered light counted
    /// at its own place; with `together`, among the toys for company, if any face the reader.
    pub(crate) fn pick(&self, at: [f64; 2], together: bool) -> Option<usize> {
        let near = |want: bool| {
            (0..self.life.doors.len())
                .filter(|&i| !want || self.life.company[i].together())
                // (a pinprick is not a light to land on: `doors/dozen.rs`)
                .filter(|&i| !self.life.faint(&self.globe, i))
                .filter_map(|i| {
                    let (p, f) = self.life.seen_at(&self.globe, i);
                    (f > 0.35).then(|| (i, (p[0] - at[0]).hypot(p[1] - at[1])))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        };
        together
            .then(|| near(true))
            .flatten()
            .or_else(|| near(false))
    }

    /// The line at the top of the Earth: while it spins free for someone who has never stopped one, how to;
    /// left alone, the first time after a toy and every other time after, the spin's hint, until the reader
    /// has used it; else the tagline.
    pub(crate) fn earth_line(&self) -> Option<&'static str> {
        let (v, free) = self.globe.hand.spinning();
        if !self.catch.spun && free && v > CATCH_AT && self.card.is_none() {
            return Some(STOP_HINT);
        }
        let line = self.tagline.now()?;
        let hint = !self.catch.spun
            && self.seen.len() >= HINT_AFTER
            && !self.reduce_motion
            && self.tagline.shown % 2 == 1;
        Some(if hint { SPIN_HINT } else { line })
    }

    /// Terra's buttons for a screen reader now: the card (to open it), then every toy by name, A to Z, each at its
    /// light if it faces the reader (alone or gathered) and else at the Earth's middle. Every toy is one press
    /// away, and a press turns the Earth to it and raises its card. (The order never follows the turning Earth,
    /// so the button read is the button pressed.)
    pub(crate) fn button_list(&self, ctx: &Ctx) -> Vec<(String, [f64; 2], Option<usize>)> {
        let mut out = Vec::new();
        if self.card.is_some_and(|c| c.gone.is_none()) {
            let s = crate::card::shape(ctx.points(), self.text).pic;
            let mid = [(s[0] + s[2]) / 2.0, (s[1] + s[3]) / 2.0];
            let d = &self.life.doors[self.door];
            out.push((format!("Open {}", d.name), mid, None));
        }
        let d = self.globe.disc();
        let mut at = vec![[d.cx, d.cy]; self.life.doors.len()];
        for s in self.life.shown(&self.globe) {
            if s.facing > 0.35 {
                for &i in &s.doors {
                    at[i] = s.at;
                }
            }
        }
        // (in Games only the games: the rest have no light there)
        let mut all: Vec<usize> = (0..at.len()).filter(|&i| self.life.here_now(i)).collect();
        all.sort_by_key(|&i| (self.life.doors[i].name.to_lowercase(), i));
        for i in all {
            out.push((self.life.doors[i].name.into(), at[i], Some(i)));
        }
        out
    }

    /// Where the reader's finger would find the light of toy `i` now, if it faces them (for the tests).
    #[cfg(test)]
    pub(crate) fn light_at(&self, i: usize) -> Option<[f64; 2]> {
        let (p, f) = self.life.spot(&self.globe, i);
        (f > 0.35).then_some(p)
    }
}
