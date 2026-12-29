//! The pen on the sketchbook page: a dip pen's line in sepia-black ink, laid with the kit's painter on top
//! of the page's washes. A line swells where the nib is pressed and thins as it lifts, wanders a little off
//! true, runs a touch past its corners, and is drawn again a little differently twelve times a second (the
//! drawing "boils", as a sketch traced again for every drawing does). Where the page sits is the camera's:
//! the page is a plane the camera moves over (`Cam`), so every mark goes world → page → screen.

use toy_kit::paint::{pm, Painter};

/// Iron-gall ink gone brown-black on the page.
pub const INK: [f32; 3] = [0.10, 0.075, 0.06];
/// A soft pencil's graphite, for the underdrawing and the evening's sketches still to be inked.
pub const GRAPHITE: [f32; 3] = [0.40, 0.40, 0.43];
/// White gouache, for the light along the silk.
pub const WHITE: [f32; 3] = [0.99, 0.97, 0.9];

/// A small, fast, seeded random source.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// The world (metres) on the page (pixels of the page as laid flat, at the screen's size).
#[derive(Clone, Copy, Debug)]
pub struct Page {
    /// page pixels a metre
    pub s: f64,
    /// the page pixel of the world's (0, 0): the near tree's foot at the water
    pub origin: [f64; 2],
    pub size: [f64; 2],
    pub ppp: f64,
}

impl Page {
    /// The page for a screen of `size` pixels and a river `w` metres wide.
    pub fn new(size: [f64; 2], ppp: f64, w: f64) -> Page {
        // the world from just behind the near tree to the far bank's trees, across the page
        let span = w + 6.0;
        let s = (size[0] / span).min(size[1] / 28.0);
        Page {
            s,
            origin: [size[0] * 0.5 - (w * 0.5 + 0.2) * s, size[1] * 0.78],
            size,
            ppp,
        }
    }
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s,
            self.origin[1] - p[1] * self.s,
        ]
    }
    pub fn world(&self, q: [f64; 2]) -> [f64; 2] {
        [
            (q[0] - self.origin[0]) / self.s,
            (self.origin[1] - q[1]) / self.s,
        ]
    }
}

/// The camera over the page: the page point at the middle of the screen, how near it is (1: the whole
/// page), and a tilt of the page plane away from the lens (a keystone: the far edge smaller).
#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub focus: [f64; 2],
    pub zoom: f64,
    pub tilt: f64,
    pub screen: [f64; 2],
}

impl Cam {
    pub fn whole(size: [f64; 2]) -> Cam {
        Cam {
            focus: [size[0] * 0.5, size[1] * 0.5],
            zoom: 1.0,
            tilt: 0.0,
            screen: size,
        }
    }
    /// A page pixel on the screen.
    pub fn sc(&self, q: [f64; 2]) -> [f64; 2] {
        let d = [
            (q[0] - self.focus[0]) * self.zoom,
            (q[1] - self.focus[1]) * self.zoom,
        ];
        let k = self.tilt / self.screen[1].max(1.0);
        let f = 1.0 / (1.0 - k * d[1]).max(0.2);
        [
            self.screen[0] * 0.5 + d[0] * f,
            self.screen[1] * 0.5 + d[1] * f,
        ]
    }
    /// The page pixel under a screen pixel (the inverse of `sc`; `page.wgsl` does the same).
    pub fn page(&self, s: [f64; 2]) -> [f64; 2] {
        let e = [s[0] - self.screen[0] * 0.5, s[1] - self.screen[1] * 0.5];
        let k = self.tilt / self.screen[1].max(1.0);
        let dy = e[1] / (1.0 + k * e[1]).max(0.2);
        let dx = e[0] * (1.0 - k * dy);
        [
            self.focus[0] + dx / self.zoom,
            self.focus[1] + dy / self.zoom,
        ]
    }
}

/// The hand that inks one drawing.
pub struct Pen<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub page: Page,
    pub cam: Cam,
    /// how unsteady the hand is (page pixels of wander a point)
    pub wobble: f64,
    /// how dark the ink (1 full; less for what is only the setting, sketched lightly)
    pub touch: f64,
    /// what's past this screen x isn't drawn (the turning page covers it)
    pub clip: f64,
    pub colour: [f32; 3],
    /// the drawing's time, for what the breeze stirs (leaves); 0 holds them still
    pub sway: f64,
}

impl<'a> Pen<'a> {
    pub fn new(painter: &'a mut Painter, page: Page, cam: Cam, seed: u64) -> Pen<'a> {
        Pen {
            painter,
            rng: Rng::new(seed),
            page,
            cam,
            wobble: 0.5,
            touch: 1.0,
            clip: f64::INFINITY,
            colour: INK,
            sway: 0.0,
        }
    }

    /// Screen pixels for a world point.
    pub fn at(&self, p: [f64; 2]) -> [f64; 2] {
        self.cam.sc(self.page.px(p))
    }

    /// Screen pixels a world metre, here.
    pub fn metre(&self) -> f64 {
        self.page.s * self.cam.zoom
    }

    /// The nib's width for `weight` (1 a firm outline), in screen pixels: the page's ink grows with the
    /// camera's nearness, but less than the page does, or a close-up's lines turn to ropes.
    fn width(&self, weight: f64) -> f64 {
        (1.05 * self.page.ppp * weight * self.cam.zoom.sqrt()).max(0.7)
    }

    /// One stroke in screen pixels from `a` to `b`: broken into pieces that drift and press unevenly.
    pub fn stroke_px(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        let dark = dark * self.touch;
        if a[0].min(b[0]) > self.clip {
            return;
        }
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]);
        if len < 0.3 || !len.is_finite() || len > 1.0e5 {
            return;
        }
        let n = [-d[1] / len, d[0] / len];
        let w = self.wobble * self.page.ppp * 0.6;
        let pieces = (len / (22.0 * self.page.ppp)).ceil().clamp(1.0, 24.0) as usize;
        let bow = self.rng.signed() * w * (len / (60.0 * self.page.ppp)).min(2.0);
        let r = self.width(weight) * 0.5;
        let mut last = a;
        let mut press = 0.55 + 0.45 * self.rng.unit();
        let c = self.colour;
        // a dip pen set down hard leaves a little pool of ink where the stroke begins
        if weight >= 1.2 && self.rng.unit() < 0.3 {
            self.painter.disc(
                [a[0] as f32, a[1] as f32],
                (r * 1.25) as f32,
                (0.5 * self.page.ppp.sqrt()) as f32,
                pm([c[0], c[1], c[2], (dark * 0.7).clamp(0.0, 1.0) as f32]),
            );
        }
        for k in 1..=pieces {
            let u = k as f64 / pieces as f64;
            let off = if k == pieces {
                0.0
            } else {
                bow * (std::f64::consts::PI * u).sin() + self.rng.signed() * w * 0.3
            };
            let p = [a[0] + d[0] * u + n[0] * off, a[1] + d[1] * u + n[1] * off];
            press = (press + self.rng.signed() * 0.22).clamp(0.3, 1.0);
            // the nib swells under pressure, and lifts off thin at a long stroke's ends
            let mid = (k as f64 - 0.5) / pieces as f64;
            let taper = if pieces >= 3 {
                0.4 + 0.6 * (std::f64::consts::PI * mid).sin().sqrt()
            } else {
                1.0
            };
            let rr = r * (0.45 + 0.85 * press) * taper;
            self.painter.line(
                [last[0] as f32, last[1] as f32],
                [p[0] as f32, p[1] as f32],
                rr as f32,
                (0.5 * self.page.ppp.sqrt()) as f32,
                pm([
                    c[0],
                    c[1],
                    c[2],
                    (dark * (0.55 + 0.45 * press)).clamp(0.0, 1.0) as f32,
                ]),
            );
            last = p;
        }
    }

    /// A line in the world, with the slight run past its ends of a quick hand.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        let (pa, pb) = (self.at(a), self.at(b));
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let over = self.page.ppp * (0.4 + 1.2 * self.rng.unit()) * weight.min(1.2);
        let e = [d[0] / len * over, d[1] / len * over];
        let a2 = [
            pa[0] - e[0] * self.rng.unit(),
            pa[1] - e[1] * self.rng.unit(),
        ];
        let b2 = [pb[0] + e[0], pb[1] + e[1]];
        self.stroke_px(a2, b2, weight, dark);
    }

    /// A polyline through world points, drawn as one movement of the hand.
    pub fn path(&mut self, pts: &[[f64; 2]], weight: f64, dark: f64) {
        for w in pts.windows(2) {
            let (a, b) = (self.at(w[0]), self.at(w[1]));
            self.stroke_px(a, b, weight, dark);
        }
    }

    /// A fine thread: one even stroke, no wander (silk is drawn with a mapping pen held still).
    pub fn thread(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        let (pa, pb) = (self.at(a), self.at(b));
        if pa[0].min(pb[0]) > self.clip {
            return;
        }
        let c = self.colour;
        let r = (0.42 * self.page.ppp * weight * self.cam.zoom.sqrt()).max(0.45);
        self.painter.line(
            [pa[0] as f32, pa[1] as f32],
            [pb[0] as f32, pb[1] as f32],
            r as f32,
            0.6,
            pm([c[0], c[1], c[2], (dark * self.touch).clamp(0.0, 1.0) as f32]),
        );
    }

    /// A spot of white gouache (the sun along a thread), `r` in points.
    pub fn glint(&mut self, p: [f64; 2], r: f64, a: f64) {
        let q = self.at(p);
        if q[0] > self.clip {
            return;
        }
        let rr = r * self.page.ppp;
        self.painter.disc(
            [q[0] as f32, q[1] as f32],
            rr as f32,
            (rr * 0.6) as f32,
            [WHITE[0], WHITE[1], WHITE[2], a.clamp(0.0, 1.0) as f32],
        );
    }

    /// A blot of ink (a body, a knot), `r` in metres.
    pub fn blot(&mut self, p: [f64; 2], r: f64, dark: f64) {
        let q = self.at(p);
        if q[0] > self.clip {
            return;
        }
        let rr = (r * self.metre()).max(0.6);
        let c = self.colour;
        self.painter.disc(
            [q[0] as f32, q[1] as f32],
            rr as f32,
            (0.5 * self.page.ppp.sqrt()) as f32,
            [c[0], c[1], c[2], (dark * self.touch).clamp(0.0, 1.0) as f32],
        );
    }

    /// A quick loop of the pen round `c` (a crown's scribble, a leaf), radii in metres.
    pub fn scribble(&mut self, c: [f64; 2], rx: f64, ry: f64, turns: f64, weight: f64, dark: f64) {
        let steps = (turns * 20.0).ceil().clamp(10.0, 90.0) as usize;
        let mut last: Option<[f64; 2]> = None;
        let start = self.rng.unit() * std::f64::consts::TAU;
        for i in 0..=steps {
            let a = start + turns * std::f64::consts::TAU * i as f64 / steps as f64;
            let k = 0.85 + 0.2 * self.rng.unit();
            let p = self.at([c[0] + rx * k * a.cos(), c[1] + ry * k * a.sin()]);
            if let Some(l) = last {
                self.stroke_px(l, p, weight, dark);
            }
            last = Some(p);
        }
    }
}
