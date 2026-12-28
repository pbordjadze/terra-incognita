//! The cel: what is inked on the clear sheet over the background for each drawing, in black and white India ink
//! as McCay inked the Lusitania's cels: the bottles, bobbing, each a black shape with a white glint; the track a
//! bottle has come by, dashed a day a dash; the ghosts of a new throw's next weeks, in grey; a splash; and, when a
//! note is out, its marks in white on the black card.

use crate::drift::Drift;
use crate::fleet::{Fleet, Kind, GHOST_DAYS};
use crate::note::Stroke;
use crate::view::View;
use toy_kit::paint::Painter;

pub const BLACK: [f32; 4] = [0.04, 0.04, 0.04, 1.0];
pub const WHITE: [f32; 4] = [0.95, 0.95, 0.95, 1.0];

/// How big a bottle is drawn at a place (pixels from cork to base).
pub fn size_at(view: &View, near: f64, lon: f64, lat: f64) -> f32 {
    let k = (near / view.depth(lon, lat)).powf(0.7).clamp(0.22, 1.35);
    (17.0 * view.ppp * k) as f32
}

/// A bottle at `p` (pixels), `len` long, at `angle` (radians from upright); `glint` its white highlight's
/// strength, `ink` its colour.
pub fn bottle(pt: &mut Painter, p: [f32; 2], len: f32, angle: f32, ink: [f32; 4], glint: f32) {
    let (s, c) = angle.sin_cos();
    let at = |a: f32, side: f32| [p[0] + s * a + c * side, p[1] - c * a + s * side];
    let body = len * 0.19;
    pt.line(at(-0.32 * len, 0.0), at(0.12 * len, 0.0), body, 0.8, ink);
    pt.line(
        at(0.12 * len, 0.0),
        at(0.42 * len, 0.0),
        body * 0.42,
        0.8,
        ink,
    );
    pt.line(
        at(0.42 * len, 0.0),
        at(0.5 * len, 0.0),
        body * 0.5,
        0.8,
        ink,
    );
    if glint > 0.01 {
        let w = [WHITE[0], WHITE[1], WHITE[2], glint];
        pt.line(
            at(-0.26 * len, -body * 0.45),
            at(0.06 * len, -body * 0.45),
            (len * 0.035).max(0.6),
            0.6,
            w,
        );
    }
}

/// The water's white ripple under a bottle afloat.
fn ripple(pt: &mut Painter, p: [f32; 2], len: f32, phase: f32, alpha: f32) {
    let w = [WHITE[0], WHITE[1], WHITE[2], alpha];
    let r = (len * 0.05).max(0.5);
    let k = 0.6 + 0.4 * phase.sin();
    pt.line(
        [p[0] - len * 0.55 * k, p[1] + len * 0.32],
        [p[0] - len * 0.18, p[1] + len * 0.28],
        r,
        0.6,
        w,
    );
    pt.line(
        [p[0] + len * 0.18, p[1] + len * 0.28],
        [p[0] + len * 0.6 * k, p[1] + len * 0.33],
        r,
        0.6,
        w,
    );
}

/// A track's dashes, from the throw along `days` of its daily points (the last part `upto` of them, 0..1).
fn track(
    pt: &mut Painter,
    view: &View,
    d: &Drift,
    from_day: usize,
    upto: f64,
    width: f32,
    ink: [f32; 4],
) {
    let n = d.track.len();
    let end = ((n as f64 - 1.0) * upto.clamp(0.0, 1.0)).floor() as usize;
    let mut last: Option<[f32; 2]> = None;
    for (i, q) in d.track.iter().enumerate().take(end + 1).skip(from_day) {
        let Some(p) = view.px(q[0] as f64, q[1] as f64) else {
            last = None;
            continue;
        };
        let p = [p[0] as f32, p[1] as f32];
        if let Some(a) = last {
            // a dash a day, the next day left open
            if i % 2 == 1 {
                pt.line(a, p, width, 0.7, ink);
            }
        }
        last = Some(p);
    }
}

/// Everything on the sea for this drawing.
pub struct Sea<'a> {
    pub view: &'a View,
    pub fleet: &'a Fleet,
    pub now: f64,
    pub t: f64,
    /// the depth of Hatteras, where a bottle is drawn its full size
    pub near: f64,
    /// a friend's bottle's track drawing itself (0..1), and the one held out on the card, if any
    pub reveal: f64,
    pub held: Option<usize>,
    /// seconds since the ghosts were thrown
    pub ghost_age: f64,
}

pub fn sea(pt: &mut Painter, s: &Sea) {
    let ppp = s.view.ppp as f32;
    for (i, b) in s.fleet.bottles.iter().enumerate() {
        let own = matches!(b.kind, Kind::Own(_));
        let reveal = if b.kind == Kind::Friend {
            s.reveal
        } else {
            1.0
        };
        for (k, d) in b.legs.iter().enumerate() {
            let from = if own {
                d.track.len().saturating_sub(45)
            } else {
                0
            };
            let alpha = if own {
                0.35
            } else {
                0.8 - 0.06 * (b.legs.len() - 1 - k) as f32
            };
            let ink = [BLACK[0], BLACK[1], BLACK[2], alpha];
            let upto = if k + 1 == b.legs.len() {
                reveal
            } else {
                reveal.max(0.999)
            };
            track(
                pt,
                s.view,
                d,
                from,
                upto,
                ppp * if own { 0.45 } else { 0.7 },
                ink,
            );
        }
        if Some(i) == s.held {
            continue;
        }
        let (lon, lat) = if reveal < 1.0 {
            let d = b.last();
            let j = ((d.track.len() as f64 - 1.0) * reveal).floor() as usize;
            let q = d.track[j.min(d.track.len() - 1)];
            (q[0] as f64, q[1] as f64)
        } else {
            b.at(s.now)
        };
        let Some(p) = s.view.px(lon, lat) else {
            continue;
        };
        let len = size_at(s.view, s.near, lon, lat);
        let t = s.t as f32 + b.bob as f32;
        let ashore = b.ashore() && reveal >= 1.0;
        let (angle, lift) = if ashore {
            (1.45, 0.0)
        } else {
            (0.32 * (2.1 * t).sin(), len * 0.08 * (1.3 * t).sin())
        };
        let p = [p[0] as f32, p[1] as f32 - len * 0.2 + lift];
        if !ashore {
            ripple(pt, p, len, t * 1.7, if own { 0.55 } else { 0.85 });
        }
        let glint = if own { 0.5 } else { 0.95 };
        bottle(pt, p, len, angle, BLACK, glint);
    }
    ghosts(pt, s);
}

/// The next weeks of the newest throw, run on ahead in a few seconds and fading.
fn ghosts(pt: &mut Painter, s: &Sea) {
    if s.fleet.ghosts.is_empty() {
        return;
    }
    let run = (s.ghost_age / 5.0).clamp(0.0, 1.0);
    let fade = 1.0 - ((s.ghost_age - 7.0) / 5.0).clamp(0.0, 1.0);
    if fade <= 0.0 {
        return;
    }
    let ppp = s.view.ppp as f32;
    for g in &s.fleet.ghosts {
        let days = run * GHOST_DAYS;
        let n = g.track.len();
        if n == 0 {
            continue;
        }
        let upto = (days / (n.max(2) - 1) as f64).min(1.0);
        let ink = [0.3, 0.3, 0.3, 0.45 * fade as f32];
        track(pt, s.view, g, 0, upto, ppp * 0.45, ink);
        let j = (days.floor() as usize).min(n - 1);
        let q = g.track[j];
        if let Some(p) = s.view.px(q[0] as f64, q[1] as f64) {
            let len = size_at(s.view, s.near, q[0] as f64, q[1] as f64) * 0.8;
            let a = 0.3 * (2.0 * s.t as f32 + j as f32).sin();
            bottle(pt, [p[0] as f32, p[1] as f32 - len * 0.2], len, a, ink, 0.0);
        }
    }
}

/// A splash where a bottle went in, `age` seconds after (drawn for about a second).
pub fn splash(pt: &mut Painter, view: &View, near: f64, at: (f64, f64), age: f64) {
    if !(0.0..1.2).contains(&age) {
        return;
    }
    let Some(p) = view.px(at.0, at.1) else {
        return;
    };
    let p = [p[0] as f32, p[1] as f32];
    let len = size_at(view, near, at.0, at.1);
    let a = age as f32;
    let w = [
        WHITE[0],
        WHITE[1],
        WHITE[2],
        (1.0 - a / 1.2).clamp(0.0, 1.0),
    ];
    for k in 0..7 {
        let side = (k as f32 - 3.0) * 0.45;
        let up = (2.6 - side.abs() * 0.6) * len;
        let x = p[0] + side * len * a * 1.6;
        let y = p[1] - up * (a * 2.2 - a * a * 2.0).max(0.0);
        pt.disc([x, y], len * 0.09, 0.8, w);
    }
    // the rings, laid on the sea in perspective
    for r in [0.6, 1.1] {
        let rad = r * a as f64 * 35.0;
        let mut last: Option<[f32; 2]> = None;
        for k in 0..=24 {
            let th = k as f64 / 24.0 * std::f64::consts::TAU;
            let lat = at.1 + rad / 111.0 * th.sin();
            let lon = at.0 + rad / (111.0 * at.1.to_radians().cos()) * th.cos();
            if let Some(q) = view.px(lon, lat) {
                let q = [q[0] as f32, q[1] as f32];
                if let Some(l) = last {
                    pt.line(l, q, (len * 0.04).max(0.6), 0.7, w);
                }
                last = Some(q);
            }
        }
    }
}

/// The card's drawing square, in pixels (left, top, side).
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub center: [f32; 2],
    pub half: [f32; 2],
    pub square: [f32; 3],
    /// the bottle to tap, at the card's foot (centre, length)
    pub cork: [f32; 3],
}

impl Card {
    pub fn new(size: [f64; 2]) -> Card {
        let (w, h) = (size[0] as f32, size[1] as f32);
        let hw = (w * 0.42).min(h * 0.3);
        let hh = hw * 1.22;
        let center = [w * 0.5, h * 0.5];
        let side = hw * 1.7;
        let square = [center[0] - side * 0.5, center[1] - hh + hw * 0.15, side];
        let cork = [center[0], center[1] + hh - hw * 0.28, hw * 0.42];
        Card {
            center,
            half: [hw, hh],
            square,
            cork,
        }
    }

    /// A point on the paper (0..256) at a pixel, if it is on the drawing square.
    pub fn paper(&self, px: [f32; 2]) -> Option<[u8; 2]> {
        let x = (px[0] - self.square[0]) / self.square[2];
        let y = (px[1] - self.square[1]) / self.square[2];
        ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y))
            .then(|| [(x * 255.0).round() as u8, (y * 255.0).round() as u8])
    }

    pub fn px(&self, p: [u8; 2]) -> [f32; 2] {
        [
            self.square[0] + p[0] as f32 / 255.0 * self.square[2],
            self.square[1] + p[1] as f32 / 255.0 * self.square[2],
        ]
    }

    pub fn inside(&self, px: [f32; 2]) -> bool {
        (px[0] - self.center[0]).abs() < self.half[0]
            && (px[1] - self.center[1]).abs() < self.half[1]
    }

    pub fn on_cork(&self, px: [f32; 2]) -> bool {
        (px[0] - self.cork[0]).abs() < self.cork[2] * 0.75
            && (px[1] - self.cork[1]).abs() < self.cork[2] * 0.45
    }
}

/// The note's marks in white ink, as far as `ink` of their length has been drawn (all of it: f32::MAX); older
/// throws' marks a little greyer. Returns the length there is to draw.
pub fn note(
    pt: &mut Painter,
    card: &Card,
    strokes: &[Stroke],
    legs: usize,
    ink: f32,
    open: f32,
    ppp: f32,
) -> f32 {
    let mut left = ink;
    let mut all = 0.0;
    let r = 1.4 * ppp;
    for s in strokes.iter().filter(|s| !s.points.is_empty()) {
        let age = legs.saturating_sub(1 + s.leg as usize) as f32;
        let g = (0.95 - 0.07 * age).max(0.6);
        let c = [g, g, g, open];
        let first = card.px(s.points[0]);
        if s.points.len() == 1 && left > 0.0 {
            pt.disc(first, r * 1.2, 0.8, c);
        }
        let mut a = first;
        for p in &s.points[1..] {
            let b = card.px(*p);
            let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            all += l;
            if left > 0.0 {
                let f = (left / l.max(1e-3)).min(1.0);
                pt.line(
                    a,
                    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f],
                    r,
                    0.8,
                    c,
                );
                left -= l;
            }
            a = b;
        }
        all += 1.0;
        left -= 1.0;
    }
    all
}

/// The card's own drawing: the bottle at its foot (to be tapped to throw), in white ink as the film's titles
/// drew their pictures, leaning and rocking a little.
pub fn cork(pt: &mut Painter, card: &Card, open: f32, t: f64) {
    let len = card.cork[2] * 1.25;
    let a = 1.15 + 0.08 * (t as f32 * 2.2).sin();
    let (s, c) = a.sin_cos();
    let at = |along: f32, side: f32| {
        let (u, v) = (along * len, side * len);
        [card.cork[0] + s * u + c * v, card.cork[1] - c * u + s * v]
    };
    let w = [WHITE[0], WHITE[1], WHITE[2], open];
    let pen = (len * 0.018).max(1.0);
    // the glass in outline, as the pen draws it: the body, round shoulders, the neck and its lip
    const SIDE: [(f32, f32); 9] = [
        (-0.40, 0.16),
        (0.02, 0.165),
        (0.10, 0.15),
        (0.16, 0.10),
        (0.20, 0.065),
        (0.40, 0.06),
        (0.41, 0.08),
        (0.45, 0.08),
        (0.46, 0.06),
    ];
    for side in [-1.0, 1.0] {
        for k in 1..SIDE.len() {
            let (a0, w0) = SIDE[k - 1];
            let (a1, w1) = SIDE[k];
            pt.line(at(a0, side * w0), at(a1, side * w1), pen, 0.8, w);
        }
    }
    // the base, a little rounded
    for k in 0..6 {
        let f = |k: f32| {
            let q = (k / 6.0 - 0.5) * std::f32::consts::PI;
            at(-0.40 - 0.03 * q.cos(), 0.16 * q.sin() * 1.0)
        };
        pt.line(f(k as f32), f(k as f32 + 1.0), pen, 0.8, w);
    }
    // the note rolled inside, tied, and a glint down the glass
    let paper = [0.82, 0.82, 0.82, open];
    pt.line(at(-0.30, 0.0), at(0.10, 0.0), len * 0.075, 0.8, paper);
    pt.line(
        at(-0.06, -0.085),
        at(-0.06, 0.085),
        pen * 0.8,
        0.8,
        [0.0, 0.0, 0.0, open],
    );
    pt.line(at(-0.33, -0.115), at(-0.02, -0.12), pen * 0.8, 0.8, w);
    // the cork, hatched
    pt.line(
        at(0.46, 0.0),
        at(0.56, 0.0),
        len * 0.055,
        0.8,
        [0.5, 0.5, 0.5, open],
    );
    for k in 0..3 {
        let u = 0.48 + 0.03 * k as f32;
        pt.line(
            at(u, -0.05),
            at(u + 0.015, 0.05),
            pen * 0.6,
            0.8,
            [0.15, 0.15, 0.15, open],
        );
    }
}

/// The marks' whole length on the card (pixels), as `note` counts it.
pub fn length(card: &Card, strokes: &[Stroke]) -> f32 {
    let mut all = 0.0;
    for s in strokes.iter().filter(|s| !s.points.is_empty()) {
        let mut a = card.px(s.points[0]);
        for p in &s.points[1..] {
            let b = card.px(*p);
            all += ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            a = b;
        }
        all += 1.0;
    }
    all
}

/// The paper's point the pen has reached after `ink` of the marks' length.
pub fn head(card: &Card, strokes: &[Stroke], ink: f32) -> Option<[u8; 2]> {
    let mut left = ink;
    for s in strokes.iter().filter(|s| !s.points.is_empty()) {
        let mut a = card.px(s.points[0]);
        for p in &s.points[1..] {
            let b = card.px(*p);
            left -= ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            if left <= 0.0 {
                return Some(*p);
            }
            a = b;
        }
        left -= 1.0;
        if left <= 0.0 {
            return s.points.last().copied();
        }
    }
    None
}
