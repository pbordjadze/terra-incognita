//! The harvester, drawn as McCay drew people: a body with weight that leans into the sweep, braces against
//! the pole and swings through after it, her gomesi's skirt swishing a beat behind. `Body` is that body's
//! motion (springs: the basket follows the hand quickly, the lean overshoots a little, the skirt lags and
//! sways); `draw` inks her from behind, facing the lake, in curves of one pen movement each.
//!
//! Her own frame: `k` pixels a metre at her distance, x right and y up from her feet, in metres.

use crate::ink::{inside, Pen, Sheet};
use std::f64::consts::PI;

/// Where she stands (m across, m out).
pub const AT: [f64; 2] = [-0.9, 5.2];
/// Her shoulders above her feet when upright (m).
const SHOULDER: f64 = 1.3;

/// Her motion: where the basket is (m, from her shoulders), the lean of her body (rad, + to the right),
/// her skirt's swing, each with its speed.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub basket: [f64; 2],
    pub basket_v: [f64; 2],
    pub lean: f64,
    pub lean_v: f64,
    pub skirt: f64,
    pub skirt_v: f64,
}

impl Default for Body {
    fn default() -> Self {
        Body {
            basket: REST,
            basket_v: [0.0; 2],
            lean: 0.0,
            lean_v: 0.0,
            skirt: 0.0,
            skirt_v: 0.0,
        }
    }
}

/// Where the basket rests when nobody sweeps: up at her right, the pole on her shoulder.
const REST: [f64; 2] = [0.8, 0.85];

/// A damped spring's step toward `to`: `w` its speed (rad/s), `z` its damping.
fn spring(x: &mut f64, v: &mut f64, to: f64, w: f64, z: f64, dt: f64) {
    // in small steps, velocity first (semi-implicit), so a stiff spring stays stable at any frame rate
    let n = (dt / 0.004).ceil().clamp(1.0, 20.0) as usize;
    let h = dt / n as f64;
    for _ in 0..n {
        let a = w * w * (to - *x) - 2.0 * z * w * *v;
        *v += a * h;
        *x += *v * h;
    }
}

impl Body {
    /// The sheet's pixels to her frame and back.
    pub fn frame(sheet: &Sheet) -> ([f64; 2], f64) {
        (sheet.px([AT[0], 0.0, AT[1]]), sheet.scale(AT[1]))
    }

    /// The basket's mouth on the sheet now (px).
    pub fn mouth(&self, sheet: &Sheet) -> [f64; 2] {
        let (foot, k) = Body::frame(sheet);
        [
            foot[0] + self.basket[0] * k,
            foot[1] - (self.basket[1] + SHOULDER) * k,
        ]
    }

    /// One step: the basket's mouth (px) where a hand holds it, or none to rest it; `t` for her breath.
    pub fn step(&mut self, sheet: &Sheet, to: Option<[f64; 2]>, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.05);
        let (foot, k) = Body::frame(sheet);
        let target = match to {
            Some(p) => [(p[0] - foot[0]) / k, (foot[1] - p[1]) / k - SHOULDER],
            None => [
                REST[0] + 0.05 * (t * 0.6).sin(),
                REST[1] + 0.03 * (t * 0.9).sin(),
            ],
        };
        // the pole is only so long: past it, the basket stays at the pole's end
        let target = reach(target, 3.6);
        for i in 0..2 {
            spring(
                &mut self.basket[i],
                &mut self.basket_v[i],
                target[i],
                22.0,
                0.8,
                dt,
            );
        }
        // she leans toward the basket and a little after it as it swings, and overshoots when it stops
        let lean_to = (self.basket[0] * 0.09 + self.basket_v[0] * 0.018).clamp(-0.32, 0.32)
            + 0.015 * (t * 0.7).sin();
        spring(&mut self.lean, &mut self.lean_v, lean_to, 9.0, 0.42, dt);
        let skirt_to = (-self.lean * 0.5 - self.basket_v[0] * 0.025).clamp(-0.4, 0.4);
        spring(&mut self.skirt, &mut self.skirt_v, skirt_to, 6.0, 0.25, dt);
        let all = [
            self.basket[0],
            self.basket[1],
            self.lean,
            self.skirt,
            self.basket_v[0],
            self.basket_v[1],
            self.lean_v,
            self.skirt_v,
        ];
        if all.iter().any(|x| !x.is_finite()) {
            *self = Body::default();
        }
    }
}
/// A point no farther than `r` from her shoulders.
fn reach(p: [f64; 2], r: f64) -> [f64; 2] {
    let l = (p[0] * p[0] + p[1] * p[1]).sqrt();
    if l > r && l.is_finite() {
        [p[0] * r / l, p[1] * r / l]
    } else if l.is_finite() {
        p
    } else {
        REST
    }
}

/// Her frame on the sheet: metres from her feet to pixels.
struct Her {
    foot: [f64; 2],
    k: f64,
}

impl Her {
    fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [self.foot[0] + p[0] * self.k, self.foot[1] - p[1] * self.k]
    }
    fn all<const N: usize>(&self, p: [[f64; 2]; N]) -> [[f64; 2]; N] {
        p.map(|q| self.px(q))
    }
}

/// `p` turned by `a` (rad, clockwise on the sheet: + leans right) about `o`.
fn turn(p: [f64; 2], o: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = (a.sin(), a.cos());
    let d = [p[0] - o[0], p[1] - o[1]];
    [o[0] + d[0] * c + d[1] * s, o[1] - d[0] * s + d[1] * c]
}

/// The joints of her body for this lean (her frame, m).
struct Joints {
    hip: [f64; 2],
    neck: [f64; 2],
    head: [f64; 2],
    sh: [[f64; 2]; 2],
    /// the torso's lean
    a: f64,
}

fn joints(b: &Body) -> Joints {
    let hip = turn([0.0, 0.9], [0.0, 0.0], b.lean * 0.45);
    let a = b.lean;
    let neck = turn([hip[0], hip[1] + 0.45], hip, a);
    let head = turn([hip[0], hip[1] + 0.62], hip, a * 1.1);
    let sh = [
        turn([hip[0] - 0.21, hip[1] + 0.4], hip, a),
        turn([hip[0] + 0.21, hip[1] + 0.4], hip, a),
    ];
    Joints {
        hip,
        neck,
        head,
        sh,
        a,
    }
}

/// Inks her and her basket.
pub fn draw(pen: &mut Pen, sheet: &Sheet, b: &Body) {
    let (foot, k) = Body::frame(sheet);
    let her = Her { foot, k };
    let j = joints(b);
    // the water round her ankles first, so her skirt lies over it
    pen.ellipse(foot, 0.42 * k, 0.05 * k, 0.8);
    pen.ellipse(
        [foot[0] - 0.05 * k, foot[1] + 0.01 * k],
        0.66 * k,
        0.08 * k,
        0.5,
    );
    skirt(pen, &her, &j, b);
    bodice(pen, &her, &j);
    head(pen, &her, &j);
    arms_and_pole(pen, &her, &j, b);
}

/// The skirt: from the sash to the water, wider at the hem, the hem swinging a beat behind her.
fn skirt(pen: &mut Pen, her: &Her, j: &Joints, b: &Body) {
    let w = [j.hip[0] - 0.19, j.hip[0] + 0.19];
    let swing = b.skirt * 0.35;
    let hem = [-0.3 + swing, 0.3 + swing];
    let l = her.all([
        [w[0], j.hip[1]],
        [w[0] - 0.05 + swing * 0.3, 0.5],
        [hem[0], 0.04],
    ]);
    let r = her.all([
        [w[1], j.hip[1]],
        [w[1] + 0.06 + swing * 0.3, 0.5],
        [hem[1], 0.04],
    ]);
    pen.flow(&l, 1.7);
    pen.flow(&r, 1.7);
    // the hem in the water: a gathered, wavering edge
    let mut h = Vec::with_capacity(9);
    for i in 0..=8 {
        let u = i as f64 / 8.0;
        let x = hem[0] + (hem[1] - hem[0]) * u;
        h.push(her.px([x, 0.04 + 0.025 * (u * PI * 4.0).sin().abs()]));
    }
    pen.flow(&h, 1.2);
    // folds from the sash, following the swing
    for f in [-0.55, -0.1, 0.35, 0.7] {
        let top = [j.hip[0] + f * 0.17, j.hip[1] - 0.06];
        let mid = [top[0] + f * 0.04 + swing * 0.25, 0.45];
        let bot = [f * 0.3 + swing, 0.1];
        pen.flow(&her.all([top, mid, bot]), 0.7);
    }
    // the shaded side (the light low behind her left shoulder): close hatching down the right of the skirt
    let poly = [
        her.px([j.hip[0] + 0.02, j.hip[1] - 0.04]),
        her.px([w[1], j.hip[1]]),
        her.px([w[1] + 0.06 + swing * 0.3, 0.5]),
        her.px([hem[1], 0.04]),
        her.px([0.05 + swing, 0.06]),
    ];
    let lo = [
        poly.iter().map(|p| p[0]).fold(f64::MAX, f64::min),
        poly.iter().map(|p| p[1]).fold(f64::MAX, f64::min),
    ];
    let hi = [
        poly.iter().map(|p| p[0]).fold(f64::MIN, f64::max),
        poly.iter().map(|p| p[1]).fold(f64::MIN, f64::max),
    ];
    pen.hatch(lo, hi, 1.25 + j.a, 1.3, &|p| inside(&poly, p));
}

/// The bodice and the gomesi's high pointed sleeves, and the sash tied at her hip.
fn bodice(pen: &mut Pen, her: &Her, j: &Joints) {
    let (l, r) = (j.sh[0], j.sh[1]);
    let up = turn([0.0, 0.17], [0.0, 0.0], j.a);
    for (s, side) in [(l, -1.0), (r, 1.0)] {
        // the sleeve: rising to a point above the shoulder, then down to the upper arm
        let out = turn([side * 0.09, 0.0], [0.0, 0.0], j.a);
        let peak = [s[0] + up[0] + out[0] * 0.3, s[1] + up[1]];
        let inner = [s[0] - out[0] * 0.9, s[1] + 0.02];
        let low = [s[0] + out[0] * 1.2, s[1] - 0.18];
        pen.flow(
            &her.all([inner, peak, [s[0] + out[0] * 1.3, s[1] - 0.02], low]),
            1.6,
        );
    }
    // the back of the bodice to the waist
    let waist = [j.hip[0], j.hip[1] + 0.02];
    for side in [-1.0, 1.0] {
        let s = if side < 0.0 { l } else { r };
        let w = turn([waist[0] + side * 0.18, waist[1]], j.hip, j.a);
        pen.flow(
            &her.all([
                [s[0], s[1] - 0.15],
                [(s[0] + w[0]) * 0.5 + side * 0.01, (s[1] + w[1]) * 0.5],
                w,
            ]),
            1.5,
        );
    }
    // the sash: a wide band at the waist and its knot at the left hip, the ends hanging
    for d in [-0.04, 0.04] {
        let a = turn([j.hip[0] - 0.2, j.hip[1] + d], j.hip, j.a);
        let m = turn([j.hip[0], j.hip[1] + d - 0.01], j.hip, j.a);
        let b = turn([j.hip[0] + 0.2, j.hip[1] + d], j.hip, j.a);
        pen.flow(&her.all([a, m, b]), 1.3);
    }
    let knot = turn([j.hip[0] - 0.15, j.hip[1]], j.hip, j.a);
    pen.ellipse(her.px(knot), 0.035 * her.k, 0.03 * her.k, 1.2);
    pen.flow(
        &her.all([
            knot,
            [knot[0] - 0.05, knot[1] - 0.12],
            [knot[0] - 0.03, knot[1] - 0.25],
        ]),
        0.9,
    );
    pen.flow(
        &her.all([
            knot,
            [knot[0] + 0.02, knot[1] - 0.13],
            [knot[0] + 0.05, knot[1] - 0.22],
        ]),
        0.9,
    );
    // the neckline seen from behind
    pen.flow(
        &her.all([
            [l[0] + 0.1, l[1] + 0.02],
            [j.neck[0], j.neck[1] - 0.03],
            [r[0] - 0.1, r[1] + 0.02],
        ]),
        1.0,
    );
}

/// Her head from behind: the wrap's round, its folds and the knot at the nape.
fn head(pen: &mut Pen, her: &Her, j: &Joints) {
    let c = her.px(j.head);
    let (rx, ry) = (0.105 * her.k, 0.12 * her.k);
    pen.ellipse(c, rx, ry, 1.7);
    // the neck between the collar and the wrap, dark
    let n0 = her.px(j.neck);
    pen.flow(
        &[
            [n0[0] - 0.035 * her.k, n0[1]],
            [c[0] - 0.04 * her.k, c[1] + ry * 0.9],
        ],
        1.4,
    );
    pen.flow(
        &[
            [n0[0] + 0.035 * her.k, n0[1]],
            [c[0] + 0.04 * her.k, c[1] + ry * 0.9],
        ],
        1.4,
    );
    // the wrap's folds wound round, curving with the head
    for i in 0..4 {
        let y = c[1] - ry * (0.6 - i as f64 * 0.33);
        let half = rx * (1.0 - ((y - c[1]) / ry).powi(2)).max(0.0).sqrt();
        pen.flow(
            &[
                [c[0] - half, y + 0.02 * her.k],
                [c[0], y - 0.02 * her.k],
                [c[0] + half, y + 0.03 * her.k],
            ],
            0.7,
        );
    }
    pen.ellipse([c[0] + rx * 0.3, c[1] + ry * 0.75], rx * 0.3, ry * 0.2, 1.2);
}

/// Her arms on the pole, and the pole out to the basket.
fn arms_and_pole(pen: &mut Pen, her: &Her, j: &Joints, b: &Body) {
    let shoulders = [
        (j.sh[0][0] + j.sh[1][0]) * 0.5,
        (j.sh[0][1] + j.sh[1][1]) * 0.5,
    ];
    let mouth = [b.basket[0], b.basket[1] + SHOULDER];
    // the pole passes a hand's breadth in front of her chest, toward the basket
    let d = [mouth[0] - shoulders[0], mouth[1] - (shoulders[1] - 0.15)];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.2);
    let u = [d[0] / l, d[1] / l];
    let grip = [
        shoulders[0] + u[0] * 0.15,
        shoulders[1] - 0.15 + u[1] * 0.15,
    ];
    let hands = [
        [grip[0] - u[0] * 0.2, grip[1] - u[1] * 0.2],
        [grip[0] + u[0] * 0.38, grip[1] + u[1] * 0.38],
    ];
    let butt = [grip[0] - u[0] * 0.55, grip[1] - u[1] * 0.55];
    let r_basket = 0.24;
    let neck = [mouth[0] - u[0] * r_basket, mouth[1] - u[1] * r_basket];
    pen.flow(&her.all([butt, grip, neck]), 2.1);
    // the arms: shoulder, elbow bent down and out, hand on the pole
    for (i, h) in hands.iter().enumerate() {
        let s = j.sh[i];
        let e = elbow(s, *h, if i == 0 { -1.0 } else { 1.0 });
        pen.flow(&her.all([s, e, *h]), 3.0);
        pen.blot(her.px(*h), 0.032 * her.k);
    }
    basket(pen, her, mouth, u);
}

/// Where the elbow is, the upper arm and forearm 0.3 m each, bent to `side`.
fn elbow(s: [f64; 2], h: [f64; 2], side: f64) -> [f64; 2] {
    let d = [h[0] - s[0], h[1] - s[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().clamp(0.05, 0.6);
    let m = [(s[0] + h[0]) * 0.5, (s[1] + h[1]) * 0.5];
    let bend = (0.09 - l * l / 4.0).max(0.0).sqrt();
    let n = [d[1] / l * side, -d[0] / l * side];
    // the elbow drops: whichever side of the arm is lower
    let n = if n[1] > 0.0 { [-n[0], -n[1]] } else { n };
    [m[0] + n[0] * bend, m[1] + n[1] * bend]
}

/// The basket: a round of woven papyrus, its rim drawn twice, the weave crossing it, seen tipped toward us.
fn basket(pen: &mut Pen, her: &Her, mouth: [f64; 2], u: [f64; 2]) {
    let c = her.px(mouth);
    let r = 0.24 * her.k;
    pen.ellipse(c, r, r * 0.72, 1.8);
    pen.ellipse([c[0], c[1] - r * 0.06], r * 0.9, r * 0.6, 0.7);
    let n = [-u[1], -u[0]];
    for m in -3..=3 {
        let o = m as f64 / 3.5 * r * 0.75;
        let a = [
            c[0] + n[0] * o * 0.3 - r * 0.6 * (1.0 - (m as f64 / 3.5).powi(2)).sqrt(),
            c[1] + o * 0.7,
        ];
        let b = [
            c[0] + n[0] * o * 0.3 + r * 0.6 * (1.0 - (m as f64 / 3.5).powi(2)).sqrt(),
            c[1] + o * 0.7,
        ];
        pen.stroke_px(a, b, 0.45);
    }
}
