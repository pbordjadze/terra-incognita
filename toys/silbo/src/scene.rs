//! The cels: everything that moves, painted flat on celluloid with an ink line round it, laid over the
//! background on the stand. Each thing is inked first (its outline, a little larger) and painted after, so
//! a figure's parts run together into one shape with one line round it, as an inker and painter's cel does.

use crate::letters::{self, Pen};
use crate::words::SILENT;
use toy_kit::paint::{pm, Painter};

pub const INK: [f32; 3] = [0.17, 0.11, 0.09];

/// A cel's painting: shapes in a part's own units, inked then painted.
pub struct Cel<'a> {
    pub p: &'a mut Painter,
    /// the ink line's width (px)
    pub ink: f32,
    shapes: Vec<(Sh, [f32; 3], f32)>,
}

#[derive(Clone, Copy)]
enum Sh {
    Line([f32; 2], [f32; 2], f32),
    Disc([f32; 2], f32),
}

impl<'a> Cel<'a> {
    pub fn new(p: &'a mut Painter, ink: f32) -> Cel<'a> {
        Cel {
            p,
            ink,
            shapes: Vec::with_capacity(32),
        }
    }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 3]) {
        self.shapes.push((Sh::Line(a, b, r), c, 1.0));
    }
    pub fn disc(&mut self, c0: [f32; 2], r: f32, c: [f32; 3]) {
        self.shapes.push((Sh::Disc(c0, r), c, 1.0));
    }
    /// Inks and paints what was laid since the last, at `alpha`.
    pub fn done(&mut self, alpha: f32) {
        let ink = pm([INK[0], INK[1], INK[2], alpha]);
        for (s, _, _) in &self.shapes {
            match *s {
                Sh::Line(a, b, r) => self.p.line(a, b, r + self.ink, 0.8, ink),
                Sh::Disc(c, r) => self.p.disc(c, r + self.ink, 0.8, ink),
            }
        }
        for (s, c, a) in &self.shapes {
            let col = pm([c[0], c[1], c[2], alpha * a]);
            match *s {
                Sh::Line(p0, p1, r) => self.p.line(p0, p1, r, 0.7, col),
                Sh::Disc(c0, r) => self.p.disc(c0, r, 0.7, col),
            }
        }
        self.shapes.clear();
    }
}

/// How a figure stands: its arm to its mouth (0..1), waving, shrugging, walking (a step's phase, or none).
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose {
    pub whistle: f32,
    pub wave: f32,
    pub shrug: f32,
    pub walk: Option<f32>,
    pub t: f32,
}

/// A whistler's clothes: the shirt, the sash, the trousers, and whether we see the face.
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub shirt: [f32; 3],
    pub sash: [f32; 3],
    pub legs: [f32; 3],
    pub face: bool,
}

fn mix2(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// A figure's frame: where its feet are, how tall, which way it faces; its own units have y up from the feet.
#[derive(Clone, Copy)]
struct Body {
    feet: [f32; 2],
    tall: f32,
    facing: f32,
}

impl Body {
    fn at(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.feet[0] + self.facing * q[0] * self.tall,
            self.feet[1] - q[1] * self.tall,
        ]
    }
    /// A limb from `a` to `b`, `r` thick (all in the figure's units).
    fn limb(&self, cel: &mut Cel, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 3]) {
        cel.line(self.at(a), self.at(b), r * self.tall, c);
    }
    fn blob(&self, cel: &mut Cel, a: [f32; 2], r: f32, c: [f32; 3]) {
        cel.disc(self.at(a), r * self.tall, c);
    }
}

const SKIN: [f32; 3] = [0.8, 0.58, 0.44];
const HAIR: [f32; 3] = [0.22, 0.16, 0.13];
const STRAW: [f32; 3] = [0.86, 0.75, 0.46];

/// A whistler standing at `feet` (px), `tall` px high, facing right (1) or left (-1).
pub fn figure(
    cel: &mut Cel,
    feet: [f32; 2],
    tall: f32,
    facing: f32,
    pose: Pose,
    d: Dress,
    alpha: f32,
) {
    let b = Body { feet, tall, facing };
    let tau = std::f32::consts::TAU;
    let step = pose.walk.map(|w| (w * tau).sin() * 0.06).unwrap_or(0.0);
    let bob = pose
        .walk
        .map(|w| (w * tau * 2.0).cos().abs() * 0.01)
        .unwrap_or(0.0);
    let lean = 0.03 * pose.whistle;
    let hip = [0.0, 0.47 + bob];
    let neck = [0.02 + lean, 0.79 + bob];
    // the pole, held off to the side (dropped while waving)
    if pose.wave < 0.5 {
        b.limb(cel, [-0.17, 0.0], [-0.09, 1.12], 0.012, [0.45, 0.32, 0.2]);
    }
    // legs, then the body over them
    b.limb(cel, hip, [-0.06 + step, 0.0], 0.045, d.legs);
    b.limb(cel, hip, [0.07 - step, 0.0], 0.045, d.legs);
    b.limb(
        cel,
        [hip[0], hip[1] + 0.03],
        [neck[0], neck[1] - 0.05],
        0.09,
        d.shirt,
    );
    b.limb(
        cel,
        [-0.06, hip[1] + 0.04],
        [0.07, hip[1] + 0.045],
        0.04,
        d.sash,
    );
    far_arm(cel, b, pose, d, neck, bob);
    // the head and the hat
    let head = [
        neck[0] + 0.02 + lean * 0.5,
        neck[1] + 0.08 - pose.shrug * 0.02,
    ];
    b.limb(
        cel,
        [neck[0], neck[1] - 0.02],
        [head[0], head[1] - 0.04],
        0.03,
        SKIN,
    );
    b.blob(cel, head, 0.064, if d.face { SKIN } else { HAIR });
    if d.face {
        b.blob(cel, [head[0] + 0.05, head[1] - 0.005], 0.012, HAIR);
    }
    b.limb(
        cel,
        [head[0] - 0.13, head[1] + 0.045],
        [head[0] + 0.14, head[1] + 0.055],
        0.018,
        STRAW,
    );
    b.blob(cel, [head[0] + 0.005, head[1] + 0.085], 0.05, STRAW);
    // the near arm: up to the mouth to whistle, two fingers in it
    let w = pose.whistle.clamp(0.0, 1.0);
    let elbow = mix2([0.07, 0.6], [0.17, 0.72], w);
    let rest = if pose.shrug > 0.0 {
        mix2([0.08, 0.47], [0.2, 0.64], pose.shrug)
    } else {
        [0.08, 0.47]
    };
    let hand = mix2(rest, [head[0] + 0.07, head[1] - 0.035], w);
    let (elbow, hand) = (
        [elbow[0], elbow[1] + bob],
        [hand[0], hand[1] + bob * (1.0 - w)],
    );
    b.limb(cel, [neck[0] + 0.04, neck[1] - 0.03], elbow, 0.032, d.shirt);
    b.limb(cel, elbow, hand, 0.03, d.shirt);
    b.blob(cel, hand, 0.026, SKIN);
    cel.done(alpha);
}

/// The far arm: holds the pole, waves, or shrugs.
fn far_arm(cel: &mut Cel, b: Body, pose: Pose, d: Dress, neck: [f32; 2], bob: f32) {
    let wave = (pose.t * 7.0).sin() * 0.05 * pose.wave;
    let hand = if pose.shrug > 0.0 {
        mix2([-0.12, 0.6], [-0.2, 0.64], pose.shrug)
    } else {
        mix2([-0.12, 0.6], [-0.16 + wave, 1.08], pose.wave)
    };
    let elbow = mix2([-0.1, 0.64], [-0.16, 0.86], pose.wave.max(pose.shrug * 0.3));
    let (elbow, hand) = ([elbow[0], elbow[1] + bob], [hand[0], hand[1] + bob]);
    b.limb(cel, [neck[0] - 0.05, neck[1] - 0.03], elbow, 0.032, d.shirt);
    b.limb(cel, elbow, hand, 0.03, d.shirt);
    b.blob(cel, hand, 0.025, SKIN);
}

/// A goat, `long` px from tail to nose, standing at `feet`, grazing (0..1 head down), its coat's colours.
pub fn goat(
    cel: &mut Cel,
    feet: [f32; 2],
    long: f32,
    facing: f32,
    graze: f32,
    step: f32,
    coat: [[f32; 3]; 2],
) {
    let at = |x: f32, y: f32| [feet[0] + facing * x * long, feet[1] - y * long];
    let s = (step * std::f32::consts::TAU).sin() * 0.05;
    let horn = [0.74, 0.68, 0.56];
    for (x, k) in [(-0.22, 1.0), (-0.14, -1.0), (0.16, -1.0), (0.24, 1.0)] {
        cel.line(at(x, 0.4), at(x + s * k, 0.0), long * 0.032, coat[1]);
    }
    cel.line(at(-0.25, 0.5), at(0.25, 0.52), long * 0.17, coat[0]);
    cel.disc(at(-0.05, 0.53), long * 0.13, coat[1]);
    cel.line(at(-0.3, 0.6), at(-0.36, 0.7), long * 0.03, coat[0]);
    let head = mix2([0.47, 0.78], [0.52, 0.22], graze);
    cel.line(
        at(0.27, 0.6),
        at(head[0] - 0.04, head[1] + 0.02),
        long * 0.075,
        coat[0],
    );
    cel.disc(at(head[0], head[1]), long * 0.08, coat[0]);
    cel.line(
        at(head[0] + 0.02, head[1] - 0.06),
        at(head[0] + 0.03, head[1] - 0.13),
        long * 0.018,
        coat[1],
    );
    cel.line(
        at(head[0] - 0.02, head[1] + 0.06),
        at(head[0] - 0.12, head[1] + 0.17),
        long * 0.022,
        horn,
    );
    cel.disc(at(0.33, 0.5 - graze * 0.08), long * 0.04, [0.8, 0.62, 0.25]);
    cel.done(1.0);
}

/// A card: a paper ticket with its word and, smaller, the word in English.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub at: [f32; 2],
    pub w: f32,
    pub h: f32,
    /// lifted (picked), 0..1
    pub lift: f32,
    /// how bright the answer's glow is, 0..1
    pub glow: f32,
    /// faded (another was the answer), 0..1
    pub fade: f32,
    pub alpha: f32,
}

pub fn card(p: &mut Painter, c: Card, word: &str, gloss: &str, ppp: f32) {
    if c.alpha <= 0.01 {
        return;
    }
    let y = c.at[1] - c.lift * c.h * 0.18;
    let half = (c.w - c.h) * 0.5;
    let (a, b) = ([c.at[0] - half, y], [c.at[0] + half, y]);
    let r = c.h * 0.5;
    if c.glow > 0.0 {
        p.line(
            a,
            b,
            r + 6.0 * ppp,
            12.0 * ppp,
            pm([1.0, 0.86, 0.45, 0.8 * c.glow * c.alpha]),
        );
    }
    // the shadow it casts on the rock, the ink, the paper
    p.line(
        [a[0] + 2.0 * ppp, a[1] + (3.0 + c.lift * 6.0) * ppp],
        [b[0] + 2.0 * ppp, b[1] + (3.0 + c.lift * 6.0) * ppp],
        r,
        3.0 * ppp,
        pm([0.1, 0.06, 0.05, 0.35 * c.alpha]),
    );
    p.line(
        a,
        b,
        r + 1.6 * ppp,
        0.8,
        pm([INK[0], INK[1], INK[2], c.alpha]),
    );
    let paper = [
        0.96 - 0.2 * c.fade,
        0.92 - 0.2 * c.fade,
        0.8 - 0.16 * c.fade,
    ];
    p.line(a, b, r, 0.8, pm([paper[0], paper[1], paper[2], c.alpha]));
    if c.glow > 0.0 {
        p.line(
            a,
            b,
            r - 2.0 * ppp,
            0.8,
            pm([0.88, 0.66, 0.2, c.glow * c.alpha]),
        );
        p.line(
            a,
            b,
            r - 4.0 * ppp,
            0.8,
            pm([paper[0], paper[1], paper[2], c.alpha]),
        );
    }
    if c.lift > 0.0 {
        p.line(
            a,
            b,
            r - 2.2 * ppp,
            0.8,
            pm([0.86, 0.32, 0.22, c.lift * c.alpha]),
        );
        p.line(
            a,
            b,
            r - 3.6 * ppp,
            0.8,
            pm([paper[0], paper[1], paper[2], c.alpha]),
        );
    }
    let fit = |s: &str, size: f32, room: f32| size.min(room / (letters::width(s, 1.0)).max(0.01));
    let size = fit(word, c.h * 0.27, c.w * 0.8);
    let ink = [INK[0], INK[1], INK[2], c.alpha * (1.0 - 0.45 * c.fade)];
    letters::centred(
        p,
        word,
        [c.at[0], y + c.h * 0.06],
        Pen {
            size,
            brush: (size * 0.09).max(0.9),
            ink: pm(ink),
            lean: 0.12,
        },
    );
    let gs = fit(gloss, c.h * 0.13, c.w * 0.74);
    let soft = [0.45, 0.3, 0.22, c.alpha * 0.9 * (1.0 - 0.45 * c.fade)];
    letters::centred(
        p,
        gloss,
        [c.at[0], y + c.h * 0.33],
        Pen {
            size: gs,
            brush: (gs * 0.08).max(0.7),
            ink: pm(soft),
            lean: 0.0,
        },
    );
}

/// Where the staff (the sky the whistle is drawn in) lies: left, right, the height of 1 and of 0 (px).
#[derive(Clone, Copy, Debug)]
pub struct Staff {
    pub x0: f32,
    pub x1: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Staff {
    pub fn y(&self, p: f32) -> f32 {
        self.bottom + (self.top - self.bottom) * p.clamp(0.0, 1.0)
    }
    pub fn x(&self, u: f32) -> f32 {
        self.x0 + (self.x1 - self.x0) * u
    }
}

/// The two bands of the staff, faintly ruled, with their vowels lettered in the margin.
pub fn staff(p: &mut Painter, s: Staff, ppp: f32, alpha: f32) {
    let rule = pm([0.98, 0.96, 0.9, 0.32 * alpha]);
    for (lv, label) in [(0.78, "i e"), (0.31, "a o u")] {
        let y = s.y(lv);
        let mut x = s.x0;
        while x < s.x1 {
            p.line([x, y], [(x + 9.0 * ppp).min(s.x1), y], 0.7 * ppp, 0.8, rule);
            x += 15.0 * ppp;
        }
        letters::centred(
            p,
            label,
            [s.x0 - 26.0 * ppp, y + 6.0 * ppp],
            Pen {
                size: 12.0 * ppp,
                brush: 2.4 * ppp,
                ink: pm([INK[0], INK[1], INK[2], 0.5 * alpha]),
                lean: 0.1,
            },
        );
        letters::centred(
            p,
            label,
            [s.x0 - 26.0 * ppp, y + 6.0 * ppp],
            Pen {
                size: 12.0 * ppp,
                brush: 1.3 * ppp,
                ink: pm([0.99, 0.97, 0.9, 0.9 * alpha]),
                lean: 0.1,
            },
        );
    }
}

/// A whistle's line in the staff: `track` up to sample `upto`, stretched over `span` samples.
pub fn line(
    p: &mut Painter,
    s: Staff,
    (track, upto): (&[f32], usize),
    span: f32,
    col: [f32; 3],
    width: f32,
    alpha: f32,
) {
    let n = upto.min(track.len());
    let pt = |i: usize| [s.x(i as f32 / span.max(1.0)), s.y(track[i])];
    let ink = pm([INK[0], INK[1], INK[2], alpha * 0.9]);
    let paint = pm([col[0], col[1], col[2], alpha]);
    for pass in 0..2 {
        let (r, c) = if pass == 0 {
            (width + 1.3, ink)
        } else {
            (width, paint)
        };
        let mut i = 0;
        while i + 1 < n {
            if track[i] > SILENT * 0.5 && track[i + 1] > SILENT * 0.5 {
                p.line(pt(i), pt(i + 1), r, 0.8, c);
            } else if track[i] > SILENT * 0.5 && (i == 0 || track[i - 1] <= SILENT * 0.5) {
                p.disc(pt(i), r, 0.8, c);
            }
            i += 1;
        }
    }
}

/// The word's line as the book has it, dotted, for the whistler to follow.
pub fn guide(p: &mut Painter, s: Staff, track: &[f32], span: f32, ppp: f32, alpha: f32) {
    let c = pm([0.99, 0.97, 0.9, 0.8 * alpha]);
    let edge = pm([INK[0], INK[1], INK[2], 0.45 * alpha]);
    let pt = |i: usize| [s.x(i as f32 / span.max(1.0)), s.y(track[i])];
    // dashes along the line: three samples drawn, two left out; a run too short to read is left out
    for pass in 0..2 {
        let (r, col) = if pass == 0 {
            (2.6 * ppp, edge)
        } else {
            (1.6 * ppp, c)
        };
        let mut i = 0;
        while i + 1 < track.len() {
            let run = track[i..].iter().take_while(|v| **v >= 0.0).count();
            if run >= 4 {
                for k in i..i + run - 1 {
                    if (k / 3) % 2 == 0 {
                        p.line(pt(k), pt(k + 1), r, 0.8, col);
                    }
                }
            }
            i += run.max(1);
        }
    }
}

/// The whistle's sound crossing the ravine: three arcs moving from `from` to `to` (px).
pub fn arcs(p: &mut Painter, from: [f32; 2], to: [f32; 2], t: f32, ppp: f32, alpha: f32) {
    let d = [to[0] - from[0], to[1] - from[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
    let dir = [d[0] / len, d[1] / len];
    let nrm = [-dir[1], dir[0]];
    for k in 0..3 {
        let f = (t * 0.8 + k as f32 / 3.0).fract();
        let c = [from[0] + d[0] * f, from[1] + d[1] * f];
        let r = (10.0 + 30.0 * f) * ppp;
        let a = alpha * (1.0 - f) * f.min(0.15) / 0.15 * 0.8;
        let col = pm([1.0, 0.98, 0.9, a]);
        let mut prev = None;
        for j in 0..=8 {
            let th = (j as f32 / 8.0 - 0.5) * 1.6;
            let q = [
                c[0] + (dir[0] * th.cos() + nrm[0] * th.sin()) * r - dir[0] * r,
                c[1] + (dir[1] * th.cos() + nrm[1] * th.sin()) * r - dir[1] * r,
            ];
            if let Some(pq) = prev {
                p.line(pq, q, 1.3 * ppp, 0.9, col);
            }
            prev = Some(q);
        }
    }
}
