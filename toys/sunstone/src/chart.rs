//! The landfall, laid on the card as a chart once the ship comes ashore: above, the whole crossing from
//! Norway past Shetland, the Faroes and Iceland to Greenland (stretched north to south so the tracks part);
//! below, Greenland's south-east coast close, where each player's ship met it, each by its sign, and the
//! landing at 61° N a star of foil. This round's track grows piece by piece and its mark comes down big,
//! then takes its place among the others.

use crate::cut::{bar, ellipse, Stand};
use crate::deck::{card, foil, grey, paper};
use crate::eye::clip_rect;
use crate::geo;
use crate::voyage::{Mark, Voyage, PLAYERS};

struct Map {
    rect: [f32; 4],
    lon: [f64; 2],
    lat: [f64; 2],
}

impl Map {
    fn px(&self, lat: f64, lon: f64) -> [f32; 2] {
        let u = (lon - self.lon[0]) / (self.lon[1] - self.lon[0]);
        let v = (self.lat[1] - lat) / (self.lat[1] - self.lat[0]);
        [
            self.rect[0] + (self.rect[2] - self.rect[0]) * u as f32,
            self.rect[1] + (self.rect[3] - self.rect[1]) * v as f32,
        ]
    }
    fn km(&self, p: [f32; 2]) -> [f32; 2] {
        let (lat, lon) = geo::latlon([p[0] as f64, p[1] as f64]);
        self.px(lat, lon)
    }
}

fn maps(size: [f32; 2]) -> (Map, Map) {
    let [w, h] = size;
    let whole = Map {
        rect: [w * 0.04, h * 0.07, w * 0.96, h * 0.27],
        lon: [-47.0, 8.0],
        lat: [57.5, 67.0],
    };
    // close: the same scale both ways (a degree of longitude is 0.485 of one of latitude here)
    let top = h * 0.32;
    let bottom = h * 0.95;
    let lat_span = 4.6;
    let px_lat = (bottom - top) as f64 / lat_span;
    let lon_span = w as f64 * 0.92 / (px_lat * 0.4848);
    let c = geo::coast_lon(geo::LAT).unwrap_or(-42.55) + 0.6;
    let close = Map {
        rect: [w * 0.04, top, w * 0.96, bottom],
        lon: [c - lon_span * 0.5, c + lon_span * 0.5],
        lat: [geo::LAT - 2.1, geo::LAT + 2.5],
    };
    (whole, close)
}

/// The chart `since` seconds after the ship came ashore (`grow` 0..1: the chart laid; `drop` 0..1: this
/// round's mark come down to its place).
pub fn lay(stand: &mut Stand, size: [f32; 2], ppp: f32, v: &Voyage, grow: f32, drop: f32) {
    card(stand, size);
    let (whole, close) = maps(size);
    stand.thin = 1.0 - grow;
    lands(stand, &whole);
    lands(stand, &close);
    frame(stand, &whole, ppp);
    frame(stand, &close, ppp);
    latitude(stand, &close, ppp);
    stand.thin = 0.0;
    for m in v.marks.iter().flatten() {
        let now = v.last == Some(m.who);
        let shown = if now { grow } else { 1.0 };
        track(stand, &whole, m, ppp, shown, now);
        track(stand, &close, m, ppp, shown, now);
    }
    star(stand, &close, ppp);
    if let Some(m) = v.last.and_then(|w| v.marks[w].as_ref()) {
        if drop >= 1.0 {
            reach(stand, &close, m, ppp);
        }
    }
    for m in v.marks.iter().flatten() {
        let now = v.last == Some(m.who);
        if now && grow < 1.0 {
            continue;
        }
        let at = place(&close, m);
        let (p, r) = if now {
            // centre stage, big, then down to its place
            let mid = [size[0] * 0.5, size[1] * 0.6];
            let e = 1.0 - (1.0 - drop).powi(3);
            (
                [mid[0] + (at[0] - mid[0]) * e, mid[1] + (at[1] - mid[1]) * e],
                (70.0 - 48.0 * e) * ppp,
            )
        } else {
            (at, 18.0 * ppp)
        };
        sign(stand, p, r, m.who, ppp);
        if now && drop >= 1.0 {
            stand.piece(&ring(p, r * 1.7, 2.0 * ppp), p, 0.0, foil(330.0));
        }
    }
}

/// Where a mark sits on the close view (held to its edge if the ship ended beyond it).
fn place(map: &Map, m: &Mark) -> [f32; 2] {
    let p = map.km([m.end[0] as f32, m.end[1] as f32]);
    let pad = 16.0;
    [
        p[0].clamp(map.rect[0] + pad, map.rect[2] - pad),
        p[1].clamp(map.rect[1] + pad, map.rect[3] - pad),
    ]
}

fn outline(map: &Map, coast: &[(f64, f64)]) -> Vec<[f32; 2]> {
    coast.iter().map(|&(lat, lon)| map.px(lat, lon)).collect()
}

fn lands(stand: &mut Stand, map: &Map) {
    let mut cut = Vec::with_capacity(64);
    for (k, coast) in [
        &geo::GREENLAND[..],
        &geo::ICELAND[..],
        &geo::FAROES[..],
        &geo::SHETLAND[..],
        &geo::NORWAY[..],
    ]
    .into_iter()
    .enumerate()
    {
        let pts = outline(map, coast);
        clip_rect(&pts, map.rect, &mut cut);
        if cut.len() >= 3 {
            let look = if k == 0 {
                grey(0.52, 300.0)
            } else {
                grey(0.4, 301.0 + k as f32)
            };
            stand.wobble = 0.6;
            stand.piece(&cut, cut[0], 0.0, look);
            stand.wobble = 1.0;
        }
    }
}

fn frame(stand: &mut Stand, map: &Map, ppp: f32) {
    let r = map.rect;
    let c = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]];
    stand.wobble = 0.3;
    for i in 0..4 {
        stand.piece(
            &bar(c[i], c[(i + 1) % 4], 1.6 * ppp),
            c[i],
            0.0,
            foil(310.0 + i as f32),
        );
    }
    stand.wobble = 1.0;
}

/// The latitude held, 61° N, a row of small squares of foil across the close view.
fn latitude(stand: &mut Stand, map: &Map, ppp: f32) {
    let a = map.px(geo::LAT, map.lon[0]);
    let b = map.px(geo::LAT, map.lon[1]);
    let n = 28;
    let s = 2.2 * ppp;
    for k in 0..n {
        let x = a[0] + (b[0] - a[0]) * (k as f32 + 0.5) / n as f32;
        let sq = [
            [x - s, a[1] - s],
            [x + s, a[1] - s],
            [x + s, a[1] + s],
            [x - s, a[1] + s],
        ];
        stand.piece(&sq, [x, a[1]], 0.0, grey(0.6, 320.0 + k as f32));
    }
}

fn star(stand: &mut Stand, map: &Map, ppp: f32) {
    let l = geo::landing();
    let c = map.km([l[0] as f32, l[1] as f32]);
    let pts: Vec<[f32; 2]> = (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let r = if i % 2 == 0 { 20.0 } else { 8.0 } * ppp;
            [c[0] + a.cos() * r, c[1] + a.sin() * r]
        })
        .collect();
    stand.piece(&pts, c, 0.0, foil(340.0));
}

/// How far this round's mark lies from the landing: a row of foil dots between them.
fn reach(stand: &mut Stand, map: &Map, m: &Mark, ppp: f32) {
    let l = geo::landing();
    let a = map.km([l[0] as f32, l[1] as f32]);
    let b = place(map, m);
    let d = (b[0] - a[0]).hypot(b[1] - a[1]);
    let n = ((d / (9.0 * ppp)) as usize).min(120);
    for k in 1..n {
        let u = k as f32 / n as f32;
        let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        stand.piece(
            &ellipse(p, [1.8 * ppp, 1.8 * ppp], 8, 0.0),
            p,
            0.0,
            foil(600.0 + k as f32),
        );
    }
}

fn track(stand: &mut Stand, map: &Map, m: &Mark, ppp: f32, shown: f32, now: bool) {
    let n = ((m.track.len() as f32 * shown).ceil() as usize).min(m.track.len());
    let w = if now { 2.6 } else { 1.6 } * ppp;
    let look = |k: usize| {
        if now {
            foil(400.0 + k as f32)
        } else if m.who == PLAYERS {
            grey(0.35, 400.0 + k as f32)
        } else {
            grey(0.62, 400.0 + k as f32)
        }
    };
    stand.wobble = 0.3;
    let r = map.rect;
    for k in 1..n {
        let (a, b) = (map.km(m.track[k - 1]), map.km(m.track[k]));
        let inside = |p: [f32; 2]| p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3];
        if !(inside(a) && inside(b)) {
            continue;
        }
        stand.piece(&bar(a, b, w), a, 0.0, look(k));
    }
    // the sightings along it, each a small disc
    if now {
        for (k, s) in m.sights.iter().enumerate() {
            let p = map.km(*s);
            if p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3] {
                stand.piece(
                    &ellipse(p, [3.0 * ppp, 3.0 * ppp], 10, 0.0),
                    p,
                    0.0,
                    paper(420.0 + k as f32),
                );
            }
        }
    }
    stand.wobble = 1.0;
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

/// A player's sign: a disc, a triangle, a square, a diamond; the ship no one navigated a small ring.
pub fn sign(stand: &mut Stand, c: [f32; 2], r: f32, who: usize, ppp: f32) {
    let poly = |n: usize, a0: f32| ellipse(c, [r, r], n, a0);
    let (pts, look) = match who {
        0 => (poly(28, 0.0), foil(500.0)),
        1 => (poly(3, -std::f32::consts::FRAC_PI_2), foil(501.0)),
        2 => (poly(4, std::f32::consts::FRAC_PI_4), foil(502.0)),
        3 => (poly(4, 0.0), foil(503.0)),
        _ => (ring(c, r * 0.7, 2.0 * ppp), grey(0.5, 504.0)),
    };
    stand.piece(&pts, c, 0.0, look);
    if who < PLAYERS {
        // a white paper centre, so foil signs read as signs and not as glints
        let inner = ellipse(c, [r * 0.32, r * 0.32], 14, 0.0);
        stand.piece(&inner, c, 0.0, paper(510.0 + who as f32));
    }
}
