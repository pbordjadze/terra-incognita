//! The trick table: a sheet of glass covered with tracing paper, lit from above, photographed from below.
//! What lies on the paper or is held over it is drawn here as what the camera underneath sees of it: its
//! shadow on the paper. Each thing has a lift, how high over the paper it is held (cm): something lying on
//! the paper casts a sharp shadow, something held higher a softer and larger one, thrown away from the
//! lamp. Glass and water let the light through, bent: the light they gather is drawn as light (`glow`),
//! everything else as how much light it stops (`shade`), in the sheet's alpha.

use crate::rng::Rng;
use crate::view::View;
use toy_kit::paint::Painter;

pub struct Table<'a> {
    pub p: &'a mut Painter,
    pub v: View,
    /// where the lamp hangs over the sheet (px), and pixels a point
    pub lamp: [f32; 2],
    pub ppp: f32,
    /// this drawing's own: each object laid again by hand sits a little differently
    pub hand: Rng,
    /// how much a hand's placing wanders (0 for Reduce Motion)
    pub wander: f32,
}

impl Table<'_> {
    /// The shadow's softness (px) and its throw away from the lamp, for a thing held `lift` cm up.
    fn throw(&self, a: [f32; 2], lift: f32) -> ([f32; 2], f32) {
        let k = lift * 0.0016;
        let off = [(a[0] - self.lamp[0]) * k, (a[1] - self.lamp[1]) * k];
        (off, (0.55 + lift * 0.9) * self.ppp)
    }

    /// A thing that stops light: a stroke from `a` to `b` of half-width `r` px, held `lift` cm up,
    /// stopping `dark` of the light (0..1).
    pub fn shade(&mut self, a: [f32; 2], b: [f32; 2], r: f32, lift: f32, dark: f32) {
        let (off, soft) = self.throw(a, lift);
        self.shade_soft(a, b, r, soft, off, dark);
    }

    fn shade_soft(
        &mut self,
        a: [f32; 2],
        b: [f32; 2],
        r: f32,
        soft: f32,
        off: [f32; 2],
        dark: f32,
    ) {
        let a = [a[0] + off[0], a[1] + off[1]];
        let b = [b[0] + off[0], b[1] + off[1]];
        self.p.line(
            a,
            b,
            r.max(0.3),
            soft,
            [0.0, 0.0, 0.0, dark.clamp(0.0, 1.0)],
        );
    }

    /// A disc that stops light.
    pub fn blot(&mut self, c: [f32; 2], r: f32, lift: f32, dark: f32) {
        self.shade(c, c, r, lift, dark);
    }

    /// Light gathered by glass or water: a stroke of light `a`..`b`, `r` px, as bright as `k` (of the
    /// paper's own light), softened by its lift as a shadow is.
    pub fn glow(&mut self, a: [f32; 2], b: [f32; 2], r: f32, lift: f32, k: f32) {
        let (_, soft) = self.throw(a, lift);
        self.p
            .glow(a, b, r.max(0.3), soft, [1.0, 1.0, 1.0, k.clamp(0.0, 2.0)]);
    }

    /// A ring of light (a ripple's crest bending the lamp's light into a line).
    pub fn glow_ring(&mut self, c: [f32; 2], r: f32, width: f32, k: f32) {
        self.p.glow_ring(
            c,
            r,
            width.max(0.3),
            0.8 * self.ppp,
            [1.0, 1.0, 1.0, k.clamp(0.0, 2.0)],
        );
    }

    /// A ring that stops light (the ripple's trough).
    pub fn shade_ring(&mut self, c: [f32; 2], r: f32, width: f32, dark: f32) {
        self.p.ring(
            c,
            r,
            width.max(0.3),
            0.9 * self.ppp,
            [0.0, 0.0, 0.0, dark.clamp(0.0, 1.0)],
        );
    }

    /// One row of an even fill `row` px tall: a thin stroke with a wide soft edge (see `band`).
    pub fn fill(&mut self, a: [f32; 2], b: [f32; 2], row: f32, lift: f32, dark: f32) {
        let (off, soft) = self.throw(a, lift);
        self.shade_soft(a, b, row * 0.25, soft.max(row * 0.8), off, dark);
    }

    /// A small displacement of a hand-placed thing (px), new each drawing.
    pub fn nudge(&mut self, by: f32) -> [f32; 2] {
        let k = by * self.wander * self.ppp;
        [self.hand.signed() as f32 * k, self.hand.signed() as f32 * k]
    }

    /// A screen point for a world place.
    pub fn at(&self, x: f64, y: f64, z: f64) -> [f32; 2] {
        self.v.at(x, y, z)
    }

    /// A band filled between two straight runs of points (the pond, the ice, the stream: each run lies at
    /// one depth, so it is straight on the screen), as horizontal strokes from the top run to the bottom
    /// one, each across the whole band, so no seam shows; `light` true draws it as light.
    pub fn band(&mut self, top: &[[f32; 2]], bottom: &[[f32; 2]], lift: f32, k: f32, light: bool) {
        let (Some(&tl), Some(&tr), Some(&bl), Some(&br)) =
            (top.first(), top.last(), bottom.first(), bottom.last())
        else {
            return;
        };
        let tall = (bl[1] - tl[1]).max(br[1] - tr[1]).max(0.0);
        let step = 4.0 * self.ppp;
        let rows = (tall / step).ceil().max(1.0) as usize;
        let row = tall / rows as f32;
        for j in 0..rows {
            let u = (j as f32 + 0.5) / rows as f32;
            let l = [tl[0] + (bl[0] - tl[0]) * u, tl[1] + (bl[1] - tl[1]) * u];
            let r = [tr[0] + (br[0] - tr[0]) * u, tr[1] + (br[1] - tr[1]) * u];
            // thin strokes with wide soft edges, so that side by side they lay an even tone
            let (off, soft) = self.throw(l, lift);
            let soft = soft.max(row * 0.8);
            if light {
                self.p.glow(l, r, row * 0.25, soft, [1.0, 1.0, 1.0, k]);
            } else {
                self.shade_soft(l, r, row * 0.25, soft, off, k);
            }
        }
    }
}

/// A twig as it lies on the paper: a slightly bent stroke from `a` to `b`, with a fork and a knot or two,
/// its look fixed by `seed`. Drawn as shadow.
pub fn twig(t: &mut Table, a: [f32; 2], b: [f32; 2], r: f32, lift: f32, seed: u64) {
    twig_k(t, a, b, r, lift, seed, 0.96);
}

/// A twig stopping only `dark` of the light (a stick in a heap of them, its bark wet and thin).
pub fn twig_k(t: &mut Table, a: [f32; 2], b: [f32; 2], r: f32, lift: f32, seed: u64, dark: f32) {
    let mut g = Rng::new(seed);
    let d = [b[0] - a[0], b[1] - a[1]];
    let n = [-d[1], d[0]];
    let bend = g.signed() as f32 * 0.06;
    let mid = [
        a[0] + d[0] * 0.5 + n[0] * bend,
        a[1] + d[1] * 0.5 + n[1] * bend,
    ];
    t.shade(a, mid, r, lift, dark);
    t.shade(mid, b, r * 0.85, lift, dark);
    // a fork off one side
    if g.unit() < 0.6 {
        let u = 0.3 + 0.4 * g.unit() as f32;
        let s = if g.unit() < 0.5 { 1.0 } else { -1.0 };
        let at = [a[0] + d[0] * u, a[1] + d[1] * u];
        let len = 0.25 + 0.2 * g.unit() as f32;
        let tip = [
            at[0] + (d[0] * 0.6 + n[0] * 0.5 * s) * len,
            at[1] + (d[1] * 0.6 + n[1] * 0.5 * s) * len,
        ];
        t.shade(at, tip, r * 0.5, lift, dark * 0.99);
    }
    // a knot where a side shoot was
    if g.unit() < 0.5 {
        let u = 0.15 + 0.7 * g.unit() as f32;
        t.blot([a[0] + d[0] * u, a[1] + d[1] * u], r * 1.5, lift, dark);
    }
}

/// A blade of sedge or reed, lying on the paper: a long tapering curve from its foot.
pub fn blade(t: &mut Table, foot: [f32; 2], len: f32, lean: f32, w: f32, lift: f32) {
    let segs = 5;
    let mut p = foot;
    for k in 0..segs {
        let u = (k + 1) as f32 / segs as f32;
        let q = [
            foot[0] + lean * len * u * u,
            foot[1] - len * u * (1.0 - 0.18 * u * lean.abs()),
        ];
        t.shade(p, q, w * (1.0 - 0.75 * u), lift, 0.93);
        p = q;
    }
}

/// A gnawed stump, a winter's mark: the beavers' two cones of tooth marks meeting at a point, chips round.
pub fn stump(t: &mut Table, foot: [f32; 2], s: f32, seed: u64) {
    let mut g = Rng::new(seed);
    let w = 0.16 * s;
    let tall = 0.32 * s * (0.8 + 0.4 * g.unit() as f32);
    let neck = foot[1] - tall * 0.55;
    t.shade([foot[0], foot[1]], [foot[0], neck], w, 0.4, 0.95);
    // the cone the teeth left, narrowing to a point
    let tip = [foot[0] + w * 0.2 * g.signed() as f32, foot[1] - tall];
    for k in 0..4 {
        let u = k as f32 / 4.0;
        let y = neck - (neck - tip[1]) * u;
        let half = w * (1.0 - u) * 0.95;
        t.shade(
            [foot[0] - half, y],
            [foot[0] + half, y],
            (tall * 0.06).max(1.0),
            0.4,
            0.95,
        );
    }
    // the bite marks catch light in the paper: pale nicks across the cone
    for k in 0..3 {
        let y = neck - (neck - tip[1]) * (0.2 + 0.25 * k as f32);
        t.glow(
            [foot[0] - w * 0.4, y],
            [foot[0] + w * 0.3, y - 1.5],
            0.5 * t.ppp,
            0.4,
            0.18,
        );
    }
    for _ in 0..5 {
        let c = [
            foot[0] + (g.signed() as f32) * w * 3.0,
            foot[1] + (g.unit() as f32) * w * 0.6,
        ];
        t.shade(c, [c[0] + w * 0.35, c[1] - w * 0.1], w * 0.12, 0.3, 0.9);
    }
}
