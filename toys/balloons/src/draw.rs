//! The drawing tools: a view from metres to pixels, a crayon and a brush that paint into the sheets (at
//! the sheets' half size), and a balloon drawn in wash and crayon.

use toy_kit::paint::Painter;

/// From the valley (metres: x south, h up) to the screen (pixels from the top left).
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Pixels a metre in the nearest plane, and the screen.
    pub s: f32,
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// The pixel of x = 0, and the field's line (h = 0) in the nearest plane.
    pub x0: f32,
    pub ground: f32,
    /// Where the far planes' ground converges (the horizon), pixels.
    pub horizon: f32,
}

impl View {
    /// The valley across a screen of `w` × `h` pixels: 64 m across a phone held upright, the field's line
    /// low on the screen.
    pub fn new(w: f32, h: f32, ppp: f32) -> View {
        let ground = h * 0.79;
        let s = (w / 64.0).min(ground / 100.0);
        View {
            s,
            w,
            h,
            ppp,
            x0: w * 0.5,
            ground,
            horizon: ground - h * 0.045,
        }
    }
    /// A point in the plane of depth `d` (1 the nearest, smaller farther).
    pub fn at(&self, x: f64, h: f64, d: f32) -> [f32; 2] {
        let g = self.horizon + (self.ground - self.horizon) * d;
        [
            self.w * 0.5 + (self.x0 - self.w * 0.5 + x as f32 * self.s) * d,
            g - h as f32 * self.s * d,
        ]
    }
    /// A point of the screen (points) back in the nearest plane (metres).
    pub fn back(&self, px: [f32; 2]) -> [f64; 2] {
        [
            ((px[0] - self.x0) / self.s) as f64,
            ((self.ground - px[1]) / self.s) as f64,
        ]
    }
    /// The half width of the valley seen at depth `d` (metres), past which a far balloon comes round.
    pub fn reach(&self, d: f32) -> f64 {
        (self.w * 0.5 / (self.s * d)) as f64 + 20.0
    }
}

/// A small hash: the crayon's wobble and the scene's chances.
pub fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// A painter at the sheets' scale (screen pixels in, half of them out).
pub struct Brush<'a> {
    pub p: &'a mut Painter,
    pub k: f32,
}

impl Brush<'_> {
    fn s(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] * self.k, p[1] * self.k]
    }
    pub fn disc(&mut self, c: [f32; 2], r: f32, col: [f32; 4]) {
        let (c, r) = (self.s(c), r * self.k);
        self.p.disc(c, r, 0.8, col);
    }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, col: [f32; 4]) {
        let (a, b, r) = (self.s(a), self.s(b), r * self.k);
        self.p.line(a, b, r, 0.7, col);
    }
    /// A crayon stroke along `pts`: each point wobbles a little with the drawing (`boil`), as a line
    /// drawn again does; `press` is how hard (the sheet's alpha).
    pub fn crayon(
        &mut self,
        pts: &[[f32; 2]],
        r: f32,
        col: [f32; 3],
        press: f32,
        seed: u32,
        boil: u32,
    ) {
        let j = r * 0.9;
        let wob = |i: usize, p: [f32; 2]| {
            let n = seed.wrapping_add(i as u32 * 7);
            [
                p[0] + (hash(n, boil) - 0.5) * j,
                p[1] + (hash(n ^ 0x55, boil) - 0.5) * j,
            ]
        };
        let c = [col[0], col[1], col[2], press];
        for i in 1..pts.len() {
            let (a, b) = (wob(i - 1, pts[i - 1]), wob(i, pts[i]));
            self.line(a, b, r, c);
        }
    }
}

/// A balloon's look: its colours and how its gores are laid out.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub c: [[f32; 3]; 3],
    /// 0 gores in turn, 1 bands, 2 a chequer.
    pub pattern: u8,
}

/// The palette: Fiesta colours as a watercolour box gives them.
pub const PAINTS: [[f32; 3]; 9] = [
    [0.86, 0.26, 0.20],
    [0.96, 0.56, 0.16],
    [0.98, 0.82, 0.26],
    [0.20, 0.42, 0.78],
    [0.14, 0.60, 0.58],
    [0.52, 0.30, 0.66],
    [0.36, 0.62, 0.26],
    [0.93, 0.46, 0.60],
    [0.97, 0.92, 0.78],
];
/// The players' colours, told apart by colour alone: red, blue, yellow, green.
pub const PLAYERS: [[f32; 3]; 4] = [PAINTS[0], PAINTS[3], PAINTS[2], PAINTS[6]];
pub const INK: [f32; 3] = [0.16, 0.13, 0.20];

/// Where a balloon's parts are, for an envelope of radius `r` pixels whose basket floor is at `f`: the
/// envelope's centre, its mouth, the basket's top.
pub struct Parts {
    pub c: [f32; 2],
    pub r: f32,
    pub mouth: f32,
    pub rim: f32,
    pub floor: f32,
}

impl Parts {
    pub fn new(f: [f32; 2], r: f32) -> Parts {
        Parts {
            c: [f[0], f[1] - 1.83 * r],
            r,
            mouth: f[1] - 0.53 * r,
            rim: f[1] - 0.13 * r,
            floor: f[1],
        }
    }
    /// The envelope's half width at `dy` pixels below its centre.
    pub fn half(&self, dy: f32) -> f32 {
        let r = self.r;
        if dy < 0.0 {
            (r * r - dy * dy).max(0.0).sqrt()
        } else {
            let t = (dy / (1.3 * r)).min(1.0);
            r * (0.3 + 0.7 * (1.0 - t * t).powf(0.8))
        }
    }
}

fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// One balloon. `veil` (0..1) mixes its colours toward the air between (`air`): the far ones half
/// exposed. Its envelope in rows of wash, a gore's colour at a time; its seams, outline, cables and
/// basket in crayon.
#[allow(clippy::too_many_arguments)] // (a balloon's place, size, look and light: all of them used)
pub fn balloon(
    wash: &mut Brush,
    wax: &mut Brush,
    p: &Parts,
    look: &Look,
    veil: f32,
    air: [f32; 3],
    seed: u32,
    boil: u32,
) {
    let col = |c: [f32; 3]| {
        let m = mix3(c, air, veil);
        [m[0], m[1], m[2], 1.0]
    };
    envelope(wash, p, look, &col);
    let top = p.c[1] - p.r;
    // the basket
    let bw = 0.17 * p.r;
    let brown = col([0.52, 0.34, 0.20]);
    wash.line(
        [p.c[0] - bw * 0.6, (p.rim + p.floor) * 0.5],
        [p.c[0] + bw * 0.6, (p.rim + p.floor) * 0.5],
        (p.floor - p.rim) * 0.5 + bw * 0.4,
        brown,
    );
    let ink = mix3(INK, air, veil * 0.8);
    let lw = (1.5 * wax.k.recip()).max(p.r * 0.035);
    let press = 0.95 - veil * 0.4;
    // the outline, the seams, the cables
    let mut left = [[0.0f32; 2]; 12];
    let mut right = [[0.0f32; 2]; 12];
    for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
        let y = top + (p.mouth - top) * (i as f32 / 11.0).powf(0.8);
        let hw = p.half(y - p.c[1]);
        *l = [p.c[0] - hw, y];
        *r = [p.c[0] + hw, y];
    }
    wax.crayon(&left, lw, ink, press, seed, boil);
    wax.crayon(&right, lw, ink, press, seed + 101, boil);
    for (s, a) in [-0.6f32, 0.0, 0.6].iter().enumerate() {
        let mut seam = [[0.0f32; 2]; 8];
        for (i, q) in seam.iter_mut().enumerate() {
            let y = top + (p.mouth - top) * (i as f32 / 7.0);
            *q = [p.c[0] + p.half(y - p.c[1]) * a.sin(), y];
        }
        let shade = mix3(look.c[0], INK, 0.55);
        wax.crayon(
            &seam,
            lw * 0.7,
            mix3(shade, air, veil),
            press * 0.7,
            seed + 7 * s as u32,
            boil,
        );
    }
    let mw = p.half(1.3 * p.r);
    for (a, b) in [(-mw, -bw), (mw, bw)] {
        wax.crayon(
            &[[p.c[0] + a, p.mouth], [p.c[0] + b, p.rim]],
            lw * 0.6,
            ink,
            press * 0.8,
            seed + 33,
            boil,
        );
    }
    let bx = [
        [p.c[0] - bw, p.rim],
        [p.c[0] + bw, p.rim],
        [p.c[0] + bw * 0.9, p.floor],
        [p.c[0] - bw * 0.9, p.floor],
        [p.c[0] - bw, p.rim],
    ];
    wax.crayon(&bx, lw * 0.7, ink, press, seed + 55, boil);
}

/// The envelope in rows of wash, a gore's colour at a time.
fn envelope(wash: &mut Brush, p: &Parts, look: &Look, col: &dyn Fn([f32; 3]) -> [f32; 4]) {
    let rows = 24;
    let top = p.c[1] - p.r;
    let dy = (p.mouth - top) / rows as f32;
    let gores = 8;
    for i in 0..=rows {
        let y = top + dy * i as f32;
        let hw = p.half(y - p.c[1]);
        let band = (i * 3 / (rows + 1)) as u8;
        let gore_colour = |g: usize| match look.pattern {
            0 => g % 2,
            1 => band as usize % 2 + (band == 0) as usize,
            _ => (g + band as usize) % 2,
        };
        // the row in its first gore's colour across, then the gores of another colour over it
        let base = gore_colour(0);
        wash.line(
            [p.c[0] - hw + dy * 0.3, y],
            [p.c[0] + hw - dy * 0.3, y],
            dy * 0.8,
            col(look.c[base.min(2)]),
        );
        for g in 0..gores {
            let k = gore_colour(g);
            if k == base {
                continue;
            }
            let a0 = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * g as f32 / gores as f32;
            let a1 = a0 + std::f32::consts::PI / gores as f32;
            let x0 = p.c[0] + hw * a0.sin();
            let x1 = p.c[0] + hw * a1.sin();
            let r = (dy * 0.8).min((x1 - x0).abs() * 0.5);
            wash.line(
                [x0 + r * 0.6, y],
                [x1 - r * 0.6, y],
                r,
                col(look.c[k.min(2)]),
            );
        }
    }
}

/// A burner alight: the flame in crayon up into the mouth, and its light through the envelope from
/// beneath, added on the frame.
pub fn flame(wax: &mut Brush, light: &mut Painter, p: &Parts, burn: f32, flick: f32, near: f32) {
    if burn <= 0.02 {
        return;
    }
    let h = (p.rim - p.mouth) * (0.5 + 0.7 * burn) * (0.8 + 0.4 * flick);
    let b = [p.c[0], p.rim - (p.rim - p.mouth) * 0.15];
    wax.crayon(
        &[b, [p.c[0] + p.r * 0.03 * (flick - 0.5), b[1] - h]],
        p.r * 0.06,
        [1.0, 0.86, 0.32],
        0.95,
        77,
        (flick * 8.0) as u32,
    );
    let g = burn * (0.6 + 0.4 * flick) * near;
    light.glow(
        b,
        [b[0], b[1] - h],
        p.r * 0.06,
        p.r * 0.25,
        [1.0, 0.62, 0.22, 0.5 * g],
    );
    light.glow(p.c, p.c, p.r * 0.55, p.r * 0.7, [1.0, 0.55, 0.2, 0.22 * g]);
}

/// The key, hung by its ring at `at` (pixels) and swung `angle` (radians from hanging straight down),
/// `size` pixels from ring to tip: a gold wash with a crayon outline, lit, and a glint that comes and
/// goes with the drawing.
pub fn key(
    wash: &mut Brush,
    wax: &mut Brush,
    light: &mut Painter,
    at: [f32; 2],
    size: f32,
    angle: f32,
    boil: u32,
) {
    let (sn, cs) = angle.sin_cos();
    // along the key (down when it hangs straight) and across it
    let along = |d: f32, x: f32| [at[0] - sn * d + cs * x, at[1] + cs * d + sn * x];
    let gold = [0.96, 0.74, 0.18, 1.0];
    let lw = (0.9 * wax.k.recip()).max(size * 0.03);
    // the bow: a ring of gold with the sky through it
    let bow = along(size * 0.2, 0.0);
    let br = size * 0.2;
    wash.disc(bow, br, gold);
    wash.disc(bow, br * 0.45, [0.98, 0.95, 0.86, 1.0]);
    // the shank and the bit's teeth
    let tip = along(size, 0.0);
    wash.line(along(size * 0.38, 0.0), tip, size * 0.06, gold);
    for (d, w) in [(0.80f32, 0.17f32), (0.92, 0.12)] {
        wash.line(
            along(size * d, 0.0),
            along(size * d, size * w),
            size * 0.045,
            gold,
        );
    }
    let ink = [0.38, 0.22, 0.06];
    let mut rim = [[0.0f32; 2]; 11];
    for (i, q) in rim.iter_mut().enumerate() {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        *q = [bow[0] + br * a.cos(), bow[1] + br * a.sin()];
    }
    wax.crayon(&rim, lw, ink, 0.85, 1500, boil);
    wax.crayon(
        &[
            along(size * 0.4, size * 0.06),
            tip,
            along(size, size * 0.17),
        ],
        lw,
        ink,
        0.8,
        1520,
        boil,
    );
    // lit from beneath, as the cels glowed, and a glint
    light.glow(bow, tip, size * 0.1, size * 0.5, [1.0, 0.82, 0.35, 0.45]);
    let g = hash(boil / 3, 1531);
    if g > 0.35 {
        let c = along(size * 0.55, -size * 0.12);
        let r = size * (0.12 + 0.1 * g);
        for (dx, dy) in [(1.0f32, 0.0f32), (0.0, 1.0)] {
            wax.crayon(
                &[
                    [c[0] - dx * r, c[1] - dy * r],
                    [c[0] + dx * r, c[1] + dy * r],
                ],
                lw * 0.8,
                [1.0, 0.98, 0.85],
                0.95,
                1540 + (dx as u32),
                boil,
            );
        }
    }
}
