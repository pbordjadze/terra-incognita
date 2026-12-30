//! The camera on its rig, tracking along the set, and the pen that lays pieces where the world puts them.
//!
//! The set is a long table: rows stand at their depths (the mountain far back, the far trees, the trail's
//! own trees, the grass at the front), and the camera tracks along it on a rig moved by hand a notch a
//! frame, so nearer rows slide past faster. It frames the hunters and the bird, and the nest once it is
//! found, the same on every phone.
//!
//! The pen lays each piece in pixels. A figure is moved by hand between frames, so its clay never sits
//! exactly as it sat: each piece is put down a hair off, and the fingers that moved it leave their prints
//! somewhere new (the boil).

use crate::hunt::mix;
use crate::pieces::{Mat, Pieces, Shape};

/// Metres across the frame: as near as it comes, and as far as it pulls back.
const NEAR: f64 = 6.6;
const WIDE: f64 = 11.5;

#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub cx: f64,
    pub w: f64,
    set: bool,
}

impl Default for Cam {
    fn default() -> Cam {
        Cam {
            cx: 0.0,
            w: NEAR,
            set: false,
        }
    }
}

impl Cam {
    /// Eases toward framing `xs` (with a little room ahead of `lead`).
    pub fn aim(&mut self, xs: &[f64], close: bool, dt: f64) {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for x in xs.iter().filter(|x| x.is_finite()) {
            lo = lo.min(*x);
            hi = hi.max(*x);
        }
        if !lo.is_finite() {
            return;
        }
        let near = if close { NEAR - 2.3 } else { NEAR };
        let w = (hi - lo + 7.0).clamp(near, WIDE);
        let cx = 0.5 * (lo + hi) + 0.8;
        if !self.set {
            *self = Cam { cx, w, set: true };
            return;
        }
        let k = 1.0 - (-dt.clamp(0.0, 0.5) * 1.3).exp();
        self.cx += (cx - self.cx) * k;
        self.w += (w - self.w) * k * 0.7;
    }
}

/// The frame as the camera takes it.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub size: [f64; 2],
    pub ppp: f64,
    /// pixels a metre on the trail's own flat
    pub s: f64,
    pub cx: f64,
    pub ground: f64,
    pub horizon: f64,
}

impl View {
    pub fn new(size: [f64; 2], ppp: f64, cam: &Cam) -> View {
        let s = size[0] / cam.w.max(1.0);
        View {
            size,
            ppp,
            s,
            cx: cam.cx,
            ground: size[1] * 0.8,
            horizon: size[1] * 0.69,
        }
    }

    /// A place on the flat at depth `k` (1 the trail's own; less is further back) to pixels.
    pub fn at(&self, p: [f64; 2], k: f64) -> [f64; 2] {
        let g = self.horizon + (self.ground - self.horizon) * k;
        [
            self.size[0] * 0.5 + (p[0] - self.cx) * self.s * k,
            g - p[1] * self.s * k,
        ]
    }

    /// A touch's place along the trail.
    pub fn x_of(&self, px: f64) -> f64 {
        self.cx + (px - self.size[0] * 0.5) / self.s
    }

    /// What of the flat at depth `k` the frame shows (x from, to).
    pub fn span(&self, k: f64) -> (f64, f64) {
        let half = self.size[0] * 0.5 / (self.s * k);
        (self.cx - half, self.cx + half)
    }
}

/// Lays pieces through the view: world places and sizes in metres, turned, at a flat's depth.
pub struct Pen<'a> {
    pub out: &'a mut Pieces,
    pub v: View,
    /// the flat's depth
    pub k: f64,
    /// the frame's number and how much a hand-moved piece is off (pixels; 0 for the set)
    frame: u32,
    pub boil: f64,
    n: u32,
    /// the lamp's shadow: where it falls (pixels) and how dark, for the pieces that cast one now
    pub shadow: Option<([f64; 2], f32, f64)>,
    /// all pieces dimmed toward the night's blue (0 none)
    pub fade: f32,
    /// how far out of focus this flat is (pixels)
    pub blur: f64,
    /// a puppet's own scale about its anchor (the set is built a little smaller than its puppets)
    pub scale: f64,
    pub anchor: [f64; 2],
}

impl<'a> Pen<'a> {
    pub fn new(out: &'a mut Pieces, v: View, frame: u32) -> Pen<'a> {
        Pen {
            out,
            v,
            k: 1.0,
            frame,
            boil: 0.0,
            n: 0,
            shadow: None,
            fade: 0.0,
            blur: 0.0,
            scale: 1.0,
            anchor: [0.0, 0.0],
        }
    }

    fn jig(&mut self) -> ([f64; 2], f64) {
        self.n = self.n.wrapping_add(1);
        if self.boil <= 0.0 {
            return ([0.0, 0.0], 0.0);
        }
        let h = mix(self.n.wrapping_mul(0x9e37_79b9) ^ self.frame.wrapping_mul(0x85eb_ca6b));
        let a = (h & 0xff) as f64 / 255.0 - 0.5;
        let b = ((h >> 8) & 0xff) as f64 / 255.0 - 0.5;
        let c = ((h >> 16) & 0xff) as f64 / 255.0 - 0.5;
        let px = self.boil * self.v.ppp;
        ([a * px, b * px], c * 0.02 * self.boil)
    }

    /// A piece centred at `c` (metres), half size `h` (metres), turned `rot` (radians, screen's sense).
    #[allow(clippy::too_many_arguments)] // a piece is all of these
    pub fn put(
        &mut self,
        c: [f64; 2],
        h: [f64; 2],
        rot: f64,
        shape: Shape,
        mat: Mat,
        seed: u32,
        col: [f32; 4],
        col2: [f32; 4],
    ) {
        self.out.blur = (self.blur * self.v.ppp) as f32;
        let (c, h) = if self.scale != 1.0 {
            let a = self.anchor;
            let s = self.scale;
            (
                [a[0] + (c[0] - a[0]) * s, a[1] + (c[1] - a[1]) * s],
                [h[0] * s, h[1] * s],
            )
        } else {
            (c, h)
        };
        let p = self.v.at(c, self.k);
        let sk = self.v.s * self.k;
        let (j, r) = self.jig();
        // a figure handled for this frame carries new fingerprints; the set, untouched, keeps its own
        let seed = if self.boil > 0.0 {
            seed.wrapping_add(self.frame.wrapping_mul(0x9e5))
        } else {
            seed
        };
        let hp = [h[0] * sk, h[1] * sk];
        let at = [p[0] + j[0], p[1] + j[1]];
        if let Some((off, a, blur)) = self.shadow {
            let mut sc = col2;
            sc[3] = (blur * self.v.ppp) as f32;
            self.out.put(
                [at[0] + off[0], at[1] + off[1]],
                hp,
                rot + r,
                shape,
                Mat::Shadow,
                seed,
                [0.0, 0.0, 0.0, a * col[3]],
                sc,
            );
        }
        let col = self.dim(col);
        let col2 = {
            let w = col2[3];
            let mut c2 = self.dim(col2);
            c2[3] = w;
            c2
        };
        self.out.put(at, hp, rot + r, shape, mat, seed, col, col2);
    }

    fn dim(&self, c: [f32; 4]) -> [f32; 4] {
        if self.fade <= 0.0 {
            return c;
        }
        let f = self.fade;
        let night = [0.16, 0.2, 0.34];
        [
            c[0] + (c[0] * night[0] * 1.4 - c[0]) * f,
            c[1] + (c[1] * night[1] * 1.4 - c[1]) * f,
            c[2] + (c[2] * night[2] * 1.8 - c[2]) * f,
            c[3],
        ]
    }

    /// A rod (wire, a limb, a branch) from `a` to `b`, `r` thick (metres).
    pub fn rod(&mut self, a: [f64; 2], b: [f64; 2], r: f64, mat: Mat, seed: u32, col: [f32; 4]) {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dx * dx + dy * dy).sqrt();
        // screen y runs down
        let rot = (-dy).atan2(dx);
        self.put(
            [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5],
            [len * 0.5 + r, r],
            rot,
            Shape::Rod,
            mat,
            seed,
            col,
            [0.0; 4],
        );
    }

    /// A shadow on the floor under something at `x` (metres wide `w`).
    pub fn foot_shadow(&mut self, x: f64, w: f64, a: f32) {
        let keep = self.shadow.take();
        let p = [x, 0.02];
        let blur = (3.0 * self.v.ppp) as f32;
        self.put(
            p,
            [w, w * 0.14],
            0.0,
            Shape::Ellipse,
            Mat::Shadow,
            0,
            [0.0, 0.0, 0.0, a],
            [0.0, 0.0, 0.0, blur],
        );
        self.shadow = keep;
    }
}

/// An angle in the screen's sense (y down) for a direction in the world's (y up).
pub fn turn(d: [f64; 2]) -> f64 {
    (-d[1]).atan2(d[0])
}
