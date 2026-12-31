//! The cel: what is inked on the clear sheet over the background for each drawing, in black and white India ink
//! as McCay inked the Lusitania's cels: the bottles, bobbing, each a black shape with a white glint; the track a
//! bottle has come by (a chart's pen line for someone's, dashed for the sea's own); the ghosts of a new throw's
//! next weeks, in grey; a splash; the bottle waiting off Hatteras. The note's paper and its marks are `pen.rs`.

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
    (17.0 * view.ppp * k * view.zoom.powf(0.8)) as f32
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

/// How a track is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    /// someone's: a chart's pen line, ticked every seventh day, the throw a ringed cross
    Chart,
    /// the sea's own: one faint unbroken line behind it, its wake on the chart (dashes far off crowd into
    /// specks that read as noise)
    Wake,
    /// the ghosts: a dash a day
    Dashes,
}

/// A track from the throw along its daily points (the first `upto` of them, 0..1), drawn as `line` says.
#[allow(clippy::too_many_arguments)] // a track's look is these eight things, each different for each kind
fn track(
    pt: &mut Painter,
    view: &View,
    d: &Drift,
    from_day: usize,
    upto: f64,
    width: f32,
    ink: [f32; 4],
    line: Line,
) {
    let chart = line == Line::Chart;
    let curved = line != Line::Dashes;
    let n = d.track.len();
    let end = ((n as f64 - 1.0) * upto.clamp(0.0, 1.0)).floor() as usize;
    let mut last: Option<[f32; 2]> = None;
    // a chart's track: the days' points joined by a curve in the pen's line, a little heavier and lighter by turns
    let mut run: Vec<[f32; 2]> = Vec::new();
    let nib = crate::curve::Nib {
        weight: width,
        ink,
        soft: 0.7,
        boil: 0.0,
    };
    let mut work = Vec::new();
    for (i, q) in d.track.iter().enumerate().take(end + 1).skip(from_day) {
        let Some(p) = view.px(q[0] as f64, q[1] as f64) else {
            crate::curve::ink(pt, &run, nib, f32::MAX, 7, 0, &[], &mut work);
            run.clear();
            last = None;
            continue;
        };
        let p = [p[0] as f32, p[1] as f32];
        if chart && i == 0 {
            pt.ring(p, width * 4.0, width * 0.9, 0.7, ink);
            pt.line(
                [p[0] - width * 6.0, p[1]],
                [p[0] + width * 6.0, p[1]],
                width * 0.5,
                0.6,
                ink,
            );
            pt.line(
                [p[0], p[1] - width * 6.0],
                [p[0], p[1] + width * 6.0],
                width * 0.5,
                0.6,
                ink,
            );
        }
        if let Some(a) = last {
            if chart {
                if i % 7 == 0 {
                    let (dx, dy) = (p[0] - a[0], p[1] - a[1]);
                    let l = (dx * dx + dy * dy).sqrt().max(1e-3);
                    let (nx, ny) = (-dy / l * width * 3.5, dx / l * width * 3.5);
                    pt.line(
                        [p[0] - nx, p[1] - ny],
                        [p[0] + nx, p[1] + ny],
                        width * 0.5,
                        0.6,
                        ink,
                    );
                }
            } else if !curved && i % 2 == 1 {
                // a dash a day, the next day left open
                pt.line(a, p, width, 0.7, ink);
            }
        }
        if curved {
            run.push(p);
        }
        last = Some(p);
    }
    crate::curve::ink(pt, &run, nib, f32::MAX, 7, 0, &[], &mut work);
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
    /// the bottle waiting off Hatteras to be taken up (pixels), when none is out
    pub waiting: Option<[f64; 2]>,
    /// how strongly the friend's bottle is ringed, as a chart rings what it shows (0..1)
    pub ringed: f32,
}

pub fn sea(pt: &mut Painter, s: &Sea) {
    let ppp = s.view.ppp as f32;
    sky(pt, s);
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
                0.2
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
                ppp * if own { 0.4 } else { 0.8 },
                ink,
                if own { Line::Wake } else { Line::Chart },
            );
        }
        if Some(i) == s.held {
            continue;
        }
        afloat(pt, s, b, reveal);
    }
    ghosts(pt, s);
    if let Some(w) = s.waiting {
        waiting(pt, s, [w[0] as f32, w[1] as f32]);
    }
}

/// The chart's sky in pen over the held wash (`sky.rs`), drawn on the unmoved picture and carried with the
/// camera when it trucks in.
fn sky(pt: &mut Painter, s: &Sea) {
    let v = s.view;
    let drawing = (s.t * crate::stage::FPS / crate::stage::TWOS as f64).floor() as u32;
    let lens = |p: [f32; 2]| {
        let q = v.lensed([p[0] as f64, p[1] as f64]);
        [q[0] as f32, q[1] as f32]
    };
    let clouds = crate::sky::Clouds {
        left: 0.0,
        width: v.size[0] as f32,
        horizon: v.horizon() as f32,
        banks: 10,
        seed: 3.0,
        lens: &lens,
    };
    let mut work = Vec::with_capacity(16);
    crate::sky::clouds(pt, &clouds, drawing, v.ppp as f32, &mut work);
    // where the wash of the sky stops at the sea, the horizon ruled in pen as in the close view, carried with
    // the camera: trucked in, it is ruled across the screen at the height the lens puts it
    let y = lens([0.0, v.horizon() as f32])[1];
    if y > 0.0 && y < v.size[1] as f32 {
        crate::sky::horizon(pt, 0.0, v.size[0] as f32, y, drawing, v.ppp as f32);
    }
}

/// The swell's period under the waiting bottle (seconds), and how often it sends a ring out.
const SWELL: f32 = 1.5;
const RINGS: f32 = 1.6;

/// The bottle waiting off Hatteras, alive from the first drawing: riding the swell up and over (rising fastest
/// at the start, so it is already moving when the iris opens on it), rocking out of time with it, and rings of the water it stirs going out in pen across the sea
/// in perspective, one after another, already on their way.
fn waiting(pt: &mut Painter, s: &Sea, at: [f32; 2]) {
    let ppp = s.view.ppp as f32;
    let len = size_at(s.view, s.near, -74.7, 35.4) * 1.9;
    let tau = std::f32::consts::TAU;
    let drawing = (s.t * crate::stage::FPS / crate::stage::TWOS as f64).floor() as u32;
    // posed for the drawing, not the moment it happens to be inked: the same drawing is the same pose, its
    // whites where they were, however often the cel is inked again within it
    let t = (drawing as f64 * crate::stage::TWOS as f64 / crate::stage::FPS) as f32;
    let swell = (tau * t / SWELL).sin();
    let lift = len * 0.2 * swell;
    let angle = 0.42 * (tau * t / 2.3 + 0.5).sin();
    let foot = [at[0], at[1] + len * 0.25];
    let mut work = Vec::with_capacity(48);
    for k in 0..2 {
        let age = (t / RINGS + 0.3 + 0.5 * k as f32).fract();
        stir(
            pt,
            foot,
            len * (0.45 + 1.1 * age),
            1.0 - age,
            ppp,
            (k, drawing),
            &mut work,
        );
    }
    let p = [at[0], at[1] - len * 0.2 - lift];
    // no white ripple under it: white on the sea's near-white paper only showed as a pale smudge, changing
    // length from drawing to drawing; the rings in pen carry the stirred water
    bottle(pt, p, len, angle, BLACK, 0.95);
    if swell > 0.55 {
        catch(pt, p, len, angle, drawing, ppp);
    }
}

/// The sun catching the waiting bottle's shoulder as it tops each swell, as the film cuts a highlight: a
/// four-pointed star scratched white into the black, and out on the paper beside it three short pen strokes
/// flicked away from the glass; a little different each drawing it is held.
fn catch(pt: &mut Painter, p: [f32; 2], len: f32, angle: f32, drawing: u32, ppp: f32) {
    let (s, c) = angle.sin_cos();
    let at = |a: f32, side: f32| [p[0] + s * a + c * side, p[1] - c * a + s * side];
    let o = at(0.12 * len, -0.07 * len);
    // cut wide enough that the gate's weave, moving the print a part of a pixel each frame, never thins a white
    // line to grey and back
    let w = (1.0 * ppp).max(1.5);
    let wob = |k: u32, j: u32| crate::curve::wobble(k, j, drawing);
    for k in 0..4u32 {
        let dir = angle + std::f32::consts::FRAC_PI_2 * k as f32 + 0.1 * wob(k, 1);
        let reach = len * if k % 2 == 0 { 0.085 } else { 0.05 } * (1.0 + 0.15 * wob(k, 2));
        let (ds, dc) = dir.sin_cos();
        let mid = [o[0] + dc * reach * 0.5, o[1] + ds * reach * 0.5];
        pt.line(o, mid, w, 0.5, WHITE);
        pt.line(
            mid,
            [o[0] + dc * reach, o[1] + ds * reach],
            w * 0.6,
            0.5,
            WHITE,
        );
    }
    pt.disc(o, w * 1.5, 0.5, WHITE);
    // the flicks: out from the glass's side, square to its length, fanned
    let out = [-c, -s];
    for k in 0..3u32 {
        let fan = (k as f32 - 1.0) * 0.55 + 0.08 * wob(k, 3);
        let (fs, fc) = fan.sin_cos();
        let d = [out[0] * fc - out[1] * fs, out[0] * fs + out[1] * fc];
        let r0 = len * (0.2 + 0.02 * wob(k, 4));
        let r1 = r0 + len * if k == 1 { 0.16 } else { 0.1 };
        let a = [o[0] + d[0] * r0, o[1] + d[1] * r0];
        let m = [o[0] + d[0] * (r0 + r1) * 0.5, o[1] + d[1] * (r0 + r1) * 0.5];
        pt.line(a, m, w * 0.9, 0.6, BLACK);
        pt.line(m, [o[0] + d[0] * r1, o[1] + d[1] * r1], w * 0.4, 0.6, BLACK);
    }
}

/// One ring of stirred water round `c`, `r` across, drawn as a pen goes round it on the sea in perspective:
/// in two arcs, front and back, the pen lifted between them, thinning as it goes out (`fade`).
fn stir(
    pt: &mut Painter,
    c: [f32; 2],
    r: f32,
    fade: f32,
    ppp: f32,
    (k, drawing): (u32, u32),
    work: &mut Vec<[f32; 2]>,
) {
    let nib = crate::curve::Nib {
        weight: ppp * (0.35 + 0.45 * fade),
        // opaque, greying as it goes out, so the pen's overlapping dabs never bead
        ink: {
            let g = BLACK[0] + (0.62 - BLACK[0]) * (1.0 - fade);
            [g, g, g, 1.0]
        },
        soft: 0.7,
        boil: 0.5 * ppp,
    };
    for (j, (a0, a1)) in [(0.25f32, 2.9f32), (3.5, 6.0)].iter().enumerate() {
        let pts: Vec<[f32; 2]> = (0..=16)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / 16.0;
                [c[0] + r * a.cos(), c[1] + r * 0.3 * a.sin()]
            })
            .collect();
        let id = 300 + 2 * k + j as u32;
        crate::curve::ink(pt, &pts, nib, f32::MAX, id, drawing, &[], work);
    }
}

/// One bottle where it is now (or as far along its track as it has drawn itself), rocking on the swell or lying
/// ashore; the friend's ringed.
fn afloat(pt: &mut Painter, s: &Sea, b: &crate::fleet::Bottle, reveal: f64) {
    let ppp = s.view.ppp as f32;
    let own = matches!(b.kind, Kind::Own(_));
    let (lon, lat) = if reveal < 1.0 {
        let d = b.last();
        let j = ((d.track.len() as f64 - 1.0) * reveal).floor() as usize;
        let q = d.track[j.min(d.track.len() - 1)];
        (q[0] as f64, q[1] as f64)
    } else {
        b.at(s.now)
    };
    let Some(p) = s.view.px(lon, lat) else {
        return;
    };
    // the sea's own set back a little greyer, so a reader's bottle and its path lead, but never so small that
    // far off it is a speck: each still reads as a bottle at the horizon
    let len = size_at(s.view, s.near, lon, lat);
    let len = if own { len.max(13.0 * ppp) } else { len };
    let t = s.t as f32 + b.bob as f32;
    let ashore = b.ashore() && reveal >= 1.0;
    let (angle, lift) = if ashore {
        (1.45, 0.0)
    } else {
        // trucked in, the same rocking covers more of the screen: it is kept to the same few pixels
        let calm = (1.0 / s.view.zoom as f32).powi(2);
        (
            0.32 * calm * (2.1 * t).sin(),
            len * 0.08 * calm * (1.3 * t).sin(),
        )
    };
    let p = [p[0] as f32, p[1] as f32 - len * 0.2 + lift];
    if !ashore {
        ripple(pt, p, len, t * 1.7, if own { 0.7 } else { 0.85 });
    }
    let glint = if own { 0.9 } else { 0.95 };
    let body = if own { [0.17, 0.17, 0.17, 1.0] } else { BLACK };
    bottle(pt, p, len, angle, body, glint);
    if b.kind == Kind::Friend && s.ringed > 0.01 && reveal >= 1.0 {
        ring(pt, p, len * 1.6, ppp, s.ringed);
    }
}

/// A ring drawn round by hand: a little open where the pen started, overrunning where it stopped.
fn ring(pt: &mut Painter, c: [f32; 2], r: f32, ppp: f32, alpha: f32) {
    let ink = [BLACK[0], BLACK[1], BLACK[2], alpha];
    let n = 28;
    let mut last: Option<[f32; 2]> = None;
    for k in 0..=n {
        let a = k as f32 / n as f32 * 6.6 + 0.4;
        let rr = r * (1.0 + 0.08 * (a * 1.7).sin()) * (1.0 + 0.04 * k as f32 / n as f32);
        let q = [c[0] + rr * a.cos() * 1.25, c[1] + rr * a.sin() * 0.8];
        if let Some(l) = last {
            pt.line(
                l,
                q,
                ppp * (0.5 + 0.5 * (k as f32 / n as f32 * 3.1).sin()),
                0.7,
                ink,
            );
        }
        last = Some(q);
    }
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
        track(pt, s.view, g, 0, upto, ppp * 0.45, ink, Line::Dashes);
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
