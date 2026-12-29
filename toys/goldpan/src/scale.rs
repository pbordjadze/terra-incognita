//! The gold scale in the middle of the rock, the round's end: the gold flies from the pan into its left
//! pan and drags the beam down; the brass weights go onto the right pan one by one, each knocking the beam
//! into a swing, until it lies level; then the gold is shaken off into the round's poke (Hiscock: "you
//! poured the gold into a small tin scoop and then shook it in to a small set of gold scales").

use crate::cam::Cam;
use crate::grains::metal;
use crate::pan::Grain;
use crate::round::{weigh_span, Stage, FLY_S, MARKS, WEIGHT_S};
use crate::scene::{grey, ink, Look, Place};
use std::f32::consts::PI;

/// The scale's unit: the rock's, and more than half again (the weighing is the round's end: it is the
/// biggest thing on the bank, across most of its width).
fn su(at: Place) -> f32 {
    at.u() * 1.6
}

/// The scale's pivot and the half-length of its beam.
fn pivot(at: Place) -> ([f32; 2], f32) {
    let u = su(at);
    let f = at.scale();
    ([f[0], f[1] - u * 27.0], u * 12.5)
}

/// Where the scale's pan hangs: `side` -1 the gold's, 1 the weights'.
fn scale_pan(at: Place, side: f32, beam: f32) -> [f32; 2] {
    let u = su(at);
    let (p, arm) = pivot(at);
    [
        p[0] + side * arm * beam.cos(),
        p[1] + side * arm * beam.sin() + u * 15.0,
    ]
}

/// Where the weighed gold is poured: the next poke on the rock, or (the old hand's) his own, off the card.
fn pour_to(at: Place, look: &Look) -> [f32; 2] {
    match look.stage {
        Stage::Weigh { who: Some(_), .. } => {
            let mut p = at.poke(look.marks.len().min(MARKS - 1));
            p[1] -= at.u() * 4.0;
            p
        }
        _ => [at.size[0] * 1.08, at.size[1] * 0.86],
    }
}

/// The scale, the gold flying to it and from it.
pub fn things(pt: &mut Cam, at: Place, pan: Place, look: &Look) {
    let mut beam = 0.0;
    let mut dust = 0.0;
    let mut on = 0;
    if let Stage::Weigh { .. } = look.stage {
        let s = look.t;
        let (pour, end) = weigh_span(look.weighing.weights);
        let fly = (s / FLY_S).clamp(0.0, 1.0) as f32;
        let heap = scale_pan(at, -1.0, -0.22);
        // the gold poured from the pan's crease onto the scale's pan, a stream of flakes one after
        // another, the heap growing as they land
        let mut landed = 0.0;
        let mut all = 0.0;
        for g in look
            .grains
            .iter()
            .filter(|g| g.here() && g.picked(look.clean))
        {
            let w = g.weight();
            all += w;
            let k = ((fly - (g.turn / std::f32::consts::TAU) * 0.5) / 0.5).clamp(0.0, 1.0);
            if k >= 1.0 {
                landed += w;
            } else if k > 0.0 {
                arc(pt, at, g, pan.px(g.p), heap, k, look.card);
            }
        }
        let size = (look.weighing.gold / 50.0).sqrt().min(2.0);
        dust = if all > 0.0 { landed / all } else { 0.0 } * size;
        on = look.weights_on;
        let w = look.weighing.weights.max(1) as f32;
        if look.weighing.gold > 0.0 {
            beam = -0.22 * (1.0 - on as f32 / w);
            // each weight knocks the beam into a swing that dies away
            let since = if on < look.weighing.weights {
                ((s - FLY_S) % WEIGHT_S).max(0.0)
            } else {
                s - FLY_S - WEIGHT_S * on as f64
            } as f32;
            let since = if s < FLY_S {
                (s - FLY_S * 0.6).max(0.0) as f32
            } else {
                since
            };
            beam += 0.05 * (since * 22.0).sin() * (-since / 0.25).exp();
        }
        if s > pour {
            // shaken off into the poke: a stream of dust in an arc
            let k = ((s - pour) / (end - pour)).clamp(0.0, 1.0) as f32;
            dust *= 1.0 - k;
            stream(
                pt,
                at,
                scale_pan(at, -1.0, beam),
                pour_to(at, look),
                k,
                size,
                look.card,
            );
        }
    }
    balance(pt, at, beam, dust, on, look.card);
}

/// A grain of gold in flight from the pan to the scale, `k` of the way (0..1).
fn arc(pt: &mut Cam, at: Place, g: &Grain, from: [f32; 2], to: [f32; 2], k: f32, card: i64) {
    let k = k * k * (3.0 - 2.0 * k);
    let lift = (k * PI).sin() * at.size[1] * 0.05;
    let jit = ((g.turn * 13.0).sin()) * at.u() * 2.0 * k;
    let p = [
        from[0] + (to[0] - from[0]) * k + jit,
        from[1] + (to[1] - from[1]) * k - lift,
    ];
    let shine = 0.5 + 0.5 * ((card as f32 * 0.9 + g.turn * 5.0).sin()).max(0.0);
    metal(pt, at, g, p, 1.0, shine, 1.0);
}

/// The gold shaken off the scale's pan into the poke, `k` of the way through.
fn stream(pt: &mut Cam, at: Place, from: [f32; 2], to: [f32; 2], k: f32, size: f32, card: i64) {
    let u = su(at);
    let n = (12.0 + 20.0 * size) as usize;
    for i in 0..n {
        // each speck leaves a little after the one before
        let f = (k * 1.6 - i as f32 / n as f32 * 0.6).clamp(0.0, 1.0);
        if f <= 0.0 || f >= 1.0 {
            continue;
        }
        let lift = (f * PI).sin() * u * 9.0;
        let p = [
            from[0] + (to[0] - from[0]) * f,
            from[1] + (to[1] - from[1]) * f - lift,
        ];
        let tw = ((card as f32 * 1.3 + i as f32 * 2.7).sin())
            .max(0.0)
            .powi(4);
        let r = u * (0.35 + 0.25 * ((i as f32 * 0.73).fract())) + at.ppp * 0.5;
        let d = [
            r * 0.6 * (i as f32 * 1.7).cos(),
            r * 0.4 * (i as f32 * 1.7).sin(),
        ];
        pt.line(
            [p[0] - d[0], p[1] - d[1]],
            [p[0] + d[0], p[1] + d[1]],
            r * 0.75,
            at.ppp * 0.3,
            ink(0.55 + 0.15 * ((i as f32 * 0.53).fract()), 0.0, 0.15, 1.0),
        );
        if tw > 0.3 {
            pt.disc(
                [p[0] - r * 0.3, p[1] - r * 0.3],
                r * 0.4,
                at.ppp * 0.3,
                ink(1.0, 0.0, 0.5, tw),
            );
        }
    }
}

/// The gold scale: a brass column on a wooden box, a beam with its pointer and the box's scale behind it,
/// a shallow pan hung by chains at either end.
fn balance(pt: &mut Cam, at: Place, beam: f32, dust: f32, weights: u32, card: i64) {
    let u = su(at);
    let f = at.scale();
    let (pv, arm) = pivot(at);
    let brass = |v: f32, a: f32| ink(v, 0.05, 0.3, a);
    let wood = |v: f32, a: f32| ink(v, 0.45, 0.0, a);
    // the box, its shadow on the rock, its lid's edge and a brass keyhole
    pt.line(
        [f[0] - u * 10.0, f[1] + u * 3.5],
        [f[0] + u * 18.0, f[1] + u * 5.0],
        u * 4.5,
        u * 2.5,
        grey(0.06, 0.6),
    );
    pt.line(
        [f[0] - u * 14.0, f[1]],
        [f[0] + u * 14.0, f[1]],
        u * 3.4,
        u * 0.4,
        wood(0.24, 1.0),
    );
    pt.line(
        [f[0] - u * 13.8, f[1] - u * 2.6],
        [f[0] + u * 13.8, f[1] - u * 2.6],
        u * 0.8,
        u * 0.3,
        wood(0.46, 1.0),
    );
    for k in [-1.0f32, 1.0] {
        pt.line(
            [f[0] + k * u * 9.0, f[1] - u * 1.0],
            [f[0] + k * u * 9.0, f[1] + u * 2.6],
            u * 0.12,
            u * 0.15,
            wood(0.15, 0.6),
        );
    }
    pt.disc(
        [f[0] + u * 4.0, f[1] + u * 0.4],
        u * 0.55,
        u * 0.2,
        brass(0.7, 1.0),
    );
    // the column
    pt.line(
        [f[0], f[1] - u * 2.6],
        pv,
        u * 2.6,
        u * 0.3,
        brass(0.4, 1.0),
    );
    pt.line(
        [f[0] - u * 0.5, f[1] - u * 2.6],
        [pv[0] - u * 0.5, pv[1]],
        u * 0.3,
        u * 0.25,
        brass(0.92, 0.8),
    );
    pt.disc([f[0], f[1] - u * 3.0], u * 2.6, u * 0.4, brass(0.46, 1.0));
    pt.disc(
        [f[0] - u * 0.8, f[1] - u * 3.6],
        u * 1.0,
        u * 0.6,
        brass(0.85, 0.6),
    );
    // the beam, its pointer and the arc it reads on
    let (c, s) = (beam.cos(), beam.sin());
    let ends = [-1.0f32, 1.0].map(|k| [pv[0] + k * arm * c, pv[1] + k * arm * s]);
    pt.line(ends[0], ends[1], u * 1.8, u * 0.25, brass(0.42, 1.0));
    pt.line(
        [ends[0][0], ends[0][1] - u * 0.45],
        [ends[1][0], ends[1][1] - u * 0.45],
        u * 0.35,
        u * 0.2,
        brass(0.95, 0.7),
    );
    for k in -3..=3 {
        let a = k as f32 * 0.08;
        let o = [pv[0] + a.sin() * u * 10.5, pv[1] - a.cos() * u * 10.5];
        let i = [pv[0] + a.sin() * u * 9.6, pv[1] - a.cos() * u * 9.6];
        pt.line(
            i,
            o,
            u * if k == 0 { 0.22 } else { 0.12 },
            u * 0.1,
            brass(0.3, 0.9),
        );
    }
    let tip = [pv[0] + s * u * 9.8, pv[1] - c * u * 9.8];
    pt.line(pv, tip, u * 0.25, u * 0.15, brass(0.72, 1.0));
    pt.disc(pv, u * 1.6, u * 0.3, brass(0.6, 1.0));
    pt.disc(
        [pv[0] - u * 0.5, pv[1] - u * 0.5],
        u * 0.6,
        u * 0.3,
        brass(0.97, 0.8),
    );
    hung(pt, at, &ends, beam, dust, weights, card);
}

/// The scale's two pans hung from the beam's ends by their chains, the gold on one, the weights on the
/// other.
fn hung(
    pt: &mut Cam,
    at: Place,
    ends: &[[f32; 2]; 2],
    beam: f32,
    dust: f32,
    weights: u32,
    card: i64,
) {
    let u = su(at);
    let brass = |v: f32, a: f32| ink(v, 0.05, 0.3, a);
    for (k, e) in ends.iter().enumerate() {
        let side = if k == 0 { -1.0 } else { 1.0 };
        let p = scale_pan(at, side, beam);
        pt.disc(*e, u * 0.7, u * 0.2, brass(0.6, 1.0));
        for dx in [-6.0, 0.0, 6.0] {
            pt.line(
                *e,
                [p[0] + u * dx, p[1] - u * 0.5],
                u * 0.18,
                u * 0.14,
                grey(0.5, 0.9),
            );
        }
        // the pan: a shallow brass bowl seen from a little above, its inside dark, its rim lit, its
        // shadow on the rock below
        pt.line(
            [p[0] - u * 5.0, p[1] + u * 11.0],
            [p[0] + u * 7.0, p[1] + u * 11.5],
            u * 1.2,
            u * 1.5,
            grey(0.08, 0.35),
        );
        // the bowl's round underside, dark below and lit along its shoulder
        for i in -6..=6 {
            let f = i as f32 / 6.0;
            let y = u * (0.4 + 1.9 * (1.0 - f * f));
            pt.disc(
                [p[0] + f * u * 5.8, p[1] + y],
                u * 1.3,
                u * 0.3,
                brass(0.3 + 0.1 * (1.0 - f.abs()), 1.0),
            );
        }
        pt.line(
            [p[0] - u * 5.6, p[1] + u * 0.6],
            [p[0] + u * 5.6, p[1] + u * 0.6],
            u * 1.6,
            u * 0.3,
            brass(0.5, 1.0),
        );
        pt.line(
            [p[0] - u * 6.6, p[1] - u * 0.5],
            [p[0] + u * 6.6, p[1] - u * 0.5],
            u * 1.2,
            u * 0.2,
            brass(0.2, 1.0),
        );
        pt.line(
            [p[0] - u * 7.0, p[1] - u * 0.6],
            [p[0] + u * 7.0, p[1] - u * 0.6],
            u * 0.4,
            u * 0.15,
            brass(0.95, 0.85),
        );
        pt.disc(
            [p[0] - u * 2.5, p[1] + u * 1.2],
            u * 1.0,
            u * 0.6,
            brass(0.75, 0.6),
        );
    }
    let gp = scale_pan(at, -1.0, beam);
    if dust > 0.01 {
        heap(pt, at, gp, dust, card);
    }
    let wp = scale_pan(at, 1.0, beam);
    for i in 0..weights {
        let p = [
            wp[0] + ((i % 4) as f32 - 1.5) * u * 3.0,
            wp[1] - u * 1.6 - (i / 4) as f32 * u * 1.5,
        ];
        weight(pt, p, u * 1.4);
    }
}

/// One brass weight, a small stamped cylinder seen from the side.
pub fn weight(pt: &mut Cam, p: [f32; 2], u: f32) {
    pt.line(
        [p[0] + u * 0.25, p[1] + u * 0.3],
        [p[0] + u * 1.15, p[1] + u * 0.3],
        u * 0.5,
        u * 0.3,
        grey(0.05, 0.5),
    );
    pt.line(
        [p[0] - u * 0.9, p[1]],
        [p[0] + u * 0.9, p[1]],
        u * 0.55,
        u * 0.15,
        ink(0.36, 0.05, 0.3, 1.0),
    );
    pt.line(
        [p[0] - u * 0.8, p[1] - u * 0.35],
        [p[0] + u * 0.6, p[1] - u * 0.35],
        u * 0.15,
        u * 0.1,
        ink(0.92, 0.0, 0.7, 0.85),
    );
    pt.disc(
        [p[0] + u * 0.2, p[1] + u * 0.05],
        u * 0.2,
        u * 0.1,
        grey(0.2, 0.7),
    );
}

/// The gold on the scale's pan at `gp`: a heap of dust and flakes, as big as the gold is, each flake a
/// dull platelet with a dark edge and, on this card, perhaps a hard glint.
fn heap(pt: &mut Cam, at: Place, gp: [f32; 2], dust: f32, card: i64) {
    let u = su(at);
    let soft = 0.3 * at.ppp;
    let c = [gp[0], gp[1] - u * 1.1];
    let w = u * (1.6 + 2.4 * dust);
    let tall = u * (0.5 + 1.5 * dust);
    // the heap's body: dark at its foot, the dust lighter up its sides
    pt.line(
        [c[0] - w, c[1] + u * 0.1],
        [c[0] + w, c[1] + u * 0.1],
        u * 0.5 + tall * 0.25,
        soft,
        ink(0.18, 0.0, 0.0, 1.0),
    );
    pt.disc([c[0], c[1] + u * 0.3], tall, soft, ink(0.2, 0.0, 0.0, 1.0));
    pt.line(
        [c[0] - w * 0.9, c[1] - u * 0.05],
        [c[0] + w * 0.9, c[1] - u * 0.05],
        u * 0.35 + tall * 0.2,
        soft,
        ink(0.48, 0.2, 0.15, 1.0),
    );
    pt.disc(
        [c[0] - w * 0.1, c[1] + u * 0.1],
        tall * 0.85,
        soft,
        ink(0.5, 0.2, 0.15, 1.0),
    );
    let n = (10.0 + 34.0 * dust) as usize;
    for i in 0..n {
        let fx = (i as f32 * 0.618).fract() * 2.0 - 1.0;
        let fy = (i as f32 * 0.377).fract();
        let x = fx * w * 0.85;
        let top = tall * (1.0 - fx * fx).max(0.0).sqrt();
        let y = -top * fy + u * 0.2;
        let q = [c[0] + x, c[1] + y];
        let r = u * (0.2 + 0.25 * ((i as f32 * 0.91).fract())) + at.ppp * 0.4;
        let v = 0.42 + 0.3 * ((i as f32 * 0.53).fract());
        let d = [
            r * 0.6 * (i as f32 * 1.7).cos(),
            r * 0.4 * (i as f32 * 1.7).sin(),
        ];
        pt.line(
            [q[0] - d[0], q[1] - d[1]],
            [q[0] + d[0], q[1] + d[1]],
            r * 0.7,
            soft,
            ink(v, 0.0, 0.1, 1.0),
        );
        let tw = ((card as f32 * (0.7 + 0.13 * i as f32) + i as f32).sin())
            .max(0.0)
            .powi(6);
        if tw > 0.3 {
            pt.disc(
                [q[0] - r * 0.3, q[1] - r * 0.35],
                r * 0.4,
                soft,
                ink(1.0, 0.0, 0.5, tw),
            );
        }
    }
}
