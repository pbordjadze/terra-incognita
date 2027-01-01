//! The keeper's dish, shared: every phone steps the same night alike (`steps.rs`), but a friend who came in
//! the middle of it laid their dish fresh, and a step heard late can tip a drop one way here and another
//! there. So every `SHARE_S` the keeper sends its oil's drops (`PER_WORD` a word) and its fish, all of one
//! step, and a follower that has heard all of them takes them as its own: the two dishes stay one.
//! Everything heard is checked (`friends.rs`) and clamped again here.

use crate::friends::Word;
use crate::oil::{self, Blob};
use crate::water::FISH;
use crate::Spawning;
use toy_kit::Ctx;

/// How often the keeper sends its dish (seconds).
const SHARE_S: f32 = 2.0;
/// Drops a word.
pub const PER_WORD: usize = 20;
/// The most words of drops (and one more of the fish).
pub const PARTS: u32 = oil::MOST.div_ceil(PER_WORD) as u32;

/// A dish being heard, word by word: its night, its step, how many words of drops, which have come.
pub(crate) struct Shared {
    round: u32,
    step: u32,
    parts: u32,
    got: u32,
    blobs: Vec<Blob>,
    fish: Vec<[i32; 7]>,
}

fn blob_word(b: &Blob) -> [i32; 8] {
    let wob = (b.age * 0.9 + b.phase).rem_euclid(std::f32::consts::TAU);
    [
        (b.x * 100.0) as i32,
        (b.y * 100.0) as i32,
        (b.r * 100.0) as i32,
        (b.grow * 100.0) as i32,
        (b.tint[0] * 100.0) as i32,
        (b.tint[1] * 100.0) as i32,
        (b.tint[2] * 100.0) as i32,
        (wob * 1000.0) as i32,
    ]
}

fn word_blob(v: &[i32; 8]) -> Blob {
    let f = |i: usize, k: f32| v[i] as f32 / k;
    Blob {
        x: f(0, 100.0).clamp(0.0, crate::dye::NX as f32),
        y: f(1, 100.0).clamp(0.0, crate::dye::NY as f32),
        r: f(2, 100.0).clamp(0.3, 10.0),
        grow: f(3, 100.0).clamp(0.0, 10.0),
        tint: [f(4, 100.0), f(5, 100.0), f(6, 100.0)].map(|t| t.clamp(0.0, 2.5)),
        age: 0.0,
        phase: f(7, 1000.0).clamp(0.0, std::f32::consts::TAU),
    }
}

impl Spawning {
    /// The keeper's dish, sent now and then.
    pub(crate) fn share(&mut self, ctx: &mut Ctx, dt: f32) {
        if !ctx.together.keeper() || !ctx.together.with_friends() {
            self.since_share = 0.0;
            return;
        }
        self.since_share += dt;
        if self.since_share < SHARE_S {
            return;
        }
        self.since_share = 0.0;
        let blobs = &self.dye.oil.blobs;
        let parts = blobs.len().div_ceil(PER_WORD).max(1) as u32;
        let head = |k: u32| Some([self.night.round, self.stepped, k, parts]);
        for k in 0..parts {
            let at = k as usize * PER_WORD;
            let o = blobs
                .iter()
                .skip(at)
                .take(PER_WORD)
                .map(blob_word)
                .collect();
            let w = Word {
                q: head(k),
                o: Some(o),
                ..Word::default()
            };
            ctx.together.send(w.text());
        }
        let f = self
            .water
            .fish
            .iter()
            .map(|f| {
                [
                    (f.x.clamp(-1.0, 2.0) * 1e4) as i32,
                    (f.y.clamp(-1.0, 2.0) * 1e4) as i32,
                    (f.vx.clamp(-1.0, 1.0) * 1e4) as i32,
                    (f.vy.clamp(-1.0, 1.0) * 1e4) as i32,
                    (f.full.clamp(0.0, 1.0) * 1e4) as i32,
                    (f.wander.rem_euclid(std::f32::consts::TAU) * 1e3) as i32,
                    (f.home.clamp(0.0, 1.0) * 1e4) as i32,
                ]
            })
            .collect();
        let w = Word {
            q: head(parts),
            f: Some(f),
            ..Word::default()
        };
        ctx.together.send(w.text());
    }

    /// A word of the keeper's dish (a follower's): gathered, and taken once all of one step has come.
    pub(crate) fn take_share(&mut self, w: &Word) {
        let Some([round, step, part, parts]) = w.q else {
            return;
        };
        if round != self.night.round || parts == 0 || parts > PARTS || part > parts {
            return;
        }
        let fresh = self
            .shared
            .as_ref()
            .is_none_or(|s| (s.round, s.step, s.parts) != (round, step, parts));
        if fresh {
            self.shared = Some(Shared {
                round,
                step,
                parts,
                got: 0,
                blobs: Vec::with_capacity(oil::MOST),
                fish: Vec::with_capacity(FISH),
            });
        }
        let Some(s) = self.shared.as_mut() else {
            return;
        };
        if s.got & (1 << part) != 0 {
            return;
        }
        s.got |= 1 << part;
        if let Some(o) = &w.o {
            for v in o.iter().take(oil::MOST - s.blobs.len().min(oil::MOST)) {
                s.blobs.push(word_blob(v));
            }
        }
        if let Some(f) = &w.f {
            s.fish = f.clone();
        }
        if s.got != (1 << (parts + 1)) - 1 {
            return;
        }
        let s = self.shared.take().unwrap_or_else(|| unreachable!());
        self.dye.oil.blobs.clear();
        self.dye.oil.blobs.extend(s.blobs);
        if s.fish.len() == self.water.fish.len() {
            for ((f, v), n) in self.water.fish.iter_mut().zip(&s.fish).zip(&mut self.nudge) {
                let g = |i: usize, k: f32| v[i] as f32 / k;
                // (a cut-out slid to where the keeper's is over a few steps, never jumped)
                *n = [
                    g(0, 1e4).clamp(-1.0, 2.0) - f.x,
                    g(1, 1e4).clamp(-1.0, 2.0) - f.y,
                ];
                f.vx = g(2, 1e4).clamp(-1.0, 1.0);
                f.vy = g(3, 1e4).clamp(-1.0, 1.0);
                f.full = g(4, 1e4).clamp(0.0, 1.0);
                f.wander = g(5, 1e3).clamp(0.0, std::f32::consts::TAU);
                f.home = g(6, 1e4).clamp(0.0, 1.0);
            }
        }
    }
}

impl Spawning {
    /// A step of the fish's slide to the keeper's places.
    pub(crate) fn nudge_fish(&mut self) {
        for (f, n) in self.water.fish.iter_mut().zip(&mut self.nudge) {
            let (dx, dy) = (n[0] * 0.12, n[1] * 0.12);
            f.x += dx;
            f.y += dy;
            *n = [n[0] - dx, n[1] - dy];
        }
    }
}
