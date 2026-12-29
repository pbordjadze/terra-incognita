//! The museum's wings as globes, so a reader can see where each toy's style, voice and science came
//! from. The sheet's wings (Animation, Sound, Science, Place;
//! toy-kit museum.rs) each get an Earth of their own: Place is Terra's Earth as it always was, the lights
//! where the toys are real; in Animation each light stands where the film its look follows was made, in
//! Sound where its voice's instrument or machine came from, in Science where its study was done
//! (`Exhibit::at`). Each wing's Earth is drawn in a process of its own (`pass.rs`, SOURCES.md › The wings'
//! globes): an ink-and-paint cel, a gramophone record, a cyanotype. Going from one wing to another the
//! Earth dissolves into the next's while every light travels over the globe to its new place.

mod pass;
mod terra;

use toy_kit::info::{Exhibit, Kind, Origin};
use toy_kit::{Globe, Gpu};

use crate::doors::Door;

/// The change of wing, seconds: the Earth's dissolve and the lights' journeys.
pub const CHANGE: f64 = 1.8;
/// How long the lights' setting off is spread over (the first leaves at once, the last this much later).
const STAGGER: f64 = 0.45;

/// How many wings the museum has (`Kind::ALL`).
pub const WINGS: usize = Kind::ALL.len();

/// Wing `kind`'s place in `Kind::ALL`.
pub fn wing(kind: Kind) -> usize {
    Kind::ALL
        .iter()
        .position(|&w| w == kind)
        .unwrap_or(WINGS - 1)
}

/// Whether a toy has a light in wing `kind`: in every wing but Games, always (where a label names nowhere, at
/// its own place); in Games only a game: one played with someone else (`together`, from `play::company`), at its
/// own place, or a traditional game, which has a label there naming where it began.
pub fn present(museum: &[Exhibit], kind: Kind, together: bool) -> bool {
    kind != Kind::Game || together || museum.iter().any(|e| e.kind == Kind::Game)
}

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

/// The wing shown, and the change into it.
pub struct Halls {
    pub kind: Kind,
    from: Kind,
    t0: f64,
    passes: Option<pass::Passes>,
    /// The lights that have landed since the change began (each rings once as it lands: `terra.rs`).
    landed: Vec<bool>,
    /// A wing picked while a change was still running: it begins when that one ends (`step`), so no light jumps.
    next: Option<Kind>,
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
            from: kind,
            t0: -100.0,
            passes: None,
            landed: Vec::new(),
            next: None,
        }
    }
}

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Halls {
    /// Into wing `kind` from the one shown (at once under Reduce Motion: the lights and the Earth are there).
    pub fn go(&mut self, kind: Kind, t: f64, reduce_motion: bool) {
        if self.changing(t) && !reduce_motion {
            self.next = (kind != self.kind).then_some(kind);
            return;
        }
        self.next = None;
        if kind == self.kind {
            return;
        }
        self.from = self.kind;
        self.kind = kind;
        self.t0 = if reduce_motion { t - CHANGE } else { t };
        self.landed.clear();
    }

    /// The lights (of `n`) landing now, each once in a change; none under Reduce Motion's change, which is at once.
    pub fn landing(&mut self, t: f64, n: usize) -> Vec<usize> {
        if self.landed.is_empty() {
            self.landed = vec![!self.changing(t); n];
        }
        let mut out = Vec::new();
        for i in 0..n.min(self.landed.len()) {
            if !self.landed[i] && self.along(t, i, n) >= 1.0 {
                self.landed[i] = true;
                out.push(i);
            }
        }
        out
    }

    /// The wing the switch shows: the one picked last, even while the change before it finishes.
    pub fn picked(&self) -> Kind {
        self.next.unwrap_or(self.kind)
    }

    /// Begins a wing picked during the last change, once that change has ended.
    pub fn step(&mut self, t: f64, reduce_motion: bool) {
        if let Some(k) = self.next.filter(|_| !self.changing(t)) {
            self.go(k, t, reduce_motion);
        }
    }

    /// Whether the wing's Earth is all that shows (opaque, every pixel), so the kit's beneath needn't be drawn.
    pub fn covers(&self, t: f64) -> bool {
        self.kind != Kind::Place && !self.changing(t)
    }

    pub fn changing(&self, t: f64) -> bool {
        t - self.t0 < CHANGE
    }

    /// How far light `i` of `n` is on its way into the wing (0 where it was, 1 there), eased.
    pub fn along(&self, t: f64, i: usize, n: usize) -> f64 {
        let delay = STAGGER * (i as f64 * 0.618_034).fract() * (n > 1) as u8 as f64;
        ease((t - self.t0 - delay) / (CHANGE - STAGGER))
    }

    /// Where light `i` is now, between its place in the wing it left and in the one shown: along the great
    /// circle between them, so it travels over the Earth's face.
    pub fn now(&self, t: f64, i: usize, n: usize, spots: &[[f64; 2]; WINGS]) -> [f64; 2] {
        let (a, b) = (spots[wing(self.from)], spots[wing(self.kind)]);
        slerp(a, b, self.along(t, i, n))
    }

    /// How far light `i` shows now (1 in a wing it has a place in, 0 in one it hasn't), fading as it goes.
    pub fn seen(&self, t: f64, i: usize, n: usize, present: &[bool; WINGS]) -> f64 {
        let (a, b) = (present[wing(self.from)], present[wing(self.kind)]);
        let (a, b) = (a as u8 as f64, b as u8 as f64);
        a + (b - a) * self.along(t, i, n)
    }

    /// The wing's Earth over the kit's (which is the Place wing's), dissolving from the wing left.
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
        if self.kind == Kind::Place && !self.changing(t) {
            return;
        }
        let (changing, from, kind) = (self.changing(t), self.from, self.kind);
        let u = ease((t - self.t0) / CHANGE);
        let passes = self
            .passes
            .get_or_insert_with(|| pass::Passes::new(gpu, globe));
        let f = |alpha: f64| pass::Frame {
            t,
            alpha,
            reduce_motion,
        };
        if changing && from != Kind::Place && kind != Kind::Place {
            passes.draw(gpu, enc, globe, from, &f(1.0), target);
        }
        let alpha = if changing { u } else { 1.0 };
        if kind == Kind::Place {
            // back to the Place wing: the one left fades off the kit's Earth
            passes.draw(gpu, enc, globe, from, &f(1.0 - u), target);
        } else {
            passes.draw(gpu, enc, globe, kind, &f(alpha), target);
        }
    }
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
    fn only_a_game_has_a_light_in_games() {
        let chess = [
            Exhibit::game("Chaturanga", "Gupta India, about 600", "It became chess.")
                .at(80.0, 25.0),
        ];
        assert!(present(&chess, Kind::Game, false) && !present(&[], Kind::Game, false));
        assert!(
            present(&[], Kind::Game, true),
            "a toy played with someone is a game"
        );
        assert!(present(&[], Kind::Look, false) && present(&[], Kind::Place, false));
        let mut h = Halls::default();
        let p = [true, true, true, false, true];
        assert_eq!(h.seen(0.0, 0, 1, &p), 1.0);
        h.go(Kind::Game, 0.0, false);
        assert_eq!(h.seen(CHANGE + 0.1, 0, 1, &p), 0.0);
        assert!(h.seen(CHANGE * 0.5, 0, 1, &p) > 0.0);
    }

    #[test]
    fn a_wing_picked_mid_change_waits_its_turn() {
        let mut h = Halls::default();
        h.go(Kind::Look, 0.0, false);
        h.go(Kind::Sound, 0.5, false);
        assert_eq!((h.kind, h.picked()), (Kind::Look, Kind::Sound));
        h.step(0.6, false);
        assert_eq!(h.kind, Kind::Look);
        h.step(CHANGE + 0.1, false);
        assert_eq!(
            (h.kind, h.from, h.picked()),
            (Kind::Sound, Kind::Look, Kind::Sound)
        );
        let far = slerp([0.0, 0.0], [180.0, 0.0], 0.5);
        assert!(far.iter().all(|v| v.is_finite()) && far[1].abs() > 80.0);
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
