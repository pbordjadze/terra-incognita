//! The cels: what moves, inked and painted on clear celluloid as a 1930s studio's cels were, a black
//! outline round every shape and flat paint inside (`Ink`), and the diver drawn in the rubber-hose manner
//! of the American cartoons the Mexico City studios learned from (limbs as bent tubes, a round head).
//! The camera photographs them over the painted background (`print.wgsl`).

use crate::sea::Rng;
use toy_kit::paint::Painter;

/// Where the world sits on the screen: metres from the cliff's foot (x right) and from the mean sea
/// level (y up), to pixels.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// pixels a metre
    pub k: f64,
    /// the cliff's foot and the mean level, in pixels
    pub x0: f64,
    pub y0: f64,
    pub size: [f64; 2],
    pub ppp: f64,
}

impl Layout {
    pub fn new(size: [u32; 2], ppp: f64) -> Layout {
        let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
        let k = (h * 0.0165).min(w / 25.0);
        Layout {
            k,
            x0: w * 0.5 - 5.6 * k,
            y0: h * 0.76,
            size: [w, h],
            ppp,
        }
    }
    pub fn px(&self, p: [f64; 2]) -> [f32; 2] {
        let y = if p[1] < 0.0 { p[1] * DEEP } else { p[1] };
        [
            (self.x0 + p[0] * self.k) as f32,
            (self.y0 - y * self.k) as f32,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        let y = (self.y0 - px[1]) / self.k;
        [
            (px[0] - self.x0) / self.k,
            if y < 0.0 { y / DEEP } else { y },
        ]
    }
    /// The world's x at the screen's right edge.
    pub fn right(&self) -> f64 {
        (self.size[0] - self.x0) / self.k
    }
    pub fn left(&self) -> f64 {
        -self.x0 / self.k
    }
}

/// The cutaway's stretch below the mean level: the gulch drawn twice as deep as it is, so its few metres
/// read against a 35 m cliff (a cartoon's licence, like the diver's size).
pub const DEEP: f64 = 2.0;

pub type Rgb = [f32; 3];

pub const INK: Rgb = [0.06, 0.05, 0.05];
pub const SKIN: Rgb = [0.98, 0.62, 0.42];
pub const TRUNKS: Rgb = [0.86, 0.22, 0.14];
pub const HAIR: Rgb = [0.08, 0.06, 0.05];
pub const WHITE: Rgb = [0.97, 0.96, 0.92];

/// Inks and paints cels in world metres: every shape gets its black outline first, then its paint.
pub struct Ink<'a> {
    pub p: &'a mut Painter,
    pub l: Layout,
    /// the outline's width (px)
    pub line: f32,
    /// a drawing's own wobble (each drawing traced anew by hand)
    pub rng: Rng,
    /// a figure drawn whole about this point, so the cutaway's stretch moves it without stretching it
    pub rigid: Option<[f64; 2]>,
}

impl<'a> Ink<'a> {
    pub fn new(p: &'a mut Painter, l: Layout, seed: u64) -> Ink<'a> {
        let line = (1.7 * l.ppp as f32).max(1.2);
        Ink {
            p,
            l,
            line,
            rng: Rng::new(seed),
            rigid: None,
        }
    }
    /// A point (m) on the screen (px).
    pub fn pt(&self, p: [f64; 2]) -> [f32; 2] {
        match self.rigid {
            Some(a) => {
                let b = self.l.px(a);
                [
                    b[0] + ((p[0] - a[0]) * self.l.k) as f32,
                    b[1] - ((p[1] - a[1]) * self.l.k) as f32,
                ]
            }
            None => self.l.px(p),
        }
    }
    fn r(&self, m: f64) -> f32 {
        (m * self.l.k) as f32
    }
    /// A painted limb or body part: a stroke `r` metres thick each side, inked round.
    pub fn limb(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: Rgb) {
        let (pa, pb, rr) = (self.pt(a), self.pt(b), self.r(r));
        self.p
            .line(pa, pb, rr + self.line, 0.8, [INK[0], INK[1], INK[2], 1.0]);
        self.p.line(pa, pb, rr, 0.8, [c[0], c[1], c[2], 1.0]);
    }
    /// The paint of a limb without its outline (for a second colour over an inked part).
    pub fn paint(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: Rgb) {
        let (pa, pb, rr) = (self.pt(a), self.pt(b), self.r(r));
        self.p.line(pa, pb, rr, 0.8, [c[0], c[1], c[2], 1.0]);
    }
    pub fn blob(&mut self, c: [f64; 2], r: f64, col: Rgb) {
        self.limb(c, c, r, col);
    }
    /// A bare ink line, `w` px wide.
    pub fn stroke(&mut self, a: [f64; 2], b: [f64; 2], w: f32) {
        let (pa, pb) = (self.pt(a), self.pt(b));
        self.p
            .line(pa, pb, w * 0.5, 0.7, [INK[0], INK[1], INK[2], 1.0]);
    }
    /// Paint at some opacity (a water wash, spray), no outline.
    pub fn wash(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: Rgb, alpha: f32) {
        let (pa, pb, rr) = (self.pt(a), self.pt(b), self.r(r));
        self.p.line(pa, pb, rr, 1.0, [c[0], c[1], c[2], alpha]);
    }
    /// Light painted onto the cel (a torch's flame): added.
    pub fn light(&mut self, c: [f64; 2], r: f64, col: Rgb, strength: f32) {
        let pc = self.pt(c);
        let rr = self.r(r);
        self.p
            .glow(pc, pc, rr * 0.3, rr, [col[0], col[1], col[2], strength]);
    }
    /// A hand-traced wobble of `m` metres, new each drawing.
    pub fn wob(&mut self, m: f64) -> f64 {
        (self.rng.unit() - 0.5) * 2.0 * m
    }
}

/// How the diver holds himself, in the drawing's terms.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// where his hips are (m)
    pub at: [f64; 2],
    /// the body's turn from upright (radians, positive: head towards the sea, clockwise on screen)
    pub turn: f64,
    /// the arms' angle from the body's line, at the shoulder (0 down by the sides, π/2 spread wide as a
    /// swan's, π straight up past the head)
    pub arms: f64,
    /// arms windmilling (0..1) and its phase
    pub flail: f64,
    pub phase: f64,
    /// a step's swing (walking) and a knee's bend
    pub step: f64,
    pub bend: f64,
    /// carrying torches
    pub torches: bool,
    /// the back's arch (swan)
    pub arch: f64,
}

/// The figure's size against the cliff: a cartoon's exaggeration (a man at true size is a speck on a
/// 35 m cliff on a phone).
pub const FIG: f64 = 4.4;

fn rot(v: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [v[0] * c + v[1] * s, -v[0] * s + v[1] * c]
}
fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

/// Draws the diver, rubber-hose: torso, head, two arms and two legs bent at the joints.
pub fn diver(ink: &mut Ink, p: &Pose, tint: f32) {
    let f = FIG;
    let up = rot([0.0, 1.0], p.turn);
    let side = rot([1.0, 0.0], p.turn);
    let mix = |c: Rgb| -> Rgb {
        // under the water every colour goes to the water's
        let w = [0.10, 0.32, 0.40];
        [
            c[0] + (w[0] - c[0]) * tint,
            c[1] + (w[1] - c[1]) * tint,
            c[2] + (w[2] - c[2]) * tint,
        ]
    };
    let hips = p.at;
    ink.rigid = Some(hips);
    // the swan's arch bows the torso: the chest pushed forward of the line
    let mid = add(add(hips, up, 0.26 * f), side, 0.06 * f * p.arch);
    let neck = add(add(hips, up, 0.52 * f), side, 0.02 * f * p.arch);
    let head = add(neck, up, 0.17 * f);
    let w = ink.wob(0.008 * f);
    // legs: thigh and shin, together when in the air, stepping when walking
    for s in [-1.0, 1.0] {
        let swing = p.step * s;
        // a bend takes the knees forward and the feet back under him
        let thigh = rot(up, std::f64::consts::PI + swing * 0.5 - 0.6 * p.bend);
        let knee = add(hips, thigh, 0.27 * f);
        let shin = rot(thigh, 1.2 * p.bend + swing * 0.2);
        let foot = add(knee, shin, 0.27 * f);
        ink.limb(hips, knee, 0.055 * f, mix(SKIN));
        ink.limb(knee, foot, 0.048 * f, mix(SKIN));
        let toe = add(foot, rot(side, -p.bend * 0.3), 0.07 * f);
        ink.limb(foot, toe, 0.03 * f, mix(SKIN));
    }
    // the torso, the trunks over the hips
    ink.limb(hips, mid, 0.10 * f, mix(SKIN));
    ink.limb(mid, neck, 0.105 * f, mix(SKIN));
    ink.limb(hips, add(hips, up, 0.05 * f), 0.11 * f, mix(TRUNKS));
    // arms: the far one first; spread at `arms`, windmilling when flailing
    for (k, s) in [1.0f64, -1.0].iter().enumerate() {
        let wind = p.flail * (p.phase * 13.0 + k as f64 * 2.6).sin() * 1.6;
        let a = p.arms * s + wind;
        let upper = rot(rot(up, std::f64::consts::PI), -a);
        let elbow = add(neck, upper, 0.24 * f + w);
        let fore = rot(upper, -0.25 * s * (1.0 - p.arms / std::f64::consts::PI));
        let hand = add(elbow, fore, 0.23 * f);
        ink.limb(neck, elbow, 0.045 * f, mix(SKIN));
        ink.limb(elbow, hand, 0.04 * f, mix(SKIN));
        ink.blob(hand, 0.05 * f, mix(SKIN));
        if p.torches {
            let tip = add(hand, fore, 0.16 * f);
            ink.limb(hand, tip, 0.02 * f, mix([0.35, 0.22, 0.12]));
            if tint < 0.5 {
                let flick = 0.8 + 0.2 * ink.rng.unit();
                ink.light(tip, 0.22 * f * flick, [1.0, 0.62, 0.22], 0.6);
                ink.blob(tip, 0.06 * f * flick, [1.0, 0.86, 0.45]);
            }
        }
    }
    // the head: a round one, black hair, a nose to show which way he faces
    ink.blob(head, 0.12 * f, mix(SKIN));
    let crown = add(head, up, 0.05 * f);
    ink.paint(crown, add(crown, side, -0.03 * f), 0.085 * f, mix(HAIR));
    let nose = add(head, side, 0.12 * f);
    ink.limb(nose, nose, 0.025 * f, mix(SKIN));
    let eye = add(add(head, side, 0.06 * f), up, 0.02 * f);
    ink.limb(eye, eye, 0.012 * f, INK);
    ink.rigid = None;
}

/// Little stars and birds round a bumped head (the cartoon's own sign for it).
pub fn stars(ink: &mut Ink, c: [f64; 2], t: f64) {
    ink.rigid = Some(c);
    for i in 0..4 {
        let a = t * 5.0 + i as f64 * std::f64::consts::FRAC_PI_2;
        let p = [c[0] + 0.55 * a.cos(), c[1] + 0.2 * a.sin() + 0.25];
        for j in 0..3 {
            let b = j as f64 * 2.094 + a * 0.3;
            let q = [p[0] + 0.12 * b.cos(), p[1] + 0.12 * b.sin()];
            ink.limb(p, q, 0.03, [1.0, 0.9, 0.4]);
        }
    }
    ink.rigid = None;
}
