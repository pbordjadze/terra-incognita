//! The figures as Reynaud drew them for the band: each a few shapes in aniline washes inside India-ink
//! outlines, in profile, moving in a cycle of drawings (a walk is eight; a pigeon's wingbeat four), so a
//! drawing comes round again exactly as it was drawn. Every drawing is made once by the hand (its seed is the
//! figure's and the phase's), so its small wobbles repeat with the cycle, as a band's do.

use crate::band::{Hand, Ink, Square};

/// Reynaud's aniline inks, as the transmission of a full wash.
pub mod aniline {
    pub const MAUVE: [f32; 3] = [0.62, 0.26, 0.72];
    pub const FUCHSINE: [f32; 3] = [0.92, 0.2, 0.42];
    pub const VIOLET: [f32; 3] = [0.42, 0.3, 0.82];
    pub const YELLOW: [f32; 3] = [0.98, 0.86, 0.22];
    pub const GREEN: [f32; 3] = [0.3, 0.76, 0.46];
    pub const BLUE: [f32; 3] = [0.22, 0.38, 0.88];
    pub const BROWN: [f32; 3] = [0.8, 0.46, 0.22];
    pub const ORANGE: [f32; 3] = [0.98, 0.58, 0.18];
    pub const FLESH: [f32; 3] = [0.98, 0.8, 0.64];
    pub const GREY: [f32; 3] = [0.55, 0.55, 0.62];
    pub const WATER: [f32; 3] = [0.34, 0.6, 0.68];
    pub const DARK: [f32; 3] = [0.2, 0.18, 0.26];
}

/// What a person wears on their feet and legs, by how deep they'll wade.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Feet {
    Shoes,
    /// the plastic overshoes sold in every doorway, to the thigh, in loud colours
    Covers,
    Wellies,
    /// a fisherman's waders to the chest
    Waders,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub coat: [f32; 3],
    pub legs: [f32; 3],
    pub feet: Feet,
    pub boots: [f32; 3],
    pub hat: bool,
    pub umbrella: Option<[f32; 3]>,
    pub height: f32,
    pub seed: u32,
}

/// A pose: where the joints are, in metres from the feet's midpoint (x forward, y up).
struct Pose {
    hip: [f32; 2],
    knee: [[f32; 2]; 2],
    foot: [[f32; 2]; 2],
    shoulder: [f32; 2],
    hand: [[f32; 2]; 2],
    head: [f32; 2],
}

/// The pose at phase `k` of 8 of a walk; `wade` 0..1 lifts the knees higher and slows the swing.
fn walk(k: u32, height: f32, wade: f32) -> Pose {
    let s = height / 1.7;
    let a = (k % 8) as f32 / 8.0 * std::f32::consts::TAU;
    let stride = 0.34 * s * (1.0 - 0.35 * wade);
    let lift = (0.07 + 0.22 * wade) * s;
    let leg = |off: f32| -> ([f32; 2], [f32; 2]) {
        let p = a + off;
        let fx = stride * p.sin();
        let fy = lift * (p.cos()).max(0.0);
        let kx = fx * 0.5 + 0.06 * s + 0.12 * wade * s * p.cos().max(0.0);
        let ky = 0.48 * s + fy * 0.8;
        ([kx, ky], [fx, fy])
    };
    let (k0, f0) = leg(0.0);
    let (k1, f1) = leg(std::f32::consts::PI);
    let bob = 0.025 * s * (2.0 * a).cos();
    let hip = [0.0, 0.92 * s + bob];
    let shoulder = [0.04 * s, 1.42 * s + bob];
    let arm = |off: f32| {
        let p = a + off;
        [
            shoulder[0] - 0.3 * s * p.sin() * (1.0 - wade * 0.5) + 0.1 * wade * s,
            0.86 * s + bob + 0.04 * s * p.cos().abs() + 0.2 * wade * s,
        ]
    };
    Pose {
        hip,
        knee: [k0, k1],
        foot: [f0, f1],
        shoulder,
        hand: [arm(std::f32::consts::PI), arm(0.0)],
        head: [0.07 * s, 1.6 * s + bob],
    }
}

/// Where a person stands and how they're drawn on the square.
pub struct Place {
    /// the feet's midpoint on the square (texels), texels a metre, facing right (+1) or left (-1)
    pub at: [f32; 2],
    pub scale: f32,
    pub facing: f32,
    /// the water's surface above the feet (m; 0 dry), and the wind across (0..1, blowing to the left)
    pub water: f32,
    pub wind: f32,
}

impl Place {
    fn p(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.at[0] + q[0] * self.scale * self.facing,
            self.at[1] - q[1] * self.scale,
        ]
    }
    fn poly(&self, q: &[[f32; 2]]) -> Vec<[f32; 2]> {
        q.iter().map(|&v| self.p(v)).collect()
    }
}

/// Corner-cutting (Chaikin's): a polygon's corners rounded off, `n` times.
pub fn smooth(pts: &[[f32; 2]], n: usize, closed: bool) -> Vec<[f32; 2]> {
    let mut p = pts.to_vec();
    for _ in 0..n {
        let m = p.len();
        let mut q = Vec::with_capacity(m * 2);
        let last = if closed { m } else { m - 1 };
        if !closed {
            q.push(p[0]);
        }
        for i in 0..last {
            let (a, b) = (p[i], p[(i + 1) % m]);
            q.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
            q.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
        }
        if !closed {
            q.push(p[m - 1]);
        }
        p = q;
    }
    p
}

/// A tube along `pts` (a limb through its joints), `w[i]` wide at each, with round ends: its outline.
pub fn tube(pts: &[[f32; 2]], w: &[f32]) -> Vec<[f32; 2]> {
    let n = pts.len();
    let normal = |i: usize| {
        let (a, b) = if i == 0 {
            (pts[0], pts[1])
        } else if i == n - 1 {
            (pts[n - 2], pts[n - 1])
        } else {
            (pts[i - 1], pts[i + 1])
        };
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-5);
        [-d[1] / l, d[0] / l]
    };
    let mut left = Vec::new();
    let mut right = Vec::new();
    for i in 0..n {
        let m = normal(i);
        let h = w[i] * 0.5;
        left.push([pts[i][0] + m[0] * h, pts[i][1] + m[1] * h]);
        right.push([pts[i][0] - m[0] * h, pts[i][1] - m[1] * h]);
    }
    let cap = |c: [f32; 2], m: [f32; 2], h: f32, sign: f32| -> Vec<[f32; 2]> {
        (1..6)
            .map(|k| {
                let a = std::f32::consts::PI * k as f32 / 6.0;
                let t = [m[1] * sign, -m[0] * sign];
                let (ca, sa) = (a.cos(), a.sin());
                [
                    c[0] + (m[0] * ca + t[0] * sa) * h,
                    c[1] + (m[1] * ca + t[1] * sa) * h,
                ]
            })
            .collect()
    };
    let mut out = left.clone();
    out.extend(cap(pts[n - 1], normal(n - 1), w[n - 1] * 0.5, 1.0));
    out.extend(right.iter().rev());
    let m0 = normal(0);
    out.extend(cap(pts[0], [-m0[0], -m0[1]], w[0] * 0.5, 1.0));
    out
}

/// One part of a figure drawn over what is behind it: the gelatine scraped clean inside its outline (the
/// draughtsman draws only what shows), the aniline laid in, the contour inked.
pub fn part(sq: &mut Square, poly: &[[f32; 2]], ink: &Ink, line: f32, hand: &mut Hand) {
    sq.clear_poly(poly, 1.0);
    sq.wash(poly, ink);
    sq.outline(poly, line, hand);
}

/// A person at phase `k`, wading as deep as `place.water`, the umbrella `ub` (tilt into the wind, and
/// turned inside out 0..1).
pub fn person(sq: &mut Square, look: &Look, place: &Place, k: u32, ub: (f32, f32)) {
    let wade = (place.water / 0.35).clamp(0.0, 1.0);
    let pose = walk(k, look.height, wade);
    let s = look.height / 1.7;
    let mut hand = Hand::new(look.seed.wrapping_mul(97).wrapping_add(k));
    let line = (0.011 * place.scale).clamp(0.7, 1.8);
    let w = |t: f32| t * s;
    // the far arm, behind everything
    arm(sq, look, place, &pose, 0, s, line, &mut hand);
    for n in [1usize, 0] {
        leg(sq, look, place, &pose, n, s, line, &mut hand);
    }
    // the coat: an A-line raincoat to the knee, its hem flapping in the wind
    let (sh, hip) = (pose.shoulder, pose.hip);
    let flap = place.wind * 0.16 * s;
    let swing = 0.04 * s * ((k as f32) * 0.785).sin();
    let coat = [
        [sh[0] - w(0.13), sh[1] - w(0.03)],
        [sh[0] - w(0.05), sh[1] + w(0.05)],
        [sh[0] + w(0.06), sh[1] + w(0.04)],
        [sh[0] + w(0.13), sh[1] - w(0.12)],
        [hip[0] + w(0.11), hip[1] + w(0.12)],
        [hip[0] + w(0.12), hip[1] + w(0.02)],
        [hip[0] + w(0.18) + swing, hip[1] - w(0.36)],
        [
            hip[0] - w(0.2) - flap + swing,
            hip[1] - w(0.38) + flap * 0.4,
        ],
        [hip[0] - w(0.14), hip[1] + w(0.04)],
        [hip[0] - w(0.12), hip[1] + w(0.16)],
    ];
    let cp = place.poly(&smooth(&coat, 2, true));
    let mut ci = Ink::new(look.coat, 1.0, look.seed + 3);
    ci.angle = 1.4;
    part(sq, &cp, &ci, line * 1.1, &mut hand);
    // the coat's front edge and belt, a fold
    sq.ink(
        &[
            place.p([hip[0] + w(0.02), hip[1] + w(0.06)]),
            place.p([hip[0] + w(0.16), hip[1] + w(0.05)]),
        ],
        line * 0.8,
        &mut hand,
    );
    head(sq, look, place, &pose, s, line, &mut hand);
    arm(sq, look, place, &pose, 1, s, line, &mut hand);
    if let Some(c) = look.umbrella {
        umbrella(sq, place, pose.hand[1], s, c, ub, &mut hand);
    }
}

#[allow(clippy::too_many_arguments)] // a figure's part: the square, the figure and its pose, which, and the pen
fn leg(
    sq: &mut Square,
    look: &Look,
    place: &Place,
    pose: &Pose,
    n: usize,
    s: f32,
    line: f32,
    hand: &mut Hand,
) {
    let w = |t: f32| t * s;
    let (knee, foot) = (pose.knee[n], pose.foot[n]);
    let ankle = [foot[0], foot[1] + w(0.07)];
    let dim = if n == 1 { 1.3 } else { 1.0 };
    let mut li = Ink::new(look.legs, 0.9 * dim, look.seed + 11);
    li.angle = 1.5;
    let lp = place.poly(&tube(&[pose.hip, knee, ankle], &[w(0.16), w(0.12), w(0.1)]));
    part(sq, &lp, &li, line, hand);
    let boot_top: f32 = match look.feet {
        Feet::Shoes => 0.0,
        Feet::Wellies => 0.4,
        Feet::Covers => 0.72,
        Feet::Waders => 1.3,
    } * s;
    let shoe = [
        [foot[0] - w(0.06), foot[1]],
        [foot[0] + w(0.21), foot[1]],
        [foot[0] + w(0.17), foot[1] + w(0.07)],
        [foot[0] + w(0.02), foot[1] + w(0.1)],
        [foot[0] - w(0.07), foot[1] + w(0.08)],
    ];
    let shoe = place.poly(&smooth(&shoe, 1, true));
    if boot_top > 0.0 {
        // the boot up the leg to its top (past the knee for the overshoes, to the chest for waders)
        let bi = Ink::new(look.boots, 1.0 * dim, look.seed + 13);
        let mut pts = vec![ankle];
        let mut ws = vec![w(0.13)];
        if boot_top > knee[1] {
            pts.push(knee);
            ws.push(w(0.15));
            let f = ((boot_top - knee[1]) / (pose.hip[1] - knee[1]).max(0.01)).min(1.3);
            pts.push([
                knee[0] + (pose.hip[0] - knee[0]) * f,
                knee[1] + (pose.hip[1] - knee[1]) * f,
            ]);
            ws.push(w(0.19));
        } else {
            let f = ((boot_top - ankle[1]) / (knee[1] - ankle[1]).max(0.01)).clamp(0.1, 1.0);
            pts.push([
                ankle[0] + (knee[0] - ankle[0]) * f,
                ankle[1] + (knee[1] - ankle[1]) * f,
            ]);
            ws.push(w(0.15));
        }
        let bp = place.poly(&tube(&pts, &ws));
        part(sq, &bp, &bi, line, hand);
        part(
            sq,
            &shoe,
            &Ink::new(look.boots, 1.3 * dim, look.seed + 14),
            line,
            hand,
        );
    } else {
        part(sq, &shoe, &Ink::new(aniline::DARK, 1.0, 5), line, hand);
    }
}

#[allow(clippy::too_many_arguments)] // a figure's part: the square, the figure and its pose, which, and the pen
fn arm(
    sq: &mut Square,
    look: &Look,
    place: &Place,
    pose: &Pose,
    n: usize,
    s: f32,
    line: f32,
    hand: &mut Hand,
) {
    let w = |t: f32| t * s;
    let h = pose.hand[n];
    let sh = pose.shoulder;
    let elbow = [
        (sh[0] + h[0]) * 0.5 - w(0.04),
        (sh[1] + h[1]) * 0.5 + w(0.02),
    ];
    let ap = place.poly(&tube(
        &[[sh[0] - w(0.03), sh[1] - w(0.04)], elbow, h],
        &[w(0.12), w(0.1), w(0.085)],
    ));
    let ink = Ink::new(
        look.coat,
        if n == 0 { 1.35 } else { 1.05 },
        look.seed + 4 + n as u32,
    );
    part(sq, &ap, &ink, line, hand);
    let fist = place.p(h);
    let r = w(0.045) * place.scale;
    let fp: Vec<[f32; 2]> = (0..8)
        .map(|i| {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            [fist[0] + a.cos() * r, fist[1] + a.sin() * r]
        })
        .collect();
    part(
        sq,
        &fp,
        &Ink::new(aniline::FLESH, 0.8, 7).flat(),
        line * 0.8,
        hand,
    );
}

#[allow(clippy::too_many_arguments)] // a figure's part: the square, the figure and its pose, and the pen
fn head(
    sq: &mut Square,
    look: &Look,
    place: &Place,
    pose: &Pose,
    s: f32,
    line: f32,
    hand: &mut Hand,
) {
    let w = |t: f32| t * s;
    let (hx, hy) = (pose.head[0], pose.head[1]);
    // the neck, then a profile: crown, brow, nose, lips, chin, jaw, nape
    let neck = place.poly(&tube(
        &[[hx - w(0.03), hy - w(0.2)], [hx - w(0.01), hy - w(0.06)]],
        &[w(0.08), w(0.08)],
    ));
    part(
        sq,
        &neck,
        &Ink::new(aniline::FLESH, 0.9, look.seed + 8),
        line,
        hand,
    );
    let prof = [
        [hx - w(0.1), hy + w(0.04)],
        [hx - w(0.06), hy + w(0.12)],
        [hx + w(0.04), hy + w(0.13)],
        [hx + w(0.1), hy + w(0.06)],
        [hx + w(0.11), hy + w(0.02)],
        [hx + w(0.14), hy - w(0.01)],
        [hx + w(0.1), hy - w(0.03)],
        [hx + w(0.11), hy - w(0.06)],
        [hx + w(0.06), hy - w(0.11)],
        [hx - w(0.03), hy - w(0.1)],
        [hx - w(0.1), hy - w(0.03)],
    ];
    let hp = place.poly(&smooth(&prof, 1, true));
    part(
        sq,
        &hp,
        &Ink::new(aniline::FLESH, 0.9, look.seed + 9),
        line,
        hand,
    );
    // a cheek's blush, an eye
    sq.dab(
        place.p([hx + w(0.05), hy - w(0.04)]),
        w(0.025) * place.scale,
        &Ink::new(aniline::FUCHSINE, 0.35, 3).flat(),
    );
    let eye = place.p([hx + w(0.065), hy + w(0.02)]);
    sq.segment(eye, [eye[0] + 0.4, eye[1] + 0.2], line * 1.2, 0.9);
    if look.hat {
        let hat = [
            [hx - w(0.16), hy + w(0.06)],
            [hx + w(0.17), hy + w(0.07)],
            [hx + w(0.09), hy + w(0.1)],
            [hx + w(0.08), hy + w(0.2)],
            [hx - w(0.02), hy + w(0.23)],
            [hx - w(0.1), hy + w(0.19)],
            [hx - w(0.1), hy + w(0.1)],
        ];
        let p = place.poly(&smooth(&hat, 1, true));
        part(
            sq,
            &p,
            &Ink::new(aniline::DARK, 1.0, look.seed + 15),
            line,
            hand,
        );
    } else {
        let hair = [
            [hx - w(0.12), hy - w(0.06)],
            [hx - w(0.11), hy + w(0.08)],
            [hx - w(0.03), hy + w(0.15)],
            [hx + w(0.08), hy + w(0.12)],
            [hx + w(0.03), hy + w(0.07)],
            [hx - w(0.04), hy + w(0.05)],
            [hx - w(0.06), hy - w(0.04)],
        ];
        let p = place.poly(&smooth(&hair, 1, true));
        part(
            sq,
            &p,
            &Ink::new(aniline::BROWN, 1.3, look.seed + 17),
            line,
            hand,
        );
    }
}

/// An umbrella held up in the near hand: its canopy leaning into the wind by `ub.0` (radians), turned inside
/// out by `ub.1`.
fn umbrella(
    sq: &mut Square,
    place: &Place,
    grip: [f32; 2],
    s: f32,
    c: [f32; 3],
    ub: (f32, f32),
    hand: &mut Hand,
) {
    let (tilt, inside_out) = ub;
    let shaft = 0.85 * s;
    let top = [grip[0] + tilt.sin() * shaft, grip[1] + tilt.cos() * shaft];
    let r = 0.52 * s;
    // the canopy's curve: a dome that flattens and turns up as the wind takes it
    let sag = 0.3 * s * (1.0 - 2.2 * inside_out);
    let line = (0.011 * place.scale).clamp(0.7, 1.8);
    let mut pts = Vec::new();
    for i in 0..=12 {
        let f = i as f32 / 12.0 * 2.0 - 1.0;
        let along = [tilt.cos() * f * r, -tilt.sin() * f * r];
        // the scallops between the ribs
        let rib = if i % 2 == 0 { 0.0 } else { 0.035 * s };
        let drop = sag * f * f + (1.0 - f * f) * 0.0 - rib;
        pts.push([
            top[0] + along[0] - tilt.sin() * drop,
            top[1] + along[1] - tilt.cos() * drop,
        ]);
    }
    let canopy = place.poly(&pts);
    let mut ci = Ink::new(c, 1.0, 51);
    ci.angle = 0.2;
    ci.pool = 1.0;
    sq.ink(
        &[place.p(grip), place.p([top[0], top[1] + 0.06 * s])],
        line,
        hand,
    );
    part(sq, &canopy, &ci, line, hand);
    for i in (0..=12).step_by(3) {
        sq.ink(&[place.p(top), place.p(pts[i])], line * 0.6, hand);
    }
    sq.ink(
        &[
            place.p(top),
            place.p([
                top[0] + tilt.sin() * 0.08 * s,
                top[1] + tilt.cos() * 0.08 * s,
            ]),
        ],
        line,
        hand,
    );
}

/// The water over a figure's feet: the aniline water washed over its legs to the surface, and the ring the
/// legs make in it, in ink.
pub fn wade_over(sq: &mut Square, place: &Place, half_width: f32, k: u32) {
    if place.water <= 0.01 {
        return;
    }
    let s = place.scale;
    let y = place.at[1] - place.water * s;
    let x0 = place.at[0] - half_width * s;
    let x1 = place.at[0] + half_width * s;
    let poly = [
        [x0, y],
        [x1, y],
        [x1, place.at[1] + 2.0],
        [x0, place.at[1] + 2.0],
    ];
    let mut wi = Ink::new(crate::figure::aniline::WATER, 1.1, 77 + k);
    wi.angle = 0.0;
    wi.pool = 0.0;
    sq.wash(&poly, &wi);
    let mut hand = Hand::new(k * 13 + 5);
    let wob = 0.04 * s;
    let pts: Vec<[f32; 2]> = (0..7)
        .map(|i| {
            let f = i as f32 / 6.0;
            [
                x0 - 0.1 * s + (x1 - x0 + 0.2 * s) * f,
                y + wob * ((f * 9.0 + k as f32).sin()),
            ]
        })
        .collect();
    sq.ink(&pts, 0.9, &mut hand);
}

/// A pigeon at phase `k`: pecking on the ground (`flying` false; two drawings) or on the wing (four).
pub fn pigeon(
    sq: &mut Square,
    at: [f32; 2],
    scale: f32,
    facing: f32,
    k: u32,
    flying: bool,
    seed: u32,
) {
    let s = scale * 0.32;
    let p = |q: [f32; 2]| [at[0] + q[0] * s * facing, at[1] - q[1] * s];
    let mut hand = Hand::new(seed * 7 + k);
    let peck = if !flying && k % 2 == 1 { 0.12 } else { 0.0 };
    let body = [
        [-0.45, 0.25],
        [-0.1, 0.48],
        [0.3, 0.45],
        [0.42, 0.3],
        [0.2, 0.12],
        [-0.2, 0.15],
    ];
    let bp: Vec<[f32; 2]> = body.iter().map(|&q| p(q)).collect();
    sq.wash(&bp, &Ink::new(aniline::GREY, 1.1, seed));
    let head = p([0.42, 0.55 - peck * 3.0]);
    sq.dab(
        head,
        0.11 * s,
        &Ink::new(aniline::VIOLET, 1.0, seed + 1).flat(),
    );
    if flying {
        let up = [0.9, 0.35, -0.3, 0.35][(k % 4) as usize];
        let wing = [[-0.1, 0.45], [0.15, 0.45], [-0.25, 0.45 + up]];
        let wp: Vec<[f32; 2]> = wing.iter().map(|&q| p(q)).collect();
        sq.wash(&wp, &Ink::new(aniline::GREY, 1.4, seed + 2));
        sq.outline(&wp, 0.7, &mut hand);
    } else {
        sq.ink(&[p([0.0, 0.14]), p([0.0, 0.0])], 0.6, &mut hand);
        sq.ink(&[p([0.12, 0.14]), p([0.14, 0.0])], 0.6, &mut hand);
    }
    sq.outline(&bp, 0.7, &mut hand);
}
