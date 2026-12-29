//! The page's watercolour, painted once a go, a brushful at a time, while the reader watches the page fill
//! in. Three pigments, as a travelling sketcher's half-pan box would hold: ultramarine (sky, water, the
//! blue of shadows; it granulates), sap green (leaves) and burnt sienna (bark, banks, the warm low sky).
//! The layer keeps how much of each pigment lies on the paper (in its red, green and blue: not colours),
//! laid as soft dabs of the kit's painter added one over another the way glazes build. The camera's shader
//! (`page.wgsl`) turns pigment into colour on the paper, pools it at the edges of each wash as it dries,
//! and settles the ultramarine into the paper's tooth.
//!
//! The washes are loose, as a sketch's are: they stop short of the page's edges with a ragged margin and
//! leave the paper bare in streaks on the water, so the white of the page is its light.

use crate::go::{Go, Kind, NEAR_TALL};
use crate::ink::{Page, Rng};
use toy_kit::paint::Painter;

/// The wash layer's size against the screen's: watercolour is soft; half is plenty.
pub const SCALE: f64 = 0.5;

/// One brushful: a soft stroke from `a` to `b` (wash-layer pixels) of radius `r`, laying `pig`.
#[derive(Clone, Copy, Debug)]
pub struct Dab {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub soft: f32,
    pub pig: [f32; 3],
}

const U: [f32; 3] = [1.0, 0.0, 0.0];
const G: [f32; 3] = [0.0, 1.0, 0.0];
const S: [f32; 3] = [0.0, 0.0, 1.0];

fn mix(a: [f32; 3], ka: f32, b: [f32; 3], kb: f32) -> [f32; 3] {
    [
        a[0] * ka + b[0] * kb,
        a[1] * ka + b[1] * kb,
        a[2] * ka + b[2] * kb,
    ]
}

/// The painting of one page, in the order a painter lays it: sky first, then the far bank, the water,
/// the near tree, and last the loose splashes.
pub struct Painting {
    pub dabs: Vec<Dab>,
    page: Page,
    rng: Rng,
}

impl Painting {
    pub fn new(go: &Go, page: Page) -> Painting {
        let mut p = Painting {
            dabs: Vec::with_capacity(6000),
            page,
            rng: Rng::new(go.seed ^ 0xA7E2 ^ go.n as u64),
        };
        p.sky();
        p.far_bank(go);
        p.water(go);
        p.near_tree();
        p.splashes();
        p
    }

    fn q(&self, w: [f64; 2]) -> [f32; 2] {
        let q = self.page.px(w);
        [(q[0] * SCALE) as f32, (q[1] * SCALE) as f32]
    }

    fn px(&self) -> f32 {
        (self.page.s * SCALE) as f32
    }

    fn dab(&mut self, a: [f32; 2], b: [f32; 2], r: f32, pig: [f32; 3], amount: f32) {
        // a sketcher's washes are thin: most of the page's light is the paper's
        let k = 0.38 * amount * (0.75 + 0.5 * self.rng.unit() as f32);
        self.dabs.push(Dab {
            a,
            b,
            r,
            // wet on dry: each brushful dries with a hard edge
            soft: r * 0.1 + 0.6,
            pig: [pig[0] * k, pig[1] * k, pig[2] * k],
        });
    }

    /// The painted area's ragged left and right edge at page row `y` (wash pixels).
    fn margin(&self, y: f32) -> (f32, f32) {
        let w = (self.page.size[0] * SCALE) as f32;
        let wob = (y * 0.013).sin() * 0.012 + (y * 0.041).sin() * 0.006;
        (w * (0.045 + wob), w * (0.965 - wob * 0.7))
    }

    /// Graded sky: dense ultramarine at the top, thinning to bare paper and a warm sienna haze above the
    /// far trees, laid in broad overlapping horizontal strokes, wet into wet.
    fn sky(&mut self) {
        let h = (self.page.size[1] * SCALE) as f32;
        let top = h * 0.105;
        let bottom = self.q([0.0, 2.0])[1];
        let rows = 30;
        let step = (bottom - top) / rows as f32;
        for i in 0..rows {
            let u = i as f32 / (rows - 1) as f32;
            let y = top + (bottom - top) * u + self.rng.signed() as f32 * step * 0.9;
            let (l, r) = self.margin(y);
            // the brush is reloaded unevenly and wanders: rows of different widths, tilts and loads
            let blue = 0.42 * (1.0 - u).powf(1.3) * (0.75 + 0.5 * self.rng.unit() as f32);
            let warm = 0.16 * u * u;
            let rad = step * (1.1 + 1.2 * self.rng.unit() as f32);
            let tilt = self.rng.signed() as f32 * step * 0.8;
            self.dab(
                [l, y - tilt],
                [r, y + tilt],
                rad,
                mix(U, blue, S, warm),
                1.0,
            );
        }
        // a few clouds lifted out: no paint, so instead a second blue round them makes them read
        for _ in 0..5 {
            let x = (self.page.size[0] * SCALE) as f32 * (0.1 + 0.8 * self.rng.unit() as f32);
            let y = top + (bottom - top) * (0.1 + 0.4 * self.rng.unit() as f32);
            let rr = self.px() * (1.0 + 1.5 * self.rng.unit() as f32);
            self.dab([x - rr * 2.0, y], [x + rr * 2.0, y + rr * 0.3], rr, U, 0.14);
        }
    }

    fn far_bank(&mut self, go: &Go) {
        let px = self.px();
        // the bank itself, and its shadow on the water's edge
        let a = self.q([go.w - 0.3, 0.2]);
        let b = self.q([go.w + 7.5, 1.0]);
        for k in 0..4 {
            let y = a[1] - k as f32 * px * 0.5;
            self.dab(
                [a[0], y],
                [b[0], b[1] - k as f32 * px * 0.4],
                px * 0.8,
                mix(S, 0.6, G, 0.25),
                0.5,
            );
        }
        for t in go.trees.clone() {
            let top = [t.foot[0] + 0.03 * t.tall, t.foot[1] + t.tall];
            // the crown: clustered blobs of green, cooled with blue on the shadow side
            let n = (t.crown * 9.0) as usize;
            for _ in 0..n {
                let c = [
                    top[0] + t.crown * 1.1 * self.rng.signed(),
                    top[1] - t.crown * (0.2 + 0.7 * self.rng.unit()),
                ];
                let p = self.q(c);
                let r = px * (0.5 + 0.7 * self.rng.unit() as f32);
                let cool = if c[0] < top[0] { 0.12 } else { 0.32 };
                self.dab(p, [p[0] + r * 0.4, p[1]], r, mix(G, 0.55, U, cool), 0.7);
            }
            let (f, tp) = (self.q(t.foot), self.q(top));
            self.dab(f, tp, px * 0.16, mix(S, 0.7, U, 0.3), 0.6);
            for (pts, kind) in &t.branches {
                for w in pts.windows(2) {
                    let (p, q) = (self.q(w[0]), self.q(w[1]));
                    self.dab(p, q, px * 0.1, mix(S, 0.6, U, 0.3), 0.6);
                }
                let tip = self.q(pts[pts.len() - 1]);
                if *kind == Kind::Leafy {
                    for _ in 0..4 {
                        let o = [
                            tip[0] + px * 0.5 * self.rng.signed() as f32,
                            tip[1] + px * 0.4 * self.rng.signed() as f32,
                        ];
                        self.dab(o, o, px * 0.35, mix(G, 0.7, S, 0.1), 0.6);
                    }
                }
            }
        }
        for p in go.reeds.clone().iter().chain(go.posts.clone().iter()) {
            let (a, b) = (self.q([p.x, 0.0]), self.q([p.x, p.top]));
            let c = if p.kind == Kind::Reed {
                mix(G, 0.5, S, 0.25)
            } else {
                mix(S, 0.6, U, 0.4)
            };
            self.dab(a, b, px * 0.14, c, 0.6);
        }
    }

    /// The river: horizontal strokes of blue and green, dense under the banks, broken so the paper shows
    /// through as the light on the water; under each tree its reflection, a darker smudge drawn down.
    fn water(&mut self, go: &Go) {
        let h = (self.page.size[1] * SCALE) as f32;
        let y0 = self.q([0.0, 0.0])[1];
        let bottom = h * 0.975;
        let rows = 34;
        for i in 0..rows {
            let u = i as f32 / (rows - 1) as f32;
            let y = y0 + (bottom - y0) * u + self.rng.signed() as f32 * 6.0;
            let (l, r) = self.margin(y);
            // long strokes the width of the river, a few broken short so the paper shows as light
            let deep = 0.16 + 0.12 * u;
            let rad = (bottom - y0) / rows as f32 * 1.9;
            if self.rng.unit() < 0.3 {
                let cut = l + (r - l) * self.rng.unit() as f32;
                let gap = (r - l) * (0.05 + 0.1 * self.rng.unit() as f32);
                self.dab([l, y], [cut, y], rad, mix(U, deep, G, 0.1), 1.0);
                self.dab([cut + gap, y], [r, y], rad, mix(U, deep, G, 0.1), 1.0);
            } else {
                self.dab([l, y], [r, y], rad, mix(U, deep, G, 0.1), 1.0);
            }
        }
        let px = self.px();
        for t in go.trees.clone() {
            let f = self.q([t.foot[0] + 0.03 * t.tall, 0.0]);
            for k in 0..5 {
                let x = f[0] + px * t.crown as f32 * (k as f32 - 2.0) * 0.35;
                let len = px * (2.0 + 2.5 * self.rng.unit() as f32);
                self.dab(
                    [x, y0 + px * 0.2],
                    [x, y0 + len],
                    px * 0.3,
                    mix(G, 0.35, U, 0.2),
                    0.45,
                );
            }
        }
        let n = self.q([0.0, 0.0]);
        for k in 0..4 {
            let x = n[0] + px * (k as f32 - 1.5) * 0.4;
            self.dab(
                [x, y0 + px * 0.2],
                [x, y0 + px * 3.5],
                px * 0.3,
                mix(S, 0.3, U, 0.25),
                0.5,
            );
        }
    }

    /// The near tree: its trunk in sienna cooled with blue, its crown overhead, ferns at its foot.
    fn near_tree(&mut self) {
        let px = self.px();
        let foot = self.q([-0.1, 0.4]);
        let top = self.q(Go::trunk(NEAR_TALL - 1.0));
        for k in 0..3 {
            let o = (k as f32 - 1.0) * px * 0.18;
            self.dab(
                [foot[0] + o, foot[1]],
                [top[0] + o * 0.5, top[1]],
                px * 0.3,
                mix(S, 0.75, U, 0.35),
                0.75,
            );
        }
        for _ in 0..42 {
            let c = [
                -1.5 + 4.5 * self.rng.unit(),
                NEAR_TALL - 3.5 + 4.5 * self.rng.unit(),
            ];
            let p = self.q(c);
            let r = px * (0.6 + 0.9 * self.rng.unit() as f32);
            self.dab(
                p,
                [p[0] + r * 0.5, p[1] + r * 0.2],
                r,
                mix(G, 0.5, S, 0.12),
                0.42,
            );
        }
        // the near bank, ferns and red earth
        let a = self.q([-3.5, 1.6]);
        let b = self.q([1.0, 0.0]);
        for k in 0..5 {
            let o = k as f32 * px * 0.35;
            self.dab(
                [a[0], a[1] + o],
                [b[0], b[1] + o * 0.3],
                px * 0.6,
                mix(S, 0.55, G, 0.35),
                0.6,
            );
        }
    }

    /// The loose, abstract splashes of a quick sketch: a few drips and spatters off the brush.
    fn splashes(&mut self) {
        let w = (self.page.size[0] * SCALE) as f32;
        let h = (self.page.size[1] * SCALE) as f32;
        for _ in 0..8 {
            // off the brush at the page's edges, where a sketcher's hand rests
            let side = if self.rng.unit() < 0.5 { 0.06 } else { 0.92 };
            let p = [
                w * (side + 0.04 * self.rng.signed() as f32),
                h * (0.12 + 0.85 * self.rng.unit() as f32),
            ];
            let r = self.px() * (0.06 + 0.2 * self.rng.unit() as f32);
            let pig = match (self.rng.unit() * 3.0) as u32 {
                0 => U,
                1 => G,
                _ => S,
            };
            self.dab(p, p, r, pig, 0.35);
        }
    }

    /// A raindrop landing on the wet page: a little bloom, its pigment pushed to a darker rim.
    pub fn drop(&mut self, rng: &mut Rng) -> Dab {
        let w = (self.page.size[0] * SCALE) as f32;
        let h = (self.page.size[1] * SCALE) as f32;
        let p = [w * rng.unit() as f32, h * (0.1 + 0.88 * rng.unit() as f32)];
        let r = self.px() * (0.12 + 0.25 * rng.unit() as f32);
        Dab {
            a: p,
            b: p,
            r,
            soft: r * 0.25,
            pig: [0.09, 0.02, 0.01],
        }
    }
}

/// Lays `dabs` into the painter (as ring-free added light: pigment adds up).
pub fn lay(painter: &mut Painter, dabs: &[Dab]) {
    for d in dabs {
        painter.glow(d.a, d.b, d.r, d.soft, [d.pig[0], d.pig[1], d.pig[2], 1.0]);
    }
}

/// A bloom's rim (rain on the page).
pub fn bloom(painter: &mut Painter, d: &Dab) {
    painter.glow_ring(
        d.a,
        d.r,
        d.r * 0.25,
        d.soft,
        [d.pig[0], d.pig[1], d.pig[2], 1.0],
    );
}
