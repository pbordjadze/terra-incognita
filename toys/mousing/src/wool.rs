//! Wool laid on glass. Every mark in the picture is a strand of yarn, or a tuft teased out of one, laid with
//! the kit's painter into a layer that the camera's shader then lights and photographs (`glass.wgsl`).
//! A strand is a few plies twisted about each other (each a fine line that winds round the strand's middle),
//! with loose fibres standing off it; a tuft is a knot of short curled fibres. Nothing is a filled shape:
//! the fox's body is rows of strand laid side by side, as a hand with tweezers would lay them.
//!
//! What is moved between frames is laid again by hand, so its fibres sit a little differently each time
//! (`boil`); what nobody touched lies exactly as it did (its seed never changes).

use toy_kit::paint::Painter;

/// A small, fast, seeded random source (the same wool however often it's laid).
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

/// The meadow (metres: x east, y north) on the glass (pixels from the top left).
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// pixels a metre, and the pixel of the meadow's middle
    pub s: f64,
    pub origin: [f64; 2],
    pub ppp: f64,
    pub size: [f64; 2],
}

impl View {
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s,
            self.origin[1] - p[1] * self.s,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [
            (px[0] - self.origin[0]) / self.s,
            (self.origin[1] - px[1]) / self.s,
        ]
    }
    /// The meadow's half extent (m) that the glass shows.
    pub fn half(&self) -> [f64; 2] {
        [self.size[0] * 0.5 / self.s, self.size[1] * 0.5 / self.s]
    }
}

/// The hand laying one frame's wool.
pub struct Wool<'a> {
    pub painter: &'a mut Painter,
    pub view: View,
    /// how far a moved strand's fibres shift when it is laid again (0: lies still)
    pub boil: f64,
    /// this frame's number (what was moved is laid anew each frame)
    pub frame: u64,
}

/// A dyed yarn's colour, and how much its fibres vary.
#[derive(Clone, Copy)]
pub struct Yarn {
    pub rgb: [f32; 3],
    pub alpha: f32,
    /// how many loose fibres stand off it (0 combed flat, 1 very hairy)
    pub fuzz: f64,
}

impl Yarn {
    pub const fn new(rgb: [f32; 3]) -> Yarn {
        Yarn {
            rgb,
            alpha: 0.92,
            fuzz: 0.5,
        }
    }
    pub const fn fuzz(mut self, f: f64) -> Yarn {
        self.fuzz = f;
        self
    }
    pub const fn alpha(mut self, a: f32) -> Yarn {
        self.alpha = a;
        self
    }
}

fn mix(c: [f32; 3], k: f32) -> [f32; 3] {
    [
        (c[0] * k).min(1.0),
        (c[1] * k).min(1.0),
        (c[2] * k).min(1.0),
    ]
}

/// The most points a strand is resampled into (a long drift is cut into several strands).
const MAX_PTS: usize = 160;

impl<'a> Wool<'a> {
    pub fn new(painter: &'a mut Painter, view: View, frame: u64) -> Wool<'a> {
        Wool {
            painter,
            view,
            boil: 0.0,
            frame,
        }
    }

    fn line(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f32; 3], alpha: f32) {
        let soft = (0.7 * self.view.ppp) as f32;
        self.painter.line(
            [a[0] as f32, a[1] as f32],
            [b[0] as f32, b[1] as f32],
            r as f32,
            soft,
            [c[0], c[1], c[2], alpha],
        );
    }

    /// A strand laid along `pts` (metres), `width` metres thick. `seed` names this piece of yarn: the
    /// same seed lies the same way, unless the strand is boiling.
    pub fn strand(&mut self, pts: &[[f64; 2]], width: f64, yarn: Yarn, seed: u64) {
        if pts.len() < 2 {
            return;
        }
        let ppp = self.view.ppp;
        let wpx = (width * self.view.s).max(1.2 * ppp);
        // the path in pixels, resampled evenly (a ply's twist needs even steps)
        let step = (2.6 * ppp).max(wpx * 0.35);
        let mut path = [[0.0f64; 2]; MAX_PTS];
        let mut n = 0;
        let mut carry = 0.0;
        let mut prev = self.view.px(pts[0]);
        path[0] = prev;
        n += 1;
        for w in &pts[1..] {
            let q = self.view.px(*w);
            let d = ((q[0] - prev[0]).powi(2) + (q[1] - prev[1]).powi(2)).sqrt();
            let mut u = step - carry;
            while u <= d && n < MAX_PTS {
                let k = u / d.max(1e-9);
                path[n] = [
                    prev[0] + (q[0] - prev[0]) * k,
                    prev[1] + (q[1] - prev[1]) * k,
                ];
                n += 1;
                u += step;
            }
            carry = d - (u - step);
            prev = q;
        }
        if n < MAX_PTS {
            path[n] = prev;
            n += 1;
        }
        if n < 2 {
            return;
        }
        let mut rng = Rng::new(seed);
        let boil = self.boil;
        let mut jig = Rng::new(seed ^ self.frame.wrapping_mul(0x517C_C1B7));
        let plies = ((wpx / (1.5 * ppp)).round() as usize).clamp(2, 6);
        let twist = wpx.max(2.0 * ppp) * (2.4 + 0.8 * rng.unit());
        let fibre_r = (0.5 * ppp).max(wpx / plies as f64 * 0.62);
        for k in 0..plies {
            let phase = k as f64 / plies as f64 * std::f64::consts::TAU + rng.signed() * 0.4;
            let shade = 0.8 + 0.3 * rng.unit() as f32;
            let c = mix(yarn.rgb, shade);
            let wander = rng.unit() * 7.0;
            let mut last: Option<[f64; 2]> = None;
            let mut along = 0.0;
            for i in 0..n {
                let a = path[i.saturating_sub(1)];
                let b = path[(i + 1).min(n - 1)];
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = (dx * dx + dy * dy).sqrt().max(1e-9);
                let nrm = [-dy / l, dx / l];
                let off = 0.5 * wpx * (phase + along / twist * std::f64::consts::TAU).sin()
                    + 0.18 * wpx * ((along / (9.0 * ppp) + wander).sin())
                    + boil * jig.signed() * 0.6 * ppp;
                let p = [path[i][0] + nrm[0] * off, path[i][1] + nrm[1] * off];
                if let Some(q) = last {
                    self.line(q, p, fibre_r, c, yarn.alpha);
                }
                last = Some(p);
                along += step;
            }
        }
        // loose fibres standing off the strand, lighter where the light comes through them
        let hairs = (n as f64 * yarn.fuzz * 0.5) as usize;
        for _ in 0..hairs {
            let i = (rng.unit() * (n - 1) as f64) as usize;
            let a = path[i];
            let b = path[(i + 1).min(n - 1)];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-9);
            let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let nrm = [-dy / l * side, dx / l * side];
            let len = wpx * (0.5 + 1.1 * rng.unit()) + 2.0 * ppp;
            let curl = rng.signed() * 0.9;
            let mut p = [a[0] + nrm[0] * wpx * 0.4, a[1] + nrm[1] * wpx * 0.4];
            let mut dir = [nrm[0] * 0.7 + dx / l * 0.7, nrm[1] * 0.7 + dy / l * 0.7];
            let c = mix(yarn.rgb, 1.08);
            for _ in 0..3 {
                let q = [p[0] + dir[0] * len / 3.0, p[1] + dir[1] * len / 3.0];
                let (s, co) = (curl * 0.6f64).sin_cos();
                dir = [dir[0] * co - dir[1] * s, dir[0] * s + dir[1] * co];
                let jig_p = [
                    q[0] + boil * jig.signed() * ppp,
                    q[1] + boil * jig.signed() * ppp,
                ];
                self.line(p, jig_p, 0.35 * ppp, c, yarn.alpha * 0.55);
                p = jig_p;
            }
        }
    }

    /// A tuft teased from a yarn: `count` short curled fibres round `c` (metres) within `r` metres.
    pub fn tuft(&mut self, c: [f64; 2], r: f64, yarn: Yarn, count: usize, seed: u64) {
        let mut rng = Rng::new(seed);
        let boil = self.boil;
        let mut jig = Rng::new(seed ^ self.frame.wrapping_mul(0x2545_F491));
        let ppp = self.view.ppp;
        let cp = self.view.px(c);
        let rp = r * self.view.s;
        for _ in 0..count {
            let a = rng.unit() * std::f64::consts::TAU;
            let d = rp * rng.unit().sqrt();
            let mut p = [
                cp[0] + a.cos() * d + boil * jig.signed() * ppp,
                cp[1] + a.sin() * d + boil * jig.signed() * ppp,
            ];
            let mut dir = rng.unit() * std::f64::consts::TAU;
            let len = (0.25 + 0.5 * rng.unit()) * rp + 1.5 * ppp;
            let curl = rng.signed() * 1.2;
            let c = mix(yarn.rgb, 0.85 + 0.3 * rng.unit() as f32);
            for _ in 0..3 {
                let q = [p[0] + dir.cos() * len / 3.0, p[1] + dir.sin() * len / 3.0];
                self.line(p, q, 0.55 * ppp, c, yarn.alpha);
                p = q;
                dir += curl;
            }
        }
    }

    /// A soft wash painted on the card under the glass (a shadow, a lee): not wool, a brush's mark.
    pub fn wash(&mut self, a: [f64; 2], b: [f64; 2], r: f64, rgb: [f32; 3], alpha: f32) {
        self.cast(a, b, r, rgb, alpha, 0.6);
    }

    /// A shadow cast on the card through the glass by the lamp: a wash whose edge is as soft as `soft`
    /// (of its width: 0.6 a wash's, nearer 0.1 a shadow's cut close under a piece lying on the glass).
    pub fn cast(&mut self, a: [f64; 2], b: [f64; 2], r: f64, rgb: [f32; 3], alpha: f32, soft: f64) {
        let (pa, pb) = (self.view.px(a), self.view.px(b));
        let rp = r * self.view.s;
        self.painter.line(
            [pa[0] as f32, pa[1] as f32],
            [pb[0] as f32, pb[1] as f32],
            (rp * 0.5) as f32,
            (rp * soft) as f32,
            [rgb[0], rgb[1], rgb[2], alpha],
        );
    }

    /// A closed loop of strand round an ellipse (metres): centre, half axes, its turn (radians from east).
    pub fn ring(
        &mut self,
        c: [f64; 2],
        ax: [f64; 2],
        turn: f64,
        width: f64,
        yarn: Yarn,
        seed: u64,
    ) {
        let mut pts = [[0.0; 2]; 25];
        let (s, co) = turn.sin_cos();
        for (i, p) in pts.iter_mut().enumerate() {
            let a = i as f64 / 24.0 * std::f64::consts::TAU;
            let (x, y) = (ax[0] * a.cos(), ax[1] * a.sin());
            *p = [c[0] + x * co - y * s, c[1] + x * s + y * co];
        }
        self.strand(&pts, width, yarn, seed);
    }
}
