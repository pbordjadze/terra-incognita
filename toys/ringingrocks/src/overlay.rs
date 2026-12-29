//! What moves in the picture, painted over the photograph each film frame before the film takes it: the
//! man with the hammer, the hammers' strokes, the chips and dust they knock off, the pale bruises a
//! hammer leaves on a ringer, and the recording horn at the edge of the frame, as Dickson's stood in his.
//! Everything is a grey of the colour-blind film: the dark coat near black, the face darker than the eye
//! would see it, the steel and the fresh bruises pale.

use crate::field::{Field, Rock, EYE};
use crate::player::{Player, STROKE};
use toy_kit::paint::Painter;

/// How the screen is laid out for the overlay: sheet pixels and the view's aspect.
#[derive(Clone, Copy)]
pub struct View {
    pub size: [f32; 2],
    pub aspect: f32,
}

impl View {
    /// A world point on the sheet (pixels), and pixels a metre there.
    pub fn at(&self, p: [f32; 3]) -> Option<([f32; 2], f32)> {
        let (uv, f) = Field::project(p, self.aspect)?;
        let th = crate::field::tan_half(self.aspect);
        let scale = self.size[1] / (2.0 * th * f);
        Some(([uv[0] * self.size[0], uv[1] * self.size[1]], scale))
    }
}

fn grey(v: f32, a: f32) -> [f32; 4] {
    [v, v, v, a]
}

/// A mote: a chip of rind or a puff of dust, flying (sheet px, px/s).
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub age: f32,
    pub life: f32,
    pub size: f32,
    /// dust (a soft puff) or a chip (a hard speck)
    pub dust: bool,
}

/// A stroke of a reader's hammer: where it landed (sheet px), when, the scale there, steel or wood.
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub at: [f32; 2],
    pub t: f64,
    pub scale: f32,
    pub steel: bool,
}

/// A bruise on a ringer where the steel struck it (world).
#[derive(Clone, Copy, Debug)]
pub struct Bruise {
    pub p: [f32; 3],
    pub size: f32,
}

/// The man's feet now (world): on his boulder, or between two as he climbs.
pub fn feet(field: &Field, pl: &Player, t: f64) -> [f32; 3] {
    let top = |r: &Rock| [r.c[0] - 0.2, r.c[1] + r.r[1] * 0.92, r.c[2]];
    let here = top(&field.rocks[pl.stand().rock]);
    match pl.climb {
        Some((from, since)) => {
            let a = top(&field.rocks[pl.stands[from].rock]);
            let u = ((t - since) / 1.6).clamp(0.0, 1.0) as f32;
            let e = u * u * (3.0 - 2.0 * u);
            let hop = (u * std::f32::consts::PI * 3.0).sin().abs() * 0.25;
            [
                a[0] + (here[0] - a[0]) * e,
                a[1] + (here[1] - a[1]) * e + hop,
                a[2] + (here[2] - a[2]) * e,
            ]
        }
        None => here,
    }
}

/// The man: legs, coat, collar, face, bowler, the hammer arm swinging at his next rock.
pub fn man(p: &mut Painter, v: &View, field: &Field, pl: &Player, t: f64, steel: bool) {
    let f = feet(field, pl, t);
    let Some((base, s)) = v.at(f) else { return };
    let up = |m: f32, side: f32| [base[0] + side * s, base[1] - m * s];
    // where he's aiming, on the sheet
    let target = pl
        .aim
        .and_then(|k| {
            let r = &field.rocks[k];
            v.at([r.c[0], r.c[1] + r.r[1] * 0.8, r.c[2]])
        })
        .map(|(q, _)| q);
    // how far through the stroke: 0 raised, 1 on the stone, then the rebound
    let phase = ((t - (pl.lands - STROKE)) / STROKE) as f32;
    // the stroke: the hammer comes up (lift), swings down onto the stone (swing), bounces, and is
    // lowered again until the next
    let live = target.is_some() && (0.0..2.4).contains(&phase);
    let (lift, swing) = if !live {
        (0.0, 0.0)
    } else if phase < 0.35 {
        // straight on from a stroke just made, the hammer is already up
        let quick = pl.lands - pl.prev < 0.75;
        (if quick { 1.0 } else { phase / 0.35 }, 0.0)
    } else if phase < 1.0 {
        (1.0, ((phase - 0.35) / 0.65).powi(2))
    } else if phase < 1.5 {
        (1.0, 1.0 - (phase - 1.0) * 1.1)
    } else {
        (
            1.0 - (phase - 1.5) / 0.9,
            0.45 * (1.0 - (phase - 1.5) / 0.9),
        )
    };
    let toward = target
        .map(|q| ((q[0] - base[0]) / s).clamp(-1.0, 1.0))
        .unwrap_or(0.4);
    // he bends toward the stone as he strikes
    let bend = swing * 0.28;
    let hip = up(0.92 - bend * 0.3, 0.0);
    let neck = [
        hip[0] + toward * bend * s * 0.9,
        hip[1] - (0.6 - bend * 0.25) * s,
    ];
    // legs, apart for balance on the stone
    let coat = grey(0.055, 1.0);
    let w = 0.075 * s;
    p.line(up(0.0, -0.17), hip, w, 0.8, grey(0.07, 1.0));
    p.line(up(0.0, 0.15), hip, w, 0.8, grey(0.07, 1.0));
    // boots
    p.line(
        up(0.02, -0.22),
        up(0.02, -0.12),
        w * 0.9,
        0.8,
        grey(0.03, 1.0),
    );
    p.line(up(0.02, 0.1), up(0.02, 0.21), w * 0.9, 0.8, grey(0.03, 1.0));
    // the frock coat: shoulders to a skirt at the knee, a little flared
    let lean = [neck[0] - hip[0], neck[1] - hip[1]];
    for k in [-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
        let top = [neck[0] + k * 0.15 * s, neck[1] + 0.06 * s];
        let hem = [hip[0] + k * 0.19 * s, hip[1] + 0.3 * s];
        p.line(top, hem, 0.07 * s, 0.8, coat);
    }
    p.line(
        [neck[0] - 0.16 * s, neck[1] + 0.05 * s],
        [neck[0] + 0.16 * s, neck[1] + 0.05 * s],
        0.07 * s,
        0.8,
        coat,
    );
    let _ = lean;
    // the other arm hangs
    p.line(
        [neck[0] - 0.14 * s, neck[1] + 0.05 * s],
        [hip[0] - 0.2 * s, hip[1] + 0.02 * s],
        0.05 * s,
        0.8,
        coat,
    );
    // collar and face
    let head = [neck[0] + toward * bend * 0.12 * s, neck[1] - 0.15 * s];
    p.line(
        [neck[0] - 0.05 * s, neck[1] - 0.02 * s],
        [neck[0] + 0.05 * s, neck[1] - 0.02 * s],
        0.03 * s,
        0.8,
        grey(0.85, 1.0),
    );
    p.disc(head, 0.1 * s, 0.8, grey(0.38, 1.0));
    // his beard (it was 1890)
    p.disc(
        [head[0], head[1] + 0.06 * s],
        0.07 * s,
        0.8,
        grey(0.12, 1.0),
    );
    // the bowler: crown and brim
    p.disc(
        [head[0], head[1] - 0.09 * s],
        0.085 * s,
        0.6,
        grey(0.04, 1.0),
    );
    p.line(
        [head[0] - 0.13 * s, head[1] - 0.05 * s],
        [head[0] + 0.13 * s, head[1] - 0.05 * s],
        0.018 * s,
        0.6,
        grey(0.04, 1.0),
    );
    arm(p, neck, target, [lift, swing], s, steel);
}

/// The hammer arm: raised behind the head, swung down at the stone (`swing` 0 raised, 1 on it).
fn arm(
    p: &mut Painter,
    neck: [f32; 2],
    target: Option<[f32; 2]>,
    pose: [f32; 2],
    s: f32,
    steel: bool,
) {
    let [lift, swing] = pose;
    let coat = grey(0.055, 1.0);
    // the hammer arm: raised behind the head, swung down to the stone
    let shoulder = [neck[0] + 0.15 * s, neck[1] + 0.05 * s];
    let raised = [shoulder[0] + 0.1 * s, shoulder[1] - 0.75 * s];
    let down = match target {
        Some(q) => {
            let d = [q[0] - shoulder[0], q[1] - shoulder[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
            let reach = l.min(1.0 * s);
            [
                shoulder[0] + d[0] / l * reach,
                shoulder[1] + d[1] / l * reach,
            ]
        }
        None => [shoulder[0] + 0.25 * s, shoulder[1] + 0.55 * s],
    };
    // at rest the hammer hangs by his side
    let rest = [shoulder[0] + 0.2 * s, shoulder[1] + 0.8 * s];
    let up = [
        rest[0] + (raised[0] - rest[0]) * lift,
        rest[1] + (raised[1] - rest[1]) * lift,
    ];
    let head_at = [
        up[0] + (down[0] - up[0]) * swing,
        up[1] + (down[1] - up[1]) * swing,
    ];
    let elbow = [
        (shoulder[0] + head_at[0]) * 0.5 + 0.08 * s,
        (shoulder[1] + head_at[1]) * 0.5,
    ];
    p.line(shoulder, elbow, 0.05 * s, 0.8, coat);
    let hand = [
        elbow[0] + (head_at[0] - elbow[0]) * 0.55,
        elbow[1] + (head_at[1] - elbow[1]) * 0.55,
    ];
    p.line(elbow, hand, 0.045 * s, 0.8, coat);
    p.disc(hand, 0.04 * s, 0.8, grey(0.35, 1.0));
    hammer(p, hand, head_at, s, steel, 1.0);
}

/// A hammer from the hand to its head (sheet px), `s` pixels a metre.
pub fn hammer(p: &mut Painter, hand: [f32; 2], head: [f32; 2], s: f32, steel: bool, a: f32) {
    p.line(hand, head, 0.016 * s, 0.8, grey(0.42, a));
    let d = [head[0] - hand[0], head[1] - hand[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let n = [-d[1] / l, d[0] / l];
    let (half, thick, shade) = if steel {
        (0.065, 0.024, 0.62)
    } else {
        (0.085, 0.045, 0.48)
    };
    p.line(
        [head[0] - n[0] * half * s, head[1] - n[1] * half * s],
        [head[0] + n[0] * half * s, head[1] + n[1] * half * s],
        thick * s,
        0.8,
        grey(shade, a),
    );
}

/// A reader's stroke: your own hammer, held from below the frame, bouncing off the stone where the finger
/// struck and swinging back out of the picture.
pub fn stroke(p: &mut Painter, v: &View, k: &Stroke, t: f64) {
    let age = (t - k.t) as f32;
    if !(0.0..0.45).contains(&age) {
        return;
    }
    // the hammer is in your hand near the lens: its size the screen's, whatever the stone's distance
    let s = v.size[1].min(v.size[0] * 2.0) * 0.55;
    let lift = (age / 0.45).powf(0.6);
    // the handle comes up from the bottom right, toward the stone
    let from = [v.size[0] * 0.92, v.size[1] * 1.05];
    let d = [k.at[0] - from[0], k.at[1] - from[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
    let u = [d[0] / l, d[1] / l];
    // after the blow the head rebounds up and away
    let head = [
        k.at[0] + lift * 0.3 * s * 0.6,
        k.at[1] - lift * 0.45 * s * 0.6,
    ];
    let hand = [head[0] - u[0] * 0.32 * s, head[1] - u[1] * 0.32 * s];
    let a = 1.0 - (age / 0.45).powi(3);
    hammer(p, hand, head, s * 0.7, k.steel, a);
    p.disc(hand, 0.03 * s, 2.0, grey(0.3, a));
    p.line(
        hand,
        [hand[0] - u[0] * 0.25 * s, hand[1] - u[1] * 0.25 * s],
        0.05 * s,
        2.0,
        grey(0.06, a),
    );
}

/// The chips and dust.
pub fn motes(p: &mut Painter, motes: &[Mote]) {
    for m in motes {
        let u = (m.age / m.life).clamp(0.0, 1.0);
        if m.dust {
            p.disc(
                m.p,
                m.size * (1.0 + 2.5 * u),
                m.size * 1.5,
                grey(0.62, 0.32 * (1.0 - u)),
            );
        } else {
            p.disc(m.p, m.size, 0.7, grey(0.7, 1.0 - u * u));
        }
    }
}

/// The bruises on the ringers.
pub fn bruises(p: &mut Painter, v: &View, b: &[Bruise]) {
    for k in b {
        if let Some((q, s)) = v.at(k.p) {
            p.disc(q, (k.size * s).max(1.2), 1.0, grey(0.62, 0.55));
        }
    }
}

/// The recording horn reaching into the top corner, its bell toward the field as Dickson's was toward
/// his violin: a cone of tinned sheet, rolled and soldered, its mouth an ellipse seen from the side.
pub fn horn(p: &mut Painter, v: &View) {
    let (w, h) = (v.size[0], v.size[1]);
    let u = w.min(h * 0.6);
    let axis = [-0.72_f32, 0.69_f32];
    let side = [-axis[1], axis[0]];
    let mouth = [w - 0.2 * u, 0.055 * h + 0.12 * u];
    let len = 1.5 * u;
    let big = 0.17 * u;
    // the cone, from its narrow end off the screen to the mouth; its near side catching the sun
    let n = 40;
    for i in 0..n {
        let k = i as f32 / (n - 1) as f32;
        let c = [
            mouth[0] - axis[0] * len * (1.0 - k),
            mouth[1] - axis[1] * len * (1.0 - k),
        ];
        let r = 0.01 * u + (big - 0.01 * u) * k.powf(1.6);
        p.disc(c, r, 1.2, grey(0.2, 1.0));
        p.disc(
            [c[0] + side[0] * r * 0.5, c[1] + side[1] * r * 0.5],
            r * 0.32,
            r * 0.3,
            grey(0.62, 0.7),
        );
    }
    // the mouth: its dark inside, filled with chords, and the rolled rim round it
    let minor = big * 0.38;
    for i in 0..14 {
        let s = -1.0 + 2.0 * (i as f32 + 0.5) / 14.0;
        let half = (1.0 - s * s).max(0.0).sqrt() * big;
        let c = [
            mouth[0] + axis[0] * minor * s,
            mouth[1] + axis[1] * minor * s,
        ];
        p.line(
            [c[0] - side[0] * half, c[1] - side[1] * half],
            [c[0] + side[0] * half, c[1] + side[1] * half],
            minor / 7.0 + 1.0,
            1.0,
            grey(0.03, 1.0),
        );
    }
    for i in 0..200 {
        let a = i as f32 / 200.0 * std::f32::consts::TAU;
        let q = [
            mouth[0] + side[0] * big * a.cos() + axis[0] * minor * a.sin(),
            mouth[1] + side[1] * big * a.cos() + axis[1] * minor * a.sin(),
        ];
        let lit = 0.45 + 0.35 * a.cos().max(0.0);
        p.disc(q, 0.008 * u, 1.2, grey(lit, 1.0));
    }
    let _ = EYE;
}
