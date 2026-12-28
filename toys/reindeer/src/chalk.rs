//! A stick of chalk on the blackboard, and the cloth. Every mark is a stroke the hand makes: a line of
//! chalk (its width the stick's edge, its pressure how much catches on the board's tooth: the camera
//! shader does the catching), often with a second, lighter pass beside it where the stick rolled. The cloth
//! takes most of a mark off and leaves its ghost (`wipe`). The layers keep chalk as their red channel.
//!
//! And the figures, drawn as a cartoonist drew at speed: a reindeer in eight or nine strokes, a swimmer in
//! five, the boat and its herder, the herders on the shore.

use crate::herd::{At, Deer};
use crate::sim::Rng;
use crate::view::View;
use toy_kit::paint::Painter;

/// A mark: a stroke from `a` to `b` (px), half as wide as `r`, as much chalk as `k`.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub k: f32,
}

/// The hand: it lays marks into a list (to be chalked, or remembered for the cloth).
pub struct Hand<'a> {
    pub marks: &'a mut Vec<Mark>,
    pub rng: Rng,
    /// the stick's half width (px) at the front of the board
    pub r: f32,
}

fn f2(p: [f64; 2]) -> [f32; 2] {
    [p[0] as f32, p[1] as f32]
}

impl Hand<'_> {
    /// One stroke, a little unsteady, with the stick's lighter second pass beside it now and then.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f64, k: f64) {
        if !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite()) {
            return;
        }
        let r = self.r * w as f32;
        let j = f64::from(r) * 0.35;
        let a2 = [a[0] + self.rng.signed() * j, a[1] + self.rng.signed() * j];
        let b2 = [b[0] + self.rng.signed() * j, b[1] + self.rng.signed() * j];
        self.marks.push(Mark {
            a: f2(a2),
            b: f2(b2),
            r,
            k: k as f32,
        });
        if self.rng.unit() < 0.45 {
            let o = f64::from(r) * 1.3;
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-6);
            let n = [-dy / l * o, dx / l * o];
            let s = 0.15 + 0.3 * self.rng.unit();
            self.marks.push(Mark {
                a: f2([a[0] + n[0] + dx * s, a[1] + n[1] + dy * s]),
                b: f2([b[0] + n[0], b[1] + n[1]]),
                r: r * 0.6,
                k: (k * 0.45) as f32,
            });
        }
    }

    /// A stroke through several points.
    pub fn poly(&mut self, pts: &[[f64; 2]], w: f64, k: f64) {
        for s in pts.windows(2) {
            self.line(s[0], s[1], w, k);
        }
    }

    /// A small round mark: a stone, a head, a dot of sand.
    pub fn dot(&mut self, c: [f64; 2], w: f64, k: f64) {
        self.line(c, [c[0] + 0.01, c[1]], w, k);
    }

    /// A little ring of strokes (a stone, a head seen close).
    pub fn ring(&mut self, c: [f64; 2], rad: f64, w: f64, k: f64) {
        let n = 7;
        let ph = self.rng.unit() * 6.3;
        let mut pts = [[0.0; 2]; 8];
        for (i, p) in pts.iter_mut().enumerate() {
            let a = ph + i as f64 / n as f64 * std::f64::consts::TAU;
            *p = [c[0] + rad * a.cos(), c[1] + rad * 0.8 * a.sin()];
        }
        self.poly(&pts, w, k);
    }
}

/// Chalks `marks` into the painter.
pub fn chalk(p: &mut Painter, marks: &[Mark]) {
    for m in marks {
        let k = m.k.clamp(0.0, 1.0);
        p.line(m.a, m.b, m.r, 0.9, [1.0, 1.0, 1.0, k]);
    }
}

/// The cloth over `marks`: it takes off all but a ghost (`keep` of them), a little wider than they were.
pub fn wipe(p: &mut Painter, marks: &[Mark], keep: f32) {
    for m in marks {
        p.line(m.a, m.b, m.r + 1.5, 1.8, [0.0, 0.0, 0.0, 1.0 - keep]);
    }
}

/// The figures are drawn larger than the sound's scale, as a sketch's figures are.
pub const FIG: f64 = 1.6;

/// The screen's way for a world heading (the far shore is up the board, and seen at a slant).
fn way(face: f64) -> [f64; 2] {
    // a heading across the sound is seen foreshortened, at half its length
    [face.cos(), -face.sin() * 0.3]
}

fn at(o: [f64; 2], u: [f64; 2], along: f64, up: f64) -> [f64; 2] {
    [o[0] + u[0] * along, o[1] + u[1] * along - up]
}

/// A reindeer: on land standing or walking, in the water only its back, neck, head and antlers.
pub fn deer(h: &mut Hand, v: &View, d: &Deer, wake: bool) {
    let s = v.px(d.p);
    let k = v.scale(d.p[1]) * d.size * FIG;
    let u = way(d.face);
    // seen end on it is shorter
    let long = 6.5 * k;
    let w = 0.8 * (k / (v.scale(0.0) * FIG)).sqrt();
    if d.at == At::Water {
        swimmer(h, s, u, long, k, w, d, wake);
        return;
    }
    let leg = 4.2 * k;
    let rump = at(s, u, -long, leg);
    let shoulder = at(s, u, long * 0.8, leg + 0.3 * k);
    h.line(rump, shoulder, w * 1.25, 0.95);
    h.line(
        at(rump, u, 0.5 * k, -1.2 * k),
        at(shoulder, u, -0.6 * k, -1.4 * k),
        w,
        0.7,
    );
    // the neck and head, carried low
    let poll = at(shoulder, u, 1.6 * k, 2.2 * k);
    h.line(shoulder, poll, w, 0.9);
    let nose = at(poll, u, 2.0 * k, -1.2 * k);
    h.line(poll, nose, w * 0.9, 0.85);
    antlers(h, poll, u, k, w);
    // the white of its rump
    h.dot(at(rump, u, -0.3 * k, 0.6 * k), w * 1.4, 0.9);
    // the legs, swinging with its stride
    let swing = (d.gait * std::f64::consts::TAU).sin() * (d.speed / 10.0).min(1.0) * 1.6 * k;
    for (i, base) in [rump, shoulder].iter().enumerate() {
        for side in [-1.0, 1.0] {
            let sw = swing * side * if i == 0 { 1.0 } else { -1.0 };
            let top = at(*base, u, side * 0.5 * k, 0.0);
            h.line(top, [top[0] + sw * u[0], top[1] + leg], w * 0.75, 0.8);
        }
    }
}

/// The antlers: a spring doe still carries hers (the bulls have cast theirs): two curved beams, a tine.
/// Seen end on (`spread` 1) the beams part sideways into a lyre; side on they lie one over the other.
fn antlers(h: &mut Hand, poll: [f64; 2], u: [f64; 2], k: f64, w: f64) {
    let spread = 1.0 - u[0].abs();
    for side in [-1.0, 1.0] {
        let x = side * spread * k;
        let b0 = at(
            [poll[0] + 0.5 * x, poll[1]],
            u,
            -0.2 * k + side * 0.4 * k,
            0.4 * k,
        );
        let b1 = at(
            [b0[0] + 1.3 * x, b0[1]],
            u,
            -1.2 * k + side * 0.6 * k,
            2.4 * k,
        );
        let b2 = at([b1[0] - 0.3 * x, b1[1]], u, 0.6 * k, 1.6 * k);
        h.poly(&[b0, b1, b2], w * 0.7, 0.85);
        h.line(
            at(b0, u, 0.0, 1.1 * k),
            at(b0, u, 1.3 * k, 1.5 * k),
            w * 0.6,
            0.75,
        );
    }
}

#[allow(clippy::too_many_arguments)] // a swimmer's few strokes want the deer's whole frame
fn swimmer(
    h: &mut Hand,
    s: [f64; 2],
    u: [f64; 2],
    long: f64,
    k: f64,
    w: f64,
    d: &Deer,
    wake: bool,
) {
    // only its back shows, floating high on its hollow coat: a low hump (wide when seen from behind),
    // the neck stretched forward, the head and antlers
    let back = at(s, u, -long * 0.6, 0.2 * k);
    let withers = at(s, u, long * 0.3, 0.4 * k);
    h.line(back, withers, w * 1.1, 0.85);
    let broad = 1.8 * k * (1.0 - u[0].abs());
    if broad > 0.4 * k {
        h.poly(
            &[
                [s[0] - broad, s[1] + 0.3 * k],
                [s[0] - 0.4 * broad, s[1] - 0.5 * k],
                [s[0] + 0.4 * broad, s[1] - 0.5 * k],
                [s[0] + broad, s[1] + 0.3 * k],
            ],
            w,
            0.8,
        );
    }
    let poll = at(withers, u, 1.4 * k, 1.5 * k);
    h.line(withers, poll, w, 0.95);
    h.line(poll, at(poll, u, 1.8 * k, -0.7 * k), w * 0.9, 0.9);
    antlers(h, poll, u, k, w);
    // the water it pushes: a ripple either side, and the V of its wake behind
    let ripple = 2.0 * k;
    h.line(
        [s[0] - ripple, s[1] + 1.4 * k],
        [s[0] + ripple, s[1] + 1.2 * k],
        w * 0.5,
        0.35,
    );
    if wake && d.speed > 2.0 {
        let tail = at(s, u, -long * 2.4, 0.0);
        let n = [-u[1], u[0]];
        for side in [-1.0, 1.0] {
            let end = [
                tail[0] + n[0] * side * 2.4 * k,
                tail[1] + n[1] * side * 2.4 * k,
            ];
            h.line(back, end, w * 0.55, 0.35);
        }
    }
    if d.circling > 0.0 {
        // a startled one turning: the water broken round it
        h.ring([s[0], s[1] + 0.6 * k], 3.2 * k, w * 0.5, 0.4);
    }
}

/// The boat: a small open boat, its herder at the outboard, and the rope to the lead.
pub fn boat(h: &mut Hand, v: &View, p: [f64; 2], face: f64, lead: Option<[f64; 2]>, bell: f64) {
    let s = v.px(p);
    let k = v.scale(p[1]) * FIG * 1.8;
    let u = way(face);
    let w = 0.8 * (k / (v.scale(0.0) * FIG)).sqrt();
    let long = 5.5 * k + 1.0 * k;
    let bow = at(s, u, long, 0.6 * k);
    let stern = at(s, u, -long, 0.4 * k);
    // across it, foreshortened as the heading is
    let n = [-face.sin(), -face.cos() * 0.3];
    // its beam, seen whole from astern
    let beam = 2.2 * k;
    let side = |sgn: f64| [s[0] + n[0] * beam * sgn, s[1] + n[1] * beam * sgn + 0.6 * k];
    h.poly(&[stern, side(1.0), bow, side(-1.0), stern], w * 0.9, 0.95);
    // the water at its sides, and the thwart across
    h.line(side(-1.15), side(-0.6), w * 0.45, 0.4);
    h.line(side(0.6), side(1.15), w * 0.45, 0.4);
    h.line(
        at(side(-0.8), u, 0.0, 0.3 * k),
        at(side(0.8), u, 0.0, 0.3 * k),
        w * 0.6,
        0.7,
    );
    // the herder, sitting at the stern with a hand on the tiller
    let seat = at(stern, u, 1.5 * k, 0.6 * k);
    let head = at(seat, u, 0.0, 3.0 * k);
    h.line(seat, at(head, u, 0.0, -0.8 * k), w * 1.0, 0.95);
    h.ring(head, 0.65 * k, w * 0.6, 0.9);
    h.line(
        at(seat, u, 0.0, 1.9 * k),
        at(stern, u, -0.8 * k, 0.8 * k),
        w * 0.7,
        0.8,
    );
    // the outboard
    h.line(stern, at(stern, u, -0.9 * k, -1.6 * k), w * 1.1, 0.8);
    if let Some(l) = lead {
        let q = v.px(l);
        h.line(stern, [q[0], q[1] - 2.0 * k], w * 0.45, 0.6);
    }
    if bell < 0.6 {
        // the bell's ringing, as a cartoonist draws a sound: short strokes standing out round it
        let r0 = 3.0 * k + bell * 10.0 * k;
        for i in 0..5 {
            let a = -0.4 - i as f64 * 0.58;
            let c = [head[0] + r0 * a.cos(), head[1] + r0 * a.sin()];
            let e = [c[0] + 2.0 * k * a.cos(), c[1] + 2.0 * k * a.sin()];
            h.line(c, e, w * 0.7, 0.9 * (1.0 - bell));
        }
    }
}

/// A herder on the shore, walking, a stick in hand.
pub fn herder(h: &mut Hand, v: &View, p: [f64; 2], gait: f64) {
    let s = v.px(p);
    let k = v.scale(p[1]) * FIG;
    let w = 0.8 * (k / (v.scale(0.0) * FIG)).sqrt();
    let hip = [s[0], s[1] - 5.0 * k];
    let neck = [s[0] + 0.4 * k, s[1] - 10.0 * k];
    let step = (gait * std::f64::consts::TAU).sin() * 1.6 * k;
    h.line([s[0] - step, s[1]], hip, w * 1.1, 0.9);
    h.line([s[0] + step, s[1]], hip, w * 1.1, 0.9);
    // a long coat to the knee
    h.poly(
        &[
            neck,
            [s[0] - 1.8 * k, s[1] - 3.0 * k],
            [s[0] + 2.0 * k, s[1] - 3.0 * k],
            neck,
        ],
        w * 1.1,
        0.9,
    );
    h.ring([neck[0], neck[1] - 1.5 * k], 1.2 * k, w * 0.9, 0.9);
    let hand = [s[0] + 2.6 * k, s[1] - 6.5 * k];
    h.line([neck[0], neck[1] + 1.0 * k], hand, w * 0.8, 0.85);
    h.line(
        [hand[0] + 0.6 * k, hand[1] - 3.0 * k],
        [hand[0] - 0.3 * k, s[1]],
        w * 0.7,
        0.75,
    );
}
