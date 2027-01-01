//! The cut cards: every bird, penguin and tuft of grass is a card silhouette held between the lamps and
//! the screen, as the stencils of the colour light plays were. A card near the screen throws one sharp
//! shadow; moved back toward the lamps, each lamp throws its own shadow of it, larger, softer and further
//! from the others (a point lamp's shadow is the card scaled about the lamp's foot by D / (D - z)), so the
//! card shows as overlapping coloured shadows, each lit by the other lamps. Here the birds on the ground
//! and the grass are held flat to the screen; a shearwater in the air is held further back the nearer it is
//! to the eye, and comes into focus as it lands.
//!
//! A frame's cards are pieces (round-capped strokes) with the card's distance from the screen as `k`
//! (D / (D - z) - 1); `lamps.rs` paints them once for each lamp.

use crate::birds::{self, Bird, Birds, State as Fly};
use crate::penguins::{Penguin, Penguins, State as Walk, SPLASH, TURN};
use crate::world::{self, Rng, View};

/// One stroke of a card, in screen pixels: from `a` to `b`, half as thick as `r`, held `k` back.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub r: f64,
    pub k: f64,
    /// how much of the light the card stops (a card far back lets the others' light round its edge)
    pub o: f64,
    /// the furthest (px) a side lamp throws the card's shadow off it, so a small card's coloured shadow
    /// stays a tidy edge on it, never a smear beside it
    pub cap: f64,
}

/// No cap on how far a card's shadow is thrown.
const FAR: f64 = 1e9;

/// The penguins drawn this much larger than life, so a 33 cm bird reads on a phone across the beach (an
/// animator's licence; SOURCES.md).
const PEN: f64 = 2.4;

/// The shearwaters in the air drawn this much larger than life, for the same reason.
const BIRD: f64 = 1.6;

/// The penguins' cards, held a little off the screen, so the sand's warm lamp and the sky's cold one each
/// throw their own shadow of them, side by side.
const STAND: f64 = 0.022;

/// The furthest back toward the lamps a card is held (its `k` over `FLAT`).
const KMAX: f64 = 0.03;

/// Held flat to the screen: the ground's things.
pub const FLAT: f64 = 0.006;

/// A tuft of the dune's grass: where it grows and its blades (lean, height).
#[derive(Clone, Debug)]
pub struct Tuft {
    xf: f64,
    d: f64,
    blades: Vec<(f64, f64)>,
}

/// The tussocks on the dune, the same every time.
pub fn tufts() -> Vec<Tuft> {
    let mut r = Rng(0x0070_550C);
    let mut out = Vec::new();
    let holes = birds::burrows();
    for i in 0..34 {
        // a line of them along the dune's foot, the rest scattered up its face
        let d = if i < 16 {
            r.range(9.0, 10.4)
        } else {
            r.range(4.0, 9.0)
        };
        let n = 5 + (r.f() * 5.0) as usize;
        let tall = r.range(0.25, 0.6) * (d / 7.0).min(1.0);
        let blades = (0..n)
            .map(|_| (r.s() * 0.45, tall * r.range(0.6, 1.0)))
            .collect();
        let xf = r.range(-1.05, 1.05);
        // bare sand round each burrow's mouth, so a bird down there shows against it
        if holes
            .iter()
            .any(|b| (b.xf - xf).abs() < 0.07 && (b.d - d).abs() < 1.2)
        {
            continue;
        }
        out.push(Tuft { xf, d, blades });
    }
    out
}

pub struct Cards {
    pub pieces: Vec<Piece>,
    /// pieces only the sand's lamp sees: the burrows' mouths
    pub mouths: Vec<Piece>,
    tufts: Vec<Tuft>,
    rafts: Vec<[f64; 3]>,
    /// the opacity `put` gives the pieces it lays now, and how far their shadows may be thrown
    o: f64,
    cap: f64,
}

impl Default for Cards {
    fn default() -> Self {
        Self::new()
    }
}

impl Cards {
    pub fn new() -> Cards {
        let mut r = Rng(0x2AF7);
        // shearwaters resting on the sea far out, waiting for dusk: [across (-1..1), distance, seed]
        let rafts = (0..70)
            .map(|i| {
                let c = (i / 14) as f64;
                [
                    -0.8 + c * 0.38 + r.s() * 0.12,
                    r.range(180.0, 260.0) * (1.0 + c * 0.9),
                    r.f() * 10.0,
                ]
            })
            .collect();
        Cards {
            pieces: Vec::with_capacity(4096),
            mouths: Vec::with_capacity(64),
            tufts: tufts(),
            rafts,
            o: 1.0,
            cap: FAR,
        }
    }

    /// Lays out this frame's cards.
    pub fn lay(&mut self, v: &View, t: f64, light: f64, birds: &Birds, pens: &Penguins) {
        self.pieces.clear();
        self.mouths.clear();
        for b in &birds.burrows {
            let p = b.at(v);
            let (q, s) = v.px([p[0], p[1], p[2] + 0.05]);
            let w = 0.06 * s;
            self.mouths.push(Piece {
                a: [q[0] - w, q[1]],
                b: [q[0] + w, q[1]],
                r: 0.045 * s,
                k: 0.0,
                o: 0.4,
                cap: FAR,
            });
        }
        self.rafts(v, t, light);
        for q in &pens.p {
            self.penguin(v, t, q);
        }
        for s in &pens.splash {
            self.splash(v, t, *s);
        }
        for b in &birds.b {
            match b.s {
                Fly::Ground(_) => self.landed(v, t, b),
                _ => self.flying(v, b),
            }
        }
        self.grass(v, t);
    }

    fn put(&mut self, a: [f64; 2], b: [f64; 2], r: f64, k: f64) {
        if self.pieces.len() < self.pieces.capacity() {
            self.pieces.push(Piece {
                a,
                b,
                r,
                k,
                o: self.o,
                cap: self.cap,
            });
        }
    }

    /// Specks on the sea: the rafts gathering through the day, gone into the dusk as they fly in.
    fn rafts(&mut self, v: &View, t: f64, light: f64) {
        let shown = ((light - 0.25) / 0.3).clamp(0.0, 1.0);
        let n = (self.rafts.len() as f64 * shown) as usize;
        for i in 0..n {
            let [xf, d, seed] = self.rafts[i];
            let x = xf * v.half_width(d) + (t * 0.05 + seed).sin() * 1.5;
            let (q, s) = v.px([x, d, 0.05 * (t * 1.3 + seed).sin()]);
            let w = (0.2 * s).max(1.1);
            self.put(
                [q[0] - w, q[1]],
                [q[0] + w, q[1]],
                (0.06 * s).max(0.7),
                FLAT,
            );
        }
    }

    /// A shearwater in the air: a card cut as the bird seen from below, slim body, short tail, the long
    /// narrow wings swept a little back and pointed, turned on the screen the way it flies. As it shears
    /// one wing shows longer than the other; when it beats, the wings shorten; coming in to land, they
    /// sweep forward as it brakes.
    fn flying(&mut self, v: &View, b: &Bird) {
        let p = b.p;
        let (q0, s) = v.px(p);
        if q0[1] < -0.3 * v.h || q0[1] > 1.2 * v.h || q0[0] < -0.5 * v.w || q0[0] > 1.5 * v.w {
            return;
        }
        // drawn larger than life, as the penguins are, so a far one is a bird and not a speck
        let span = 0.9 * s * BIRD;
        // one too near the eye to be a card at all is flown past, gone over the top of the screen
        if span > 0.45 * v.h {
            return;
        }
        // a near one is cut no larger than this, as a card held near the lamps would be cut
        let span = span.min(0.1 * v.h);
        // which way it goes on the screen
        let q1 = v.px(add(p, scale(b.v, 0.05))).0;
        let (mut dx, mut dy) = (q1[0] - q0[0], q1[1] - q0[1]);
        let n = dx.hypot(dy);
        if n < 1e-3 {
            (dx, dy) = (1.0, 0.0);
        } else {
            (dx, dy) = (dx / n, dy / n);
        }
        let above = p[2] - world::ground(p[1]);
        let flare = if b.s == Fly::Approach {
            (1.0 - (above - 0.3) / 3.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let near = 2.2 / p[1].max(1.0);
        // held back toward the lamps, but never closer than this: the cards' rail
        let back = (near * near).min(KMAX) * ((above - 0.2) / 1.5).clamp(0.0, 1.0);
        let k = FLAT + back;
        self.o = 1.0;
        // its coloured shadows a tidy edge on it, a little wider the nearer it is
        self.cap = 0.6 + 0.07 * span;
        if flare > 0.05 {
            self.braking(q0, span, dx, flare, b.flap, k);
            self.o = 1.0;
            self.cap = FAR;
            return;
        }
        // local (forward, to the side) in spans, onto the screen
        let at = |x: f64, y: f64| {
            [
                q0[0] + (x * dx - y * dy) * span,
                q0[1] + (x * dy + y * dx) * span,
            ]
        };
        let r = span;
        // the body, the head and the short tail
        self.put(at(0.13, 0.0), at(-0.11, 0.0), 0.034 * r, k);
        self.put(at(0.16, 0.0), at(0.16, 0.0), 0.026 * r, k);
        self.put(at(-0.11, 0.0), at(-0.19, 0.0), 0.02 * r, k);
        let (rs, rc) = b.roll.sin_cos();
        let beat = 1.0 - 0.3 * b.flap.abs();
        for side in [-1.0, 1.0] {
            // foreshortened as it rolls, the lower wing the longer
            let l = (0.74 + 0.26 * rc + side * 0.14 * rs) * beat * (1.0 - 0.3 * flare);
            let sweep = 0.17 * (1.0 - 2.0 * flare);
            // a crescent: the leading edge bowed forward at the wrist, the tip swept back to a point
            let pt = |u: f64| {
                at(
                    0.03 + 0.035 * (u * std::f64::consts::PI).sin() - sweep * u * u,
                    side * 0.6 * l * u,
                )
            };
            self.put(at(0.04, 0.0), pt(0.35), 0.048 * r, k);
            self.put(pt(0.35), pt(0.7), 0.032 * r, k);
            self.put(pt(0.7), pt(1.0), 0.013 * r, k);
        }
        self.o = 1.0;
        self.cap = FAR;
    }

    /// A shearwater braking over the dune to land, seen from the side: the body tipped up, the feet down,
    /// the wings thrown up over its back in a V and beating.
    fn braking(&mut self, q: [f64; 2], span: f64, dx: f64, flare: f64, flap: f64, k: f64) {
        let f = if dx < 0.0 { -1.0 } else { 1.0 };
        let r = span;
        let tilt = 0.35 * flare;
        let (sn, cs) = tilt.sin_cos();
        let at = |x: f64, y: f64| {
            let (x, y) = (x * cs - y * sn, x * sn + y * cs);
            [q[0] + f * x * span, q[1] - y * span]
        };
        self.put(at(0.13, 0.0), at(-0.13, 0.0), 0.04 * r, k);
        self.put(at(0.17, 0.01), at(0.17, 0.01), 0.028 * r, k);
        self.put(at(0.2, 0.008), at(0.24, -0.004), 0.007 * r, k);
        self.put(at(-0.13, 0.0), at(-0.2, -0.01), 0.02 * r, k);
        // the feet let down
        self.put(at(-0.04, -0.03), at(-0.06, -0.1), 0.007 * r, k);
        // the wings: up over its back, the near one higher as they beat
        let up = 1.0 + 0.15 * flap;
        // the far wing swept back, the near one forward, so the two show as a V
        for (wx, wy, tx, ty) in [(-0.08, 0.17, -0.2, 0.36), (0.09, 0.19, 0.12, 0.4)] {
            let wrist = at(wx, wy * up);
            self.put(at(0.0, 0.03), wrist, 0.034 * r, k);
            self.put(wrist, at(tx, ty * up), 0.015 * r, k);
        }
    }

    /// A shearwater down in the dune: it lands with its wings still up, folds them, stands up on its short
    /// legs with its head raised and the thin hooked bill, shuffles, and goes head first into its burrow;
    /// at dawn it comes out the same way.
    fn landed(&mut self, v: &View, t: f64, b: &Bird) {
        let a = b.age();
        let wob = (t * 9.0 + b.p[0] * 3.0).sin() * 0.02;
        let (q, s) = v.px([b.p[0], b.p[1], b.p[2] + 0.07]);
        // a little larger than life, as the penguins are, to read in the dune, but never a log across it
        let s = (s * 1.5).min(0.11 * v.h);
        // which way it faces, its own
        let f = if (b.p[0] * 7.3).sin() > 0.0 {
            1.0
        } else {
            -1.0
        };
        let (going_in, end) = match b.s {
            Fly::Ground(i) => (i, b.home_at()),
            _ => (true, 1.0),
        };
        // into the hole in front of it, or (at dawn) out of it
        let g = if going_in {
            ((a - (end - 0.8)) / 0.8).clamp(0.0, 1.0)
        } else {
            1.0 - (a / 0.45).clamp(0.0, 1.0)
        };
        let g = g * g * (3.0 - 2.0 * g);
        // just down: the wings still up, folding
        let fold = if going_in {
            (a / 0.45).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (sn, cs) = (-0.7 * g).sin_cos();
        let shrink = 1.0 - 0.95 * g;
        let mouth = 0.2;
        let at = |x: f64, y: f64| {
            let y = y + wob * (x + 0.1);
            let (x, y) = (x - mouth, y);
            let (x, y) = (x * cs - y * sn, x * sn + y * cs);
            let (x, y) = (mouth + x * shrink, y * shrink);
            [q[0] + f * x * s, q[1] - y * s]
        };
        let r = s * shrink;
        self.cap = 0.1 * s;
        // the legs, short and set far back
        self.put(at(-0.035, 0.0), at(-0.03, 0.06), 0.008 * r, FLAT);
        self.put(at(0.0, 0.0), at(-0.005, 0.06), 0.008 * r, FLAT);
        // the body held up, breast high
        self.put(at(-0.13, 0.065), at(0.06, 0.125), 0.05 * r, FLAT);
        // the neck and the round head held up
        self.put(at(0.07, 0.14), at(0.105, 0.2), 0.024 * r, FLAT);
        self.put(at(0.115, 0.21), at(0.115, 0.21), 0.031 * r, FLAT);
        // the bill, thin, its tip turned down
        self.put(at(0.14, 0.21), at(0.195, 0.198), 0.008 * r, FLAT);
        self.put(at(0.195, 0.198), at(0.205, 0.185), 0.006 * r, FLAT);
        // the wings: up in a V as it comes down, then folded along the back, tips crossed past the tail
        let up = 1.0 - fold;
        for (dx, dy) in [(-0.02, 0.0), (0.03, 0.015)] {
            let tip = [
                -0.25 + 0.17 * up + dx * up * 3.0,
                0.05 + 0.27 * up + dy * up * 4.0,
            ];
            self.put(at(0.04, 0.14), at(tip[0], tip[1]), 0.016 * r, FLAT);
        }
        self.cap = FAR;
    }

    /// A little penguin: upright, flippers out a little, rocking from foot to foot as it walks; in the sea
    /// only its head and back.
    fn penguin(&mut self, v: &View, t: f64, q: &Penguin) {
        let g = world::ground(q.d);

        if q.s == Walk::Swim {
            let bob = 0.04 * (t * 1.7 + q.seed).sin();
            let (c, s) = v.px([q.x, q.d, bob]);
            let s = s * PEN;
            let l = 0.13 * s;
            self.put([c[0] - l, c[1]], [c[0] + l * 0.6, c[1]], 0.045 * s, STAND);
            self.put(
                [c[0] + l * 0.7, c[1] - 0.05 * s],
                [c[0] + l * 0.7, c[1] - 0.05 * s],
                0.045 * s,
                STAND,
            );
            return;
        }
        let (foot, s) = v.px([q.x, q.d, g]);
        let s = s * PEN;
        let pi = std::f64::consts::PI;
        // startled: it stops dead, turns about to face the sea, and waddles back hard
        let fleeing = q.s == Walk::Flee;
        let turning = fleeing && q.t < TURN;
        let spin = ((q.t - 0.3) / (TURN - 0.3)).clamp(0.0, 1.0);
        let rock = if turning {
            0.0
        } else if fleeing {
            q.side() * 0.1 + 0.2 * (q.step * pi).sin()
        } else if q.walking {
            0.16 * (q.step * pi).sin()
        } else {
            0.03 * (t * 0.7 + q.seed).sin()
        };
        let hop = if turning {
            0.04 * (spin * pi).sin()
        } else if q.walking {
            0.012 * (q.step * std::f64::consts::TAU).sin().abs()
        } else {
            0.0
        };
        // the spin: seen edge-on halfway round, so narrowed
        let wide = if turning {
            0.35 + 0.65 * (spin * pi).cos().abs()
        } else {
            1.0
        };
        let (sn, cs) = rock.sin_cos();
        // up the penguin, rocked about its feet
        let at = |x: f64, y: f64| -> [f64; 2] {
            let y = y + hop;
            let x = x * wide;
            [
                foot[0] + (x * cs + y * sn) * s,
                foot[1] - (y * cs - x * sn) * s,
            ]
        };
        // a pear: a full belly low, a narrower chest, the round head on no neck to speak of
        self.put(at(0.0, 0.085), at(0.0, 0.13), 0.085 * s, STAND);
        self.put(at(0.0, 0.15), at(0.0, 0.24), 0.062 * s, STAND);
        self.put(at(0.0, 0.295), at(0.0, 0.295), 0.047 * s, STAND);
        // the bill: toward the way it goes once it has turned
        let side = if fleeing && !turning {
            q.side()
        } else if turning {
            // round it comes: the bill swings from one side to the other
            if spin < 0.5 {
                1.0
            } else {
                q.side()
            }
        } else if q.s == Walk::Down {
            -1.0
        } else {
            1.0
        };
        self.put(
            at(0.03 * side, 0.29),
            at(0.085 * side, 0.28),
            0.014 * s,
            STAND,
        );
        for f in [-1.0, 1.0] {
            let flare = if fleeing { 0.17 } else { 0.07 };
            self.put(
                at(f * 0.07, 0.21),
                at(f * (0.07 + flare), 0.12),
                0.018 * s,
                STAND,
            );
            self.put(at(f * 0.035, 0.01), at(f * 0.07, 0.0), 0.016 * s, STAND);
        }
    }

    /// A penguin back into the sea: a spray of drops thrown up and falling, gone in a moment.
    fn splash(&mut self, v: &View, t: f64, s: [f64; 3]) {
        let a = ((t - s[2]) / SPLASH).clamp(0.0, 1.0);
        let (c, sc) = v.px([s[0], s[1], 0.0]);
        let sc = sc * PEN;
        for i in 0..9 {
            let u = i as f64 / 8.0 - 0.5;
            let up = 0.45 * (1.0 - u.abs()) + 0.12;
            let x = u * 0.7 * a;
            let y = up * 4.0 * a * (1.0 - a);
            let r = 0.032 * (1.0 - 0.5 * a);
            let p = [c[0] + x * sc, c[1] - y * sc];
            self.put(p, p, r * sc, STAND);
        }
    }

    /// The tussocks, swaying a little in the sea wind.
    fn grass(&mut self, v: &View, t: f64) {
        let tufts = std::mem::take(&mut self.tufts);
        for tf in &tufts {
            let x = tf.xf * v.half_width(tf.d);
            let g = world::ground(tf.d);
            let (base, s) = v.px([x, tf.d, g]);
            for (i, &(lean, h)) in tf.blades.iter().enumerate() {
                let sway = 0.06 * (t * 1.1 + x * 0.7 + i as f64).sin();
                let foot = [base[0] + lean * 0.08 * s, base[1]];
                // a blade bends: stiff low, leaning more toward its tip, and tapering
                let mid = [
                    base[0] + (lean * 0.35 + sway * 0.3) * h * s,
                    base[1] - 0.55 * h * s,
                ];
                let tip = [
                    base[0] + (lean + sway) * h * s,
                    base[1] - h * s * (1.0 - 0.15 * lean.abs()),
                ];
                self.put(foot, mid, 0.009 * s, FLAT);
                self.put(mid, tip, 0.004 * s, FLAT);
            }
        }
        self.tufts = tufts;
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
