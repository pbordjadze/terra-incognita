//! The animator's hand: each exposure, every figure laid in its next position, each joint turned. A sardine's
//! tail swings on its hinge; a dolphin's tail stock and flukes beat up and down on two hinges and its flipper
//! moves a little; a gannet's wings beat on the shoulder and wrist and sweep back along its body as it folds
//! for the dive; the shark's tail sweeps. Figures far off are cut smaller and lie under a sheet of tissue, so
//! they stop only part of the light.

use crate::figures::{Frame, Laying, View};
use crate::hunters::{Flight, Hunters};
use crate::shoal::{Shoal, BL};

/// Sardines are cut a little larger than life, so a fish reads at a phone's size (SOURCES.md).
pub const FISH: f32 = 1.6;
/// The far shoal, under one sheet of tissue: how much light its card stops, and how much smaller it is cut.
const FAR_STOP: f32 = 0.6;
const FAR_SIZE: f32 = 0.85;

pub struct Far {
    fish: Vec<[f32; 3]>,
}

impl Far {
    /// The run going by, far behind: a band of fish at depth, drawn under tissue.
    pub fn new(n: usize, seed: u64) -> Far {
        let mut s = seed | 1;
        let fish = (0..n)
            .map(|_| {
                [
                    crate::shoal::rand(&mut s) * 60.0 - 30.0,
                    crate::shoal::rand(&mut s),
                    crate::shoal::rand(&mut s) * std::f32::consts::TAU,
                ]
            })
            .collect();
        Far { fish }
    }

    pub fn lay(&self, l: &mut Laying, v: &View, t: f32) {
        let (fish, tail) = (l.pieces.id("fish"), l.pieces.id("fish_tail"));
        let j = l.pieces.joint(fish, "tail");
        for f in &self.fish {
            // a band that swims right, its fish weaving through it
            let x = ((f[0] + t * 0.9 + 30.0).rem_euclid(60.0)) - 30.0;
            let band = -14.0 + 1.6 * (x * 0.15 + t * 0.1).sin();
            let y = band + (f[1] - 0.5) * 3.0 + 0.6 * (t * 0.8 + f[2]).sin();
            let dy = 0.35 * (x * 0.15 + t * 0.1).cos() * 0.15 * 2.6 + 0.25 * (t * 0.8 + f[2]).cos();
            let l2 = (1.0 + dy * dy).sqrt();
            let d = [1.0 / l2, dy / l2];
            let fr = v.figure([x, y], d, FISH * FAR_SIZE, false);
            l.lay(fr, fish, FAR_STOP);
            l.lay(
                fr.hinge(j, 0.35 * (t * 9.0 + f[2] * 3.0).sin()),
                tail,
                FAR_STOP,
            );
        }
    }
}

pub fn sardines(l: &mut Laying, v: &View, shoal: &Shoal) {
    let (fish, tail) = (l.pieces.id("fish"), l.pieces.id("fish_tail"));
    let j = l.pieces.joint(fish, "tail");
    for f in shoal.fish.iter().filter(|f| f.alive) {
        let fr = v.figure(f.p, f.d, FISH, f.d[0] < 0.0);
        l.lay(fr, fish, 1.0);
        let swing = (0.28 + 0.25 * f.fear) * f.beat.sin();
        l.lay(fr.hinge(j, swing), tail, 1.0);
    }
    let _ = BL;
}

pub fn dolphins(l: &mut Laying, v: &View, h: &Hunters) {
    let p = l.pieces;
    let (body, stock, fluke, flipper) = (
        p.id("dolphin"),
        p.id("dolphin_stock"),
        p.id("dolphin_fluke"),
        p.id("dolphin_flipper"),
    );
    let js = p.joint(body, "stock");
    let jp = p.joint(body, "flipper");
    let jf = p.joint(stock, "fluke");
    for d in &h.dolphins {
        // the body hinge is at the tail stock: lay the body so its middle sits at the dolphin's place
        let centre = [d.p[0] - d.d[0] * 0.75, d.p[1] - d.d[1] * 0.75];
        let fr = v.figure(centre, d.d, 1.0, d.left);
        let b = d.beat.sin();
        l.lay(fr, body, 1.0);
        let st = fr.hinge(js, 0.22 * b);
        l.lay(st, stock, 1.0);
        l.lay(st.hinge(jf, 0.32 * (d.beat - 0.9).sin()), fluke, 1.0);
        l.lay(
            fr.hinge(jp, 0.15 + 0.12 * (d.beat * 0.5).sin()),
            flipper,
            1.0,
        );
    }
}

pub fn gannets(l: &mut Laying, v: &View, h: &Hunters) {
    let p = l.pieces;
    let (body, wing, hand) = (p.id("gannet"), p.id("gannet_wing"), p.id("gannet_hand"));
    let jw = p.joint(body, "wing");
    let jh = p.joint(wing, "hand");
    for g in &h.gannets {
        let at = g.at();
        // the heading: along its fall, or level as it soars (tilted a little with its climb)
        let vel = if g.h > 0.0 {
            [g.v[0], g.v[1] * crate::hunters::SKY]
        } else {
            g.v
        };
        let mut d = match g.flight {
            Flight::Soar | Flight::Rest(_) => [if vel[0] < 0.0 { -1.0 } else { 1.0 }, 0.0],
            _ => vel,
        };
        if matches!(g.flight, Flight::Fold(_)) {
            // tipping over into the dive
            let k = if let Flight::Fold(k) = g.flight {
                k
            } else {
                1.0
            };
            let s = if vel[0] < 0.0 { -1.0 } else { 1.0 };
            d = [s * (1.0 - k).max(0.05), -k.max(0.2)];
        }
        if matches!(g.flight, Flight::Soar) {
            d[1] = (vel[1] * 0.08).clamp(-0.4, 0.4);
        }
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let d = [d[0] / len, d[1] / len];
        let left = d[0] < 0.0;
        let fr = v.figure(at, d, 1.0, left);
        // the wing: raised and lowered as it flaps (gliding mostly, a few beats now and then), swept back
        // along the body as it folds, and folded on its back on the water
        let beat = (g.flap * 3.4).sin() * (0.5 + 0.5 * (g.flap * 0.45).sin()).powi(2);
        let open = match g.flight {
            Flight::Rest(_) => 2.95,
            _ => 1.85 + 0.6 * beat,
        };
        let shoulder = open * (1.0 - g.wings) + 2.95 * g.wings;
        let wrist = match g.flight {
            Flight::Rest(_) => 0.1,
            _ => (-0.35 * (g.flap * 3.4 - 0.6).sin() * (1.0 - g.wings)) + 0.1 * g.wings,
        };
        l.lay(fr, body, 1.0);
        let w = fr.hinge(jw, shoulder);
        l.lay(w, wing, 1.0);
        l.lay(w.hinge(jh, wrist), hand, 1.0);
    }
}

pub fn shark(l: &mut Laying, v: &View, h: &Hunters) {
    let p = l.pieces;
    let (body, tail) = (p.id("shark"), p.id("shark_tail"));
    let j = p.joint(body, "tail");
    let s = &h.shark;
    let centre = [s.p[0] - s.d[0] * 1.0, s.p[1] - s.d[1] * 1.0];
    let fr: Frame = v.figure(centre, s.d, 1.0, s.left);
    l.lay(fr, body, 1.0);
    l.lay(fr.hinge(j, 0.25 * s.beat.sin()), tail, 1.0);
}

pub fn bits(l: &mut Laying, v: &View, h: &Hunters) {
    let (bubble, drop) = (l.pieces.id("bubble"), l.pieces.id("drop"));
    for b in &h.bubbles {
        let fr = v.figure(b.p, [1.0, 0.0], b.r / 0.05, false);
        l.lay(fr, bubble, 1.0);
    }
    for d in &h.drops {
        l.lay(v.figure(d.p, [1.0, 0.0], 1.6, false), drop, 1.0);
    }
}
