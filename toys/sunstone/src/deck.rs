//! The crossing as laid on the card for one exposure, seen from the deck: the overcast torn from grey
//! paper, the horizon a strip of white, the lands that rise over it, the swell's crests in perspective
//! (Eggeling's combs of lines), the ship's rails and stem in paper,
//! and the sunstone in the navigator's hand with its two images of one dot. All in the card's pixels.

use crate::cut::{bar, ellipse, Ink, Look, Stand};
use crate::eye::{clip_near, Eye, FOV};
use crate::geo;
use crate::voyage::{Voyage, FRESH};

pub const PAPER: [f32; 3] = [0.93, 0.92, 0.88];
pub const FOIL: [f32; 3] = [1.0, 1.0, 1.0];

pub fn paper(seed: f32) -> Look {
    Look::inked(PAPER, Ink::Paper, 0.0, 0.0, seed)
}
pub fn foil(seed: f32) -> Look {
    Look::inked(FOIL, Ink::Foil, 0.0, 0.0, seed)
}
pub fn grey(tone: f32, seed: f32) -> Look {
    Look::inked([tone; 3], Ink::Grey, 0.0, 0.0, seed)
}
pub fn card(stand: &mut Stand, size: [f32; 2]) {
    let pad = 40.0;
    let o = [
        [-pad, -pad],
        [size[0] + pad, -pad],
        [size[0] + pad, size[1] + pad],
        [-pad, size[1] + pad],
    ];
    stand.flat(
        &o,
        [0.0, 0.0],
        0.0,
        Look::inked([0.0; 3], Ink::Card, 0.0, 0.0, 0.5),
        1.0,
    );
}

/// A torn strip of the overcast: its bearing, height and span (degrees), thickness, tone and seed.
#[derive(Clone, Copy)]
pub struct Cloud {
    pub bearing: f64,
    pub elev: f32,
    pub span: f32,
    pub thick: f32,
    pub tone: f32,
    pub seed: f32,
}

pub fn clouds(seed: u32) -> Vec<Cloud> {
    let r = |k: u32| crate::cut::hash(seed as f32 + k as f32 * 0.37, k as f32 * 1.91);
    (0..44)
        .map(|i| {
            let k = i * 7;
            // denser and flatter toward the horizon, as an overcast's base seen from under it
            let e = r(k + 1);
            Cloud {
                bearing: 360.0 * r(k) as f64,
                elev: 1.0 + 48.0 * e * e,
                span: 40.0 + 60.0 * r(k + 2),
                thick: 1.5 + 9.0 * e + 3.0 * r(k + 3),
                tone: 0.2 + 0.32 * r(k + 4) + 0.15 * (1.0 - e),
                seed: i as f32 * 3.1 + 0.7,
            }
        })
        .collect()
}

/// What the deck scene needs besides the voyage.
pub struct Scene<'a> {
    pub clouds: &'a [Cloud],
    /// The swell's phase (crests passed), the time (s) and Reduce Motion.
    pub sea: f64,
    pub t: f64,
    pub still: bool,
}

pub fn lay(stand: &mut Stand, eye: &Eye, v: &Voyage, s: &Scene) {
    card(stand, eye.size);
    sky(stand, eye, s);
    horizon(stand, eye);
    lands(stand, eye, v);
    birds(stand, eye, v, s);
    sun(stand, eye, v);
    swell(stand, eye, v, s);
    sun_line(stand, eye, v);
    crate::ship::lay(stand, eye);
    stone(stand, eye, v);
}

pub fn sky(stand: &mut Stand, eye: &Eye, s: &Scene) {
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(40);
    for c in s.clouds {
        // the overcast drifts east on a westerly
        let b = c.bearing + if s.still { 0.0 } else { s.t * 0.4 };
        let rel = eye.rel(b);
        if rel.abs() > 0.5 * FOV + c.span * 0.5 + 6.0 {
            continue;
        }
        pts.clear();
        let n = 10;
        for k in 0..=n {
            let a = b - c.span as f64 * 0.5 + c.span as f64 * k as f64 / n as f64;
            let lift = (std::f32::consts::PI * k as f32 / n as f32).sin();
            if let Some(p) = eye.far(a, c.elev + c.thick * (0.55 + 0.45 * lift)) {
                pts.push(p);
            }
        }
        for k in (0..=n).rev() {
            let a = b - c.span as f64 * 0.5 + c.span as f64 * k as f64 / n as f64;
            if let Some(p) = eye.far(a, c.elev) {
                pts.push(p);
            }
        }
        if pts.len() >= 4 {
            let rim = [0.0, -eye.ppp];
            stand.torn(&pts, pts[0], 0.0, grey(c.tone, c.seed), rim);
        }
    }
}

pub fn horizon(stand: &mut Stand, eye: &Eye) {
    let w = eye.size[0];
    let (a, b) = (
        eye.far(eye.facing - 40.0, 0.0),
        eye.far(eye.facing + 40.0, 0.0),
    );
    if let (Some(a), Some(b)) = (a, b) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]).max(1.0);
        let k = w / l;
        let a = [a[0] - d[0] * k, a[1] - d[1] * k];
        let b = [b[0] + d[0] * k, b[1] + d[1] * k];
        stand.wobble = 0.3;
        stand.piece(&bar(a, b, 1.6 * eye.ppp), a, 0.0, paper(2.0));
        stand.wobble = 1.0;
    }
}

/// The heights over the horizon: Shetland, the Faroes, Iceland's glaciers if the ship strays north,
/// Greenland's mountains at the last. Drawn eight times their height (SOURCES.md), the sea hiding what
/// the Earth's curve hides.
fn lands(stand: &mut Stand, eye: &Eye, v: &Voyage) {
    const TALLER: f64 = 8.0;
    for (i, h) in geo::heights().enumerate() {
        let d = geo::dist(v.pos, h.at);
        let up = h.high - geo::hidden(d);
        if d < 2.0 || up <= 0.0 || d > 400.0 {
            continue;
        }
        let b = geo::bearing(v.pos, h.at);
        if eye.rel(b).abs() > 0.5 * FOV + 20.0 {
            continue;
        }
        let top = ((up / d * TALLER).atan().to_degrees() as f32).min(5.0);
        let half = (0.5 * h.wide / d).atan().to_degrees();
        let ice = h.land >= 2;
        let mut pts = Vec::with_capacity(8);
        let shape: &[(f64, f32)] = if ice {
            &[
                (-1.0, 0.0),
                (-0.6, 0.7),
                (-0.15, 1.0),
                (0.4, 0.92),
                (1.0, 0.0),
            ]
        } else {
            &[
                (-1.0, 0.0),
                (-0.45, 0.55),
                (-0.1, 1.0),
                (0.3, 0.6),
                (1.0, 0.0),
            ]
        };
        for &(u, k) in shape {
            if let Some(p) = eye.far(b + u * half, top * k) {
                pts.push(p);
            }
        }
        if pts.len() < 4 {
            continue;
        }
        // far land is paler: the air between
        let tone = (0.75 - (d / 600.0) as f32).clamp(0.3, 0.75);
        let look = if ice && d < 160.0 {
            paper(10.0 + i as f32)
        } else {
            grey(tone, 10.0 + i as f32)
        };
        stand.piece(&pts, pts[0], 0.0, look);
    }
}

/// Birds off Iceland: the sailing directions keep a ship far enough south of it to see only its birds.
fn birds(stand: &mut Stand, eye: &Eye, v: &Voyage, s: &Scene) {
    let iceland = geo::km(63.6, -19.0);
    let d = geo::dist(v.pos, iceland);
    if d > 380.0 {
        return;
    }
    let n = ((380.0 - d) / 60.0).ceil().clamp(1.0, 6.0) as usize;
    for i in 0..n {
        let k = i as f64;
        let t = if s.still { 0.0 } else { s.t };
        let b = geo::bearing(v.pos, iceland) - 40.0 + 23.0 * k + 6.0 * (t * 0.3 + k).sin();
        let e = 3.0 + 2.5 * (i % 3) as f32 + (t * 0.5 + k).cos() as f32;
        let Some(c) = eye.far(b, e) else { continue };
        let w = (9.0 + 3.0 * (i % 2) as f32) * eye.ppp;
        let flap = ((t * 6.0 + k * 1.7).sin() as f32) * 0.5;
        stand.wobble = 0.3;
        for side in [-1.0f32, 1.0] {
            let tip = [c[0] + side * w, c[1] - w * flap];
            stand.piece(&bar(c, tip, 1.3 * eye.ppp), c, 0.0, paper(40.0 + k as f32));
        }
        stand.wobble = 1.0;
    }
}

/// The sun at a sighting: for a moment the navigator's reckoning puts it where the stone said, a disc
/// of foil laid ray by ray; then it goes back behind the cloud as a pale disc of paper, taken away a
/// piece at a time as the reckoning grows old (time to sight again).
fn sun(stand: &mut Stand, eye: &Eye, v: &Voyage) {
    let Some((t0, _, _)) = v.sighted else { return };
    let age = (v.t - t0) as f32;
    if !(0.0..FRESH as f32).contains(&age) {
        return;
    }
    let (az, el) = v.sun();
    let Some(c) = eye.far(az, (el as f32).max(0.4)) else {
        return;
    };
    let r = eye.size[0] * 0.07;
    if age > 2.6 {
        // the reckoning remembered: a pale disc of grey paper and a ring of short rays, thinning
        stand.thin = ((age - 2.6) / (FRESH as f32 - 2.6))
            .clamp(0.0, 1.0)
            .powf(0.7);
        stand.piece(
            &ellipse(c, [r * 0.8, r * 0.8], 24, 0.0),
            c,
            0.0,
            grey(0.5, 62.0),
        );
        stand.wobble = 0.4;
        for k in 0..12 {
            let a = k as f32 * std::f32::consts::TAU / 12.0;
            let (s, co) = a.sin_cos();
            let p = [c[0] + co * r * 1.1, c[1] + s * r * 1.1];
            let q = [c[0] + co * r * 1.6, c[1] + s * r * 1.6];
            stand.piece(
                &bar(p, q, 2.0 * eye.ppp),
                p,
                0.0,
                grey(0.45, 63.0 + k as f32),
            );
        }
        stand.wobble = 1.0;
        stand.thin = 0.0;
        return;
    }
    let grow = (age / 0.6).min(1.0);
    let rays = ((age * 24.0) as usize).min(16);
    stand.piece(
        &ellipse(c, [r * grow, r * grow], 28, 0.0),
        c,
        0.0,
        foil(60.0),
    );
    stand.wobble = 0.4;
    for k in 0..rays {
        let a = k as f32 * std::f32::consts::TAU / 16.0;
        let (s, co) = a.sin_cos();
        let p = [c[0] + co * r * 1.35, c[1] + s * r * 1.35];
        let q = [c[0] + co * r * 2.4, c[1] + s * r * 2.4];
        stand.piece(&bar(p, q, 3.0 * eye.ppp), p, 0.0, foil(61.0 + k as f32));
    }
    stand.wobble = 1.0;
}

/// The swell's crests: straight lines on the sea, coming from the swell's bearing, so on the card they
/// run in a fan to the horizon that turns as the eye turns. Each a strip of paper, thinner far off.
fn swell(stand: &mut Stand, eye: &Eye, v: &Voyage, s: &Scene) {
    const SPACING: f32 = 7.0;
    const FACE: f32 = 0.35;
    let to = ((v.swell + 180.0) as f32).to_radians();
    let u = [to.sin(), to.cos()];
    let w = [u[1], -u[0]];
    let phase = s.sea.fract() as f32;
    let down = -crate::eye::EYE;
    for i in -72i32..=72 {
        let c = SPACING * (i as f32 + phase);
        let b = [u[0] * c, u[1] * c];
        let qb = eye.cam(b[0], b[1], down);
        let qw = eye.cam(w[0], w[1], 0.0);
        // the stretch of the crest in front of the eye and within the view's width (both linear in τ)
        let mut lo = -2000.0f32;
        let mut hi = 2000.0f32;
        let mut keep = |a: f32, k: f32| {
            // a + k τ > 0
            if k.abs() < 1e-6 {
                if a <= 0.0 {
                    lo = 1.0;
                    hi = 0.0;
                }
            } else if k > 0.0 {
                lo = lo.max(-a / k);
            } else {
                hi = hi.min(-a / k);
            }
        };
        let near = 3.0;
        keep(qb[0] - near, qw[0]);
        keep(400.0 - qb[0], -qw[0]);
        let m = 0.75;
        keep(qb[0] * m - qb[1], qw[0] * m - qw[1]);
        keep(qb[0] * m + qb[1], qw[0] * m + qw[1]);
        if hi - lo < 1.0 {
            continue;
        }
        let qu = eye.cam(u[0] * FACE, u[1] * FACE, 0.0);
        let [mut a0, mut b0, mut b1, mut a1] = face(eye, [qb, qw, qu], [lo, hi], down);
        // never thinner than a strip of paper can be cut
        let least = 1.4 * eye.ppp;
        for (p, q) in [(&mut a0, &mut a1), (&mut b0, &mut b1)] {
            if p[1] - q[1] < least {
                q[1] = p[1] - least;
            }
        }
        let tone = (0.45 + 0.55 * (1.0 - (qb[0] / 150.0).clamp(0.0, 1.0))).min(1.0);
        stand.wobble = 0.35;
        // paper only: a foil crest read as a streak, not the sun's glint
        let look = Look::inked(
            [tone * PAPER[0], tone * PAPER[1], tone * PAPER[2]],
            Ink::Paper,
            0.0,
            0.0,
            80.0 + i as f32,
        );
        stand.piece(&[a0, b0, b1, a1], a0, 0.0, look);
        stand.wobble = 1.0;
    }
}

/// A swell crest's height, m.
const CREST: f32 = 0.12;

/// A swell crest's face, `lo..hi` along it: from the trough's line on the sea up to its top and back
/// along the swell (`q`: the crest's base, its run and its breadth, in the camera's terms), so the strip
/// has breadth on the sea as well as height and a crest running straight away from the eye is a wedge
/// narrowing to the horizon like the others, never a hair. Of the two ways back, the one that reads
/// thicker on the card (height and breadth adding, not cancelling).
fn face(eye: &Eye, q: [[f32; 3]; 3], span: [f32; 2], down: f32) -> [[f32; 2]; 4] {
    let [qb, qw, qu] = q;
    let at = |t: f32, top: bool, way: f32| {
        let (up, back) = if top { (CREST, way) } else { (0.0, 0.0) };
        eye.px([
            qb[0] + qw[0] * t + qu[0] * back,
            qb[1] + qw[1] * t + qu[1] * back,
            down + up,
        ])
    };
    let quad = |way: f32| {
        [
            at(span[0], false, way),
            at(span[1], false, way),
            at(span[1], true, way),
            at(span[0], true, way),
        ]
    };
    let thick = |p: &[[f32; 2]; 4]| {
        let d = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
        let e = [p[3][0] - p[0][0], p[3][1] - p[0][1]];
        (d[0] * e[1] - d[1] * e[0]).abs() / d[0].hypot(d[1]).max(1e-3)
    };
    let (one, other) = (quad(1.0), quad(-1.0));
    if thick(&one) >= thick(&other) {
        one
    } else {
        other
    }
}

/// At a sighting, the line from the stone to the sun's place laid along the sea, segment by segment.
fn sun_line(stand: &mut Stand, eye: &Eye, v: &Voyage) {
    let Some((t0, facing, _)) = v.sighted else {
        return;
    };
    let age = (v.t - t0) as f32;
    if !(0.0..3.0).contains(&age) {
        return;
    }
    let (s, c) = (facing as f32).to_radians().sin_cos();
    let n = ((age * 30.0) as usize).min(15);
    stand.thin = ((age - 2.0) / 1.0).clamp(0.0, 1.0);
    let mut poly = Vec::with_capacity(8);
    let mut cut = Vec::with_capacity(8);
    for k in 0..n {
        let (d0, d1) = (
            12.0 * 1.45f32.powi(k as i32),
            12.0 * 1.45f32.powi(k as i32 + 1) * 0.8,
        );
        let half = 0.5;
        poly.clear();
        for (d, sd) in [(d0, -half), (d1, -half), (d1, half), (d0, half)] {
            let east = s * d + c * sd;
            let north = c * d - s * sd;
            poly.push(eye.cam(east, north, -crate::eye::EYE));
        }
        clip_near(&poly, 1.0, &mut cut);
        if cut.len() >= 3 {
            let pts: Vec<[f32; 2]> = cut.iter().map(|q| eye.px(*q)).collect();
            stand.piece(&pts, pts[0], 0.0, foil(90.0 + k as f32));
        }
    }
    stand.thin = 0.0;
}

/// The sunstone in the navigator's hand: a rhomb of Iceland spar over a white card with one dot on it,
/// seen through as two dots, one dark as ink and one pale while the stone lies off the sun's line. Their
/// darkness is the two images' brightness. Matched, each dot is ringed in foil at once, the rings growing
/// as the hold builds; at the sighting, rays of foil burst from the stone.
fn stone(stand: &mut Stand, eye: &Eye, v: &Voyage) {
    let [w, h] = eye.size;
    let c = [w * 0.5, h * 0.8];
    let side = w * 0.36;
    let (sa, ca) = (-0.3f32).sin_cos();
    let a = [ca * side, sa * side];
    // the rhomb's acute angle, about 78° (calcite's cleavage)
    let ang = -0.3 + 78f32.to_radians();
    let b = [ang.cos() * side * 0.8, ang.sin() * side * 0.8];
    let corner = |u: f32, k: f32| [c[0] + a[0] * u + b[0] * k, c[1] + a[1] * u + b[1] * k];
    let quad = |s: f32| [corner(-s, -s), corner(s, -s), corner(s, s), corner(-s, s)];
    let rh = quad(0.5);
    let lit = v.sighted.map_or(9.0, |(t0, _, _)| (v.t - t0) as f32);
    // the sighting's flare: long rays of foil round the stone, laid out and then taken in
    if lit < 1.2 {
        let reach = (lit / 0.25).min(1.0);
        stand.thin = ((lit - 0.7) / 0.5).clamp(0.0, 1.0);
        stand.wobble = 0.4;
        for k in 0..20 {
            let t = k as f32 * std::f32::consts::TAU / 20.0 + 0.1;
            let (s, co) = t.sin_cos();
            let long = if k % 2 == 0 { 1.0 } else { 0.7 };
            let p = [c[0] + co * side * 0.55, c[1] + s * side * 0.45];
            let q = [
                c[0] + co * side * (0.55 + 0.6 * long * reach),
                c[1] + s * side * (0.45 + 0.6 * long * reach),
            ];
            stand.piece(&bar(p, q, 4.0 * eye.ppp), p, 0.0, foil(130.0 + k as f32));
        }
        stand.wobble = 1.0;
        stand.thin = 0.0;
    }
    // the card under it, then the crystal: clear spar over white
    stand.piece(&quad(0.62), c, -0.3, paper(100.0));
    stand.piece(&rh, c, -0.3, paper(101.0));
    stand.wobble = 0.35;
    for i in 0..4 {
        stand.piece(
            &bar(rh[i], rh[(i + 1) % 4], 2.4 * eye.ppp),
            rh[i],
            0.0,
            foil(102.0 + i as f32),
        );
    }
    stand.wobble = 1.0;
    // the dot's two images, along the crystal's long diagonal: darker the brighter its image
    let d = [(a[0] + b[0]) * 0.17, (a[1] + b[1]) * 0.17];
    let r = w * 0.062;
    let matched = v.matched;
    // the two images' difference: unmatched, one dot is always near black and one pale (never grey on
    // grey), a little further apart the further off the line; matched, the two are one grey
    let apart = ((v.images[0] - v.images[1]) as f32 / 0.21).tanh();
    let spread = if matched {
        0.0
    } else {
        (0.3 + 0.06 * apart.abs()) * if apart < 0.0 { -1.0 } else { 1.0 }
    };
    for (k, s) in [(0usize, -1.0f32), (1, 1.0)] {
        let tone = 0.4 + spread * s;
        let p = [c[0] + d[0] * s, c[1] + d[1] * s];
        if matched || lit < 0.7 {
            // matched: a ring of foil round each dot, thicker as the hold builds
            let hold = if lit < 0.7 { 1.0 } else { v.hold as f32 };
            let rr = r * (1.25 + 0.35 * hold);
            stand.piece(
                &ellipse(p, [rr, rr], 30, 0.0),
                p,
                0.0,
                foil(112.0 + k as f32),
            );
        }
        stand.piece(
            &ellipse(p, [r, r], 30, 0.0),
            p,
            0.0,
            grey(tone.clamp(0.03, 0.9), 110.0 + k as f32),
        );
    }
}
