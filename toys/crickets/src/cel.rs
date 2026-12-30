//! The cel: what is inked and painted on celluloid in front of the set, as a cartoon studio of 1936 did
//! it. Each part is inked first (a keyline a little wider than the shape) and painted after in flat colour,
//! so overlapping parts share one outline, as paint on the back of an inked cel does. Everything is lit by
//! the foreground lamps (`lamp`), whose light wheel turns with the night.
//!
//! The figures move as the studio's did (`SOURCES.md`): rubber-hose legs with no knees, squash and
//! stretch with the volume kept, and a dance of six drawings a beat, held between drawings.
//!
//! The crickets are snowy tree crickets (15 to 18 mm, pale green with translucent pale wings; the males
//! sing with their broad wings raised over the back). A cartoon gives them eyes; the rest is the insect.

use toy_kit::paint::Painter;

pub type V2 = [f32; 2];
pub type Rgb = [f32; 3];

pub const INK: Rgb = [0.07, 0.06, 0.05];
const BODY: Rgb = [0.66, 0.82, 0.48];
const BODY_LIT: Rgb = [0.84, 0.93, 0.64];
const WING: Rgb = [0.78, 0.90, 0.78];
const WING_VEIN: Rgb = [0.55, 0.70, 0.48];
const LEG: Rgb = [0.55, 0.70, 0.38];
const LEAF: Rgb = [0.20, 0.42, 0.20];
const LEAF_LIT: Rgb = [0.34, 0.58, 0.28];
const STEM: Rgb = [0.24, 0.36, 0.16];

/// A player's colour and mark, so each phone finds its own cricket from across the room: eight colours
/// that nothing else in the scene wears (no green: the field's crickets and the leaves are green), each with
/// a star first and a ring after, so fifteen players never share both.
pub const COLOURS: [(Rgb, &str); 8] = [
    ([0.93, 0.16, 0.16], "red"),
    ([1.0, 0.84, 0.10], "yellow"),
    ([0.22, 0.47, 1.0], "blue"),
    ([0.99, 0.98, 0.95], "white"),
    ([1.0, 0.52, 0.06], "orange"),
    ([0.70, 0.28, 0.95], "purple"),
    ([1.0, 0.45, 0.76], "pink"),
    ([0.12, 0.88, 0.96], "sky blue"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Star,
    Ring,
}

impl Mark {
    pub fn name(self) -> &'static str {
        match self {
            Mark::Star => "star",
            Mark::Ring => "ring",
        }
    }
}

/// The colour and mark of the `i`th leaf given out.
pub fn coat(i: usize) -> (Rgb, &'static str, Mark) {
    let (c, n) = COLOURS[i % COLOURS.len()];
    let m = if (i / COLOURS.len()).is_multiple_of(2) {
        Mark::Star
    } else {
        Mark::Ring
    };
    (c, n, m)
}

/// A mark painted in its colour with the keyline round it: `r` its radius.
pub fn mark(p: &mut Painter, at: V2, r: f32, m: Mark, c: Rgb, line: f32, alpha: f32) {
    let ink = [INK[0], INK[1], INK[2], alpha];
    let col = [c[0], c[1], c[2], alpha];
    match m {
        Mark::Ring => {
            p.ring(at, r * 0.72, r * 0.56 + line * 2.0, 0.8, ink);
            p.ring(at, r * 0.72, r * 0.56, 0.8, col);
        }
        Mark::Star => {
            // five points and the five hollows between them, each point filled as a fan of strokes
            let pt = |i: usize, rr: f32| -> V2 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                [at[0] + a.cos() * rr, at[1] + a.sin() * rr]
            };
            for (w, cc) in [(line, ink), (0.0, col)] {
                p.disc(at, r * 0.42 + w, 0.8, cc);
                for k in 0..5 {
                    let tip = pt(2 * k, r);
                    let (b0, b1) = (pt(2 * k + 9, r * 0.42), pt(2 * k + 1, r * 0.42));
                    for j in 0..=6 {
                        let s = j as f32 / 6.0;
                        let q = [b0[0] + (b1[0] - b0[0]) * s, b0[1] + (b1[1] - b0[1]) * s];
                        p.line(tip, q, r * 0.06 + w, 0.8, cc);
                    }
                }
            }
        }
    }
}

/// Paints in two passes, keylines then colour, so a part's outline lies under every part's paint.
#[derive(Default)]
pub struct Cel {
    ink: Vec<(V2, V2, f32, [f32; 4])>,
    paint: Vec<(V2, V2, f32, [f32; 4])>,
    /// the keyline's width (pixels) and the foreground lamps' colour
    pub line: f32,
    pub lamp: Rgb,
    /// how present everything on it is (a cricket hopping off fades)
    pub alpha: f32,
}

fn lit(c: Rgb, l: Rgb) -> [f32; 4] {
    [
        (c[0] * l[0]).min(1.0),
        (c[1] * l[1]).min(1.0),
        (c[2] * l[2]).min(1.0),
        1.0,
    ]
}

impl Cel {
    pub fn new(line: f32, lamp: Rgb) -> Cel {
        Cel {
            line,
            lamp,
            alpha: 1.0,
            ..Default::default()
        }
    }

    /// A part: a stroke from `a` to `b` of half-width `r` (a disc when they meet), keylined and painted.
    pub fn part(&mut self, a: V2, b: V2, r: f32, c: Rgb) {
        self.ink
            .push((a, b, r + self.line, [INK[0], INK[1], INK[2], 1.0]));
        self.paint.push((a, b, r, lit(c, self.lamp)));
    }

    /// Paint alone (a highlight, a vein), over the parts.
    pub fn touch(&mut self, a: V2, b: V2, r: f32, c: Rgb, alpha: f32) {
        let mut col = lit(c, self.lamp);
        col[3] = alpha;
        self.paint.push((a, b, r, col));
    }

    /// A line of ink alone (an antenna, a vein, a sound line).
    pub fn inked(&mut self, a: V2, b: V2, r: f32, alpha: f32) {
        self.paint.push((a, b, r, [INK[0], INK[1], INK[2], alpha]));
    }

    /// Everything so far onto the painter, keylines first; the cel is empty again.
    pub fn flush(&mut self, p: &mut Painter) {
        let k = self.alpha.clamp(0.0, 1.0);
        for (a, b, r, c) in self.ink.drain(..) {
            p.line(a, b, r, 0.9, [c[0], c[1], c[2], c[3] * k]);
        }
        for (a, b, r, c) in self.paint.drain(..) {
            p.line(a, b, r, 0.9, [c[0], c[1], c[2], c[3] * k]);
        }
    }
}

/// How a cricket stands: where (the middle of its body, px), how long (px), which way (1 right, −1 left),
/// how far its wings are raised (0 folded .. 1 up), how hard they shake in a chirp (0..1), how it is lit (a
/// player in time glows on its rim: `glow` 0..1) and how present (a cricket gone fades: `alpha`).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub at: V2,
    pub len: f32,
    pub face: f32,
    pub wing: f32,
    pub buzz: f32,
    pub glow: f32,
    pub t: f32,
    /// a player's colour on its wings (None: the field's own pale green)
    pub coat: Option<Rgb>,
    /// where it is in the beat it dances to (0 on the beat .. 1; None: it stands), and how big the dance is
    /// (0..1: the field dances bigger the more of the room is in time)
    pub bounce: Option<f32>,
    pub swing: f32,
    /// seconds since its last chirp began (the squash each chirp gives it)
    pub since: f32,
    /// asleep: eyes shut, antennae hanging, wings folded (a phone waiting for its screen)
    pub asleep: bool,
}

impl Pose {
    pub fn new(at: V2, len: f32, face: f32, t: f32) -> Pose {
        Pose {
            at,
            len,
            face,
            wing: 0.0,
            buzz: 0.0,
            glow: 0.0,
            t,
            coat: None,
            bounce: None,
            swing: 1.0,
            since: 99.0,
            asleep: false,
        }
    }
}

/// The drawings of one beat's dance, as a Fleischer chorus's cycle was drawn: six extremes and breakdowns
/// to the beat, held between (so the dance moves by drawings, not smoothly), landing on the beat in a squash.
/// Each is (how high, in lengths; the squash: + flattened and spread, − stretched tall and thin).
const DANCE: [(f32, f32); 6] = [
    // the contact on the beat: down, squashed wide, legs bowed out
    (0.0, 0.40),
    // the rebound
    (0.03, 0.08),
    // up, stretched thin, the legs straightened under it
    (0.12, -0.16),
    // the top, a little round again
    (0.16, -0.06),
    // falling, stretched
    (0.09, -0.14),
    // just before the beat: down to meet it
    (0.02, 0.04),
];

/// How high the body stands on its legs (lengths): a rubber-hose figure stands on long limbs.
const RISE: f32 = 0.15;

/// The dance's drawing at `ph` of the beat, `swing` its size, and what a chirp gives as an accent: a
/// drawing squashed flat, then one popped up off its feet and stretched (the antennae snap up with it).
/// Returns (how high, the squash).
pub fn bounce(ph: Option<f32>, swing: f32, since: f32) -> (f32, f32) {
    let (pop, kick) = if (0.0..0.09).contains(&since) {
        (0.0, 0.22)
    } else if (0.09..0.19).contains(&since) {
        (0.07, -0.12)
    } else {
        (0.0, 0.0)
    };
    let Some(ph) = ph else {
        return (pop, kick);
    };
    let d = ((ph.rem_euclid(1.0) * DANCE.len() as f32) as usize).min(DANCE.len() - 1);
    let (hop, sq) = DANCE[d];
    let s = swing.clamp(0.0, 1.0);
    (hop * s + pop, (sq * s + kick).clamp(-0.24, 0.48))
}

/// A rubber-hose limb: one even tube from `hip` to `foot`, no knee, bowing out toward `side` (a unit normal)
/// just as far as keeps its length `len` (px) as the two ends close; a rounded foot at its end.
fn hose(cel: &mut Cel, hip: V2, foot: V2, len: f32, side: V2, r: f32, face: f32) {
    let d = ((foot[0] - hip[0]).powi(2) + (foot[1] - hip[1]).powi(2)).sqrt();
    // a quadratic's control point twice the sag a curve of that length has over that chord
    let sag = 0.5 * (len * len - d * d).max(0.0).sqrt();
    let mid = [(hip[0] + foot[0]) / 2.0, (hip[1] + foot[1]) / 2.0];
    let c = [mid[0] + side[0] * sag * 1.3, mid[1] + side[1] * sag * 1.3];
    let n = 10;
    let mut prev = hip;
    for i in 1..=n {
        let s = i as f32 / n as f32;
        let u = 1.0 - s;
        let q = [
            u * u * hip[0] + 2.0 * u * s * c[0] + s * s * foot[0],
            u * u * hip[1] + 2.0 * u * s * c[1] + s * s * foot[1],
        ];
        cel.part(prev, q, r, LEG);
        prev = q;
    }
    cel.part(foot, [foot[0] + face * r * 1.6, foot[1]], r * 1.25, LEG);
}

/// A cricket, in its own keylined parts. Returns where its near wing is broadest (for a player's mark).
pub fn cricket(cel: &mut Cel, k: &Pose) -> V2 {
    let l = k.len;
    let f = k.face;
    let bob = k.buzz * 0.012;
    let (hop, squash) = bounce(k.bounce, k.swing, k.since);
    // squashed from its feet (y 0.2 is where it stands): flatter and wider, or taller and thinner, its
    // volume kept, as the studio's characters were; the body held up on its hose legs (`RISE`)
    let wide = 1.0 / (1.0 - squash).max(0.4).sqrt();
    let at = |x: f32, y: f32| -> V2 {
        [
            k.at[0] + f * x * wide * l,
            k.at[1] + (0.2 + (y - RISE - 0.2) * (1.0 - squash) - bob - hop) * l,
        ]
    };
    // the feet stay on the leaf until the hop is more than the legs can stretch
    let lift = (hop - 0.08).max(0.0);
    let ground = |x: f32| -> V2 { [k.at[0] + f * x * l, k.at[1] + (0.2 - lift) * l] };
    // the far wing and the far legs, behind the body
    wings(cel, k, &at, -1.0);
    hose(
        cel,
        at(0.12, 0.04),
        ground(0.30),
        0.44 * l,
        [f * 0.8, -0.6],
        0.017 * l,
        f,
    );
    hose(
        cel,
        at(-0.04, 0.05),
        ground(-0.16),
        0.38 * l,
        [-f * 0.8, -0.6],
        0.017 * l,
        f,
    );
    hose(
        cel,
        at(-0.14, 0.02),
        ground(-0.52),
        0.80 * l,
        [-f * 0.3, -1.0],
        0.022 * l,
        f,
    );
    // the abdomen tapering behind, the pronotum, the head
    for i in 0..6 {
        let s = i as f32 / 5.0;
        let x = -0.48 + s * 0.46;
        cel.part(
            at(x, 0.0),
            at(x, 0.0),
            (0.07 + 0.055 * s.powf(0.6)) * l,
            BODY,
        );
    }
    cel.part(at(0.0, -0.01), at(0.16, -0.02), 0.10 * l, BODY);
    cel.part(at(0.27, -0.03), at(0.27, -0.03), 0.11 * l, BODY);
    cel.part(at(0.35, 0.05), at(0.39, 0.10), 0.016 * l, LEG);
    // the belly a shade darker, light along the back
    cel.touch(at(-0.40, 0.045), at(0.12, 0.05), 0.04 * l, LEG, 0.8);
    cel.touch(at(-0.36, -0.05), at(0.14, -0.07), 0.03 * l, BODY_LIT, 0.9);
    cel.touch(at(0.24, -0.10), at(0.24, -0.10), 0.03 * l, BODY_LIT, 0.9);
    // the near legs, over the body as a rubber hose crosses it: the front and middle pairs bowing out
    // as the body comes down on them, the hind leg's long arch over the abdomen
    hose(
        cel,
        at(0.17, 0.05),
        ground(0.40),
        0.48 * l,
        [f * 0.75, -0.66],
        0.021 * l,
        f,
    );
    hose(
        cel,
        at(0.02, 0.07),
        ground(-0.06),
        0.40 * l,
        [-f * 0.75, -0.66],
        0.021 * l,
        f,
    );
    hose(
        cel,
        at(-0.06, 0.03),
        ground(-0.70),
        1.2 * l,
        [-f * 0.2, -1.0],
        0.034 * l,
        f,
    );
    // the near wing, over it
    let spot = wings(cel, k, &at, 1.0);
    head(cel, k, &at, squash);
    spot
}

/// The head's cartoon eye, the antennae and, in time, the gold on its rim.
fn head(cel: &mut Cel, k: &Pose, at: &dyn Fn(f32, f32) -> V2, squash: f32) {
    let l = k.len;
    // the eye: a cartoon's, black with a glint
    cel.part(
        at(0.31, -0.06),
        at(0.31, -0.06),
        0.052 * l,
        [0.98, 0.98, 0.94],
    );
    if k.asleep {
        // shut: the lid down over it, its lashes one inked curve
        cel.part(at(0.31, -0.06), at(0.31, -0.06), 0.054 * l, BODY);
        cel.inked(at(0.28, -0.05), at(0.31, -0.035), 0.007 * l + 0.4, 1.0);
        cel.inked(at(0.31, -0.035), at(0.345, -0.05), 0.007 * l + 0.4, 1.0);
    } else {
        cel.touch(at(0.327, -0.058), at(0.327, -0.058), 0.034 * l, INK, 1.0);
        cel.touch(
            at(0.32, -0.075),
            at(0.32, -0.075),
            0.011 * l,
            [1.0, 1.0, 1.0],
            1.0,
        );
    }
    // antennae, longer than the body, swaying, flung down as it lands (the follow-through) and snapped up
    // straight as a chirp pops it off its feet; asleep, they hang
    let snap = if (0.09..0.19).contains(&k.since) {
        -0.45
    } else {
        0.0
    };
    let (snap, sway_by) = if k.asleep { (0.75, 0.2) } else { (snap, 1.0) };
    for (j, lift) in [(0.0f32, 0.0f32), (1.0, 0.12)] {
        let mut prev = at(0.32, -0.12);
        for i in 1..=12 {
            let s = i as f32 / 12.0;
            let sway = (k.t * 1.7 + j * 1.3).sin() * 0.06 * s * s * sway_by;
            let p = at(
                0.32 + s * (1.15 - lift * 0.4),
                -0.12 - s * (0.36 + lift) + s * s * (0.40 + sway + squash * 0.9 + snap),
            );
            cel.inked(prev, p, (0.011 - 0.005 * s) * l + 0.5, 1.0);
            prev = p;
        }
    }
    if k.glow > 0.01 {
        // in time: the rim lit gold, as a second lamp would catch it
        cel.touch(
            at(-0.40, -0.09),
            at(0.16, -0.12),
            0.024 * l,
            [1.0, 0.85, 0.4],
            0.7 * k.glow,
        );
        cel.touch(
            at(0.24, -0.135),
            at(0.24, -0.135),
            0.03 * l,
            [1.0, 0.85, 0.4],
            0.7 * k.glow,
        );
    }
}

/// The wings: folded over the back (`wing` 0), or raised to sing (a tree cricket's broad, clear forewings
/// held up over its back like a spoon), shaking in a chirp: ghost edges and sound lines drawn as a cartoon
/// draws a vibration.
fn wings(cel: &mut Cel, k: &Pose, at: &dyn Fn(f32, f32) -> V2, side: f32) -> V2 {
    let l = k.len;
    let raise = k.wing.clamp(0.0, 1.0);
    let shake = (k.t * 90.0).sin() * k.buzz * 0.06;
    // the angle up from lying back along the body
    let a = 0.08 + 1.05 * raise + side * 0.10 * raise + shake;
    let dir = [-a.cos(), -a.sin()];
    let nrm = [-dir[1], dir[0]];
    let base = (0.0, -0.09);
    let len = 0.40 + 0.06 * raise;
    let p = |d: f32, w: f32| {
        at(
            base.0 + dir[0] * d + nrm[0] * w,
            base.1 + dir[1] * d + nrm[1] * w,
        )
    };
    let shade = if side < 0.0 { 0.78 } else { 1.0 };
    let w0 = k.coat.unwrap_or(WING);
    let wc = [w0[0] * shade, w0[1] * shade, w0[2] * shade];
    let vein = k
        .coat
        .map_or(WING_VEIN, |c| [c[0] * 0.6, c[1] * 0.6, c[2] * 0.6]);
    // a spoon: narrow at the hinge, broad and round at the end
    let n = 9;
    for i in 0..n {
        let s = i as f32 / (n - 1) as f32;
        let wid = (0.03 + 0.10 * (s * 1.25).min(1.0).powf(0.8)) * (0.6 + 0.4 * raise);
        let r = wid
            * l
            * if s > 0.85 {
                1.0 - (s - 0.85) * 1.6
            } else {
                1.0
            };
        let c = p(0.06 + s * (len - 0.12), 0.0);
        cel.part(c, c, r, wc);
    }
    // veins: the harp's few strong ones fanning from the hinge
    for v in [-0.6f32, -0.15, 0.3, 0.7] {
        cel.touch(
            p(0.08, 0.0),
            p(len * 0.86, v * 0.10),
            0.0045 * l + 0.3,
            vein,
            0.75,
        );
    }
    cel.touch(
        p(len * 0.45, -0.07),
        p(len * 0.75, -0.08),
        0.018 * l,
        [1.0, 1.0, 1.0],
        0.45,
    );
    if side > 0.0 && k.buzz > 0.05 {
        // the shake: the wing's edge again either side, and lines of sound off its end
        for sgn in [-1.0f32, 1.0] {
            let b = a + sgn * 0.14;
            let d2 = [-b.cos(), -b.sin()];
            let q = |d: f32| at(base.0 + d2[0] * d, base.1 + d2[1] * d);
            cel.inked(q(len * 0.55), q(len * 1.02), 0.006 * l + 0.4, 0.55 * k.buzz);
        }
        let tip = p(len - 0.02, 0.0);
        for i in 0..3 {
            let r = (0.05 + 0.05 * i as f32) * l * (0.8 + 0.4 * k.buzz);
            let mut prev: Option<V2> = None;
            for j in 0..=6 {
                let ang = (j as f32 / 6.0 - 0.5) * 1.1;
                let (sa, ca) = ang.sin_cos();
                let d = [dir[0] * ca - dir[1] * sa, dir[0] * sa + dir[1] * ca];
                let q = [tip[0] + k.face * d[0] * r, tip[1] + d[1] * r];
                if let Some(pv) = prev {
                    cel.inked(pv, q, 0.008 * l + 0.4, 0.85 * k.buzz);
                }
                prev = Some(q);
            }
        }
    }
    p(len * 0.62, 0.0)
}

/// A morning glory's heart-shaped leaf, lying almost flat (seen from a little above), its tip toward `face`,
/// the middle at `at`, `len` long: discs along the midrib, wide at the lobes and narrowing to the tip, so the
/// keyline round them is one smooth edge.
pub fn leaf(cel: &mut Cel, at: V2, len: f32, face: f32, tilt: f32) {
    let sq = 0.62;
    let pt = |x: f32, y: f32| -> V2 {
        let (s, c) = tilt.sin_cos();
        let (x, y) = (x * face, y * sq);
        [at[0] + (x * c - y * s) * len, at[1] + (x * s + y * c) * len]
    };
    // the two lobes either side of the stalk
    for y in [-0.17f32, 0.17] {
        cel.part(
            pt(-0.36, y * 1.3),
            pt(-0.28, y * 1.3),
            0.22 * len * sq,
            LEAF,
        );
    }
    let n = 14;
    for i in 0..n {
        let s = i as f32 / (n - 1) as f32;
        let x = -0.38 + s * 0.86;
        let r = (0.40 * (1.0 - s).powf(0.7) * (0.75 + 0.25 * (s * 3.0).min(1.0)) + 0.01) * len * sq;
        cel.part(pt(x, 0.0), pt(x, 0.0), r, LEAF);
    }
    // the midrib and the veins, and the lamps' light on the near half
    cel.touch(pt(-0.42, 0.0), pt(0.45, 0.0), 0.010 * len, STEM, 0.85);
    for i in 0..4 {
        let x = -0.25 + i as f32 * 0.17;
        for sgn in [-1.0f32, 1.0] {
            cel.touch(
                pt(x, 0.0),
                pt(x + 0.12, sgn * (0.22 - i as f32 * 0.04)),
                0.006 * len,
                STEM,
                0.6,
            );
        }
    }
    cel.touch(
        pt(-0.30, -0.13),
        pt(0.15, -0.09),
        0.045 * len * sq,
        LEAF_LIT,
        0.55,
    );
}

/// A leaf of the vine in the shade, behind the lit ones.
pub fn leaf_dark(cel: &mut Cel, at: V2, len: f32, face: f32, tilt: f32) {
    let lamp = cel.lamp;
    cel.lamp = [lamp[0] * 0.62, lamp[1] * 0.66, lamp[2] * 0.72];
    leaf(cel, at, len, face, tilt);
    cel.lamp = lamp;
}

/// A run of vine through `pts`.
pub fn vine(cel: &mut Cel, pts: &[V2], r: f32) {
    for s in pts.windows(2) {
        cel.part(s[0], s[1], r, STEM);
    }
}
