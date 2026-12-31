//! A dip pen on a sheet of white paper, as a drawtoon was inked: the scene first pencilled and rubbed out
//! to guidelines only the artist could see, then inked under the camera a section at a time, the camera
//! shooting between, so on the screen the drawing seems to draw itself (SOURCES.md).
//!
//! Every mark is a `Stroke` in the world (metres), and the pen lays it piece by piece into the paper's
//! layer, which keeps what is inked: ink can't be taken back, so a mark once down stays down until the sheet
//! is changed. A stroke's wobble and pressure come from its own seed, so the same stroke inked again (a new
//! sheet, a new screen) is the same mark. A nib's line swells as it presses and thins at the lift; where it
//! stops, the ink pools a little.

use std::collections::VecDeque;
use toy_kit::paint::{pm, Painter};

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

/// The world (metres) on the screen (pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// pixels a metre, and where the world's origin falls
    pub s: f64,
    pub origin: [f64; 2],
    /// pixels a point
    pub ppp: f64,
    pub size: [f64; 2],
}

impl Sheet {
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
    /// The top and bottom of the screen in the world (m).
    pub fn top(&self) -> f64 {
        self.world([0.0, 0.0])[1]
    }
    pub fn bottom(&self) -> f64 {
        self.world([0.0, self.size[1]])[1]
    }
    pub fn left(&self) -> f64 {
        self.world([0.0, 0.0])[0]
    }
    pub fn right(&self) -> f64 {
        self.world([self.size[0], 0.0])[0]
    }
}

/// The inks: India ink; a red drawing ink for your own bird and the straws it brings, the one thing on the
/// sheet to follow; India ink let down with water for everyone else's birds, so they stay quiet; and the
/// pencil (the red and the wash are the toy's invention, SOURCES.md).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ink {
    Black,
    Red,
    /// the red let dry on the thatch: your straws, a darker red than your bird
    Rust,
    Wash,
    /// the faint pencil of the guidelines, under where the ink will go
    Pencil,
}

impl Ink {
    pub fn rgb(self) -> [f32; 3] {
        match self {
            Ink::Black => [0.035, 0.03, 0.03],
            Ink::Red => [0.74, 0.12, 0.06],
            Ink::Rust => [0.5, 0.11, 0.07],
            Ink::Wash => [0.36, 0.33, 0.31],
            Ink::Pencil => [0.42, 0.42, 0.46],
        }
    }
}

/// One mark: a line through world points, its weight (1: a firm outline) and how dark (0..1).
#[derive(Clone, Debug)]
pub struct Stroke {
    pub pts: Vec<[f64; 2]>,
    pub weight: f64,
    pub dark: f64,
    pub ink: Ink,
    pub seed: u64,
    /// a small drawing's line (a bird's): the nib's pieces short, so a little curve stays a curve
    pub fine: bool,
}

impl Stroke {
    pub fn new(pts: Vec<[f64; 2]>, weight: f64, dark: f64, seed: u64) -> Stroke {
        Stroke {
            pts,
            weight,
            dark,
            ink: Ink::Black,
            seed,
            fine: false,
        }
    }
    fn length(&self, sheet: &Sheet) -> f64 {
        self.pts
            .windows(2)
            .map(|w| {
                let (a, b) = (sheet.px(w[0]), sheet.px(w[1]));
                ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
            })
            .sum()
    }
}

/// Inks the part `u0..u1` (0..1 along it) of a stroke into the painter: the line broken into short pieces
/// that wander a little off true, as a hand's do, the nib's pressure swelling and easing along it.
pub fn ink(painter: &mut Painter, sheet: &Sheet, s: &Stroke, u0: f64, u1: f64) {
    let len = s.length(sheet);
    if !(len.is_finite()) || len < 0.2 || u1 <= u0 {
        return;
    }
    let step = if s.fine { 1.5 } else { 5.0 } * sheet.ppp;
    let n = (len / step).ceil().clamp(1.0, 200.0) as usize;
    let mut r = Rng::new(s.seed);
    let wander = if s.fine { 0.1 } else { 0.22 };
    let bow = r.signed() * 0.35 * sheet.ppp * (len / (40.0 * sheet.ppp)).min(3.0);
    let press0 = 0.75 + 0.25 * r.unit();
    let rgb = s.ink.rgb();
    let width = (0.42 * sheet.ppp * s.weight).max(0.45);
    // the polyline's own lengths, to walk it evenly
    let pts: Vec<[f64; 2]> = s.pts.iter().map(|&p| sheet.px(p)).collect();
    let mut acc = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        let d = ((pts[i][0] - pts[i - 1][0]).powi(2) + (pts[i][1] - pts[i - 1][1]).powi(2)).sqrt();
        acc[i] = acc[i - 1] + d;
    }
    let at = |u: f64| -> ([f64; 2], [f64; 2]) {
        let d = u * len;
        let mut i = 1;
        while i < pts.len() - 1 && acc[i] < d {
            i += 1;
        }
        let seg = (acc[i] - acc[i - 1]).max(1e-6);
        let f = ((d - acc[i - 1]) / seg).clamp(0.0, 1.0);
        let a = pts[i - 1];
        let b = pts[i];
        let dir = [(b[0] - a[0]) / seg, (b[1] - a[1]) / seg];
        ([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f], dir)
    };
    let wob: Vec<f64> = (0..=n).map(|_| r.signed() * wander * sheet.ppp).collect();
    let k0 = (u0 * n as f64).floor() as usize;
    let k1 = ((u1 * n as f64).ceil() as usize).min(n);
    for k in k0..k1 {
        let (ua, ub) = (k as f64 / n as f64, (k + 1) as f64 / n as f64);
        let place = |u: f64, j: usize| {
            let (p, d) = at(u);
            let off = bow * (std::f64::consts::PI * u).sin() + wob[j];
            [p[0] - d[1] * off, p[1] + d[0] * off]
        };
        let a = place(ua, k);
        let b = place(ub, k + 1);
        let um = (ua + ub) * 0.5;
        // the nib: pressed in from the touch-down, easing off to the lift
        let press = press0 * (0.55 + 0.45 * (std::f64::consts::PI * um).sin().powf(0.6));
        let rad = (width * press).max(0.4) as f32;
        let alpha = (s.dark * (0.82 + 0.18 * press)).clamp(0.0, 1.0) as f32;
        painter.line(
            [a[0] as f32, a[1] as f32],
            [b[0] as f32, b[1] as f32],
            rad,
            (0.5 * sheet.ppp.sqrt()) as f32,
            pm([rgb[0], rgb[1], rgb[2], alpha]),
        );
    }
    // the ink pools a little where the nib lifted
    if u1 >= 1.0 && s.weight > 0.9 {
        let (p, _) = at(1.0);
        painter.disc(
            [p[0] as f32, p[1] as f32],
            (width * 0.9) as f32,
            (0.5 * sheet.ppp.sqrt()) as f32,
            [rgb[0], rgb[1], rgb[2], (s.dark * 0.6) as f32],
        );
    }
}

/// A stroke being inked: from when, for how long, how far it has got.
struct Job {
    stroke: Stroke,
    dur: f64,
    u: f64,
}

/// The pen: what waits to be inked, in order, and how fast it goes.
#[derive(Default)]
pub struct Pen {
    queue: VecDeque<Job>,
    /// the pen's speed: seconds a stroke, at its slowest
    pub pace: f64,
    /// where the nib is now (world m), while it's inking
    pub nib: Option<[f64; 2]>,
}

/// The most strokes waiting; past this the oldest are inked at once.
const MAX_QUEUE: usize = 12_000;

impl Pen {
    pub fn new() -> Pen {
        Pen {
            queue: VecDeque::new(),
            pace: 0.16,
            nib: None,
        }
    }
    pub fn add(&mut self, stroke: Stroke) {
        if stroke.pts.len() < 2 {
            return;
        }
        self.queue.push_back(Job {
            stroke,
            dur: 0.0,
            u: 0.0,
        });
    }
    pub fn waiting(&self) -> usize {
        self.queue.len()
    }
    pub fn clear(&mut self) {
        self.queue.clear();
        self.nib = None;
    }

    /// Inks at once every stroke waiting but the last `keep`.
    pub fn flush(&mut self, painter: &mut Painter, sheet: &Sheet, keep: usize) {
        while self.queue.len() > keep {
            if let Some(j) = self.queue.pop_front() {
                ink(painter, sheet, &j.stroke, j.u, 1.0);
            }
        }
    }

    /// Inks `dt` seconds' worth into the painter: one stroke after another, the faster the more wait.
    pub fn run(&mut self, painter: &mut Painter, sheet: &Sheet, dt: f64, instant: bool) {
        while self.queue.len() > MAX_QUEUE {
            if let Some(j) = self.queue.pop_front() {
                ink(painter, sheet, &j.stroke, j.u, 1.0);
            }
        }
        let mut left = if instant { f64::INFINITY } else { dt };
        self.nib = None;
        let n = self.queue.len();
        while left > 0.0 {
            let Some(j) = self.queue.front_mut() else {
                break;
            };
            if j.dur <= 0.0 {
                // a long wait (a whole sheet) goes in a few seconds; a straw or two at a hand's pace
                let hurry = (n as f64 / 4.0).max(1.0);
                j.dur = (self.pace / hurry).max(0.0008);
            }
            let need = (1.0 - j.u) * j.dur;
            if need <= left {
                ink(painter, sheet, &j.stroke, j.u, 1.0);
                left -= need;
                self.queue.pop_front();
            } else {
                let u1 = j.u + left / j.dur;
                ink(painter, sheet, &j.stroke, j.u, u1);
                j.u = u1;
                let i =
                    ((u1 * (j.stroke.pts.len() - 1) as f64) as usize).min(j.stroke.pts.len() - 1);
                self.nib = Some(j.stroke.pts[i]);
                left = 0.0;
            }
        }
    }
}
