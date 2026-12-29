//! The landfall, laid on the card once the ship comes ashore: the view from the sea west to Greenland's
//! south-east coast, its mountains and the inland ice behind them cut in grey and white paper, Cape
//! Farewell where the coast ends on the left, and at the middle Hvarf, the landing at 61° N, a cairn of foil
//! by three turf houses. Each player's ship lies off the coast where it met it, its sail marked with the
//! player's sign; this round's comes in big, then sails down to its place, and a row of foil dots along
//! the shore measures it from the cairn. A ship that missed the coast (south past the cape, or out of the
//! view's reach, or out of day) is lost: small, heeled over and half hidden in fog.

use crate::cut::{bar, ellipse, hash, Stand};
use crate::deck::{self, card, foil, grey, paper, Scene, PAPER};
use crate::eye::Eye;
use crate::geo;
use crate::voyage::{Mark, Voyage, PLAYERS};

/// Kilometres of coast either side of the landing that the view spans.
pub const SPAN: f64 = 260.0;

/// How far north (+) or south (−) of the landing a mark ended, km.
pub fn along(m: &Mark) -> f64 {
    m.end[1] - geo::landing()[1]
}

/// The ship missed the coast: past the cape, beyond the view or still at sea.
pub fn lost(m: &Mark) -> bool {
    !m.ashore || along(m).abs() > SPAN
}

/// The card's x of a place `along` km up the coast (held inside the view).
fn x_of(w: f32, along: f64) -> f32 {
    let u = (along / SPAN).clamp(-0.95, 0.95) as f32;
    w * (0.5 + 0.43 * u)
}

/// The landfall `grow` (0..1: the coast laid) and `drop` (0..1: this round's ship come to its place).
pub fn lay(stand: &mut Stand, eye: &Eye, v: &Voyage, s: &Scene, grow: f32, drop: f32) {
    let [w, h] = eye.size;
    card(stand, eye.size);
    stand.thin = 1.0 - grow;
    deck::sky(stand, eye, s);
    sea(stand, eye, s);
    deck::horizon(stand, eye);
    land(stand, eye);
    hvarf(stand, eye);
    stand.thin = 0.0;
    if grow < 1.0 {
        return;
    }
    for m in v.marks.iter().flatten() {
        let now = v.last == Some(m.who);
        let (at, len) = rest(eye, m);
        if now {
            // centre stage, big, then down to its place
            let mid = [w * 0.5, h * 0.8];
            let e = 1.0 - (1.0 - drop).powi(3);
            let p = [mid[0] + (at[0] - mid[0]) * e, mid[1] + (at[1] - mid[1]) * e];
            let big = w * 0.5;
            let heel = if lost(m) { 0.3 * e } else { 0.0 };
            if drop >= 1.0 {
                reach(stand, eye, at);
            }
            ship(stand, p, big + (len - big) * e, heel, m.who, eye.ppp);
            if lost(m) && drop >= 1.0 {
                fog(stand, at, len, 700.0);
            }
        } else {
            ship(
                stand,
                at,
                len,
                if lost(m) { 0.3 } else { 0.0 },
                m.who,
                eye.ppp,
            );
            if lost(m) {
                fog(stand, at, len, 720.0 + m.who as f32 * 9.0);
            }
        }
    }
}

/// Where a mark's ship lies off the coast, and how long it is drawn: each player a row of their own,
/// the ship no one navigated furthest out; a lost one smaller.
fn rest(eye: &Eye, m: &Mark) -> ([f32; 2], f32) {
    let [w, h] = eye.size;
    let x = x_of(w, along(m));
    let y = eye.hy + h * (0.075 + 0.07 * m.who.min(PLAYERS) as f32);
    let len = if lost(m) { w * 0.14 } else { w * 0.2 };
    ([x, y], len)
}

/// The sea between the eye and the coast: Eggeling's comb of lines, closer together toward the horizon,
/// coming in a crest at a time.
fn sea(stand: &mut Stand, eye: &Eye, s: &Scene) {
    let [w, h] = eye.size;
    let n = 16;
    let phase = s.sea.fract() as f32;
    stand.wobble = 0.35;
    for i in 0..n {
        let u = (i as f32 + phase) / n as f32;
        let y = eye.hy + (h - eye.hy) * u * u;
        let t = (0.6 + 3.2 * u) * eye.ppp;
        let tone = 0.35 + 0.55 * u;
        let look = if i % 6 == 0 {
            foil(800.0 + i as f32)
        } else {
            crate::cut::Look::inked(
                [tone * PAPER[0], tone * PAPER[1], tone * PAPER[2]],
                crate::cut::Ink::Paper,
                0.0,
                0.0,
                800.0 + i as f32,
            )
        };
        let a = [-10.0, y];
        let b = [w + 10.0, y];
        stand.piece(&bar(a, b, t), a, 0.0, look);
    }
    stand.wobble = 1.0;
}

/// Greenland from the sea: the inland ice a long white band, the coast's peaks in front of it, grey with
/// white caps, from the cape on the left to beyond the view on the right.
fn land(stand: &mut Stand, eye: &Eye) {
    let [w, h] = eye.size;
    let base = eye.hy;
    let cape = x_of(w, (geo::EAST_COAST[0].0 - geo::LAT) * geo::KM_LAT);
    // the ice behind
    let mut ice = Vec::with_capacity(16);
    ice.push([cape + w * 0.04, base]);
    for k in 0..=10 {
        let u = k as f32 / 10.0;
        let x = cape + w * 0.08 + (w + 20.0 - cape - w * 0.08) * u;
        let dome = 0.06 + 0.05 * u.sqrt() + 0.012 * hash(k as f32, 8.8);
        ice.push([x, base - h * dome]);
    }
    ice.push([w + 20.0, base]);
    stand.piece(&ice, ice[0], 0.0, grey(0.78, 820.0));
    // the peaks, cut one by one
    let mut x = cape;
    let mut k = 0;
    while x < w + 30.0 && k < 40 {
        let r1 = hash(k as f32 * 1.7, 3.1);
        let r2 = hash(k as f32 * 2.3, 5.9);
        let half = w * (0.05 + 0.05 * r1);
        // lower toward the cape
        let rise = ((x - cape) / (w * 0.12)).clamp(0.35, 1.0);
        let top = h * (0.07 + 0.08 * r2) * rise;
        let peak = [x + half * (0.2 * r2 - 0.1), base - top];
        let tri = [[x - half, base], peak, [x + half, base]];
        stand.piece(&tri, tri[0], 0.0, grey(0.42 + 0.18 * r1, 830.0 + k as f32));
        // its snow: the top third, white
        let cap = 0.36;
        let snow = [
            [peak[0] + (x - half - peak[0]) * cap, peak[1] + top * cap],
            peak,
            [peak[0] + (x + half - peak[0]) * cap, peak[1] + top * cap],
        ];
        stand.piece(&snow, snow[0], 0.0, paper(870.0 + k as f32));
        x += half * (1.1 + 0.5 * r2);
        k += 1;
    }
    // the cape's last low rocks running into the sea
    let tip = [
        [cape - w * 0.06, base],
        [cape - w * 0.02, base - h * 0.012],
        [cape + w * 0.02, base - h * 0.02],
        [cape + w * 0.04, base],
    ];
    stand.piece(&tip, tip[0], 0.0, grey(0.4, 910.0));
}

/// Hvarf, the landing: a cairn of foil stones on the shore and three turf houses by it.
fn hvarf(stand: &mut Stand, eye: &Eye) {
    let [w, h] = eye.size;
    let x = x_of(w, 0.0);
    let y = eye.hy + h * 0.016;
    // the shore it stands on: a strip of dark paper laid over the sea's edge
    let shore = [
        [x - w * 0.17, y + h * 0.008],
        [x - w * 0.14, y - h * 0.012],
        [x + w * 0.14, y - h * 0.012],
        [x + w * 0.17, y + h * 0.008],
    ];
    stand.piece(&shore, shore[0], 0.0, grey(0.22, 920.0));
    for (i, dx) in [-0.12f32, -0.075, 0.085].into_iter().enumerate() {
        let hx = x + w * dx;
        let (hw, hh) = (w * 0.036, h * 0.015);
        let wall = [
            [hx - hw, y - h * 0.004],
            [hx - hw * 0.85, y - h * 0.004 - hh],
            [hx + hw * 0.85, y - h * 0.004 - hh],
            [hx + hw, y - h * 0.004],
        ];
        stand.piece(&wall, wall[0], 0.0, grey(0.32, 930.0 + i as f32));
        let roof = bar(wall[1], wall[2], 2.4 * eye.ppp);
        stand.piece(&roof, roof[0], 0.0, paper(940.0 + i as f32));
    }
    // the cairn: stones of foil, wide below and narrowing, taller than the houses
    let s = w * 0.024;
    let rows: [(f32, usize); 5] = [(0.0, 3), (1.0, 3), (2.0, 2), (3.0, 2), (4.0, 1)];
    for (r, (row, n)) in rows.into_iter().enumerate() {
        for j in 0..n {
            let cx = x + (j as f32 - (n as f32 - 1.0) * 0.5) * s * 1.6;
            let cy = y - h * 0.006 - row * s * 1.25;
            let st = ellipse([cx, cy], [s * 0.85, s * 0.65], 9, 0.3 * j as f32);
            stand.piece(&st, [cx, cy], 0.0, foil(950.0 + (r * 4 + j) as f32));
        }
    }
}

/// How far this round's ship lies from the landing: a row of foil dots along its row, from the cairn.
fn reach(stand: &mut Stand, eye: &Eye, at: [f32; 2]) {
    let x0 = x_of(eye.size[0], 0.0);
    let d = at[0] - x0;
    let step = 9.0 * eye.ppp;
    let n = ((d.abs() / step) as usize).min(160);
    let y = at[1] + eye.size[1] * 0.012;
    for k in 0..n {
        let p = [x0 + d.signum() * step * k as f32, y];
        stand.piece(
            &ellipse(p, [2.0 * eye.ppp, 2.0 * eye.ppp], 8, 0.0),
            p,
            0.0,
            foil(600.0 + k as f32),
        );
    }
    // the cairn's own end of it, a taller post
    let a = [x0, y + 6.0 * eye.ppp];
    stand.piece(
        &bar(a, [x0, y - 6.0 * eye.ppp], 2.4 * eye.ppp),
        a,
        0.0,
        foil(599.0),
    );
}

/// Torn grey strips of fog across a lost ship.
fn fog(stand: &mut Stand, at: [f32; 2], len: f32, seed: f32) {
    for k in 0..2 {
        let y = at[1] - len * (0.5 - 0.45 * k as f32);
        let half = len * (0.9 + 0.3 * k as f32);
        let x = at[0] + len * 0.2 * (k as f32 - 1.0);
        let pts = [
            [x - half, y],
            [x + half, y - len * 0.04],
            [x + half, y + len * 0.05],
            [x - half, y + len * 0.04],
        ];
        stand.torn(&pts, pts[0], 0.0, grey(0.3, seed + k as f32), [0.0, -1.0]);
    }
}

/// A knarr side on, `len` long, its keel's middle at `at`, heeled `heel` radians, its sail marked with
/// the player's sign (the ship no one navigated grey, its sign a ring).
pub fn ship(stand: &mut Stand, at: [f32; 2], len: f32, heel: f32, who: usize, ppp: f32) {
    let (s, c) = heel.sin_cos();
    let p = |x: f32, y: f32| [at[0] + x * c - y * s, at[1] + x * s + y * c];
    let navigated = who < PLAYERS;
    let hull_look = if navigated {
        paper(960.0 + who as f32)
    } else {
        grey(0.4, 965.0)
    };
    // the hull: a long crescent, stem and stern rising
    let n = 12;
    let mut hull = Vec::with_capacity(2 * n + 6);
    for i in 0..=n {
        let u = -1.0 + 2.0 * i as f32 / n as f32;
        hull.push(p(u * len * 0.5, -len * 0.02 + len * 0.1 * (1.0 - u * u)));
    }
    hull.push(p(len * 0.56, -len * 0.2));
    for i in (0..=n).rev() {
        let u = -1.0 + 2.0 * i as f32 / n as f32;
        hull.push(p(u * len * 0.47, -len * 0.06 - len * 0.03 * u * u));
    }
    hull.push(p(-len * 0.56, -len * 0.2));
    stand.piece(&hull, at, heel, hull_look);
    // the mast and the sail
    let foot = p(0.0, -len * 0.06);
    let top = p(0.0, -len * 0.72);
    stand.piece(&bar(foot, top, 2.2 * ppp), foot, heel, grey(0.6, 967.0));
    let sail = [
        p(-len * 0.26, -len * 0.7),
        p(len * 0.26, -len * 0.7),
        p(len * 0.28, -len * 0.2),
        p(-len * 0.28, -len * 0.2),
    ];
    let sail_look = if navigated {
        paper(970.0 + who as f32)
    } else {
        grey(0.3, 975.0)
    };
    stand.piece(&sail, sail[0], heel, sail_look);
    sign(stand, p(0.0, -len * 0.45), len * 0.14, who, ppp);
}

fn ring(c: [f32; 2], r: f32, w: f32) -> Vec<[f32; 2]> {
    // a ring cut as a C (a cut piece has no holes): out round, a slit, back in
    let n = 32;
    let mut pts = Vec::with_capacity(2 * n + 2);
    for i in 0..=n {
        let a = 0.08 + (std::f32::consts::TAU - 0.16) * i as f32 / n as f32;
        pts.push([c[0] + a.cos() * r, c[1] + a.sin() * r]);
    }
    for i in (0..=n).rev() {
        let a = 0.08 + (std::f32::consts::TAU - 0.16) * i as f32 / n as f32;
        pts.push([c[0] + a.cos() * (r - w), c[1] + a.sin() * (r - w)]);
    }
    pts
}

/// A player's sign: a disc, a triangle, a square, a diamond, in foil; the ship no one navigated a grey ring.
pub fn sign(stand: &mut Stand, c: [f32; 2], r: f32, who: usize, ppp: f32) {
    let poly = |n: usize, a0: f32| ellipse(c, [r, r], n, a0);
    let (pts, look) = match who {
        0 => (poly(28, 0.0), foil(500.0)),
        1 => (poly(3, -std::f32::consts::FRAC_PI_2), foil(501.0)),
        2 => (poly(4, std::f32::consts::FRAC_PI_4), foil(502.0)),
        3 => (poly(4, 0.0), foil(503.0)),
        _ => (ring(c, r * 0.8, 2.0 * ppp), grey(0.55, 504.0)),
    };
    stand.piece(&pts, c, 0.0, look);
}
