//! The harvester, drawn as McCay drew people: a pose drawing made whole on every sheet. Her body has weight:
//! it leans into the sweep, her hips shift the other way to balance it, her shoulders turn toward the
//! basket, her head looks after it a moment later, and her skirt swings a beat behind and settles. `Body` is
//! that motion (damped springs, each its own speed); `draw` inks her from behind, facing the lake, each side
//! of her one long line of the pen from shoulder to hem.
//!
//! Her own frame: `k` pixels a metre at her distance, x right and y up from her feet, in metres.

use crate::ink::{inside, Pen, Sheet};
use std::f64::consts::PI;

/// Where she stands (m across, m out).
pub const AT: [f64; 2] = [-0.9, 5.2];
/// Her shoulders above her feet when upright (m).
const SHOULDER: f64 = 1.32;
/// Where the basket rests when nobody sweeps: up at her right, the pole on her shoulder.
const REST: [f64; 2] = [0.8, 0.85];

/// Her motion: where the basket is (m, from her shoulders), and her lean (rad, + right), the shift of her
/// hips (m), the turn of her shoulders and of her head (-1 left .. 1 right), her skirt's swing; each with
/// its speed.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub basket: [f64; 2],
    pub basket_v: [f64; 2],
    pub lean: [f64; 2],
    pub hip: [f64; 2],
    pub turn: [f64; 2],
    pub head: [f64; 2],
    pub skirt: [f64; 2],
    /// her breath and idle weight-shift's clock (s)
    pub t: f64,
}

impl Default for Body {
    fn default() -> Self {
        Body {
            basket: REST,
            basket_v: [0.0; 2],
            lean: [0.0; 2],
            hip: [0.0; 2],
            turn: [0.3, 0.0],
            head: [0.3, 0.0],
            skirt: [0.0; 2],
            t: 0.0,
        }
    }
}

/// A damped spring's step toward `to`: `w` its speed (rad/s), `z` its damping; `s` is [value, speed].
fn spring(s: &mut [f64; 2], to: f64, w: f64, z: f64, dt: f64) {
    // in small steps, speed first (semi-implicit), so a stiff spring stays stable at any frame rate
    let n = (dt / 0.004).ceil().clamp(1.0, 20.0) as usize;
    let h = dt / n as f64;
    for _ in 0..n {
        let a = w * w * (to - s[0]) - 2.0 * z * w * s[1];
        s[1] += a * h;
        s[0] += s[1] * h;
    }
}

impl Body {
    /// Her feet on the sheet (px) and pixels a metre at her distance.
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

    /// One step: the basket's mouth (px) where a hand aims it, or none to rest it.
    pub fn step(&mut self, sheet: &Sheet, to: Option<[f64; 2]>, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.05);
        self.t = t;
        let (foot, k) = Body::frame(sheet);
        // the basket stays on the sheet: her pole swings no farther out than the page
        let to = to.map(|p| {
            let r = 0.3 * k;
            [
                p[0].clamp(r, sheet.size[0] - r),
                p[1].max(r).min(sheet.size[1]),
            ]
        });
        let target = match to {
            Some(p) => [(p[0] - foot[0]) / k, (foot[1] - p[1]) / k - SHOULDER],
            None => [
                REST[0] + 0.05 * (t * 0.6).sin(),
                REST[1] + 0.03 * (t * 0.9).sin(),
            ],
        };
        // the pole is only so long: past it, the basket stays at the pole's end
        let target = reach(target, 3.6);
        spring_pair(&mut self.basket, &mut self.basket_v, target, dt);
        let (bx, vx) = (self.basket[0], self.basket_v[0]);
        // idle, she shifts her weight from one foot to the other every few seconds
        let idle = if to.is_none() {
            0.05 * (t * 0.45).sin().signum() * (t * 0.45).sin().abs().sqrt()
        } else {
            0.0
        };
        // the bend of her body at the waist toward the stroke (her feet stay where they are)
        let lean_to = (bx * 0.12 + vx * 0.03).clamp(-0.4, 0.4) + idle * 0.6;
        spring(&mut self.lean, lean_to, 8.0, 0.4, dt);
        // the hips go the other way to keep her over her feet
        spring(
            &mut self.hip,
            (-self.lean[0] * 0.15 + idle).clamp(-0.07, 0.07),
            7.0,
            0.6,
            dt,
        );
        spring(&mut self.turn, (bx / 1.4).clamp(-1.0, 1.0), 6.0, 0.7, dt);
        // her head follows the basket a moment later, and a little past it
        spring(
            &mut self.head,
            (bx / 1.1 + vx * 0.08).clamp(-1.0, 1.0),
            4.0,
            0.55,
            dt,
        );
        spring(
            &mut self.skirt,
            (-self.lean[0] * 0.5 - vx * 0.04).clamp(-0.35, 0.35),
            5.0,
            0.2,
            dt,
        );
        let all = [
            self.basket[0],
            self.basket[1],
            self.basket_v[0],
            self.basket_v[1],
            self.lean[0],
            self.lean[1],
            self.hip[0],
            self.hip[1],
            self.turn[0],
            self.turn[1],
            self.head[0],
            self.head[1],
            self.skirt[0],
            self.skirt[1],
        ];
        if all.iter().any(|x| !x.is_finite()) {
            *self = Body::default();
        }
    }
}

fn spring_pair(x: &mut [f64; 2], v: &mut [f64; 2], to: [f64; 2], dt: f64) {
    for i in 0..2 {
        let mut s = [x[i], v[i]];
        spring(&mut s, to[i], 22.0, 0.8, dt);
        x[i] = s[0];
        v[i] = s[1];
    }
}

/// A point no farther than `r` from her shoulders.
fn reach(p: [f64; 2], r: f64) -> [f64; 2] {
    let l = (p[0] * p[0] + p[1] * p[1]).sqrt();
    if !l.is_finite() {
        REST
    } else if l > r {
        [p[0] * r / l, p[1] * r / l]
    } else {
        p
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

/// `p` turned by `a` (rad, + leans right) about `o`.
fn turn(p: [f64; 2], o: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = (a.sin(), a.cos());
    let d = [p[0] - o[0], p[1] - o[1]];
    [o[0] + d[0] * c + d[1] * s, o[1] - d[0] * s + d[1] * c]
}

/// Her pose on this sheet, in her frame (m).
struct Pose {
    /// the middle of her hips, and the torso's lean about it
    hip: [f64; 2],
    a: f64,
    /// shoulders, waist and hips each side (left, right), the neck and the head's middle
    sh: [[f64; 2]; 2],
    waist: [[f64; 2]; 2],
    hips: [[f64; 2]; 2],
    neck: [f64; 2],
    head: [f64; 2],
    /// how far her shoulders and head are turned (-1 .. 1), the skirt's swing (m at the hem)
    look: f64,
    swing: f64,
}

fn pose(b: &Body) -> Pose {
    let a = b.lean[0];
    // her feet and hem stay planted: the hips sit over them, tipped a few degrees at most, and the body
    // bends above them, a little at the hips, more at the waist, most through the shoulders
    let hip = [b.hip[0], 0.92];
    let pelvis = (a * 0.12).clamp(-0.06, 0.06);
    let low = |x: f64, y: f64, r: f64| turn([hip[0] + x, hip[1] + y], hip, r);
    let waist_c = low(0.0, 0.1, pelvis);
    let bend = a - pelvis;
    let up = |x: f64, y: f64, r: f64| turn([waist_c[0] + x, waist_c[1] + y], waist_c, pelvis + r);
    // her shoulders twist toward the stroke: narrower as they turn, the stroke's side dropping
    let tw = 0.2 * (1.0 - 0.35 * b.turn[0].abs());
    let lift = 0.06 * b.turn[0] * (0.5 + bend.abs());
    let breath = 0.006 * (b.t * 1.7).sin();
    let shift = 0.04 * b.turn[0];
    Pose {
        hip,
        a: pelvis + bend,
        sh: [
            up(-tw + shift, 0.32 + lift + breath, bend),
            up(tw + shift, 0.32 - lift + breath, bend),
        ],
        waist: [up(-0.12, 0.0, bend * 0.3), up(0.12, 0.0, bend * 0.3)],
        hips: [low(-0.21, -0.08, pelvis), low(0.21, -0.08, pelvis)],
        neck: up(shift, 0.37 + breath, bend),
        head: up(shift + 0.02 * b.head[0], 0.5 + breath, bend * 1.1),
        look: b.head[0],
        swing: b.skirt[0] * 0.3,
    }
}

/// Inks her and her basket.
pub fn draw(pen: &mut Pen, sheet: &Sheet, b: &Body) {
    let (foot, k) = Body::frame(sheet);
    let her = Her { foot, k };
    let p = pose(b);
    // the water round her ankles first, so her skirt lies over it
    let sway = p.swing * 0.4 * k;
    pen.flow(&ripple(foot, sway, 0.42 * k, 0.05 * k), 0.8);
    pen.flow(&ripple(foot, sway * 1.5, 0.68 * k, 0.085 * k), 0.5);
    outline(pen, &her, &p);
    head(pen, &her, &p);
    arms_and_pole(pen, &her, &p, b);
}

/// A ripple ring round her: an open ellipse, its back hidden by her skirt.
fn ripple(c: [f64; 2], dx: f64, rx: f64, ry: f64) -> [[f64; 2]; 7] {
    let mut out = [[0.0; 2]; 7];
    for (i, q) in out.iter_mut().enumerate() {
        let a = PI * (0.0 - 0.15 + 1.3 * i as f64 / 6.0);
        *q = [c[0] + dx + rx * a.cos(), c[1] + ry * a.sin()];
    }
    out
}

/// Her body's outline, each side one line of the pen from the shoulder's point down past the waist and
/// the hip to the hem, the skirt trailing; the sleeves' high points, the sash, the folds and the shade.
fn outline(pen: &mut Pen, her: &Her, p: &Pose) {
    // the hem lies on the water: the cloth swings a little, the edge stays level
    let hem = [[-0.32 + p.swing * 0.5, 0.05], [0.32 + p.swing * 0.6, 0.05]];
    for i in 0..2 {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let knee = [p.hips[i][0] * 0.4 + side * 0.2 + p.swing * 0.6, 0.48];
        let arm = turn([p.sh[i][0], p.sh[i][1] - 0.13], p.hip, 0.0);
        pen.flow(&her.all([arm, p.waist[i], p.hips[i], knee, hem[i]]), 1.8);
        // the gomesi's sleeve: rising to its point above the shoulder and puffed out over the upper arm
        let s = p.sh[i];
        let peak = turn([s[0] + side * 0.02, s[1] + 0.15], s, p.a);
        let inner = [s[0] - side * 0.08, s[1] + 0.015];
        let outer = [s[0] + side * 0.11, s[1] - 0.05];
        pen.flow(&her.all([inner, peak, outer, arm]), 1.6);
    }
    // the hem in the water: a gathered, wavering edge
    let mut h = [[0.0; 2]; 9];
    for (i, q) in h.iter_mut().enumerate() {
        let u = i as f64 / 8.0;
        let x = hem[0][0] + (hem[1][0] - hem[0][0]) * u;
        let y = hem[0][1] + (hem[1][1] - hem[0][1]) * u;
        *q = her.px([x, y + 0.025 * (u * PI * 4.0 + p.swing * 6.0).sin().abs()]);
    }
    pen.flow(&h, 1.2);
    // the sash round her waist, high and wide, its knot at the left hip with the ends hanging and swinging
    let (wl, wr) = (p.waist[0], p.waist[1]);
    for d in [-0.035, 0.035] {
        let m = [(wl[0] + wr[0]) * 0.5, (wl[1] + wr[1]) * 0.5 + d - 0.012];
        pen.flow(
            &her.all([[wl[0] - 0.01, wl[1] + d], m, [wr[0] + 0.01, wr[1] + d]]),
            1.3,
        );
    }
    let knot = [wl[0] + 0.03, wl[1]];
    let tail = p.swing * 0.5;
    pen.flow(
        &her.all([
            knot,
            [knot[0] - 0.06 + tail * 0.5, knot[1] - 0.14],
            [knot[0] - 0.04 + tail, knot[1] - 0.28],
        ]),
        1.0,
    );
    pen.flow(
        &her.all([
            knot,
            [knot[0] + 0.01 + tail * 0.5, knot[1] - 0.13],
            [knot[0] + 0.04 + tail, knot[1] - 0.24],
        ]),
        1.0,
    );
    // folds from the sash, falling with her and trailing as the skirt does
    for f in [-0.6, -0.15, 0.3, 0.7] {
        let top = [p.hip[0] + f * 0.15, p.waist[0][1] - 0.07];
        let mid = [p.hip[0] + f * 0.22 + p.swing * 0.4, 0.45];
        let bot = [f * 0.28 + p.swing * 0.55, 0.1];
        pen.flow(&her.all([top, mid, bot]), 0.6);
    }
    shade(pen, her, p, hem[1]);
}

/// The shaded side: the low light is behind her left shoulder, so her right side is hatched, closer down
/// the skirt, the strokes leaning with her.
fn shade(pen: &mut Pen, her: &Her, p: &Pose, hem: [f64; 2]) {
    let poly = [
        her.px([p.hip[0] + 0.03, p.waist[1][1] - 0.05]),
        her.px(p.waist[1]),
        her.px(p.hips[1]),
        her.px([p.hips[1][0] * 0.4 + 0.2 + p.swing * 0.6, 0.48]),
        her.px(hem),
        her.px([0.06 + p.swing * 0.55, 0.06]),
    ];
    let lo = [
        poly.iter().map(|q| q[0]).fold(f64::MAX, f64::min),
        poly.iter().map(|q| q[1]).fold(f64::MAX, f64::min),
    ];
    let hi = [
        poly.iter().map(|q| q[0]).fold(f64::MIN, f64::max),
        poly.iter().map(|q| q[1]).fold(f64::MIN, f64::max),
    ];
    pen.hatch(lo, hi, 1.3 + p.a * 0.7, 1.25, &|q| inside(&poly, q));
}

/// Her head from behind, turned as far as she looks: the back of the skull and the nape, the headscarf's
/// wound bulk and its knot, and, as she turns, the line of her cheek and the tip of her nose on that side.
fn head(pen: &mut Pen, her: &Her, p: &Pose) {
    let c = p.head;
    let lk = p.look.clamp(-1.0, 1.0);
    let side = if lk >= 0.0 { 1.0 } else { -1.0 };
    // the neck, from the collar up into the skull
    let n = p.neck;
    pen.flow(
        &her.all([[n[0] - 0.04, n[1] - 0.03], [c[0] - 0.045, c[1] - 0.07]]),
        1.3,
    );
    pen.flow(
        &her.all([[n[0] + 0.04, n[1] - 0.03], [c[0] + 0.045, c[1] - 0.07]]),
        1.3,
    );
    // the skull's back and jaw: an egg, wider at the crown
    let skull = [
        [c[0] - 0.095, c[1] + 0.02],
        [c[0] - 0.085, c[1] - 0.06],
        [c[0] - 0.03, c[1] - 0.1],
        [c[0] + 0.03, c[1] - 0.1],
        [c[0] + 0.085, c[1] - 0.06],
        [c[0] + 0.095, c[1] + 0.02],
    ];
    pen.flow(&her.all(skull), 1.6);
    // turned, the cheek shows past the skull's edge on that side, with the ear and the nose's tip
    if lk.abs() > 0.15 {
        let t = lk.abs();
        let e = [c[0] + side * 0.095, c[1] - 0.01];
        let cheek = [
            e,
            [e[0] + side * 0.02 * t, e[1] - 0.04],
            [e[0] + side * 0.035 * t, e[1] - 0.025],
            [e[0] + side * 0.015 * t, e[1] - 0.085],
            [c[0] + side * 0.04, c[1] - 0.105],
        ];
        pen.flow(&her.all(cheek), 1.2);
        let ear = [c[0] + side * 0.07 * (1.0 - 0.4 * t), c[1] - 0.02];
        pen.flow(
            &her.all([
                [ear[0], ear[1] + 0.03],
                [ear[0] + side * 0.02, ear[1]],
                [ear[0], ear[1] - 0.03],
            ]),
            0.9,
        );
    }
    // the headscarf: wound high over the crown, its bulk lifted to one side and back, uneven as cloth is
    let lean = 0.03 * side + 0.02 * lk;
    let w = [
        [c[0] - 0.1, c[1] - 0.005],
        [c[0] - 0.13, c[1] + 0.07],
        [c[0] - 0.08 + lean, c[1] + 0.16],
        [c[0] + 0.01 + lean, c[1] + 0.2],
        [c[0] + 0.1 + lean, c[1] + 0.15],
        [c[0] + 0.125, c[1] + 0.06],
        [c[0] + 0.1, c[1] - 0.01],
    ];
    pen.flow(&her.all(w), 1.8);
    // the cloth's edge across the brow, dipping at the nape
    pen.flow(
        &her.all([
            [c[0] - 0.1, c[1] - 0.005],
            [c[0], c[1] + 0.025],
            [c[0] + 0.1, c[1] - 0.01],
        ]),
        0.9,
    );
    // its folds are gathered into the knot: drawn from the knot down, each a different length
    let knot = [c[0] + lean - side * 0.02, c[1] + 0.175];
    for (dx, dy, bend) in [
        (-0.09, -0.12, 0.02),
        (-0.02, -0.14, -0.015),
        (0.07, -0.1, 0.018),
    ] {
        let end = [knot[0] + dx, knot[1] + dy];
        let mid = [(knot[0] + end[0]) * 0.5 + bend, (knot[1] + end[1]) * 0.5];
        pen.flow(&her.all([knot, mid, end]), 0.65);
    }
    // the knot and its two ends standing up like a bow
    pen.flow(
        &her.all([
            [knot[0] - 0.035, knot[1] - 0.01],
            [knot[0] - 0.06, knot[1] + 0.04],
            [knot[0] - 0.01, knot[1] + 0.02],
        ]),
        1.2,
    );
    pen.flow(
        &her.all([
            [knot[0] + 0.01, knot[1] + 0.02],
            [knot[0] + 0.065, knot[1] + 0.055],
            [knot[0] + 0.04, knot[1] - 0.01],
        ]),
        1.2,
    );
}

/// Her arms on the pole, and the pole out to the basket.
fn arms_and_pole(pen: &mut Pen, her: &Her, p: &Pose, b: &Body) {
    let chest = [
        (p.sh[0][0] + p.sh[1][0]) * 0.5,
        (p.sh[0][1] + p.sh[1][1]) * 0.5 - 0.15,
    ];
    let mouth = [b.basket[0], b.basket[1] + SHOULDER];
    let d = [mouth[0] - chest[0], mouth[1] - chest[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.2);
    let u = [d[0] / l, d[1] / l];
    // the pole passes a hand's breadth in front of her, toward the basket
    let grip = [chest[0] + u[0] * 0.15, chest[1] + u[1] * 0.15];
    let hands = [
        [grip[0] - u[0] * 0.2, grip[1] - u[1] * 0.2],
        [grip[0] + u[0] * 0.4, grip[1] + u[1] * 0.4],
    ];
    let butt = [grip[0] - u[0] * 0.55, grip[1] - u[1] * 0.55];
    let neck = [mouth[0] - u[0] * 0.24, mouth[1] - u[1] * 0.24];
    pen.flow(&her.all([butt, grip, neck]), 2.0);
    // the arms: from under the sleeve, the elbow bent down and out, a fist round the pole
    let near = if u[0] >= 0.0 { 1 } else { 0 };
    for (i, h) in [(1 - near, hands[0]), (near, hands[1])] {
        let s = [p.sh[i][0], p.sh[i][1] - 0.08];
        let e = elbow(s, h);
        // a limb, not a wire: its two edges, the upper arm full and the wrist slight, meeting at the fist
        for side in [-1.0, 1.0] {
            let edge = [
                off(s, e, s, side * 0.045),
                off(s, h, e, side * 0.038),
                off(e, h, h, side * 0.026),
            ];
            pen.flow(&her.all(edge), 1.5);
        }
        let n = [-u[1], u[0]];
        pen.flow(
            &her.all([
                [
                    h[0] - u[0] * 0.035 + n[0] * 0.03,
                    h[1] - u[1] * 0.035 + n[1] * 0.03,
                ],
                [h[0] + n[0] * 0.04, h[1] + n[1] * 0.04],
                [
                    h[0] + u[0] * 0.035 + n[0] * 0.02,
                    h[1] + u[1] * 0.035 + n[1] * 0.02,
                ],
                [
                    h[0] + u[0] * 0.03 - n[0] * 0.02,
                    h[1] + u[1] * 0.03 - n[1] * 0.02,
                ],
            ]),
            1.4,
        );
    }
    basket(pen, her, mouth, u);
}

/// `p` moved `d` (m) square to the line from `a` to `b`.
fn off(a: [f64; 2], b: [f64; 2], p: [f64; 2], d: f64) -> [f64; 2] {
    let v = [b[0] - a[0], b[1] - a[1]];
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
    [p[0] - v[1] / l * d, p[1] + v[0] / l * d]
}

/// Where the elbow is, the upper arm and forearm 0.3 m each, the elbow dropping below the line.
fn elbow(s: [f64; 2], h: [f64; 2]) -> [f64; 2] {
    let d = [h[0] - s[0], h[1] - s[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().clamp(0.05, 0.6);
    let m = [(s[0] + h[0]) * 0.5, (s[1] + h[1]) * 0.5];
    let bend = (0.09 - l * l / 4.0).max(0.0).sqrt();
    let n = [d[1] / l, -d[0] / l];
    let n = if n[1] > 0.0 { [-n[0], -n[1]] } else { n };
    [m[0] + n[0] * bend, m[1] + n[1] * bend]
}

/// The basket: a round of woven papyrus, its rim drawn twice, the weave across it, tipped toward us.
fn basket(pen: &mut Pen, her: &Her, mouth: [f64; 2], u: [f64; 2]) {
    let c = her.px(mouth);
    let r = 0.24 * her.k;
    pen.ellipse(c, r, r * 0.72, 1.8);
    pen.ellipse([c[0], c[1] - r * 0.06], r * 0.88, r * 0.58, 0.7);
    let tilt = u[0] * 0.15;
    for m in -3..=3 {
        let f = m as f64 / 3.5;
        let half = r * 0.62 * (1.0 - f * f).sqrt();
        let y = c[1] + f * r * 0.5;
        pen.stroke_px(
            [c[0] - half, y - half * tilt],
            [c[0] + half, y + half * tilt],
            0.45,
        );
    }
}
