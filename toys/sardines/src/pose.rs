//! The animator's hand: each exposure, every figure laid in its next position, each joint turned. A sardine's
//! tail swings on its hinge; a dolphin's tail stock and flukes beat up and down on two hinges and its flipper
//! moves a little; a gannet's wings beat on the shoulder and wrist and sweep back along its body as it folds
//! for the dive; the shark's tail sweeps. Figures far off are cut smaller and lie under a sheet of tissue, so
//! they stop only part of the light.

use crate::figures::{lit, under_tissue, Frame, Laying, View};
use crate::hunters::{Flight, Hunters, CROWN};
use crate::shoal::{Shoal, BL};

/// The figures are cut larger than life against the sea, as a puppet is: a sardine so one reads on a phone, and
/// the hunters so each is a figure you follow (SOURCES.md).
pub const FISH: f32 = 2.4;
const DOLPHIN: f32 = 1.3;
const SHARK: f32 = 1.8;
/// The far shoal, under a sheet of tissue: how much light its card stops, and how much smaller it is cut.
const FAR_STOP: f32 = 0.4;
const FAR_SIZE: f32 = 0.8;
/// The ball's back fish, on the lower glass under tissue (Reiniger's layers), so the ball has a near side and a
/// far one: which share of the fish, how much light they stop, how much smaller they are cut.
const BACK_EVERY: usize = 9;
const BACK_OF: usize = 4;
const BACK_STOP: f32 = 0.55;
const BACK_SIZE: f32 = 0.85;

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
            let band = -12.6 + 0.6 * (x * 0.15 + t * 0.1).sin();
            let y = band + (f[1] - 0.5) * 2.0 + 0.4 * (t * 0.8 + f[2]).sin();
            let dy = 0.35 * (x * 0.15 + t * 0.1).cos() * 0.15 * 2.6 + 0.25 * (t * 0.8 + f[2]).cos();
            let l2 = (1.0 + dy * dy).sqrt();
            let d = [1.0 / l2, dy / l2];
            let fr = v.figure([x, y], d, FISH * FAR_SIZE, false);
            let stop = under_tissue(FAR_STOP);
            l.lay(fr, fish, stop);
            l.lay(fr.hinge(j, 0.35 * (t * 9.0 + f[2] * 3.0).sin()), tail, stop);
        }
    }
}

pub fn sardines(l: &mut Laying, v: &View, shoal: &Shoal) {
    let (fish, tail) = (l.pieces.id("fish"), l.pieces.id("fish_tail"));
    let j = l.pieces.joint(fish, "tail");
    for (i, f) in shoal.fish.iter().enumerate().filter(|(_, f)| f.alive) {
        let back = i % BACK_EVERY < BACK_OF;
        let (size, stop) = if back {
            (FISH * BACK_SIZE, under_tissue(BACK_STOP))
        } else {
            (FISH, 1.0)
        };
        let fr = v.figure(f.p, f.d, size, f.d[0] < 0.0);
        l.lay(fr, fish, stop);
        let swing = (0.4 + 0.3 * f.fear) * f.beat.sin();
        l.lay(fr.hinge(j, swing), tail, stop);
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
        let off = 0.75 * DOLPHIN;
        let centre = [d.p[0] - d.d[0] * off, d.p[1] - d.d[1] * off];
        let fr = v.figure(centre, d.d, DOLPHIN, d.left);
        let b = d.beat.sin();
        l.lay(fr, body, 1.0);
        let st = fr.hinge(js, 0.3 * b);
        l.lay(st, stock, 1.0);
        l.lay(st.hinge(jf, 0.45 * (d.beat - 0.9).sin()), fluke, 1.0);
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
        let fr = v.figure(at, d, g.drawn, left);
        // the wing: raised and lowered as it flaps (gliding mostly, a few beats now and then), swept back
        // along the body as it folds, and folded on its back on the water
        let beat = (g.flap * 3.4).sin() * (0.5 + 0.5 * (g.flap * 0.45).sin()).powi(2);
        let (shoulder, wrist) = match g.flight {
            // folded on its back on the water
            Flight::Rest(_) => (3.0, 0.05),
            // under water: half open and swept back, rowing
            Flight::Under(_) | Flight::Rise if g.wings < 0.9 => {
                (2.55 + 0.15 * (g.flap * 5.0).sin(), -0.35)
            }
            _ => {
                let open = 1.85 + 0.6 * beat;
                let flex = -0.35 * (g.flap * 3.4 - 0.6).sin();
                // folding: the wings sweep back along the body and the hands fold onto the arms, a spear, bill first
                let k = g.wings;
                (open * (1.0 - k) + 3.04 * k, flex * (1.0 - k) - 2.7 * k)
            }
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
    let centre = [s.p[0] - s.d[0] * SHARK, s.p[1] - s.d[1] * SHARK];
    let fr: Frame = v.figure(centre, s.d, SHARK, s.left);
    l.lay(fr, body, 1.0);
    l.lay(fr.hinge(j, 0.35 * s.beat.sin()), tail, 1.0);
}

pub fn bits(l: &mut Laying, v: &View, h: &Hunters) {
    let p = l.pieces;
    let (bubble, disc, drop, crown) = (p.id("bubble"), p.id("disc"), p.id("drop"), p.id("crown"));
    for b in &h.bubbles {
        // a ring of card, and the lamp shining up through the hole: a bright bead
        let fr = v.figure(b.p, [1.0, 0.0], b.r / 0.05 * 1.3, false);
        l.lay(fr, disc, lit(3.0));
        l.lay(fr, bubble, 1.0);
    }
    for d in &h.drops {
        // each drop's point along its flight
        let s = (d.v[0] * d.v[0] + d.v[1] * d.v[1]).sqrt().max(0.01);
        l.lay(
            v.figure(d.p, [d.v[1] / s, -d.v[0] / s], d.size, false),
            drop,
            1.0,
        );
    }
    for c in &h.crowns {
        // standing up round the hole and falling back
        let k = c.age / CROWN;
        let rise = 1.7 * (k * std::f32::consts::PI).sin().max(0.0).sqrt();
        let fr = v.figure(
            [c.x, -0.15],
            [1.0, 0.0],
            2.6 * c.hard * (0.6 + 0.5 * k),
            false,
        );
        let fr = Frame {
            ay: [fr.ay[0] * rise, fr.ay[1] * rise],
            ..fr
        };
        l.lay(fr, crown, 1.0);
    }
}
