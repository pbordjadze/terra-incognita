//! The whistlers and the goats, drawn as an inker and a painter draw a cel: each part a shape of its own
//! (a limb's taper, a shirt's fall, the hat's brim and crown, a goat's barrel and its horns' curve), painted
//! in two tones with the light from the upper left, then inked round with a pen that swells on the shadow
//! side (`ink.rs`). Parts are laid back to front, so an arm over the body keeps its own line, as on a cel.
//!
//! The figures are La Gomera's shepherds as we draw them: a white shirt, a dark waistcoat, a sash, a straw
//! hat, and the long pole they carry on the slopes. The friends' sashes and neckerchiefs are each friend's
//! colour (the dots on the cards). Every proportion is ours.

use crate::ink::{self, Paint, Pen};
use toy_kit::paint::Painter;

/// How a figure stands, each 0..1 and eased by the caller: two fingers to the mouth (whistling); the far
/// arm waving, or raised and still (a hail: "listen", or "I have it"); a shrug; a hand cupped to the ear;
/// a nod; walking (a step's phase, or none).
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose {
    pub whistle: f32,
    pub wave: f32,
    pub hail: f32,
    pub shrug: f32,
    pub ear: f32,
    pub nod: f32,
    /// the hat off and swung high in the waving hand (a message understood), 0..1
    pub doff: f32,
    pub walk: Option<f32>,
    pub t: f32,
}

/// A whistler's clothes: the shirt, the waistcoat, the sash (and neckerchief), the trousers, and whether we
/// see the face (else the back of the head: the near one, seen from behind).
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub shirt: [f32; 3],
    pub vest: [f32; 3],
    pub sash: [f32; 3],
    pub legs: [f32; 3],
    pub face: bool,
}

const SKIN: [f32; 3] = [0.8, 0.57, 0.43];
const HAIR: [f32; 3] = [0.2, 0.14, 0.12];
const STRAW: [f32; 3] = [0.87, 0.76, 0.47];
const BAND: [f32; 3] = [0.3, 0.2, 0.16];
const BOOT: [f32; 3] = [0.36, 0.24, 0.17];
const WOOD: [f32; 3] = [0.52, 0.37, 0.22];

fn mix2(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// A drawing's frame: its feet (px), its size (px a unit), which way it faces; its own units have y up.
#[derive(Clone, Copy)]
struct Body {
    feet: [f32; 2],
    size: f32,
    facing: f32,
}

impl Body {
    fn at(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.feet[0] + self.facing * q[0] * self.size,
            self.feet[1] - q[1] * self.size,
        ]
    }
    fn all(&self, q: &[[f32; 2]]) -> Vec<[f32; 2]> {
        q.iter().map(|q| self.at(*q)).collect()
    }
    /// A closed shape through these control points (figure units).
    fn shape(&self, p: &mut Painter, q: &[[f32; 2]], paint: Paint, pen: Pen) {
        let poly = ink::smooth(&self.all(q), 4, true);
        ink::part(p, &poly, paint, pen);
    }
    /// A limb along these spine points, these wide (figure units).
    fn limb(&self, p: &mut Painter, spine: &[[f32; 2]], w: &[f32], paint: Paint, pen: Pen) {
        let w: Vec<f32> = w.iter().map(|w| w * self.size).collect();
        let poly = ink::tube(&self.all(spine), &w);
        ink::part(p, &poly, paint, pen);
    }
    fn stroke(&self, p: &mut Painter, q: &[[f32; 2]], w: [f32; 2], c: [f32; 3], alpha: f32) {
        let pts = ink::smooth(&self.all(q), 3, false);
        ink::stroke(p, &pts, w[0] * self.size, w[1] * self.size, c, alpha);
    }
}

/// The cel's pen for a drawing `size` px high, at `ppp` pixels a point.
pub fn pen(size: f32, ppp: f32, alpha: f32) -> Pen {
    Pen {
        ink: (size * 0.013).max(0.9 * ppp),
        step: 0.45 * ppp,
        alpha,
        boil: 0,
    }
}

/// The joints of a standing whistler (figure units).
struct Joints {
    hip: [f32; 2],
    neck: [f32; 2],
    head: [f32; 2],
    feet: [[f32; 2]; 2],
    knees: [[f32; 2]; 2],
    bob: f32,
}

fn joints(pose: &Pose) -> Joints {
    let tau = std::f32::consts::TAU;
    let step = pose.walk.map(|w| (w * tau).sin() * 0.07).unwrap_or(0.0);
    let lift = pose
        .walk
        .map(|w| (w * tau).cos().max(0.0) * 0.03)
        .unwrap_or(0.0);
    let bob = pose
        .walk
        .map(|w| (w * tau * 2.0).cos().abs() * 0.012)
        .unwrap_or(0.0);
    let lean = 0.03 * pose.whistle + 0.02 * pose.ear;
    let hip = [0.0, 0.48 + bob];
    let neck = [0.02 + lean, 0.8 + bob - 0.015 * pose.shrug];
    let head = [
        neck[0] + 0.02 + lean * 0.5 + 0.01 * pose.nod,
        neck[1] + 0.085 - 0.025 * pose.nod + 0.02 * pose.shrug,
    ];
    Joints {
        hip,
        neck,
        head,
        feet: [[-0.05 - step, 0.03], [0.05 + step, 0.03 + lift]],
        knees: [
            [-0.035 - step * 0.5, 0.26 + bob],
            [0.045 + step * 0.6, 0.26 + bob + lift],
        ],
        bob,
    }
}

/// A whistler standing at `feet` (px), `tall` px high, facing right (1) or left (-1).
pub fn figure(
    p: &mut Painter,
    feet: [f32; 2],
    tall: f32,
    facing: f32,
    pose: Pose,
    d: Dress,
    pen: Pen,
) {
    let b = Body {
        feet,
        size: tall,
        facing,
    };
    let j = joints(&pose);
    // the pole, planted beside him, behind
    let pole_top = [-0.06, 1.2];
    b.limb(
        p,
        &[[-0.16, 0.0], pole_top],
        &[0.022, 0.018],
        Paint::flat(WOOD),
        pen,
    );
    far_arm(p, b, &pose, &j, d, pen);
    // the legs, back then front, and the boots
    for k in 0..2 {
        let top = add(j.hip, [if k == 0 { -0.032 } else { 0.032 }, 0.0]);
        b.limb(
            p,
            &[top, j.knees[k], j.feet[k]],
            &[0.09, 0.068, 0.056],
            Paint::flat(d.legs),
            pen,
        );
        let f = j.feet[k];
        b.shape(
            p,
            &[
                add(f, [-0.035, 0.02]),
                add(f, [0.02, 0.025]),
                add(f, [0.075, -0.005]),
                add(f, [0.07, -0.03]),
                add(f, [-0.035, -0.03]),
            ],
            Paint::flat(BOOT),
            pen,
        );
    }
    torso(p, b, &j, d, pen);
    head(p, b, &j, d, pen);
    if pose.doff < 0.5 {
        hat(p, b, j.head, pen);
    } else {
        bare(p, b, j.head, pen);
    }
    near_arm(p, b, &pose, &j, d, pen);
}

/// The shirt, the waistcoat over it, the sash and the neckerchief.
fn torso(p: &mut Painter, b: Body, j: &Joints, d: Dress, pen: Pen) {
    let (h, n) = (j.hip, j.neck);
    let sway = n[0] - 0.02;
    let at = |x: f32, y: f32| [x + sway * (y - h[1]) / (n[1] - h[1]), y];
    let shirt = [
        at(-0.082, h[1] - 0.01),
        at(0.082, h[1] - 0.01),
        at(0.09, h[1] + 0.12),
        at(0.105, n[1] - 0.06),
        at(0.1, n[1] - 0.02),
        at(0.035, n[1] + 0.01),
        at(-0.035, n[1] + 0.01),
        at(-0.1, n[1] - 0.02),
        at(-0.105, n[1] - 0.06),
        at(-0.09, h[1] + 0.12),
    ];
    b.shape(p, &shirt, Paint::flat(d.shirt), pen);
    let vest = Paint::flat(d.vest);
    if d.face {
        // the waistcoat open down the front, the shirt showing between
        b.shape(
            p,
            &[
                at(-0.086, h[1] + 0.01),
                at(-0.005, h[1] + 0.01),
                at(0.005, h[1] + 0.13),
                at(-0.02, n[1] - 0.01),
                at(-0.095, n[1] - 0.04),
                at(-0.093, h[1] + 0.12),
            ],
            vest,
            pen,
        );
        b.shape(
            p,
            &[
                at(0.045, h[1] + 0.01),
                at(0.088, h[1] + 0.01),
                at(0.096, h[1] + 0.12),
                at(0.097, n[1] - 0.05),
                at(0.055, n[1] - 0.01),
                at(0.05, h[1] + 0.12),
            ],
            vest,
            pen,
        );
    } else {
        b.shape(
            p,
            &[
                at(-0.084, h[1] + 0.01),
                at(0.084, h[1] + 0.01),
                at(0.094, h[1] + 0.13),
                at(0.096, n[1] - 0.05),
                at(0.04, n[1] - 0.015),
                at(-0.04, n[1] - 0.015),
                at(-0.096, n[1] - 0.05),
                at(-0.094, h[1] + 0.13),
            ],
            vest,
            pen,
        );
    }
    let sash = Paint::flat(d.sash);
    b.shape(
        p,
        &[
            at(-0.088, h[1] - 0.02),
            at(0.088, h[1] - 0.02),
            at(0.092, h[1] + 0.045),
            at(-0.092, h[1] + 0.045),
        ],
        sash,
        pen,
    );
    // its end hanging at his side, and the neckerchief knotted at the throat
    b.limb(
        p,
        &[
            at(-0.07, h[1] + 0.01),
            at(-0.085, h[1] - 0.06),
            at(-0.078, h[1] - 0.12),
        ],
        &[0.04, 0.034, 0.03],
        sash,
        pen,
    );
    b.shape(
        p,
        &[
            at(-0.045, n[1] + 0.005),
            at(0.05, n[1] + 0.005),
            at(0.012, n[1] - 0.075),
        ],
        sash,
        pen,
    );
}

/// The head, the hair, the ear, the face (or the back of the head) and the hat.
fn head(p: &mut Painter, b: Body, j: &Joints, d: Dress, pen: Pen) {
    let c = j.head;
    let at = |x: f32, y: f32| [c[0] + x, c[1] + y];
    b.limb(
        p,
        &[at(-0.012, -0.075), at(-0.004, -0.03)],
        &[0.045, 0.045],
        Paint::flat(SKIN),
        pen,
    );
    if d.face {
        let face = [
            at(-0.056, 0.008),
            at(-0.03, 0.058),
            at(0.035, 0.05),
            at(0.056, 0.018),
            at(0.074, -0.004),
            at(0.058, -0.017),
            at(0.06, -0.03),
            at(0.046, -0.055),
            at(0.0, -0.062),
            at(-0.04, -0.04),
        ];
        b.shape(p, &face, Paint::flat(SKIN), pen);
        b.shape(
            p,
            &[
                at(-0.06, 0.0),
                at(-0.04, 0.055),
                at(0.03, 0.058),
                at(0.0, 0.03),
                at(-0.03, 0.01),
                at(-0.045, -0.03),
            ],
            Paint::flat(HAIR),
            pen,
        );
        b.shape(
            p,
            &[
                at(-0.022, 0.012),
                at(-0.006, 0.014),
                at(-0.008, -0.012),
                at(-0.024, -0.008),
            ],
            Paint::flat(SKIN),
            pen,
        );
        // the eye, the brow, the moustache
        let k = pen.alpha;
        b.stroke(
            p,
            &[at(0.03, 0.013), at(0.038, 0.012)],
            [0.016, 0.012],
            ink::INK,
            k,
        );
        b.stroke(
            p,
            &[at(0.022, 0.03), at(0.05, 0.028)],
            [0.008, 0.005],
            HAIR,
            k,
        );
        b.stroke(
            p,
            &[at(0.064, -0.02), at(0.05, -0.026), at(0.034, -0.03)],
            [0.014, 0.008],
            HAIR,
            k,
        );
    } else {
        // from behind: the back of the head, the hair over it, both ears
        for x in [-0.058, 0.058] {
            b.shape(
                p,
                &[
                    at(x, 0.012),
                    at(x * 1.18, 0.0),
                    at(x * 1.1, -0.022),
                    at(x * 0.9, -0.018),
                ],
                Paint::flat(SKIN),
                pen,
            );
        }
        let back = [
            at(-0.055, 0.0),
            at(-0.04, 0.05),
            at(0.0, 0.064),
            at(0.04, 0.05),
            at(0.055, 0.0),
            at(0.04, -0.045),
            at(0.0, -0.058),
            at(-0.04, -0.045),
        ];
        b.shape(p, &back, Paint::flat(HAIR), pen);
    }
}

/// Bare-headed, the hat off: his hair on top.
fn bare(p: &mut Painter, b: Body, c: [f32; 2], pen: Pen) {
    let top: Vec<[f32; 2]> = [
        (-0.06, 0.02),
        (-0.03, 0.065),
        (0.02, 0.07),
        (0.06, 0.03),
        (0.0, 0.035),
    ]
    .iter()
    .map(|(x, y)| [c[0] + x, c[1] + y])
    .collect();
    b.shape(p, &top, Paint::flat(HAIR), pen);
}

fn hat(p: &mut Painter, b: Body, c: [f32; 2], pen: Pen) {
    let at = |x: f32, y: f32| [c[0] + x, c[1] + y];
    let straw = Paint::flat(STRAW);
    b.shape(
        p,
        &[
            at(-0.17, 0.048),
            at(-0.09, 0.068),
            at(0.0, 0.074),
            at(0.1, 0.07),
            at(0.18, 0.054),
            at(0.1, 0.036),
            at(0.0, 0.032),
            at(-0.1, 0.034),
        ],
        straw,
        pen,
    );
    b.shape(
        p,
        &[
            at(-0.066, 0.06),
            at(-0.06, 0.105),
            at(-0.02, 0.128),
            at(0.03, 0.126),
            at(0.064, 0.104),
            at(0.068, 0.06),
        ],
        straw,
        pen,
    );
    b.stroke(
        p,
        &[at(-0.066, 0.07), at(0.0, 0.075), at(0.068, 0.07)],
        [0.018, 0.018],
        BAND,
        pen.alpha,
    );
}

/// A hand: a small mitten of a shape round `c` (figure units).
fn hand(p: &mut Painter, b: Body, c: [f32; 2], pen: Pen) {
    let r = 0.026;
    let q: Vec<[f32; 2]> = (0..6)
        .map(|k| {
            let a = k as f32 / 6.0 * std::f32::consts::TAU;
            let s = if k == 1 { 1.25 } else { 1.0 };
            [c[0] + a.cos() * r * s, c[1] + a.sin() * r * 1.1]
        })
        .collect();
    b.shape(p, &q, Paint::flat(SKIN), pen);
}

/// The far arm: holds the pole, or waves, or is raised and held (a hail), or shrugs.
fn far_arm(p: &mut Painter, b: Body, pose: &Pose, j: &Joints, d: Dress, pen: Pen) {
    let n = j.neck;
    let shoulder = [n[0] - 0.08, n[1] - 0.035];
    let up = pose.wave.max(pose.hail).max(pose.doff).clamp(0.0, 1.0);
    let wag = (pose.t * 7.0).sin() * (0.06 * pose.wave + 0.05 * pose.doff);
    let mut h = mix2(
        [-0.13, 0.62 + j.bob],
        [-0.14 + wag, 1.16 + 0.08 * pose.doff],
        up,
    );
    let mut e = mix2([-0.12, 0.68 + j.bob], [-0.17, 0.92], up);
    if pose.shrug > 0.0 {
        h = mix2(h, [-0.21, 0.66], pose.shrug);
        e = mix2(e, [-0.15, 0.6], pose.shrug);
    }
    b.limb(
        p,
        &[shoulder, e, h],
        &[0.064, 0.052, 0.044],
        Paint::flat(d.shirt),
        pen,
    );
    hand(p, b, h, pen);
    if pose.doff >= 0.5 {
        // the hat held up by its brim, swung over his head
        hat(p, b, add(h, [0.0, -0.02]), pen);
    }
}

/// The near arm: two fingers to the mouth, or a hand cupped to the ear, or a shrug, or hanging.
fn near_arm(p: &mut Painter, b: Body, pose: &Pose, j: &Joints, d: Dress, pen: Pen) {
    let (n, c) = (j.neck, j.head);
    let shoulder = [n[0] + 0.08, n[1] - 0.035];
    let w = pose.whistle.clamp(0.0, 1.0);
    let ear = pose.ear.clamp(0.0, 1.0) * (1.0 - w);
    let mut h = [0.1, 0.46 + j.bob];
    let mut e = [0.115, 0.63 + j.bob];
    if pose.shrug > 0.0 {
        h = mix2(h, [0.2, 0.66], pose.shrug);
        e = mix2(e, [0.15, 0.6], pose.shrug);
    }
    let (mouth, ear_at) = ([c[0] + 0.07, c[1] - 0.035], [c[0] + 0.05, c[1] + 0.0]);
    h = mix2(mix2(h, ear_at, ear), mouth, w);
    e = mix2(mix2(e, [0.17, 0.76], ear), [0.18, 0.72], w);
    b.limb(
        p,
        &[shoulder, e, h],
        &[0.064, 0.052, 0.044],
        Paint::flat(d.shirt),
        pen,
    );
    hand(p, b, h, pen);
    if w > 0.5 {
        // two fingers in the mouth
        b.stroke(
            p,
            &[add(h, [-0.01, 0.006]), add(h, [0.008, 0.012])],
            [0.016, 0.012],
            SKIN,
            pen.alpha,
        );
    }
}

/// A goat's coat: its colour, the colour of its legs and face, and its patches (goat units).
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub hair: [f32; 3],
    pub dark: [f32; 3],
    pub patch: Option<([f32; 2], f32)>,
}

/// Where a drawing stands: its feet (px), its size (px), which way it faces (1 right, -1 left).
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub feet: [f32; 2],
    pub size: f32,
    pub facing: f32,
}

/// A goat at `at` (its size from tail to nose), grazing (0..1, head down), mid-step.
pub fn goat(p: &mut Painter, at: Spot, graze: f32, step: f32, c: Coat, pen: Pen) {
    let (feet, long, facing) = (at.feet, at.size, at.facing);
    let b = Body {
        feet,
        size: long,
        facing,
    };
    let s = (step * std::f32::consts::TAU).sin() * 0.05;
    let legs = Paint::flat(c.dark);
    let leg = |p: &mut Painter, x: f32, k: f32, paint: Paint| {
        b.limb(
            p,
            &[[x, 0.44], [x + 0.01 + s * k * 0.5, 0.2], [x + s * k, 0.03]],
            &[0.075, 0.042, 0.036],
            paint,
            pen,
        );
        b.shape(
            p,
            &[
                [x + s * k - 0.022, 0.035],
                [x + s * k + 0.024, 0.035],
                [x + s * k + 0.03, 0.0],
                [x + s * k - 0.026, 0.0],
            ],
            Paint::flat([0.12, 0.09, 0.08]),
            pen,
        );
    };
    let far = Paint::flat(ink::shaded(c.dark));
    leg(p, -0.17, -1.0, far);
    leg(p, 0.27, 1.0, far);
    // the tail, up
    b.limb(
        p,
        &[[-0.31, 0.62], [-0.36, 0.7], [-0.355, 0.75]],
        &[0.05, 0.035, 0.02],
        Paint::flat(c.hair),
        pen,
    );
    let patches: Vec<([f32; 2], f32, [f32; 3])> = c
        .patch
        .map(|(q, r)| vec![(b.at(q), r * long, c.dark)])
        .unwrap_or_default();
    let body = Paint {
        base: c.hair,
        shade: 0.3,
        patches: &patches,
    };
    b.shape(
        p,
        &[
            [-0.35, 0.56],
            [-0.3, 0.65],
            [-0.1, 0.645],
            [0.12, 0.655],
            [0.27, 0.69],
            [0.35, 0.6],
            [0.31, 0.44],
            [0.12, 0.39],
            [-0.12, 0.4],
            [-0.3, 0.43],
        ],
        body,
        pen,
    );
    leg(p, -0.25, 1.0, legs);
    leg(p, 0.19, -1.0, legs);
    goat_head(p, b, graze, c, pen);
}

fn goat_head(p: &mut Painter, b: Body, graze: f32, c: Coat, pen: Pen) {
    let h = mix2([0.45, 0.82], [0.5, 0.2], graze);
    // the head's own turn: level when up, the muzzle to the ground when grazing
    let a = -0.5 - 0.9 * graze;
    let rot = |x: f32, y: f32| {
        let (s, co) = a.sin_cos();
        [h[0] + x * co - y * s, h[1] + x * s + y * co]
    };
    b.limb(
        p,
        &[[0.25, 0.6], mix2([0.25, 0.6], h, 0.55), rot(-0.03, 0.0)],
        &[0.16, 0.12, 0.09],
        Paint::flat(c.hair),
        pen,
    );
    // the horns, swept back
    b.limb(
        p,
        &[rot(-0.02, 0.06), rot(-0.08, 0.13), rot(-0.16, 0.14)],
        &[0.036, 0.024, 0.01],
        Paint::flat([0.72, 0.65, 0.52]),
        pen,
    );
    b.shape(
        p,
        &[
            rot(-0.06, 0.03),
            rot(0.01, 0.065),
            rot(0.09, 0.03),
            rot(0.16, -0.005),
            rot(0.17, -0.04),
            rot(0.11, -0.055),
            rot(0.0, -0.05),
            rot(-0.06, -0.025),
        ],
        Paint::flat(c.dark),
        pen,
    );
    // the ear, out to the side, the eye, the beard, and the bell at the throat
    b.shape(
        p,
        &[
            rot(-0.03, 0.02),
            rot(-0.11, 0.0),
            rot(-0.13, -0.02),
            rot(-0.04, -0.005),
        ],
        Paint::flat(c.dark),
        pen,
    );
    b.stroke(
        p,
        &[rot(0.05, 0.015), rot(0.06, 0.016)],
        [0.022, 0.018],
        ink::INK,
        pen.alpha,
    );
    b.stroke(
        p,
        &[rot(0.1, -0.05), rot(0.08, -0.1), rot(0.07, -0.13)],
        [0.03, 0.006],
        c.dark,
        pen.alpha,
    );
    let throat = mix2([0.3, 0.55], h, 0.25);
    b.shape(
        p,
        &[
            add(throat, [-0.03, 0.0]),
            add(throat, [0.03, 0.0]),
            add(throat, [0.035, -0.07]),
            add(throat, [-0.035, -0.07]),
        ],
        Paint::flat([0.8, 0.62, 0.25]),
        pen,
    );
}
