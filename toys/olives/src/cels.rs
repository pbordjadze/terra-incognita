//! The cels: every moving thing inked and painted on celluloid, as the Balet y Blay studio in Barcelona
//! made Garbancito de la Mancha's (1943–45): an ink line traced round each figure on the front of the
//! sheet, flat gouache filled in on the back, so the line always sits over the paint and the paint never
//! crosses it. Here a figure's ink is laid as a slightly larger shape under its paint (`Cel::ink` then
//! `Cel::paint`), which is how a line traced round a painted shape looks from the front. A new set of cels
//! for every frame of film; the painted background behind them is the camera's (`camera.wgsl`).

use crate::harvest::{Harvest, Mark, Phase, CRATE_HALF, CRATE_X, MARKS, NET_HALF};
use crate::tree::{At, Ripe, Tree, OLIVES};
use toy_kit::paint::{pm, Painter};

/// The ink, a warm black, and the paints.
pub const INK: [f32; 3] = [0.10, 0.07, 0.05];
const BARK: [f32; 3] = [0.47, 0.40, 0.32];
const BARK_LIT: [f32; 3] = [0.62, 0.55, 0.44];
const LEAF: [[f32; 3]; 3] = [[0.22, 0.28, 0.19], [0.38, 0.45, 0.31], [0.60, 0.65, 0.50]];
const JUTE: [f32; 3] = [0.80, 0.71, 0.52];
const JUTE_DARK: [f32; 3] = [0.64, 0.55, 0.38];
const WOOD: [f32; 3] = [0.70, 0.50, 0.29];
const WOOD_DARK: [f32; 3] = [0.50, 0.33, 0.18];
const POLE: [f32; 3] = [0.84, 0.72, 0.48];
/// How much bigger a player's crate is drawn at the end of the row, near the camera.
pub const MARK_SIZE: f32 = 1.9;
/// Each player's colour, painted on their crate: red, blue, green, yellow.
pub const PLAYERS: [[f32; 3]; MARKS] = [
    [0.80, 0.20, 0.14],
    [0.18, 0.34, 0.72],
    [0.22, 0.56, 0.28],
    [0.93, 0.74, 0.18],
];

pub fn olive_paint(r: Ripe) -> [f32; 3] {
    match r {
        Ripe::Black => [0.14, 0.09, 0.14],
        Ripe::Turning => [0.48, 0.17, 0.32],
        Ripe::Green => [0.44, 0.58, 0.14],
    }
}

/// Where the world is on the screen: pixels a metre, the tree's foot, the depth across the ground.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub s: f32,
    pub cx: f32,
    pub ground: f32,
    pub size: [f32; 2],
    /// how far the row has walked on (m)
    pub pan: f32,
}

impl View {
    pub fn new(size: [f32; 2]) -> View {
        // the net and the crate at its end across the width; the tree's foot a little over a third up
        let s = (size[0] / 6.2).min(size[1] / 11.5);
        View {
            s,
            cx: size[0] * 0.5,
            ground: size[1] * 0.6,
            size,
            pan: 0.0,
        }
    }
    /// A point `x` along the row, `h` up, `z` across the ground (0 the net's back edge, 1 its front).
    pub fn px(&self, x: f32, h: f32, z: f32) -> [f32; 2] {
        [
            self.cx + (x - self.pan) * self.s,
            self.ground + (z * 1.25 - 0.25) * self.s - h * self.s,
        ]
    }
    /// A point on the screen (px) back to the row (m, on the tree's plane, z = 0.35).
    pub fn world(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.cx) / self.s + self.pan,
            (self.ground + (0.35 * 1.25 - 0.25) * self.s - p[1]) / self.s,
        ]
    }
    /// Where the row of players' crates sits, and slot `i`'s middle (m along, px down).
    pub fn mark_y(&self) -> f32 {
        self.ground + 2.45 * self.s
    }
    pub fn slot(&self, i: usize) -> f32 {
        (i as f32 - (MARKS as f32 - 1.0) * 0.5) * 1.5
    }
}

/// One frame's cels, painted with the painter.
pub struct Cel<'a> {
    pub p: &'a mut Painter,
    pub v: View,
    /// the ink line's width (px)
    pub line: f32,
}

impl Cel<'_> {
    fn ink_disc(&mut self, c: [f32; 2], r: f32) {
        let l = self.line;
        self.p
            .disc(c, r + l, 0.9, pm([INK[0], INK[1], INK[2], 1.0]));
    }
    fn paint_disc(&mut self, c: [f32; 2], r: f32, col: [f32; 3]) {
        self.p.disc(c, r, 0.8, pm([col[0], col[1], col[2], 1.0]));
    }
    fn ink_line(&mut self, a: [f32; 2], b: [f32; 2], r: f32) {
        let l = self.line;
        self.p
            .line(a, b, r + l, 0.9, pm([INK[0], INK[1], INK[2], 1.0]));
    }
    fn paint_line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, col: [f32; 3]) {
        self.p.line(a, b, r, 0.8, pm([col[0], col[1], col[2], 1.0]));
    }
    /// A plain inked stroke: a line of ink alone, as the net's cords and the crate's nails.
    fn stroke(&mut self, a: [f32; 2], b: [f32; 2], r: f32, col: [f32; 3], alpha: f32) {
        self.p
            .line(a, b, r, 0.8, pm([col[0], col[1], col[2], alpha]));
    }

    /// An olive: an oval, inked, painted, with the gloss the painters put on everything round.
    pub fn olive(&mut self, c: [f32; 2], ripe: Ripe, size: f32, turn: f32) {
        let s = self.v.s * 0.036 * size;
        let d = [turn.cos() * s * 0.45, turn.sin() * s * 0.45];
        let (a, b) = ([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]]);
        self.ink_line(a, b, s);
        self.paint_line(a, b, s, olive_paint(ripe));
        let g = [c[0] - s * 0.35, c[1] - s * 0.4];
        let gloss = if ripe == Ripe::Green { 0.35 } else { 0.55 };
        self.p
            .disc(g, s * 0.28, s * 0.15, pm([1.0, 0.97, 0.9, gloss]));
    }

    /// The tree: trunk and limbs, the crown's masses over them, the olives still on it.
    pub fn tree(&mut self, t: &Tree, x0: f32) {
        let v = self.v;
        let give = |g: f32| [t.sway[0] * g, t.sway[1] * g];
        let at = |p: [f32; 2], g: f32| v.px(x0 + p[0] + give(g)[0], p[1] + give(g)[1], 0.35);
        // the foot flares into its roots
        let foot = v.px(x0, 0.0, 0.35);
        let root = |dx: f32| [foot[0] + dx * v.s, foot[1] + v.s * 0.02];
        for dx in [-0.32, 0.32] {
            self.ink_line(root(0.0), root(dx), v.s * 0.13);
        }
        for l in &t.limbs {
            self.ink_line(at(l.a, l.give[0]), at(l.b, l.give[1]), l.w * v.s * 0.5);
        }
        for dx in [-0.32, 0.32] {
            self.paint_line(root(0.0), root(dx), v.s * 0.13, BARK);
        }
        for l in &t.limbs {
            let (a, b) = (at(l.a, l.give[0]), at(l.b, l.give[1]));
            self.paint_line(a, b, l.w * v.s * 0.5, BARK);
            // the light down one side of the bark
            let off = l.w * v.s * 0.18;
            self.paint_line(
                [a[0] - off, a[1]],
                [b[0] - off, b[1]],
                l.w * v.s * 0.16,
                BARK_LIT,
            );
        }
        // the crown: the ink round all the masses first, then their paint, darker ones behind
        for (i, m) in t.masses.iter().enumerate() {
            let d = t.offset(i);
            let c = v.px(x0 + m.c[0] + d[0], m.c[1] + d[1], 0.35);
            self.ink_disc(c, m.r * v.s);
        }
        for (i, m) in t.masses.iter().enumerate() {
            let d = t.offset(i);
            let c = v.px(x0 + m.c[0] + d[0], m.c[1] + d[1], 0.35);
            // the shaded masses darker, the sunny ones silvery
            let k = ((1.0 - m.shade) * 2.0).clamp(0.0, 1.99);
            let col = mix(LEAF[k as usize], LEAF[k as usize + 1], k.fract());
            self.paint_disc(c, m.r * v.s, col);
            // the silver undersides catching the light on the upper edge of each mass
            let hi = [c[0] - m.r * v.s * 0.25, c[1] - m.r * v.s * 0.35];
            self.p.disc(
                hi,
                m.r * v.s * 0.45,
                m.r * v.s * 0.25,
                pm([LEAF[2][0], LEAF[2][1], LEAF[2][2], 0.55]),
            );
        }
        // the leaves drawn in on each mass: dark dashes in its shade, silver ones on its lit side
        for (i, m) in t.masses.iter().enumerate() {
            let d = t.offset(i);
            let c = v.px(x0 + m.c[0] + d[0], m.c[1] + d[1], 0.35);
            let r = m.r * v.s;
            for k in 0..5 {
                let a = m.phase * 3.0 + k as f32 * 1.9;
                let q = [c[0] + a.cos() * r * 0.6, c[1] + a.sin() * r * 0.55];
                let lit = a.sin() < -0.2;
                let tilt = a * 1.7;
                let e = [tilt.cos() * r * 0.16, tilt.sin() * r * 0.08];
                let col = if lit { LEAF[2] } else { LEAF[0] };
                self.stroke(
                    [q[0] - e[0], q[1] - e[1]],
                    [q[0] + e[0], q[1] + e[1]],
                    self.line * 0.7,
                    col,
                    0.85,
                );
            }
        }
        for o in &t.olives {
            if o.at == At::Tree {
                let h = t.hanging(o);
                let c = v.px(x0 + h[0], h[1], 0.35);
                self.olive(c, o.ripe, o.size, o.turn + 1.2);
            }
        }
    }

    /// The net on the ground: a jute cloth round the tree's foot, its high end lifted by the hands. Laid
    /// as rows of cloth across its depth, inked round the whole, its cords painted over.
    pub fn net(&mut self, h: &Harvest, x0: f32) {
        let v = self.v;
        let (nx, nz) = (14, 10);
        let lift = |x: f32| h.net_height(x);
        let at = |i: usize, j: usize| {
            let x = -NET_HALF + 2.0 * NET_HALF * i as f32 / nx as f32;
            let z = j as f32 / nz as f32;
            v.px(x0 + x, lift(x), z)
        };
        let r = v.s * 1.25 / nz as f32 * 0.62;
        for pass in 0..2 {
            for j in 0..=nz {
                for i in 0..nx {
                    let (a, b) = (at(i, j), at(i + 1, j));
                    if pass == 0 {
                        self.ink_line(a, b, r);
                    } else {
                        let shade = if (i + j) % 3 == 0 {
                            mix(JUTE, JUTE_DARK, 0.2)
                        } else {
                            JUTE
                        };
                        self.paint_line(a, b, r, shade);
                    }
                }
            }
        }
        // its weave: cords along and across
        for j in 0..=nz {
            for i in 0..nx {
                self.stroke(at(i, j), at(i + 1, j), self.line * 0.3, JUTE_DARK, 0.6);
            }
        }
        for i in 0..=nx {
            for j in 0..nz {
                self.stroke(at(i, j), at(i, j + 1), self.line * 0.3, JUTE_DARK, 0.6);
            }
        }
    }

    /// The olives and leaves on the net or the ground, and those falling.
    pub fn fallen(&mut self, h: &Harvest, x0: f32) {
        let v = self.v;
        for l in &h.leaves {
            let c = v.px(x0 + l.p[0], l.p[1], if l.down { l.p[2] } else { 0.35 });
            let d = [l.turn.cos() * v.s * 0.075, l.turn.sin() * v.s * 0.03];
            let (a, b) = ([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]]);
            self.ink_line(a, b, v.s * 0.011);
            let side = if l.turn.sin() > 0.0 { LEAF[2] } else { LEAF[1] };
            self.paint_line(a, b, v.s * 0.011, side);
        }
        for o in h.olives() {
            match o.at {
                At::Net | At::Ground => {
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

    /// A crate at `c` (px, its bottom middle), `k` times its size, `held` olives heaped in it, a player's
    /// colour painted on it.
    pub fn crate_at(&mut self, c: [f32; 2], k: f32, held: [u16; 3], colour: Option<u8>) {
        let s = self.v.s * k;
        let (w, hgt) = (CRATE_HALF * s, 0.34 * s);
        let slat = hgt / 7.0;
        // the inside, seen over the front: its back boards in shadow
        let mid = c[1] - hgt * 0.5;
        let inner = [c[0] - w + hgt * 0.5, c[0] + w - hgt * 0.5];
        self.ink_line([inner[0], mid], [inner[1], mid], hgt * 0.5);
        self.paint_line([inner[0], mid], [inner[1], mid], hgt * 0.5, WOOD_DARK);
        self.heap(c, w, hgt, held, k);
        // the front: two boards, the posts at the corners, a nail head at each end
        for b in 0..2 {
            let y = c[1] - slat * 1.2 - b as f32 * hgt * 0.4;
            self.ink_line([c[0] - w, y], [c[0] + w, y], slat);
            self.paint_line([c[0] - w, y], [c[0] + w, y], slat, WOOD);
            for sx in [-0.85, 0.85] {
                let n = [c[0] + sx * w, y];
                self.p
                    .disc(n, slat * 0.3, 0.6, pm([INK[0], INK[1], INK[2], 0.9]));
            }
        }
        for sx in [-1.0, 1.0] {
            let x = c[0] + sx * w;
            self.ink_line([x, c[1]], [x, c[1] - hgt], slat * 0.8);
            self.paint_line([x, c[1]], [x, c[1] - hgt], slat * 0.8, WOOD_DARK);
        }
        if let Some(n) = colour {
            // the player's colour, stencilled on the lower board
            let col = PLAYERS[n as usize % MARKS];
            let y = c[1] - slat * 1.2;
            self.paint_line([c[0] - w * 0.55, y], [c[0] + w * 0.55, y], slat * 0.6, col);
        }
    }

    /// The olives heaped in a crate, as many as it holds (a heap's olive stands for about eight of the
    /// tree's), mounded over its rim when it is full.
    fn heap(&mut self, c: [f32; 2], w: f32, hgt: f32, held: [u16; 3], k: f32) {
        let total: u16 = held.iter().sum();
        let dots = ((total as f32 / OLIVES as f32) * 30.0).round() as usize;
        if dots == 0 {
            return;
        }
        // black at the bottom (they came first), green on top
        let mut left = [held[2], held[1], held[0]];
        let ripe = [Ripe::Black, Ripe::Turning, Ripe::Green];
        let per = total as f32 / dots as f32;
        let step = 2.0 * w / 7.0;
        let mut kind = 0;
        for i in 0..dots {
            while kind < 2 && (left[kind] as f32) < per * 0.5 {
                kind += 1;
            }
            left[kind] = left[kind].saturating_sub(per.ceil() as u16);
            let row = i / 7;
            let col = i % 7;
            // each row a little narrower: a mound
            let narrow = 1.0 - row as f32 * 0.12;
            let x = c[0]
                + (col as f32 - 3.0) * step * narrow
                + if row % 2 == 1 { step * 0.3 } else { 0.0 };
            let y = c[1] - hgt * 0.62 - row as f32 * step * 0.5;
            let turn = (i as f32 * 2.3).sin();
            self.olive([x, y], ripe[kind], 0.9 * k, turn);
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

    /// The row of players' crates at the end of the row, the newest on the right.
    pub fn marks(&mut self, marks: &[Mark], skip_last: bool) {
        let v = self.v;
        let n = if skip_last {
            marks.len().saturating_sub(1)
        } else {
            marks.len()
        };
        for (i, m) in marks.iter().take(n).enumerate() {
            let x = v.cx + v.slot(i) * v.s;
            self.crate_at([x, v.mark_y()], MARK_SIZE, m.held, Some(m.colour));
        }
    }

    /// The crate being filled at the net's end, or carried off.
    pub fn working_crate(&mut self, h: &Harvest, x0: f32) {
        let v = self.v;
        let at_net = v.px(x0 + CRATE_X, 0.0, 0.55);
        let k = h.carry();
        let colour = h.playing.then_some((h.rounds % MARKS as u32) as u8);
        let to = if h.playing {
            let slot = h.marks.len().min(MARKS - 1);
            // (a full row moves along as this one comes)
            [v.cx + v.slot(slot) * v.s, v.mark_y()]
        } else {
            [v.size[0] + v.s, at_net[1]]
        };
        if matches!(h.phase, Phase::Walking { .. }) {
            // the next tree's empty crate, waiting at the end of its net
            let c = v.px(x0 + crate::ROW + CRATE_X, 0.0, 0.55);
            self.crate_at(c, 1.0, [0; 3], None);
            return;
        }
        let e = k * k * (3.0 - 2.0 * k);
        let hop = (k * std::f32::consts::PI).sin() * v.s * 0.6;
        let c = [
            at_net[0] + (to[0] - at_net[0]) * e,
            at_net[1] + (to[1] - at_net[1]) * e - hop,
        ];
        let size = if h.playing {
            1.0 + (MARK_SIZE - 1.0) * e
        } else {
            1.0
        };
        self.crate_at(c, size, h.crate_held, colour);
    }
}

pub fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// The whole frame's cels for the harvest now.
pub fn paint(p: &mut Painter, v: View, h: &Harvest, line: f32) {
    let mut c = Cel { p, v, line };
    // walking on: this tree goes off to the left as the next comes in from the right
    let walk = h.walk();
    let e = walk * walk * (3.0 - 2.0 * walk);
    let x0 = -e * crate::ROW;
    c.v.pan = 0.0;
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
    c.working_crate(h, x0);
    c.pole(h, x0);
    c.marks(&h.marks, false);
}
