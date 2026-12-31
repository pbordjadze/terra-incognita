//! The birds on cellophane over the drawing, as the studio's animators did the moving parts: each drawing
//! (twelve a second) a new sheet with the bird drawn on it again by hand, in the same dip pen as the tree,
//! so its line boils a little from one drawing to the next as a traced line does. Behind the line the cel is
//! painted the paper's own white, so the thatch doesn't show through the bird, and nothing else: the birds
//! are pen line, not painted shapes.
//!
//! A sociable weaver is a small finch-like bird with a stout pale bill, a black chin, a scalloped back and
//! black bars on its flanks; the pygmy falcon that lodges with them is drawn in `falcon.rs`.
//!
//! Whose bird is in whose ink (`Hand`): the colony's in India ink, everyone else's in the same ink let down
//! with water (quiet, all alike), and yours in red, the one thing on the sheet to follow, a little larger.
//! Drawn half as big again as life, so a finger can follow one.

use crate::birds::{Bird, Feel, Who};
use crate::ink::{self, Ink, Rng, Sheet, Stroke};
use std::f64::consts::PI;
use toy_kit::paint::{pm, Painter};

/// The paper's white, for the back of a cel's drawing.
pub const PAPER: [f32; 4] = [0.955, 0.94, 0.905, 1.0];

/// A cel: the painter and the sheet's placing, and the drawing's number (for the boil and the flap).
pub struct Cel<'a> {
    pub p: &'a mut Painter,
    pub sheet: Sheet,
    pub drawing: i64,
    /// Reduce Motion: each bird drawn the same every drawing (no boil)
    pub still: bool,
}

/// How a bird is drawn: whose ink, how dark, how heavy the line, how big.
#[derive(Clone, Copy)]
pub struct Hand {
    pub ink: Ink,
    pub dark: f64,
    pub weight: f64,
    pub k: f64,
}

impl Hand {
    pub fn of(who: Who) -> Hand {
        match who {
            Who::Me => Hand {
                ink: Ink::Red,
                dark: 1.0,
                weight: 1.35,
                k: 2.7,
            },
            Who::Seat(_) => Hand {
                ink: Ink::Wash,
                dark: 0.7,
                weight: 0.8,
                k: 1.85,
            },
            Who::Colony => Hand {
                ink: Ink::Black,
                dark: 0.95,
                weight: 0.95,
                k: 1.9,
            },
        }
    }
}

/// A point on an oval: centre `c`, half-axes `a` (along `th`) and `b`, at `phi`.
pub fn oval(c: [f64; 2], a: f64, b: f64, th: f64, phi: f64) -> [f64; 2] {
    let (s, co) = th.sin_cos();
    let (x, y) = (a * phi.cos(), b * phi.sin());
    [c[0] + x * co - y * s, c[1] + x * s + y * co]
}

/// Points along an oval from `p0` to `p1`.
pub fn arc(c: [f64; 2], a: f64, b: f64, th: f64, p0: f64, p1: f64, n: usize) -> Vec<[f64; 2]> {
    (0..=n)
        .map(|i| oval(c, a, b, th, p0 + (p1 - p0) * i as f64 / n as f64))
        .collect()
}

/// One drawing of one creature: where it stands (`o`), which way it faces (`f`), how big (`hand.k`), how
/// far it leans (rad, forward), and its seed, so its lines are its own and boil from drawing to drawing.
pub struct Sketch<'p> {
    pub p: &'p mut Painter,
    pub sheet: Sheet,
    pub o: [f64; 2],
    pub f: f64,
    pub lean: f64,
    pub hand: Hand,
    pub seed: u64,
    n: u64,
    boil: f64,
}

impl<'p> Sketch<'p> {
    pub fn new(cel: &'p mut Cel, o: [f64; 2], f: f64, hand: Hand, seed: u64) -> Sketch<'p> {
        let boil = if cel.still { 0.0 } else { 1.0 };
        let d = if cel.still { 0 } else { cel.drawing as u64 };
        Sketch {
            p: cel.p,
            sheet: cel.sheet,
            o,
            f,
            lean: 0.0,
            hand,
            seed: seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ d.wrapping_mul(0x9E37_79B9),
            n: 0,
            boil,
        }
    }

    /// A point of the drawing (its own units, facing right, before its size) in the world.
    pub fn at(&self, p: [f64; 2]) -> [f64; 2] {
        let (s, c) = (-self.lean).sin_cos();
        let (x, y) = (p[0] * c - p[1] * s, p[0] * s + p[1] * c);
        [
            self.o[0] + self.f * x * self.hand.k,
            self.o[1] + y * self.hand.k,
        ]
    }
    fn px(&self, p: [f64; 2]) -> [f32; 2] {
        let q = self.sheet.px(self.at(p));
        [q[0] as f32, q[1] as f32]
    }
    fn m(&self, r: f64) -> f32 {
        (r * self.hand.k * self.sheet.s) as f32
    }

    /// A pen line through the drawing's points, each a hair off where it was last drawing.
    pub fn pen(&mut self, pts: &[[f64; 2]], weight: f64) {
        self.n += 1;
        let seed = self.seed ^ self.n.wrapping_mul(0x0100_0000_01B3);
        let mut r = Rng::new(seed);
        let j = 0.0032 * self.boil;
        let pts: Vec<[f64; 2]> = pts
            .iter()
            .map(|p| self.at([p[0] + j * r.signed(), p[1] + j * r.signed()]))
            .collect();
        let mut s = Stroke::new(pts, self.hand.weight * weight, self.hand.dark, seed);
        s.ink = self.hand.ink;
        s.fine = true;
        ink::ink(self.p, &self.sheet, &s, 0.0, 1.0);
    }

    /// The paper's white behind the line, from `a` to `b`, `r` wide.
    pub fn fill(&mut self, a: [f64; 2], b: [f64; 2], r: f64) {
        let (pa, pb) = (self.px(a), self.px(b));
        let soft = (0.5 * self.sheet.ppp.sqrt()) as f32;
        let r = self.m(r);
        self.p.line(pa, pb, r, soft, PAPER);
    }

    /// A patch filled solid with the ink (a weaver's black chin).
    pub fn blob(&mut self, a: [f64; 2], b: [f64; 2], r: f64) {
        let (pa, pb) = (self.px(a), self.px(b));
        let soft = (0.5 * self.sheet.ppp.sqrt()) as f32;
        let c = self.hand.ink.rgb();
        let r = self.m(r);
        self.p.line(
            pa,
            pb,
            r,
            soft,
            pm([c[0], c[1], c[2], self.hand.dark as f32]),
        );
    }

    /// An eye: a dot of ink, or a short line shut.
    pub fn eye(&mut self, at: [f64; 2], shut: bool) {
        if shut {
            self.pen(
                &[[at[0] - 0.006, at[1]], [at[0] + 0.006, at[1] - 0.001]],
                0.6,
            );
        } else {
            let pe = self.px(at);
            let c = self.hand.ink.rgb();
            let s = self.sheet.ppp as f32 * (self.hand.k / 2.0).sqrt() as f32;
            self.p.disc(
                pe,
                1.35 * s,
                0.4,
                pm([c[0], c[1], c[2], self.hand.dark as f32]),
            );
        }
    }
}

impl Cel<'_> {
    /// One weaver as this drawing has it.
    pub fn weaver(&mut self, b: &Bird) {
        if b.gone {
            return;
        }
        let hand = Hand::of(b.who);
        let mut o = b.pos;
        let puffed = b.feel == Feel::Cold;
        if puffed && !self.still {
            // a shiver: each drawing a little off the last
            o[0] += (((self.drawing * 7919) % 5) as f64 - 2.0) * 0.005;
        }
        if b.who == Who::Me && b.heard > 0.0 {
            let c = if b.inside {
                b.home
            } else {
                [o[0], o[1] + 0.06]
            };
            self.heard(c, b.heard, hand);
        }
        let flap = (self.drawing + b.seed as i64) % 2 == 0;
        let mut s = Sketch::new(self, o, b.face, hand, b.seed);
        if b.inside {
            s.o = [b.home[0] - b.face * 0.034 * hand.k, b.home[1] - 0.01];
            at_the_door(&mut s, puffed);
        } else if b.flying {
            flying(&mut s, flap, b.straws);
        } else {
            s.lean = 0.45 * b.poking;
            perched(&mut s, puffed, b.feel == Feel::Hot, b.straws);
        }
    }

    /// It heard you: a burst of short strokes round it, as a cartoon's start of surprise.
    fn heard(&mut self, c: [f64; 2], left: f64, hand: Hand) {
        let grow = 1.0 - left / 0.6;
        let mut s = Sketch::new(
            self,
            c,
            1.0,
            Hand {
                k: 1.0,
                weight: 0.9,
                ..hand
            },
            77,
        );
        for i in 0..7 {
            let a = 0.5 + i as f64 * PI * 2.0 / 7.0;
            let (r0, r1) = (0.19 + 0.07 * grow, 0.25 + 0.09 * grow);
            let (sa, ca) = a.sin_cos();
            s.pen(&[[ca * r0, sa * r0 * 0.9], [ca * r1, sa * r1 * 0.9]], 1.0);
        }
    }

    /// The sun or the moon, painted on a cel under the drawing: it shows between the drawing's lines.
    pub fn sky_disc(&mut self, at: [f64; 2], r: f64, paint: [f32; 4]) {
        let q = self.sheet.px(at);
        let soft = (1.2 * self.sheet.ppp) as f32;
        self.p.disc(
            [q[0] as f32, q[1] as f32],
            (r * self.sheet.s) as f32,
            soft,
            paint,
        );
    }
}

/// The straws in a bird's bill, trailing back and down from its tip, a bunch fanned a little.
fn straws(s: &mut Sketch, tip: [f64; 2], n: u8) {
    for i in 0..n.min(3) {
        let fan = f64::from(i) * 0.022;
        let a = [tip[0] + 0.012 + fan * 0.3, tip[1] + 0.004];
        let b = [tip[0] - 0.05 + fan, tip[1] - 0.075 + fan * 0.6];
        let z = [tip[0] - 0.1 + fan * 1.4, tip[1] - 0.13 + fan];
        s.pen(&[a, b, z], 0.6);
    }
}

/// Perched: upright on its toes, the head up, the tail cocked down; leaning in as it pokes a straw.
fn perched(s: &mut Sketch, puffed: bool, hot: bool, carrying: u8) {
    let sw: f64 = if puffed { 1.22 } else { 1.0 };
    let hc = [0.034, 0.06];
    let hr = 0.026 * sw.sqrt();
    let (bc, ba, bb, th): ([f64; 2], f64, f64, f64) =
        ([-0.008, 0.012], 0.054 * sw.sqrt(), 0.037 * sw, 0.55);
    let ax = [th.cos(), th.sin()];
    let e = ba - bb;
    // the cel's white behind the line
    s.fill(
        [bc[0] - ax[0] * e, bc[1] - ax[1] * e],
        [bc[0] + ax[0] * e, bc[1] + ax[1] * e],
        bb * 1.04,
    );
    s.fill(hc, hc, hr * 1.04);
    s.fill([-0.048, -0.012], [-0.088, -0.054], 0.013);
    // the crown and the back in one line, the throat and the belly in another
    let mut back: Vec<[f64; 2]> = (0..=8)
        .map(|i| {
            let a = 0.35 + 3.25 * i as f64 / 8.0;
            [hc[0] + hr * a.cos(), hc[1] + hr * a.sin()]
        })
        .collect();
    back.extend(arc(bc, ba, bb, th, 1.25, 2.95, 8));
    s.pen(&back, 1.0);
    let mut belly = vec![[hc[0] + hr * (-1.1f64).cos(), hc[1] + hr * (-1.1f64).sin()]];
    belly.extend(arc(bc, ba, bb, th, -0.25, -2.75, 9));
    s.pen(&belly, 1.0);
    // the tail
    s.pen(&[[-0.05, -0.008], [-0.072, -0.03], [-0.094, -0.05]], 0.9);
    s.pen(&[[-0.046, -0.022], [-0.066, -0.042], [-0.088, -0.062]], 0.9);
    s.pen(&[[-0.094, -0.05], [-0.088, -0.062]], 0.7);
    // the folded wing, held out from the body in the heat, and the scallops of its feathers
    let d = if hot { 0.016 } else { 0.0 };
    s.pen(
        &[
            [0.016, 0.03],
            [-0.02, 0.033 - d * 0.3],
            [-0.068, -0.004 - d],
        ],
        0.85,
    );
    s.pen(&[[0.012, 0.012], [-0.03, -d], [-0.068, -0.004 - d]], 0.75);
    for u in [0.2, 0.45, 0.7] {
        let p = [0.012 - 0.07 * u, 0.022 - 0.024 * u - d * u];
        s.pen(
            &[
                [p[0] + 0.006, p[1] + 0.004],
                [p[0], p[1] - 0.003],
                [p[0] - 0.006, p[1] + 0.004],
            ],
            0.55,
        );
    }
    // the back's brown in close strokes, nape to rump, above the wing
    for i in 0..5 {
        let u = i as f64 / 4.0;
        let p = oval(bc, ba * 0.86, bb * 0.86, th, 1.0 + 1.5 * u);
        s.pen(&[p, [p[0] - 0.012, p[1] - 0.016]], 0.5);
    }
    // the flanks' black bars
    s.pen(&[[-0.004, -0.006], [0.001, -0.019]], 1.5);
    s.pen(&[[0.011, -0.001], [0.017, -0.013]], 1.5);
    // the bill, stout and pale, open when panting; the black chin under it
    s.fill([0.058, 0.06], [0.074, 0.057], 0.007);
    let low = if hot { [0.08, 0.044] } else { [0.083, 0.057] };
    s.pen(&[[0.054, 0.071], [0.07, 0.066], [0.083, 0.057]], 0.85);
    s.pen(&[[0.056, 0.048], low], 0.85);
    s.blob([0.049, 0.047], [0.043, 0.037], 0.0095);
    s.eye([0.041, 0.067], puffed);
    // the cap's few strokes
    for a in [1.35f64, 1.75, 2.15] {
        let (sa, ca) = a.sin_cos();
        s.pen(
            &[
                [hc[0] + hr * 0.82 * ca, hc[1] + hr * 0.82 * sa],
                [hc[0] + hr * 0.4 * ca, hc[1] + hr * 0.45 * sa],
            ],
            0.45,
        );
    }
    if puffed {
        // feathers fluffed out against the cold
        for phi in [-1.2f64, -1.9, 1.9, 2.4] {
            let a = oval(bc, ba, bb, th, phi);
            let z = oval(bc, ba * 1.18, bb * 1.18, th, phi + 0.08);
            s.pen(&[a, z], 0.5);
        }
    }
    // the legs and toes
    s.pen(&[[-0.004, -0.022], [-0.008, -0.056]], 0.6);
    s.pen(&[[0.01, -0.018], [0.012, -0.054]], 0.6);
    s.pen(&[[-0.022, -0.058], [0.004, -0.057]], 0.55);
    s.pen(&[[0.0, -0.056], [0.026, -0.055]], 0.55);
    straws(s, [0.083, 0.057], carrying);
}

/// In flight: level, the wings up on one drawing and down on the next, legs tucked.
fn flying(s: &mut Sketch, up: bool, carrying: u8) {
    let hc = [0.062, 0.026];
    let hr = 0.024;
    let (bc, ba, bb, th) = ([0.0, 0.004], 0.056, 0.03, 0.1);
    s.fill(
        [bc[0] - 0.026, bc[1] - 0.003],
        [bc[0] + 0.026, bc[1] + 0.003],
        bb * 1.04,
    );
    s.fill(hc, hc, hr * 1.04);
    let wing: [[f64; 2]; 3] = if up {
        [[0.012, 0.022], [0.0, 0.08], [-0.035, 0.135]]
    } else {
        [[0.012, 0.0], [0.0, -0.05], [-0.02, -0.1]]
    };
    let trail: Vec<[f64; 2]> = if up {
        vec![
            [-0.035, 0.135],
            [-0.046, 0.1],
            [-0.033, 0.096],
            [-0.05, 0.062],
            [-0.036, 0.056],
            [-0.046, 0.02],
        ]
    } else {
        vec![
            [-0.02, -0.1],
            [-0.036, -0.07],
            [-0.023, -0.064],
            [-0.041, -0.035],
            [-0.027, -0.03],
            [-0.037, 0.0],
        ]
    };
    s.fill(
        wing[0],
        [(wing[2][0] + trail[3][0]) * 0.5, wing[1][1]],
        0.016,
    );
    let mut back: Vec<[f64; 2]> = (0..=8)
        .map(|i| {
            let a = 0.3 + 2.9 * i as f64 / 8.0;
            [hc[0] + hr * a.cos(), hc[1] + hr * a.sin()]
        })
        .collect();
    back.extend(arc(bc, ba, bb, th, 1.3, 3.0, 8));
    s.pen(&back, 1.0);
    let mut belly = vec![[hc[0] + hr * (-1.2f64).cos(), hc[1] + hr * (-1.2f64).sin()]];
    belly.extend(arc(bc, ba, bb, th, -0.3, -2.9, 9));
    s.pen(&belly, 1.0);
    s.pen(&[[-0.052, 0.006], [-0.104, 0.012]], 0.9);
    s.pen(&[[-0.05, -0.006], [-0.1, -0.012]], 0.9);
    s.pen(&[[-0.104, 0.012], [-0.1, -0.012]], 0.7);
    s.pen(&wing, 1.0);
    s.pen(&trail, 0.8);
    s.fill([0.084, 0.026], [0.098, 0.024], 0.006);
    s.pen(&[[0.08, 0.036], [0.106, 0.024]], 0.85);
    s.pen(&[[0.08, 0.014], [0.106, 0.024]], 0.85);
    s.blob([0.074, 0.015], [0.068, 0.009], 0.009);
    s.eye([0.068, 0.033], false);
    s.pen(&[[0.004, -0.014], [0.01, -0.024]], 1.4);
    for i in 0..4 {
        let p = oval(bc, ba * 0.8, bb * 0.7, th, 1.1 + 0.45 * i as f64);
        s.pen(&[p, [p[0] - 0.014, p[1] - 0.01]], 0.5);
    }
    straws(s, [0.106, 0.024], carrying);
}

/// Inside its chamber: only its head at the mouth, looking out.
fn at_the_door(s: &mut Sketch, puffed: bool) {
    let hc = [0.034, 0.06];
    let hr = 0.026 * if puffed { 1.1 } else { 1.0 };
    s.fill(hc, hc, hr * 1.04);
    let ring: Vec<[f64; 2]> = (0..=12)
        .map(|i| {
            let a = -0.9 + 5.6 * i as f64 / 12.0;
            [hc[0] + hr * a.cos(), hc[1] + hr * a.sin()]
        })
        .collect();
    s.pen(&ring, 1.0);
    s.fill([0.058, 0.06], [0.074, 0.057], 0.007);
    s.pen(&[[0.054, 0.071], [0.07, 0.066], [0.083, 0.057]], 0.85);
    s.pen(&[[0.056, 0.048], [0.083, 0.057]], 0.85);
    s.blob([0.049, 0.047], [0.043, 0.037], 0.0095);
    s.eye([0.041, 0.067], puffed);
}
