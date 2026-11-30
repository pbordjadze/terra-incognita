//! Drawing the animals as Lye drew the creatures of *Tusalava*: ringed outlines, a line inside a line;
//! insides of small rings (a tardigrade's storage cells really are loose rings floating in its body) and
//! dotted fills dotted again each drawing (its gut, full of what it has sucked out). Legs are stubby lobes
//! with hooked claws; the stylets show when they go into a cell. A tun is a creased barrel, rings round it;
//! a body dried without one a flattened, ragged husk. A swallowed rotifer shows inside the predator, shrinking.

use crate::bear::{Bear, Kind, State};
use crate::crowd::{Cuticle, Egg, Rotifer, Worm, ROT_LEN, WN};
use crate::ink::Pen;
use crate::world::{at, dir, h, mix, sub};

/// A body's shape: length and width (µm), how deep its creases and how many, how much the head tapers, and
/// how ragged (a husk).
struct Shape {
    lb: f32,
    wb: f32,
    crease: f32,
    creases: f32,
    taper: f32,
    ragged: f32,
}

/// The body's outline round its middle `o`, facing `d`, pushed back `back` µm.
fn outline(o: [f32; 2], d: [f32; 2], s: &Shape, back: f32, seed: u32, out: &mut [[f32; 2]; 40]) {
    for (i, q) in out.iter_mut().enumerate() {
        let a = i as f32 / 40.0 * std::f32::consts::TAU;
        // a plump body, its ends round, not a lens
        let (ca, sa) = (a.cos(), a.sin());
        let ca = ca.signum() * ca.abs().powf(0.85);
        let sa = sa.signum() * sa.abs().powf(0.6);
        let x = 0.5 * s.lb * ca;
        let taper = 1.0 - s.taper * ca.max(0.0).powi(3);
        let bump = 1.0 + s.crease * ((x / s.lb + 0.5) * s.creases * std::f32::consts::TAU).cos();
        let rag = 1.0 + s.ragged * (h(mix(seed, i as u32)) - 0.5);
        let y = 0.5 * s.wb * sa * taper * bump * rag;
        *q = at(o, d, x * rag - back, y);
    }
}

fn shape(b: &Bear) -> Shape {
    let l = b.len();
    let w = l * if b.kind == Kind::Mil { 0.32 } else { 0.42 };
    let tun = b.tun;
    Shape {
        lb: l * (1.0 - 0.14 * b.headin) * (1.0 - 0.42 * tun) * (1.0 - 0.08 * b.dead),
        wb: w * (1.0 + 0.2 * tun + 0.4 * b.dead),
        crease: 0.035 + 0.05 * tun,
        creases: 4.0 + 3.0 * tun,
        taper: 0.3 * (1.0 - tun),
        ragged: 0.28 * b.dead,
    }
}

pub fn bear(pen: &mut Pen, b: &Bear) {
    let s = shape(b);
    if !pen.seen(b.p, s.lb) {
        return;
    }
    let d = dir(b.head);
    let seed = b.seed;
    let mut pts = [[0.0f32; 2]; 40];
    let husk = b.state == State::Dead || b.state == State::Die;
    if b.legs > 0.05 && b.tun <= 0.6 {
        legs(pen, b, &s, d);
    }
    // the body hides what lies under it
    let whole = Shape {
        lb: s.lb * (1.0 + 0.08 * b.tun),
        wb: s.wb * (1.0 + 0.1 * b.tun),
        ..s
    };
    outline(b.p, d, &whole, 0.0, seed, &mut pts);
    fill(pen, b.p, &pts, 0.06 * s.lb);
    // the ringed outline: the cuticle, and a line inside it
    outline(b.p, d, &s, 0.0, seed, &mut pts);
    pen.closed(
        &pts,
        if b.kind == Kind::Mil { 1.5 } else { 1.3 },
        mix(seed, 1),
    );
    let inner = Shape {
        lb: s.lb * 0.9,
        wb: s.wb * 0.84,
        ..s
    };
    outline(b.p, d, &inner, s.lb * 0.02, seed, &mut pts);
    pen.closed(&pts, 0.6, mix(seed, 2));
    if b.tun > 0.5 {
        // the tun's rings: a third outline and creases across the barrel
        let outer = Shape {
            lb: s.lb * 1.08,
            wb: s.wb * 1.1,
            ..s
        };
        outline(b.p, d, &outer, 0.0, seed, &mut pts);
        pen.closed(&pts, 0.55, mix(seed, 3));
        for k in 0..5u32 {
            let x = (k as f32 / 4.0 - 0.5) * s.lb * 0.7;
            let y = s.wb * 0.42 * (1.0 - (2.0 * x / s.lb).powi(2)).max(0.0).sqrt();
            let arc = [
                at(b.p, d, x - 4.0, -y),
                at(b.p, d, x + 5.0, 0.0),
                at(b.p, d, x - 4.0, y),
            ];
            pen.line(&arc, 0.5, mix(seed, 10 + k));
        }
    }
    if b.moult > 0.0 {
        // the old cuticle sliding off backward, the bear walking out of it
        outline(b.p, d, &s, b.moult * s.lb * 0.45, seed ^ 0xC0, &mut pts);
        pen.closed(&pts, 0.55, mix(seed, 4));
    }
    insides(pen, b, &s, d, husk);
}

/// A meal: the pierced cell ringed hard where the stylets went in, and its contents running down the buccal
/// tube into the gut, a string of dots placed afresh each drawing.
fn sucking(pen: &mut Pen, b: &Bear, front: f32, d: [f32; 2]) {
    let l = b.len();
    let seed = mix(b.seed, 0xFEED);
    let tip = at(b.p, d, front + b.stylet * 0.07 * l, 0.0);
    let cell = at(tip, d, 9.0, 0.0);
    pen.loop_(cell, 15.0, 12.0, b.head, 1.3, mix(seed, 1));
    pen.loop_(cell, 11.0, 9.0, b.head + 0.4, 0.5, mix(seed, 2));
    let gut = at(b.p, d, -0.05 * l, 0.0);
    for i in 0..9u32 {
        let u = pen.r(seed, 10 + i);
        let side = (pen.r(seed, 30 + i) - 0.5) * 0.05 * l * u;
        let p = [
            cell[0] + (gut[0] - cell[0]) * u,
            cell[1] + (gut[1] - cell[1]) * u,
        ];
        pen.dot(at(p, d, 0.0, side), 1.2 - 0.5 * u, mix(seed, 50 + i));
    }
}

/// Paper over the inside of an outline round `c`: spokes from the middle, each stopping its own width short
/// of the edge so the paper doesn't spill past the line.
fn fill(pen: &mut Pen, c: [f32; 2], pts: &[[f32; 2]], r: f32) {
    for p in pts {
        let v = sub(*p, c);
        let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
        if l > r {
            let k = 1.0 - r / l;
            pen.blank(c, [c[0] + v[0] * k, c[1] + v[1] * k], r);
        }
    }
    pen.blank(c, c, r * 1.5);
}

/// Storage cells, gut, mouthparts, eyes.
fn insides(pen: &mut Pen, b: &Bear, s: &Shape, d: [f32; 2], husk: bool) {
    let seed = b.seed;
    let l = b.len();
    let cells = if b.kind == Kind::Mil { 16 } else { 11 };
    for i in 0..cells {
        let x = (h(mix(seed, 100 + i)) - 0.5) * 0.72 * s.lb;
        let y = (h(mix(seed, 200 + i)) - 0.5)
            * 0.62
            * s.wb
            * (1.0 - (2.0 * x / s.lb).powi(2)).max(0.0).sqrt();
        pen.ring(at(b.p, d, x, y), l * 0.024, 0.4, mix(seed, 300 + i));
    }
    if !husk {
        let dots = (b.gut * if b.kind == Kind::Mil { 30.0 } else { 38.0 }) as u32;
        for i in 0..dots {
            // a new dotted fill every drawing: the dots are not where they were
            let u = pen.r(mix(seed, 400), i) - 0.5;
            let v = pen.r(mix(seed, 401), i) - 0.5;
            let x = -0.06 * s.lb + u * 0.5 * s.lb;
            let y = v * 0.5 * s.wb * (1.0 - (2.0 * u).powi(2)).max(0.0).sqrt();
            pen.dot(at(b.p, d, x, y), 1.0, mix(seed, 500 + i));
        }
    }
    if b.tun > 0.6 {
        return;
    }
    let front = 0.5 * s.lb;
    // the buccal tube and the pharynx's bulb (with its placoids in the herbivore)
    let (tube, bulb) = if b.kind == Kind::Mil {
        (0.03, 0.0)
    } else {
        (0.012, 0.055)
    };
    for side in [-1.0f32, 1.0] {
        let a = at(b.p, d, front * 0.97, side * tube * l);
        let c = at(b.p, d, front * 0.62, side * tube * l * 0.8);
        pen.line(&[a, c], 0.45, mix(seed, 600 + (side > 0.0) as u32));
        if b.stylet > 0.05 {
            let tip = at(b.p, d, front + b.stylet * 0.07 * l, side * 2.0);
            pen.line(
                &[at(b.p, d, front * 0.8, side * tube * l * 1.6), tip],
                0.4,
                mix(seed, 610 + (side > 0.0) as u32),
            );
        }
        // the eyes
        pen.dot(
            at(b.p, d, front * 0.74, side * 0.15 * s.wb),
            1.5,
            mix(seed, 620 + (side > 0.0) as u32),
        );
    }
    if b.state == State::Feed && b.stylet > 0.3 {
        sucking(pen, b, front, d);
    }
    if bulb > 0.0 {
        let c = at(b.p, d, front * 0.52, 0.0);
        pen.loop_(c, bulb * l, bulb * l * 0.85, b.head, 0.55, mix(seed, 630));
        for k in 0..2u32 {
            let x = front * 0.52 + (k as f32 - 0.5) * bulb * l * 0.8;
            pen.line(
                &[
                    at(b.p, d, x, -bulb * l * 0.35),
                    at(b.p, d, x, bulb * l * 0.35),
                ],
                0.5,
                mix(seed, 640 + k),
            );
        }
    } else {
        // the carnivore's ring of papillae round its mouth
        for k in 0..6u32 {
            let a = (k as f32 / 5.0 - 0.5) * 2.4;
            pen.dot(
                at(
                    b.p,
                    d,
                    front * 0.97 + a.cos() * 0.02 * l,
                    a.sin() * 0.06 * l,
                ),
                1.0,
                mix(seed, 650 + k),
            );
        }
    }
    if b.inside > 0.02 {
        // the rotifer it swallowed, whole, shrinking as it is digested
        let k = b.inside;
        let c = at(b.p, d, -0.05 * s.lb, 0.0);
        pen.loop_(c, 0.2 * l * k, 0.07 * l * k, b.head, 0.8, mix(seed, 660));
        pen.loop_(c, 0.15 * l * k, 0.05 * l * k, b.head, 0.45, mix(seed, 661));
    }
}

/// The legs: three walking pairs swinging in their wave, the hind pair grasping, each a stubby lobe
/// ending in a pair of hooked claws.
fn legs(pen: &mut Pen, b: &Bear, s: &Shape, d: [f32; 2]) {
    let l = b.len();
    let reach = l * 0.12 * b.legs;
    let amp = l * 0.06;
    let husk = b.state == State::Dead || b.state == State::Die;
    for pair in 0..4usize {
        for side in 0..2usize {
            let sy = if side == 0 { -1.0 } else { 1.0 };
            let mark = mix(b.seed, 700 + (pair * 2 + side) as u32);
            let (base, foot) = if pair < 3 {
                let x = [0.22, 0.0, -0.22][pair] * s.lb;
                let f = if husk {
                    0.2 + 0.3 * side as f32
                } else {
                    b.foot(pair, side)
                };
                let off = if f < 0.35 {
                    -amp + 2.0 * amp * f / 0.35
                } else {
                    amp - 2.0 * amp * (f - 0.35) / 0.65
                };
                let lift = if f < 0.35 && !husk { 0.82 } else { 1.0 };
                let y0 = sy * 0.42 * s.wb * (1.0 - (2.0 * x / s.lb).powi(2)).max(0.0).sqrt();
                ([x, y0], [x + off, y0 + sy * reach * lift])
            } else {
                let x = -0.46 * s.lb;
                (
                    [x, sy * 0.2 * s.wb],
                    [x - reach * 0.9, sy * (0.26 * s.wb + reach * 0.3)],
                )
            };
            lobe(pen, b, d, base, foot, l, mark);
        }
    }
}

fn lobe(pen: &mut Pen, b: &Bear, d: [f32; 2], base: [f32; 2], foot: [f32; 2], l: f32, mark: u32) {
    // no two legs alike: each its own girth, as a hand draws them
    let girth = 0.85 + 0.35 * h(mix(mark, 77));
    let (w0, w1) = (l * 0.075 * girth, l * 0.052 * girth);
    let ax = sub(foot, base);
    let n = (ax[0] * ax[0] + ax[1] * ax[1]).sqrt().max(1e-3);
    let (tx, ty) = (ax[0] / n, ax[1] / n);
    let (nx, ny) = (-ty, tx);
    let p = |x: f32, y: f32| at(b.p, d, x, y);
    // a stubby cone, its end rounded
    let mut lobe = [[0.0f32; 2]; 9];
    lobe[0] = p(base[0] + nx * w0, base[1] + ny * w0);
    lobe[1] = p(foot[0] + nx * w1, foot[1] + ny * w1);
    for i in 0..5 {
        let a = std::f32::consts::FRAC_PI_2 - i as f32 * std::f32::consts::PI / 4.0;
        let (ca, sa) = (a.cos(), a.sin());
        lobe[2 + i] = p(
            foot[0] + (nx * sa + tx * ca) * w1,
            foot[1] + (ny * sa + ty * ca) * w1,
        );
    }
    lobe[7] = p(foot[0] - nx * w1, foot[1] - ny * w1);
    lobe[8] = p(base[0] - nx * w0, base[1] - ny * w0);
    pen.blank(p(base[0], base[1]), p(foot[0], foot[1]), w1 * 0.9);
    pen.line(&lobe, 1.0, mark);
    // two claws on the foot, hooked toward the head (the hind pair's backward)
    let fwd = if base[0] < -0.3 * l { -1.0 } else { 1.0 };
    let tip = [foot[0] + tx * w1, foot[1] + ty * w1];
    let c = l * 0.045 * (0.8 + 0.4 * h(mix(mark, 78)));
    for (j, k) in [-0.5f32, 0.5].iter().enumerate() {
        let root = [tip[0] + fwd * k * w1, tip[1]];
        let mid = [root[0] + tx * c + fwd * k * c * 0.3, root[1] + ty * c];
        let hook = [mid[0] + fwd * c * 0.55, mid[1] - ty * c * 0.15];
        pen.line(
            &[p(root[0], root[1]), p(mid[0], mid[1]), p(hook[0], hook[1])],
            0.55,
            mix(mark, 9 + j as u32),
        );
    }
}

pub fn rotifer(pen: &mut Pen, r: &Rotifer) {
    let c = r.body(0.5);
    if !pen.seen(c, ROT_LEN) {
        return;
    }
    let d = dir(r.head);
    let seed = r.seed;
    let ball = r.ball.max(r.shrink * 0.6);
    if ball > 0.55 {
        // drawn into a ball: a creased knot, ringed
        let rx = ROT_LEN * 0.13;
        pen.blank(c, c, rx * 0.95);
        pen.loop_(c, rx, rx * 0.8, r.head, 1.2, mix(seed, 1));
        pen.loop_(c, rx * 0.78, rx * 0.6, r.head + 0.3, 0.55, mix(seed, 2));
        for i in 0..5u32 {
            let a = pen.r(seed, 30 + i) * std::f32::consts::TAU;
            let o = rx * 0.45 * pen.r(seed, 40 + i);
            pen.dot(
                [c[0] + a.cos() * o, c[1] + a.sin() * o],
                0.9,
                mix(seed, 50 + i),
            );
        }
        return;
    }
    let len = r.len();
    let wp = |u: f32| -> f32 {
        let trunk = (1.0 - ((u - 0.5) / 0.38).powi(2)).max(0.0).sqrt() * 0.12;
        let neck = 0.06 + 0.035 * ((u - 0.82) / 0.1).powi(2).min(1.0);
        ROT_LEN
            * if u < 0.75 {
                trunk.max(0.025)
            } else {
                neck.min(0.1)
            }
    };
    for i in 0..13 {
        let (u0, u1) = (i as f32 / 13.0, (i + 1) as f32 / 13.0);
        let w = wp(0.5 * (u0 + u1)) * 0.92;
        pen.blank(
            at(r.foot, d, u0 * len, 0.0),
            at(r.foot, d, u1 * len, 0.0),
            w,
        );
    }
    let mut pts = [[0.0f32; 2]; 28];
    for i in 0..14 {
        let u = i as f32 / 13.0;
        pts[i] = at(r.foot, d, u * len, wp(u));
        pts[27 - i] = at(r.foot, d, u * len, -wp(u));
    }
    pen.closed(&pts, 1.15, mix(seed, 3));
    // the telescoping folds
    for (k, u) in [0.18f32, 0.32, 0.66, 0.8].iter().enumerate() {
        let w = wp(*u) * 0.9;
        pen.line(
            &[at(r.foot, d, u * len, -w), at(r.foot, d, u * len + 4.0, w)],
            0.5,
            mix(seed, 10 + k as u32),
        );
    }
    // the toes
    for k in [-1.0f32, 1.0] {
        pen.line(
            &[r.foot, at(r.foot, d, -len * 0.06, k * len * 0.03)],
            0.6,
            mix(seed, 20 + (k > 0.0) as u32),
        );
    }
    // the jaws (mastax), working
    let jaw = at(r.foot, d, 0.68 * len, 0.0);
    pen.loop_(
        jaw,
        ROT_LEN * 0.03,
        ROT_LEN * 0.025,
        r.head,
        0.5,
        mix(seed, 25),
    );
    if r.corona > 0.05 {
        wheels(pen, r, d, len);
    }
}

/// The two wheels: rings fringed with cilia, the fringe a step further round each drawing.
fn wheels(pen: &mut Pen, r: &Rotifer, d: [f32; 2], len: f32) {
    let rr = ROT_LEN * 0.07 * r.corona;
    for (k, side) in [-1.0f32, 1.0].iter().enumerate() {
        let c = at(r.foot, d, len * 1.0, side * rr * 1.05);
        let m = mix(r.seed, 60 + k as u32);
        pen.loop_(c, rr, rr, 0.0, 0.8, m);
        for i in 0..11u32 {
            let a = i as f32 / 11.0 * std::f32::consts::TAU + side * r.spin * std::f32::consts::TAU;
            let (ca, sa) = (a.cos(), a.sin());
            let p0 = [c[0] + ca * rr, c[1] + sa * rr];
            let p1 = [c[0] + ca * rr * 1.35, c[1] + sa * rr * 1.35];
            pen.line(&[p0, p1], 0.45, mix(m, 100 + i));
        }
    }
}

pub fn worm(pen: &mut Pen, w: &Worm) {
    if !pen.seen(w.pts[WN / 2], 400.0) {
        return;
    }
    // the thrash: a wave running down the body from the head, gone when it coils
    let mut pts = w.pts;
    let amp = 24.0 * (1.0 - w.coil);
    for i in 0..WN {
        let a = w.pts[i.saturating_sub(1)];
        let b = w.pts[(i + 1).min(WN - 1)];
        let t = sub(b, a);
        let n = (t[0] * t[0] + t[1] * t[1]).sqrt().max(1e-3);
        let u = i as f32 / (WN - 1) as f32;
        let y = amp * (u * 9.0 - w.phase).sin() * (0.3 + 0.7 * u);
        pts[i] = [w.pts[i][0] - t[1] / n * y, w.pts[i][1] + t[0] / n * y];
    }
    for i in 1..WN {
        pen.blank(pts[i - 1], pts[i], 8.0);
    }
    let mut edge = [[0.0f32; 2]; 2 * WN];
    for i in 0..WN {
        let a = pts[i.saturating_sub(1)];
        let b = pts[(i + 1).min(WN - 1)];
        let t = sub(b, a);
        let n = (t[0] * t[0] + t[1] * t[1]).sqrt().max(1e-3);
        let (nx, ny) = (-t[1] / n, t[0] / n);
        let u = i as f32 / (WN - 1) as f32;
        let th = 10.0 * (std::f32::consts::PI * (0.04 + 0.92 * u)).sin().powf(0.45);
        edge[i] = [pts[i][0] + nx * th, pts[i][1] + ny * th];
        edge[2 * WN - 1 - i] = [pts[i][0] - nx * th, pts[i][1] - ny * th];
    }
    pen.closed(&edge, 1.0, mix(w.seed, 1));
    for i in (1..WN - 1).step_by(2) {
        let p = pts[i];
        let j = pen.r(w.seed, 10 + i as u32) - 0.5;
        pen.dot(
            [p[0] + j * 6.0, p[1] - j * 6.0],
            0.8,
            mix(w.seed, 20 + i as u32),
        );
    }
}

pub fn egg(pen: &mut Pen, e: &Egg, ripe: f32) {
    if !pen.seen(e.p, 60.0) {
        return;
    }
    let s = e.seed;
    if e.ornate {
        let r = 30.0;
        pen.loop_(e.p, r, r * 0.96, 0.0, 1.0, mix(s, 1));
        // the shell's processes, each a short stalk with a knob
        for i in 0..16u32 {
            let a = i as f32 / 16.0 * std::f32::consts::TAU + h(s) * 0.4;
            let p0 = [e.p[0] + a.cos() * r, e.p[1] + a.sin() * r];
            let p1 = [e.p[0] + a.cos() * (r + 9.0), e.p[1] + a.sin() * (r + 9.0)];
            pen.line(&[p0, p1], 0.5, mix(s, 10 + i));
            pen.dot(p1, 0.9, mix(s, 40 + i));
        }
    } else {
        pen.loop_(e.p, 26.0, 23.0, h(s) * 3.0, 0.9, mix(s, 1));
        pen.loop_(e.p, 21.0, 18.0, h(s) * 3.0, 0.45, mix(s, 2));
    }
    // the embryo: dots at first, then a curled body with its eyes
    if ripe > 0.6 {
        pen.loop_(
            e.p,
            15.0,
            10.0,
            h(s ^ 9) * std::f32::consts::TAU,
            0.6,
            mix(s, 70),
        );
        pen.dot(
            at(e.p, dir(h(s ^ 9) * std::f32::consts::TAU), 10.0, 3.0),
            0.9,
            mix(s, 71),
        );
    } else {
        for i in 0..6u32 {
            let a = pen.r(s, 80 + i) * std::f32::consts::TAU;
            let o = 14.0 * pen.r(s, 90 + i);
            pen.dot(
                [e.p[0] + a.cos() * o, e.p[1] + a.sin() * o],
                0.8,
                mix(s, 100 + i),
            );
        }
    }
}

/// A cast cuticle: an empty outline, crumpled, the claws still on it.
pub fn cuticle(pen: &mut Pen, c: &Cuticle) {
    if !pen.seen(c.p, c.len) {
        return;
    }
    let d = dir(c.head);
    let s = Shape {
        lb: c.len * 0.96,
        wb: c.len * 0.34,
        crease: 0.06,
        creases: 5.0,
        taper: 0.25,
        ragged: 0.12,
    };
    let mut pts = [[0.0f32; 2]; 40];
    outline(c.p, d, &s, 0.0, c.seed, &mut pts);
    pen.closed(&pts, 0.7, mix(c.seed, 1));
    for k in 0..8u32 {
        let pair = (k / 2) as f32;
        let sy = if k % 2 == 0 { -1.0 } else { 1.0 };
        let x = if pair < 3.0 {
            (0.22 - 0.22 * pair) * s.lb
        } else {
            -0.48 * s.lb
        };
        let y = sy * s.wb * if pair < 3.0 { 0.55 } else { 0.25 };
        let a = at(c.p, d, x, y);
        let b = at(c.p, d, x + c.len * 0.03, y + sy * c.len * 0.035);
        pen.line(
            &[a, b, at(c.p, d, x + c.len * 0.05, y + sy * c.len * 0.02)],
            0.5,
            mix(c.seed, 10 + k),
        );
    }
}
