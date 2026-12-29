//! The cels: every moving thing inked and painted on celluloid, as the Balet y Blay studio in Barcelona
//! made Garbancito de la Mancha's (1943–45): an ink line traced round each figure on the front of the
//! sheet with a pen, flat gouache filled in on the back, so the line always sits over the paint and the
//! paint never crosses it. The tracer's pen line is not even: thin where the light falls (the upper left),
//! pressed heavier on the shadow side, and a little different on every sheet. Here a figure's ink is laid
//! as its shape a line wider, twice (the second pushed toward the lower right), under its paint, which is
//! how a traced line over gouache on the back looks from the front; the paint is flat, a few numbered
//! colours a figure, its light and shade painted as hard-edged shapes of their own (`fill`, `trace`; the tree in `crown.rs`). A shadow on the
//! ground is a cel of its own, painted in the earth's shade. A new set of cels for every frame of film;
//! the painted background behind them is the camera's (`camera.wgsl`); the crates and the cart are in
//! `cart.rs`.

use crate::harvest::{Harvest, NET_HALF};
use crate::tree::{At, Ripe};
use toy_kit::paint::Painter;

/// The ink, a warm black, and the paints.
pub const INK: [f32; 3] = [0.10, 0.07, 0.05];
pub const LEAF: [[f32; 3]; 3] = [[0.17, 0.30, 0.16], [0.32, 0.45, 0.24], [0.52, 0.62, 0.43]];
const JUTE: [f32; 3] = [0.82, 0.73, 0.54];
const JUTE_DARK: [f32; 3] = [0.62, 0.52, 0.36];
/// The earth's shade, as the shadow cels are painted.
pub const EARTH_SHADE: [f32; 3] = [0.50, 0.32, 0.19];
const POLE: [f32; 3] = [0.84, 0.72, 0.48];
const GLOSS: [f32; 3] = [0.97, 0.94, 0.86];

pub fn olive_paint(r: Ripe) -> [f32; 3] {
    match r {
        Ripe::Black => [0.15, 0.09, 0.15],
        Ripe::Turning => [0.50, 0.17, 0.33],
        Ripe::Green => [0.47, 0.60, 0.15],
    }
}

/// Where the world is on the screen: pixels a metre, the tree's foot, the depth across the ground.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub s: f32,
    pub cx: f32,
    pub ground: f32,
    pub size: [f32; 2],
}

impl View {
    pub fn new(size: [f32; 2]) -> View {
        // the net and the crate at its end across the width; the tree's foot about half way down, the
        // cart with the players' crates on the track below
        let s = (size[0] / 6.2).min(size[1] / 11.5);
        View {
            s,
            cx: size[0] * 0.44,
            ground: size[1] * 0.6,
            size,
        }
    }
    /// A point `x` along the row, `h` up, `z` across the ground (0 the net's back edge, 1 its front).
    pub fn px(&self, x: f32, h: f32, z: f32) -> [f32; 2] {
        [
            self.cx + x * self.s,
            self.ground + (z * 1.25 - 0.25) * self.s - h * self.s,
        ]
    }
    /// A point on the screen (px) back to the row (m, on the tree's plane, z = 0.35).
    pub fn world(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.cx) / self.s,
            (self.ground + (0.35 * 1.25 - 0.25) * self.s - p[1]) / self.s,
        ]
    }
}

/// One frame's cels, painted with the painter.
pub struct Cel<'a> {
    pub p: &'a mut Painter,
    pub v: View,
    /// the ink line's width (px)
    pub line: f32,
    /// the tracer's hand: each line a little different on each sheet
    pub hand: u64,
    /// where a scanline crosses a shape being painted (kept between frames: no allocation)
    pub xs: &'a mut Vec<f32>,
}

impl Cel<'_> {
    /// The pen's weight for the next line traced: 0.75 to 1.25 of the line.
    pub fn weight(&mut self) -> f32 {
        let mut x = self.hand;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.hand = x;
        self.line * (0.75 + 0.5 * ((x >> 40) as f32 / (1u64 << 24) as f32))
    }
    fn ink(alpha: f32) -> [f32; 4] {
        [INK[0], INK[1], INK[2], alpha]
    }
    /// The ink round a disc: thin on the lit side, pressed on the shadow side.
    pub fn ink_disc(&mut self, c: [f32; 2], r: f32) {
        let l = self.weight();
        self.p.disc(c, r + l * 0.5, 0.7, Self::ink(1.0));
        let o = [c[0] + l * 0.55, c[1] + l * 0.8];
        self.p.disc(o, r + l * 0.5, 0.7, Self::ink(1.0));
    }
    pub fn paint_disc(&mut self, c: [f32; 2], r: f32, col: [f32; 3]) {
        self.p.disc(c, r, 0.7, [col[0], col[1], col[2], 1.0]);
    }
    /// The ink round a stroke, heavier on its lower right as on a disc.
    pub fn ink_line(&mut self, a: [f32; 2], b: [f32; 2], r: f32) {
        let l = self.weight();
        self.p.line(a, b, r + l * 0.5, 0.7, Self::ink(1.0));
        let d = [l * 0.55, l * 0.8];
        self.p.line(
            [a[0] + d[0], a[1] + d[1]],
            [b[0] + d[0], b[1] + d[1]],
            r + l * 0.5,
            0.7,
            Self::ink(1.0),
        );
    }
    pub fn paint_line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, col: [f32; 3]) {
        self.p.line(a, b, r, 0.7, [col[0], col[1], col[2], 1.0]);
    }
    /// A line of the pen alone, as the net's cords and a leaf's vein.
    pub fn pen(&mut self, a: [f32; 2], b: [f32; 2], scale: f32, col: [f32; 3]) {
        let r = self.weight() * scale;
        self.p.line(a, b, r, 0.7, [col[0], col[1], col[2], 1.0]);
    }

    /// Gouache laid flat inside a closed outline (px), the way a painter fills a cel from the back:
    /// strokes of the brush across it, close enough to leave no gap, stopping at its edge.
    pub fn fill(&mut self, pts: &[[f32; 2]], col: [f32; 3]) {
        let n = pts.len();
        if n < 3 {
            return;
        }
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in pts {
            lo = lo.min(p[1]);
            hi = hi.max(p[1]);
        }
        let step = (self.v.s * 0.022).max(1.5);
        let r = step * 0.62;
        let paint = [col[0], col[1], col[2], 1.0];
        let rows = (((hi - lo) / step).ceil() as usize).min(2000);
        for k in 0..rows {
            let y = lo + (k as f32 + 0.5) * step;
            self.xs.clear();
            for i in 0..n {
                let (a, b) = (pts[i], pts[(i + 1) % n]);
                if (a[1] <= y) != (b[1] <= y) {
                    self.xs
                        .push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            self.xs.sort_unstable_by(f32::total_cmp);
            for pair in self.xs.as_chunks::<2>().0 {
                let (x0, x1) = (pair[0] + r * 0.55, pair[1] - r * 0.55);
                let (x0, x1) = if x1 > x0 {
                    (x0, x1)
                } else {
                    let m = 0.5 * (pair[0] + pair[1]);
                    (m, m)
                };
                self.p.line([x0, y], [x1, y], r, 0.7, paint);
            }
        }
    }

    /// The tracer's pen round an outline (px), on the front of the cel: its weight swells where the
    /// edge faces away from the light (the lower right) and thins where it faces it, and wavers a little
    /// from stroke to stroke. `closed` joins its end to its start; `heavy` scales the whole line.
    pub fn trace(&mut self, pts: &[[f32; 2]], closed: bool, heavy: f32) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let segs = if closed { n } else { n - 1 };
        // a slow waver along the line, new on each sheet
        let ph = self.weight() / self.line.max(1e-3) * 9.0;
        // the light from the upper left: the outward side of an edge on a clockwise outline
        for i in 0..segs {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
            let out = [d[1] / len, -d[0] / len];
            let dark = (0.5 + 0.5 * (out[0] * 0.6 + out[1] * 0.8)).clamp(0.0, 1.0);
            let waver = 0.85 + 0.3 * ((i as f32 * 0.7 + ph).sin() * 0.5 + 0.5);
            let w = self.line * heavy * (0.45 + 1.1 * dark) * waver;
            self.p.line(a, b, w * 0.5, 0.6, Self::ink(1.0));
        }
    }

    /// An olive: an oval, inked, painted flat, with the white spot of gloss the painters put on
    /// everything round.
    pub fn olive(&mut self, c: [f32; 2], ripe: Ripe, size: f32, turn: f32) {
        let s = self.v.s * 0.036 * size;
        let d = [turn.cos() * s * 0.45, turn.sin() * s * 0.45];
        let (a, b) = ([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]]);
        self.ink_line(a, b, s);
        self.paint_line(a, b, s, olive_paint(ripe));
        let g = [c[0] - s * 0.4, c[1] - s * 0.45];
        self.paint_disc(g, s * 0.26, GLOSS);
    }

    /// The net under the tree: a jute cloth round the tree's foot, its high end lifted by the hands at
    /// its corners, so it runs down to the crate sagging as cloth does, along and across, its shadow on
    /// the earth showing how high. Laid as strips of cloth across its depth, inked round, its cords drawn
    /// over with the pen, the rolled hem at the lifted end.
    pub fn net(&mut self, h: &Harvest, x0: f32) {
        let v = self.v;
        let (nx, nz) = (12, 8);
        let x_of = |i: usize| -NET_HALF + 2.0 * NET_HALF * i as f32 / nx as f32;
        let at = |i: usize, j: usize| {
            let (x, z) = (x_of(i), j as f32 / nz as f32);
            v.px(x0 + x, h.net_height(x) - h.net_droop(x, z), z)
        };
        let r = v.s * 1.25 / nz as f32 * 0.62;
        // the shadow cel: the cloth's outline on the earth, cast down and to the right of the lifted part
        if h.slope.abs() > 0.01 {
            for j in 0..=nz {
                let z = j as f32 / nz as f32;
                let sh = |i: usize| {
                    let x = x_of(i);
                    let lift = h.net_height(x) - h.net_droop(x, z);
                    v.px(x0 + x + lift * 0.45, 0.0, (z + lift * 0.12).min(1.15))
                };
                for i in 0..nx {
                    self.paint_line(sh(i), sh(i + 1), r, EARTH_SHADE);
                }
            }
        }
        for j in 0..=nz {
            for i in 0..nx {
                self.ink_line(at(i, j), at(i + 1, j), r);
            }
        }
        for j in 0..=nz {
            let shade = if j % 3 == 1 {
                mix(JUTE, JUTE_DARK, 0.25)
            } else {
                JUTE
            };
            for i in 0..nx {
                self.paint_line(at(i, j), at(i + 1, j), r, shade);
            }
        }
        // its weave: cords along and across
        for j in 0..=nz {
            for i in 0..nx {
                self.pen(at(i, j), at(i + 1, j), 0.35, JUTE_DARK);
            }
        }
        for i in (0..=nx).step_by(2) {
            for j in 0..nz {
                self.pen(at(i, j), at(i, j + 1), 0.35, JUTE_DARK);
            }
        }
        // the hem rolled up in the hands at the high end
        if h.slope.abs() > 0.02 {
            let i = if h.slope > 0.0 { 0 } else { nx };
            let rr = v.s * 0.07;
            for j in 0..nz {
                let (a, b) = (at(i, j), at(i, j + 1));
                self.ink_line(a, b, rr);
            }
            for j in 0..nz {
                let (a, b) = (at(i, j), at(i, j + 1));
                self.paint_line(a, b, rr, JUTE_DARK);
                self.pen(a, b, 0.5, JUTE);
            }
        }
    }

    /// The olives and leaves on the net or the ground, and those falling.
    pub fn fallen(&mut self, h: &Harvest, x0: f32) {
        let v = self.v;
        for l in &h.leaves {
            let (z, droop) = if l.down {
                (l.p[2], h.net_droop(l.p[0], l.p[2]))
            } else {
                (0.35, 0.0)
            };
            let droop = if h.on[1] && l.p[0].abs() < NET_HALF {
                droop
            } else {
                0.0
            };
            let c = v.px(x0 + l.p[0], l.p[1] - droop, z);
            let d = [l.turn.cos() * v.s * 0.075, l.turn.sin() * v.s * 0.03];
            let (a, b) = ([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]]);
            self.ink_line(a, b, v.s * 0.011);
            let side = if l.turn.sin() > 0.0 { LEAF[2] } else { LEAF[1] };
            self.paint_line(a, b, v.s * 0.011, side);
        }
        for o in h.olives() {
            match o.at {
                At::Net => {
                    let c = v.px(x0 + o.p[0], o.p[1] - h.net_droop(o.p[0], o.p[2]), o.p[2]);
                    self.olive(c, o.ripe, o.size, o.turn);
                }
                At::Ground => {
                    let c = v.px(x0 + o.p[0], o.p[1], o.p[2]);
                    self.olive(c, o.ripe, o.size, o.turn);
                }
                At::Falling => {
                    // falling, it is still over the tree's plane, coming down onto its own place on the net
                    let k = (1.0 - o.p[1] / 2.0).clamp(0.0, 1.0);
                    let z = 0.35 + (o.p[2] - 0.35) * k;
                    let c = v.px(x0 + o.p[0], o.p[1], z);
                    self.olive(c, o.ripe, o.size, o.turn);
                }
                _ => {}
            }
        }
    }

    /// The pole beating the crown: swung in from an unseen picker's hands, below and to the left.
    pub fn pole(&mut self, h: &Harvest, x0: f32) {
        let v = self.v;
        let Some(s) = h.strikes.last() else {
            return;
        };
        let age = h.t - s.t;
        if !(0.0..0.45).contains(&age) {
            return;
        }
        // in fast, a moment on the branch, back out
        let reach = if age < 0.08 {
            age / 0.08
        } else {
            (1.0 - (age - 0.08) / 0.37).max(0.0)
        };
        let hands = v.px(x0 - 4.6, 0.9, 0.9);
        let tip = v.px(x0 + s.at[0], s.at[1], 0.35);
        let tip = [
            hands[0] + (tip[0] - hands[0]) * (0.75 + 0.25 * reach),
            hands[1] + (tip[1] - hands[1]) * (0.75 + 0.25 * reach),
        ];
        self.ink_line(hands, tip, v.s * 0.035);
        self.paint_line(hands, tip, v.s * 0.035, POLE);
    }
}

pub fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// The whole frame's cels for the harvest now; `frame` the film's frame (each sheet traced anew).
pub fn paint(p: &mut Painter, xs: &mut Vec<f32>, v: View, h: &Harvest, line: f32, frame: i64) {
    let mut c = Cel {
        p,
        v,
        line,
        hand: (frame as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        xs,
    };
    // walking on: this tree goes off to the left as the next comes in from the right
    let walk = h.walk();
    let e = walk * walk * (3.0 - 2.0 * walk);
    let x0 = -e * crate::ROW;
    if h.on[1] {
        c.net(h, x0);
    }
    if walk > 0.0 {
        if h.on[1] {
            c.net(h, x0 + crate::ROW);
        }
        c.tree(&h.next, x0 + crate::ROW);
    }
    c.tree(&h.tree, x0);
    c.fallen(h, x0);
    crate::cart::working_crate(&mut c, h, x0);
    c.pole(h, x0);
    // the cart on the track, with the players' crates on it, rolling on with the crew
    let rolled = (e + h.trees as f32) * crate::ROW;
    crate::cart::cart(&mut c, h, rolled);
}
