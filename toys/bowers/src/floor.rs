//! The forest floor's layout and its happenings: where the blue things lie at a round's start, the
//! rosellas that cross and moult, the female waiting when the courts are level at the bell, and what is
//! already happening in the toy's first second.
//!
//! The floor is not a grid of prizes. Under a rainforest canopy things lie where they fell: two berries
//! dropped together under the fruiting tree, a feather somewhere else, a bottle top or a flower, a dead leaf
//! and a snail's shell among them, and the rest of the floor bare litter. Each half is laid out the same,
//! mirrored, so neither is luckier; the layout changes every round.

use crate::game::{At, Game, Kind, Rng, Rosella};

impl Game {
    /// A new round: each court with two blue things, a few more lying on the floor between.
    pub fn reset(&mut self, round: u32) {
        self.rng = Rng::new(0xB0E5 ^ self.seed ^ (round as u64).wrapping_mul(7919));
        self.items.clear();
        self.female = None;
        self.waiting = None;
        let kinds = [Kind::Feather, Kind::Cap, Kind::Berry, Kind::Flower];
        for s in 0..2 {
            for k in 0..2 {
                let u = if k == 0 { -0.45 } else { 0.4 };
                let p = self.bowers[s].on_court(u, 0.2 * self.rng.signed());
                self.add(p, kinds[k * 2 + s % 2], At::Court(s));
            }
            let b = &mut self.birds[s];
            b.p = self.bowers[s].court_pt();
            b.to = b.p;
            b.carrying = None;
            b.stun = 0.0;
            b.lunge = 0.0;
            b.dance = 0.0;
            b.face = if s == 0 { 1.0 } else { -1.0 };
        }
        // where things lie (across 0..1, deep 0..1 of a half from its player's edge): the fruiting tree's
        // drop to one side, the rest wherever
        let r = &mut self.rng;
        let tree = if r.unit() < 0.5 { 0.2 } else { 0.8 };
        let tree = [tree + 0.06 * r.signed(), 0.80 + 0.08 * r.unit()];
        let lone = [1.0 - tree[0] + 0.12 * r.signed(), 0.66 + 0.12 * r.unit()];
        let mid = [0.5 + 0.12 * r.signed(), 0.88 + 0.06 * r.unit()];
        let third = if r.unit() < 0.5 {
            Kind::Cap
        } else {
            Kind::Flower
        };
        let tilt = r.signed();
        let lay: [([f64; 2], Kind); 6] = [
            ([tree[0] - 0.035, tree[1]], Kind::Berry),
            ([tree[0] + 0.03, tree[1] + 0.03 * tilt], Kind::Berry),
            (lone, Kind::Feather),
            (mid, third),
            ([tree[0] + 0.08, tree[1] - 0.07], Kind::Leaf),
            ([lone[0] + 0.1 * tilt, lone[1] + 0.14], Kind::Shell),
        ];
        for (q, kind) in lay {
            for s in 0..2 {
                let seat = self.bowers[s].seat;
                let [w, h] = seat.size();
                let a = if s == 0 { q[0] } else { 1.0 - q[0] };
                let p = seat.to_screen([a.clamp(0.06, 0.94) * w, q[1].clamp(0.6, 0.95) * h]);
                self.add(p, kind, At::Loose);
            }
        }
    }

    /// A rosella sets off across the line where the halves meet, `off` (a fraction of the screen) off it,
    /// to let its feather go `drop` of the way across; `lead` puts it so many seconds short of the drop
    /// already (else it comes in from the edge).
    pub(crate) fn launch(&mut self, off: f64, drop: f64, lead: Option<f64>) {
        let [w, h] = self.size;
        let (along, across) = if h >= w { (0, 1) } else { (1, 0) };
        let span = self.size[along];
        let from_start = self.rng.unit() < 0.5;
        let speed = 170.0 + 50.0 * self.rng.unit();
        let dir = if from_start { 1.0 } else { -1.0 };
        let drop_x = span * drop;
        let mut p = [0.0; 2];
        let mut v = [0.0; 2];
        p[along] = match lead {
            Some(s) => drop_x - dir * speed * s,
            None if from_start => -30.0,
            None => span + 30.0,
        };
        p[across] = self.size[across] * (0.5 + off);
        v[along] = dir * speed;
        v[across] = if off == 0.0 {
            0.0
        } else {
            -12.0 * self.rng.signed()
        };
        if self.rosellas.len() < 4 {
            self.rosellas.push(Rosella {
                p,
                v,
                drop_x,
                dropped: false,
                flap: self.rng.unit(),
            });
        }
    }

    /// The bell has gone with the courts level: she waits at the middle, and a rosella crosses at once and
    /// lets a feather go over the very middle, for whichever bird is quicker to it.
    pub fn wait(&mut self) {
        if self.waiting.is_some() {
            return;
        }
        self.waiting = Some(self.t);
        self.events.push(crate::game::Ev::Waits);
        if self.on[crate::game::ROSELLAS] {
            self.launch(0.0, 0.5, Some(0.5));
        }
    }

    /// The toy's first second: a rosella pair already crossing, one about to let a feather go, and the
    /// near male already flying out after something blue.
    pub fn opening(&mut self) {
        self.rosellas.clear();
        self.launch(0.1, 0.4, Some(0.45));
        if let Some(&r) = self.rosellas.first() {
            // its mate a length behind, keeping its feathers
            self.rosellas.push(Rosella {
                p: [r.p[0] - r.v[0] * 0.3, r.p[1] - r.v[1] * 0.3 + 22.0],
                dropped: true,
                flap: r.flap + 0.4,
                ..r
            });
        }
        if let Some(to) = self.nearest(0, |a| a == At::Loose) {
            let b = &mut self.birds[0];
            if b.carrying.is_none() {
                b.to = to;
                b.think = self.t + 1.2;
            }
        }
        self.next_rosella = self.t + 3.5;
    }
}
