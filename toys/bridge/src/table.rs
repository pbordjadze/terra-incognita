//! The harmonograph, as Tisley and Spiller made it in London from 1874 and Newton & Co. sold it in 1909
//! (Harmonic Vibrations and Vibration Figures, SOURCES.md): two pendulums, one carrying a small brass table
//! with a card clipped to it, the other a long rod with a glass pen at its end resting on the card. Each
//! swings in one direction only, at right angles, so the pen draws the two motions compounded. Here the
//! table's pendulum is the bridge (the card moves as the deck sways) and the pen's is the crowd (it moves
//! as the walkers' sideways push on the span): walkers out of step leave a scribble in the middle; in step,
//! they push with the deck's motion and the pen draws the unison figure, a ring, widening as the sway
//! grows and spiralling in when it dies. When a figure is done the card is changed, and each new card
//! takes another ink (the book: "the inks should be also of different colours").

use crate::crowd::{B, OMEGA0};
use toy_kit::paint::Painter;

/// The deck's sway (m at the mode's peak) that reaches the figure's edge, and the crowd's push that
/// does: the push that holds that sway steady against the bare deck's damping, so a crowd and deck in
/// balance draw a circle.
pub const X_FULL: f64 = 0.065;
pub const F_FULL: f64 = B * OMEGA0 * X_FULL;

/// The inks, one a card in turn: aniline violet, blue-black, crimson, green.
pub const INKS: [[f32; 3]; 4] = [
    [0.33, 0.13, 0.52],
    [0.09, 0.16, 0.42],
    [0.62, 0.08, 0.14],
    [0.07, 0.33, 0.22],
];

/// Ink drawn before the card is full (px a point of figure radius).
const FULL_INK: f64 = 260.0;
/// The most points kept for the next drawing (the model's steps in 30 s).
const MAX_POINTS: usize = 7200;
/// Seconds the card takes to go out, and the new one to come in.
const SWAP: f64 = 0.75;

/// Where the instrument lies on the screen, px.
#[derive(Clone, Copy, Debug, Default)]
pub struct Layout {
    /// the sheet with the bridge on it
    pub sheet: [f64; 4],
    /// the card's centre at rest, its half size
    pub card: [f64; 2],
    pub half: [f64; 2],
    /// the figure's radius
    pub r: f64,
    /// the pen rod's pivot
    pub pivot: [f64; 2],
}

impl Layout {
    pub fn new(w: f64, h: f64, ppp: f64) -> Layout {
        let top = (h * 0.065).max(40.0 * ppp);
        let tall = (h * 0.4).min(w * 1.02);
        let sheet = [w * 0.035, top, w * 0.965, top + tall];
        let below = h - sheet[3];
        let half = [(w * 0.31).min(below * 0.42), (below * 0.36).min(w * 0.38)];
        let card = [w * 0.5, sheet[3] + below * 0.5];
        let r = half[0].min(half[1]) * 0.8;
        Layout {
            sheet,
            card,
            half,
            r,
            pivot: [w * 1.25, card[1] + half[1] * 0.15],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Swap {
    None,
    Out(f64),
    In(f64),
}

pub struct Table {
    pub lay: Layout,
    pub ppp: f64,
    /// the table's offset now (px) and the pen's
    pub dx: f64,
    pub dy: f64,
    /// the ink in use
    pub ink: usize,
    /// points to draw (ink coordinates, px) and the last one drawn
    points: Vec<[f64; 2]>,
    last: Option<[f64; 2]>,
    swap: Swap,
    /// the ink layer is to be cleared before the next drawing
    pub clear: bool,
    inked: f64,
    biggest: f64,
    quiet: f64,
    recent: f64,
    /// how fast the pen moves over the card (px/s), for the scratch
    pub speed: f64,
}

impl Table {
    pub fn new(lay: Layout, ppp: f64) -> Table {
        Table {
            lay,
            ppp,
            dx: 0.0,
            dy: 0.0,
            ink: 0,
            points: Vec::with_capacity(MAX_POINTS),
            last: None,
            swap: Swap::None,
            clear: true,
            inked: 0.0,
            biggest: 0.0,
            quiet: 0.0,
            recent: 0.0,
            speed: 0.0,
        }
    }

    /// The pen is on the card.
    pub fn down(&self) -> bool {
        self.swap == Swap::None
    }

    /// The two pendulums now: the deck's sway `x` (m) and the crowd's push `f` (N).
    pub fn feed(&mut self, x: f64, f: f64) {
        let r = self.lay.r;
        self.dx = (x / X_FULL * r).clamp(-r * 1.6, r * 1.6);
        self.dy = (-f / F_FULL * r).clamp(-r * 1.6, r * 1.6);
        if !self.down() {
            self.last = None;
            return;
        }
        let q = [self.lay.card[0] - self.dx, self.lay.card[1] + self.dy];
        // (unpainted a long while, as when nothing is drawn: the line breaks rather than jumps)
        if self.points.len() >= MAX_POINTS {
            self.points.clear();
            self.last = None;
        }
        self.points.push(q);
    }

    /// The card's sideways shift while it is changed (px).
    pub fn shift(&self, w: f64) -> f64 {
        let ease = |t: f64| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        match self.swap {
            Swap::None => 0.0,
            Swap::Out(t) => -ease(t / SWAP) * w * 1.3,
            Swap::In(t) => (1.0 - ease(t / SWAP)) * w * 1.3,
        }
    }

    /// A fresh card now (a finger, or the figure done).
    pub fn change(&mut self) {
        if self.swap == Swap::None {
            self.swap = Swap::Out(0.0);
        }
    }

    /// Time passes: the card is changed when its figure is done or it is full of ink.
    pub fn update(&mut self, dt: f64) {
        match self.swap {
            Swap::Out(t) if t + dt >= SWAP => {
                self.swap = Swap::In(0.0);
                self.clear = true;
                self.ink = (self.ink + 1) % INKS.len();
                self.inked = 0.0;
                self.biggest = 0.0;
                self.quiet = 0.0;
            }
            Swap::Out(t) => self.swap = Swap::Out(t + dt),
            Swap::In(t) if t + dt >= SWAP => self.swap = Swap::None,
            Swap::In(t) => self.swap = Swap::In(t + dt),
            Swap::None => {
                let size = self.dx.abs().max(self.dy.abs()) / self.lay.r;
                self.recent = (self.recent - dt * 0.6).max(size);
                self.biggest = self.biggest.max(self.recent);
                if self.biggest > 0.45 && self.recent < 0.12 {
                    self.quiet += dt;
                } else {
                    self.quiet = 0.0;
                }
                if self.quiet > 4.0 || self.inked > FULL_INK * self.lay.r {
                    self.change();
                }
            }
        }
    }

    /// Paints the new stretch of the figure into the ink layer's painter; `dt` is the time it took.
    pub fn paint(&mut self, p: &mut Painter, dt: f64) {
        let n = self.points.len();
        let mut run = 0.0;
        let c = INKS[self.ink];
        for i in 0..n {
            let q = self.points[i];
            if let Some(l) = self.last {
                let d = ((q[0] - l[0]).powi(2) + (q[1] - l[1]).powi(2)).sqrt();
                run += d;
                // a glass pen lays more ink where it goes slowly
                let v = d / (dt / n as f64).max(1e-4) / (self.lay.r * 6.0);
                let wide = 1.0 - v.clamp(0.0, 1.0);
                let r = (self.ppp * (0.5 + 0.45 * wide)) as f32;
                let a = (0.82 + 0.18 * wide) as f32;
                p.line(
                    [l[0] as f32, l[1] as f32],
                    [q[0] as f32, q[1] as f32],
                    r,
                    (0.55 * self.ppp) as f32,
                    [c[0], c[1], c[2], a],
                );
            }
            self.last = Some(q);
        }
        self.inked += run;
        self.speed = if dt > 0.0 { run / dt } else { 0.0 };
        self.points.clear();
    }

    /// Forgets the figure's stroke (the next point starts afresh), as after a resize.
    pub fn lift(&mut self) {
        self.last = None;
        self.points.clear();
    }
}
