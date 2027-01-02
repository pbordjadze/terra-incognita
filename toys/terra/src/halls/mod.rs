//! The museum's wings as globes, so a reader can see where each toy's style, voice and science came
//! from. The sheet's wings (Animation, Sound, Science, Place;
//! toy-kit museum.rs) each get an Earth of their own: Place is Terra's Earth as it always was, the lights
//! where the toys are real; in Animation each light stands where the film its look follows was made, in
//! Sound where its voice's instrument or machine came from, in Science where its study was done
//! (`Exhibit::at`). Each wing's Earth is drawn in a process of its own (`pass.rs`, SOURCES.md › The wings'
//! globes): an ink-and-paint cel, a gramophone record, a cyanotype. Going from one wing to another the
//! Earth dissolves into the next's while every light travels over the globe to its new place.

mod faults;
mod pass;
mod terra;

pub use faults::Watch;

use toy_kit::info::{Exhibit, Kind, Origin};
use toy_kit::{Globe, Gpu};

use crate::doors::Door;

/// The change of wing, seconds: the Earth's dissolve and the lights' journeys.
pub const CHANGE: f64 = 1.8;
/// How long the lights' setting off is spread over (the first leaves at once, the last this much later).
const STAGGER: f64 = 0.45;

/// Where a toy's light stands in a wing: the place its label there names (the first, if it has two), or its
/// own place if the label names none, or if it has no label in that wing.
pub fn spot(door: &Door, museum: &[Exhibit], kind: Kind) -> [f64; 2] {
    if kind == Kind::Place {
        return door.at;
    }
    match museum.iter().find(|e| e.kind == kind).and_then(|e| e.at) {
        Some(Origin::At(p)) => p,
        _ => door.at,
    }
}

/// A toy's card's words in a wing: its name, then the work its label there credits ("Growth"), then where and
/// when it was made (the label's last two parts: "Tokyo, 1983"; the whole credit is on the sheet's wall label).
/// In Place, or with no label in that wing, the postcard's own (its name, its place, its line).
pub fn words(door: &Door, museum: &[Exhibit], kind: Kind) -> [&'static str; 3] {
    match museum
        .iter()
        .find(|e| e.kind == kind && kind != Kind::Place)
    {
        Some(e) => [door.name, e.title, where_and_when(e.by)],
        None => [door.name, door.place, door.line],
    }
}

/// A credit's last two parts ("Yoichiro Kawaguchi, Tokyo, 1983": "Tokyo, 1983"), or all of it if it has fewer.
fn where_and_when(by: &'static str) -> &'static str {
    let mut cut = by.len();
    for _ in 0..2 {
        match by[..cut].rfind(", ") {
            Some(i) => cut = i,
            None => return by,
        }
    }
    &by[cut + 2..]
}

/// The most Earths dissolving at once (fast taps along the switch): past this the oldest, nearly covered, goes.
const MOST_LAYERS: usize = 6;

/// The wing shown, and the change into it. A pick always takes at once, even mid-change: each light sets off
/// from wherever it is then, and the new wing's Earth dissolves in over whatever shows, so no light jumps and no
/// pick waits (`layers`).
pub struct Halls {
    /// The wing picked last: the switch shows it, the cards speak of it, the lights are on their way to it.
    pub kind: Kind,
    /// The Earths showing, the oldest first, each with when it began to dissolve in over the ones beneath (the
    /// first is whole). One once a change is over.
    layers: Vec<(Kind, f64)>,
    /// When the last pick came (the lights' journeys are timed from it).
    t0: f64,
    /// How many picks there have been: a new one sets every light off from where it is (`Life::update`).
    pub picks: u64,
    /// The clock last seen: one run back moves every time here back with it, so no change is left hanging.
    last: f64,
    passes: Option<pass::Passes>,
    /// The lights that have landed since the change began (each rings once as it lands: `terra.rs`).
    landed: Vec<bool>,
}

impl Default for Halls {
    /// The Place wing; or the wing `TERRA_HALL` names ("animation", "sound", "science"), for a check's pictures.
    fn default() -> Self {
        let kind = std::env::var("TERRA_HALL")
            .ok()
            .and_then(|w| Kind::by_wing(&w))
            .unwrap_or(Kind::Place);
        Halls {
            kind,
            layers: vec![(kind, -100.0)],
            t0: -100.0,
            picks: 0,
            last: 0.0,
            passes: None,
            landed: Vec::new(),
        }
    }
}

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Halls {
    /// Into wing `kind` from whatever shows (at once under Reduce Motion: the lights and the Earth are there).
    pub fn go(&mut self, kind: Kind, t: f64, reduce_motion: bool) {
        self.keep_time(t);
        if kind == self.kind {
            return;
        }
        self.kind = kind;
        self.picks += 1;
        self.landed.clear();
        if reduce_motion {
            self.t0 = t - CHANGE;
            self.layers = vec![(kind, self.t0)];
            return;
        }
        self.t0 = t;
        self.layers.push((kind, t));
        if self.layers.len() > MOST_LAYERS {
            // the one showing least goes (never the newest), so what shows changes by no more than that
            let share = self.shares_of(t);
            let least = (0..self.layers.len() - 1)
                .min_by(|&a, &b| share[a].total_cmp(&share[b]))
                .unwrap_or(0);
            self.layers.remove(least);
            if least == 0 {
                // (the oldest is whole beneath the rest: the next takes its place as the one beneath)
                self.layers[0].1 = f64::NEG_INFINITY;
            }
        }
    }

    /// The lights (of `n`) landing now, each once in a change; none under Reduce Motion's change, which is at once.
    pub fn landing(&mut self, t: f64, n: usize) -> Vec<usize> {
        if self.landed.len() != n {
            self.landed = vec![!self.changing(t); n];
        }
        let mut out = Vec::new();
        for i in 0..n {
            if !self.landed[i] && self.along(t, i, n) >= 1.0 {
                self.landed[i] = true;
                out.push(i);
            }
        }
        out
    }

    /// The wing the switch shows: the one picked last.
    pub fn picked(&self) -> Kind {
        self.kind
    }

    /// Each frame: the Earths now covered by one dissolved in over them put away, and a clock run back followed.
    pub fn step(&mut self, t: f64) {
        self.keep_time(t);
        if let Some(j) = self.layers.iter().rposition(|l| t - l.1 >= CHANGE) {
            self.layers.drain(..j);
        }
    }

    /// A clock run back (a frame's clock can) moves every time here back with it.
    pub fn keep_time(&mut self, t: f64) {
        if t < self.last {
            let back = self.last - t;
            self.t0 -= back;
            for l in &mut self.layers {
                l.1 -= back;
            }
        }
        self.last = t;
    }

    /// Whether the wing's Earth is all that shows (opaque, every pixel), so the kit's beneath needn't be drawn.
    pub fn covers(&self, t: f64) -> bool {
        self.kind != Kind::Place && !self.changing(t)
    }

    /// Whether light `i` of `n` has reached its place in the wing shown, as of the last frame.
    pub fn arrived(&self, i: usize, n: usize) -> bool {
        self.along(self.last, i, n) >= 1.0
    }

    /// Whether the last change is over, as of the last frame.
    pub fn settled(&self) -> bool {
        !self.changing(self.last)
    }

    pub fn changing(&self, t: f64) -> bool {
        t - self.t0 < CHANGE
    }

    /// How far light `i` of `n` is on its way into the wing (0 where it set off, 1 there), eased.
    pub fn along(&self, t: f64, i: usize, n: usize) -> f64 {
        let delay = STAGGER * (i as f64 * 0.618_034).fract() * (n > 1) as u8 as f64;
        ease((t - self.t0 - delay) / (CHANGE - STAGGER))
    }

    /// Where light `i` is now, on its way from where it was when the last pick came (`from`) to its place in the
    /// wing shown: along the great circle between them, so it travels over the Earth's face.
    pub fn now(
        &self,
        t: f64,
        i: usize,
        n: usize,
        from: [f64; 2],
        spots: &[[f64; 2]; 4],
    ) -> [f64; 2] {
        slerp(from, spots[wing(self.kind)], self.along(t, i, n))
    }

    /// Each layer's share of the picture: its own dissolve, times what the ones over it leave (the oldest whole).
    fn shares_of(&self, t: f64) -> Vec<f64> {
        let n = self.layers.len();
        let mut share = vec![0.0; n];
        let mut left = 1.0;
        for j in (0..n).rev() {
            let a = if j == 0 {
                1.0
            } else {
                ease((t - self.layers[j].1) / CHANGE)
            };
            share[j] = a * left;
            left *= 1.0 - a;
        }
        share
    }

    /// How many Earths are dissolving in over the oldest.
    pub fn coming(&self) -> usize {
        self.layers.len().saturating_sub(1)
    }

    /// How much of the picture each wing's Earth is now (`Kind::ALL`'s order; Place's the kit's Earth).
    pub fn shares(&self, t: f64) -> [f64; 4] {
        let mut out = [0.0; 4];
        for (l, s) in self.layers.iter().zip(self.shares_of(t)) {
            out[wing(l.0)] += s;
        }
        out
    }

    /// How much of each Earth showing to draw over the ones beneath it, the oldest first, so that together they
    /// show each as much as the dissolves say (the newest `a` of it, the one beneath `a` of the rest, and so on);
    /// the Place wing's is the kit's Earth, beneath them all.
    pub fn alphas(&self, t: f64) -> Vec<(Kind, f64)> {
        let n = self.layers.len();
        let share = self.shares_of(t);
        // drawn oldest first, over the kit's Earth: each at the share it must end with, over what the ones
        // drawn after it leave of it
        let mut out = Vec::new();
        let mut over = 1.0;
        for j in (0..n).rev() {
            if self.layers[j].0 == Kind::Place {
                continue;
            }
            let alpha = if over > 1e-9 {
                (share[j] / over).clamp(0.0, 1.0)
            } else {
                0.0
            };
            over *= 1.0 - alpha;
            out.push((self.layers[j].0, alpha));
        }
        out.reverse();
        out
    }

    /// The wing's Earth over the kit's (which is the Place wing's), dissolving from whatever showed.
    #[allow(clippy::too_many_arguments)] // a drawing call: each argument is one thing it draws with
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        globe: &Globe,
        t: f64,
        reduce_motion: bool,
        target: &wgpu::TextureView,
    ) {
        let layers = self.alphas(t);
        if layers.is_empty() {
            return;
        }
        let passes = self
            .passes
            .get_or_insert_with(|| pass::Passes::new(gpu, globe));
        for (slot, (kind, alpha)) in layers.into_iter().enumerate() {
            let f = pass::Frame {
                t,
                alpha,
                reduce_motion,
            };
            passes.draw(gpu, enc, globe, kind, &f, slot, target);
        }
    }
}

/// A wing's place in `Kind::ALL`'s order (each light's places and words are kept in it).
pub fn wing(kind: Kind) -> usize {
    Kind::ALL.iter().position(|&w| w == kind).unwrap_or(3)
}

/// Between two places (longitude, latitude) along the great circle, `u` of the way.
fn slerp(a: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    if u <= 0.0 || a == b {
        return a;
    }
    if u >= 1.0 {
        return b;
    }
    let xyz = |p: [f64; 2]| {
        let (lo, la) = (p[0].to_radians(), p[1].to_radians());
        [la.cos() * lo.sin(), la.sin(), la.cos() * lo.cos()]
    };
    let (p, q) = (xyz(a), xyz(b));
    let c = (p[0] * q[0] + p[1] * q[1] + p[2] * q[2]).clamp(-1.0, 1.0);
    let w = c.acos();
    if w < 1e-6 {
        return b;
    }
    if w > std::f64::consts::PI - 1e-4 {
        // the far side of the Earth: every great circle goes there, so take one a hair to the north (or south)
        let tilt = if b[1] > 89.0 { -0.5 } else { 0.5 };
        return slerp(a, [b[0], b[1] + tilt], u);
    }
    let (s0, s1) = (((1.0 - u) * w).sin() / w.sin(), (u * w).sin() / w.sin());
    let r = [0, 1, 2].map(|j| p[j] * s0 + q[j] * s1);
    [
        r[0].atan2(r[2]).to_degrees(),
        r[1].clamp(-1.0, 1.0).asin().to_degrees(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_light_has_a_place_in_every_wing() {
        // a toy's labels each say where their work comes from, so its light has somewhere to stand in
        // each wing: a new toy's look, sound and science labels need `.at(lon, lat)` or `.here()`
        for d in crate::doors::doors() {
            let m = (d.museum)();
            for kind in [Kind::Look, Kind::Sound, Kind::Real] {
                for e in m.iter().filter(|e| e.kind == kind) {
                    assert!(
                        e.at.is_some(),
                        "{}: its {} label \"{}\" says nowhere: add .at(lon, lat) where it comes from, or .here()",
                        d.id,
                        kind.wing(),
                        e.title
                    );
                }
            }
            assert!(
                m.iter().any(|e| e.kind == Kind::Real) && m.iter().any(|e| e.kind == Kind::Sound),
                "{}: no Science or Sound label, so no place in those wings",
                d.id
            );
        }
    }

    #[test]
    fn a_card_says_where_and_when() {
        assert_eq!(
            where_and_when("Yoichiro Kawaguchi, Tokyo, 1983"),
            "Tokyo, 1983"
        );
        assert_eq!(
            where_and_when("Robert Moog, Trumansburg, New York, 1964"),
            "New York, 1964"
        );
        assert_eq!(
            where_and_when("Edo, from the early 1800s"),
            "Edo, from the early 1800s"
        );
        assert_eq!(where_and_when("Pando"), "Pando");
    }

    #[test]
    fn a_wing_picked_mid_change_takes_at_once() {
        let mut h = Halls::default();
        h.go(Kind::Look, 0.0, false);
        h.go(Kind::Sound, 0.5, false);
        assert_eq!((h.kind, h.picked(), h.picks), (Kind::Sound, Kind::Sound, 2));
        h.step(CHANGE + 0.6);
        assert_eq!(h.alphas(CHANGE + 0.6), vec![(Kind::Sound, 1.0)]);
        let far = slerp([0.0, 0.0], [180.0, 0.0], 0.5);
        assert!(far.iter().all(|v| v.is_finite()) && far[1].abs() > 80.0);
    }

    #[test]
    fn earths_dissolving_at_once_show_as_much_as_their_dissolves_say() {
        // Place, then Animation half in, then Sound a quarter in: the picture is a quarter Sound, the rest
        // Animation and Place half and half; drawn in passes one over the other
        let mut h = Halls::default();
        h.go(Kind::Look, 0.0, false);
        let t = CHANGE / 2.0;
        h.go(Kind::Sound, t - 0.2 * CHANGE, false);
        let a = ease(0.5);
        let b = ease(0.2);
        let shown = h.alphas(t);
        assert_eq!(shown.len(), 2);
        // composited over the kit's Earth: what is left of each
        let (look, sound) = (shown[0].1, shown[1].1);
        assert!((sound - b).abs() < 1e-9);
        assert!((look * (1.0 - sound) - a * (1.0 - b)).abs() < 1e-9);
        // back to Place mid-dissolve: the kit's Earth comes up over both, nothing of them pops
        let mut h = Halls::default();
        h.go(Kind::Look, 0.0, false);
        h.go(Kind::Place, CHANGE / 2.0, false);
        let just = h.alphas(CHANGE / 2.0 + 1e-6);
        assert!((just[0].1 - ease(0.5)).abs() < 1e-3);
        h.step(CHANGE * 1.6);
        assert!(h.alphas(CHANGE * 1.6).is_empty());
    }

    #[test]
    fn a_clock_run_back_leaves_no_change_hanging() {
        let mut h = Halls::default();
        h.step(100.0);
        h.go(Kind::Look, 100.0, false);
        h.step(50.0);
        assert!(h.changing(50.0));
        h.step(50.0 + CHANGE + 0.01);
        assert!(!h.changing(50.0 + CHANGE + 0.01));
    }

    #[test]
    fn a_journey_follows_the_great_circle() {
        let (a, b) = ([0.0, 0.0], [90.0, 0.0]);
        let m = slerp(a, b, 0.5);
        assert!((m[0] - 45.0).abs() < 1e-9 && m[1].abs() < 1e-9);
        assert_eq!(slerp(a, b, 0.0), a);
        assert_eq!(slerp(a, b, 1.0), b);
        // over the pole, not round the equator
        let m = slerp([0.0, 60.0], [180.0, 60.0], 0.5);
        assert!(m[1] > 89.0);
    }
}
