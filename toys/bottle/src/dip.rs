//! A dip pen on paper, worked out from the marks' points alone (all a link carries), so a mark looks the same
//! wherever it shows and on every phone: a pointed, flexible drawing nib (a Gillott No. 290 in Higgins black
//! drawing ink, as McCay drew), held in a right hand.
//!
//! - **Pressure and direction.** A pointed nib's two tines spread when the hand presses, and the hand presses
//!   when it pulls the pen toward itself (down, a little left) and when it goes slowly; pushed away or run
//!   fast, the tines close to a hairline. The finger's points come at a steady pace, so the gap between two
//!   points is the hand's speed. The tines open and close over a little distance, never at once.
//! - **Landing and lifting.** Where the nib lands it leaves a small blot, bigger just after a dip; it presses
//!   in over the first stroke's width and lets go at the lift, in a long flick when the hand was going fast
//!   and a short blunt end, with a little pool, when it stopped.
//! - **The ink's load.** The nib holds a load that the line drinks as it goes, more where it is wide and
//!   slow. The penman re-dips before a stroke when the load is low (and each thrower starts with a fresh
//!   dip), so a long stroke can run out: the line greys, breaks where the paper's tooth stands proud of the
//!   nib, and on a wide stroke the spread tines draw two rails with paper between.
//! - **Pooling and bleeding.** Where the hand slows or turns sharply the ink pools, darker; a wet line soaks
//!   a little way into the paper's fibres at its edge, the hairs fixed in the paper.
//! - **The boil.** The line is inked again for each held drawing (`drawing`), as a cel sequence is: its path
//!   and width a touch off where the last drawing put them, its dry breaks falling a little differently.

use crate::curve::{at, wobble};
use toy_kit::paint::Painter;

/// The nib's half-width at full pressure, and at its finest (of the paper's 256 across).
const HALF: f32 = 1.3;
const HAIR: f32 = 0.26;
/// How far apart the nib's places are worked out (paper units).
const STEP: f32 = 0.45;
/// How much of a load a unit of line drinks at a half-width of one.
const DRINK: f32 = 1.0 / 170.0;
/// Below this load, the penman dips again before the next stroke.
const REDIP: f32 = 0.42;
/// The way the hand pulls the pen toward itself (down the paper and a little left).
const PULL: [f32; 2] = [-0.29, 0.957];
/// How far the line wanders between drawings, and how much its width (paper units, a share).
const BOIL: f32 = 0.55;
const BOIL_W: f32 = 0.2;
/// How far along a stroke the hand's wander changes its mind (paper units).
const KNOT: f32 = 3.5;

/// Where the paper lies on the screen (an affine map, so the same pen inks the note held flat and the roll
/// glimpsed through the glass) and the ink's tones on it.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// the paper's (0, 0) in pixels, and one paper unit along x and along y
    pub origin: [f32; 2],
    pub x: [f32; 2],
    pub y: [f32; 2],
    /// the ink's darkest grey, the paper's, and how strongly the whole is laid (0..1)
    pub dark: f32,
    pub paper: f32,
    pub alpha: f32,
    pub drawing: u32,
    /// the nib's width against the paper's (1 for the note held flat)
    pub bold: f32,
}

impl Sheet {
    fn px(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.origin[0] + self.x[0] * q[0] + self.y[0] * q[1],
            self.origin[1] + self.x[1] * q[0] + self.y[1] * q[1],
        ]
    }
    /// Pixels to a paper unit.
    fn scale(&self) -> f32 {
        (self.x[0] * self.y[1] - self.x[1] * self.y[0]).abs().sqrt() * self.bold
    }
    /// The ink at `density` (1 the darkest, 0 the paper), opaque so lines laid over each other never bead.
    fn ink(&self, density: f32) -> [f32; 4] {
        let g = self.paper + (self.dark - self.paper) * density.clamp(0.0, 1.0);
        [g, g, g, self.alpha]
    }
}

/// One place the nib passed: where, which way, how far into its stroke and its spans, its half-width, how
/// dark, how dry, how wet.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dab {
    p: [f32; 2],
    dir: [f32; 2],
    s: f32,
    span: f32,
    speed: f32,
    w: f32,
    density: f32,
    dry: f32,
    wet: f32,
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A number in 0..1 for a place on the paper and a channel: the paper's tooth, its fibres.
fn grain(cell: [i32; 2], k: u32) -> f32 {
    0.5 + 0.5 * wobble(cell[0] as u32 ^ 0x5bd1, cell[1] as u32, k)
}

/// The paper's tooth at a point (0..1), smooth between cells a paper unit apart.
fn tooth(q: [f32; 2], k: u32) -> f32 {
    let (fx, fy) = (q[0].floor(), q[1].floor());
    let (u, v) = (q[0] - fx, q[1] - fy);
    let c = [fx as i32, fy as i32];
    let g = |dx: i32, dy: i32| grain([c[0] + dx, c[1] + dy], k);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * u;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * u;
    a + (b - a) * v
}

/// A slow wander along a stroke for drawing `d`: knots every `every` paper units, eased between.
fn wander(id: u32, channel: u32, d: u32, s: f32, every: f32) -> f32 {
    let k = s / every;
    let i = k.floor();
    let f = k - i;
    let f = f * f * (3.0 - 2.0 * f);
    let a = wobble(id, channel + 4 * i as u32, d);
    let b = wobble(id, channel + 4 * (i as u32 + 1), d);
    a + (b - a) * f
}

/// The curve through a stroke's points, laid out a step apart, each place with its direction and the speed
/// of the span it is on.
fn trace(pts: &[[f32; 2]], out: &mut Vec<Dab>) {
    out.clear();
    let mut s = 0.0;
    let mut last = pts[0];
    for i in 0..pts.len() - 1 {
        let (a, b) = (pts[i], pts[i + 1]);
        let speed = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = ((speed / STEP).ceil() as usize).clamp(1, 60);
        for k in usize::from(i > 0)..=n {
            let u = k as f32 / n as f32;
            let q = at(pts, i, u);
            let d = (q[0] - last[0]).hypot(q[1] - last[1]);
            s += d;
            let dir = if d > 1e-4 {
                [(q[0] - last[0]) / d, (q[1] - last[1]) / d]
            } else {
                [
                    (b[0] - a[0]) / speed.max(1e-4),
                    (b[1] - a[1]) / speed.max(1e-4),
                ]
            };
            out.push(Dab {
                p: q,
                dir,
                s,
                span: i as f32 + u,
                speed,
                ..Dab::default()
            });
            last = q;
        }
    }
    if let Some(d) = out.get(1).map(|d| d.dir) {
        out[0].dir = d;
    }
}

/// How hard the hand presses at a place, before the nib's own lag: harder pulled toward the hand and slow,
/// to a hairline pushed away and fast.
fn press(dir: [f32; 2], speed: f32) -> f32 {
    let pull = dir[0] * PULL[0] + dir[1] * PULL[1];
    let way = if pull > 0.0 {
        0.62 + 0.38 * pull
    } else {
        0.62 + 0.30 * pull
    };
    let slow = smooth(15.0, 3.5, speed);
    way * (0.5 + 0.5 * slow)
}

/// How sharply the line turns at dab `i` (0 straight, 1 a hairpin), over about a paper unit either side.
fn turn(dabs: &[Dab], i: usize) -> f32 {
    let k = (1.2 / STEP) as usize;
    let a = dabs[i.saturating_sub(k)].dir;
    let b = dabs[(i + k).min(dabs.len() - 1)].dir;
    smooth(0.75, -0.2, a[0] * b[0] + a[1] * b[1])
}

/// The pen along a traced stroke: its width, darkness, dryness and wetness at each place, drinking the load.
fn ink(dabs: &mut [Dab], load: &mut f32) {
    let whole = dabs.last().map_or(0.0, |d| d.s);
    let flick = (1.4 + 0.3 * dabs.last().map_or(0.0, |d| d.speed)).clamp(1.4, 6.0);
    let lag = (STEP / 1.4).min(1.0);
    // a nib set down still presses in over its own width; one already moving as it touches comes in on a
    // hairline and spreads over a longer way
    let moving = smooth(4.0, 16.0, dabs[0].speed);
    let (low, reach) = (0.5 - 0.35 * moving, 2.2 + 3.5 * moving);
    let mut p = press(dabs[0].dir, dabs[0].speed) * 0.7;
    for i in 0..dabs.len() {
        let d = dabs[i];
        p += (press(d.dir, d.speed) - p) * lag;
        let land = low + (1.0 - low) * smooth(0.0, reach, d.s);
        let lift = 0.1 + 0.9 * smooth(0.0, flick, whole - d.s);
        let wet = smooth(0.62, 1.0, *load);
        let dry = smooth(0.30, 0.0, *load) * 0.62;
        let pool = (smooth(9.0, 3.0, d.speed) * 0.55 + turn(dabs, i)).min(1.0) * (1.0 - dry);
        let w = (HAIR + (HALF - HAIR) * p * land * lift) * (1.0 + 0.1 * wet) * (1.0 - 0.15 * dry);
        *load = (*load - STEP * w * DRINK * (0.7 + 0.6 * pool)).max(0.0);
        dabs[i].w = w;
        let fast = smooth(6.0, 18.0, d.speed);
        dabs[i].density = 0.87 + 0.13 * pool - 0.08 * fast - 0.55 * dry;
        dabs[i].dry = dry;
        dabs[i].wet = wet.max(pool * 0.6);
    }
}

/// The nib's ink, carried from stroke to stroke as the penman draws a note.
pub struct Pen {
    load: f32,
    leg: Option<u8>,
    pts: Vec<[f32; 2]>,
    dabs: Vec<Dab>,
}

impl Pen {
    pub fn new() -> Pen {
        Pen {
            load: 1.0,
            leg: None,
            pts: Vec::with_capacity(256),
            dabs: Vec::with_capacity(4096),
        }
    }

    /// Ink one stroke of points (paper units, 0..256), as far as `upto` of its spans (all: f32::MAX), as
    /// stroke `id` drawn by the thrower of `leg`; `fade` lightens an older thrower's marks (0..1).
    #[allow(clippy::too_many_arguments)] // the paper, the points, whose, how faded, how far, which
    pub fn stroke(
        &mut self,
        pt: &mut Painter,
        sheet: &Sheet,
        points: &[[u8; 2]],
        leg: u8,
        fade: f32,
        upto: f32,
        id: u32,
    ) {
        self.pts.clear();
        self.pts
            .extend(points.iter().map(|p| [p[0] as f32, p[1] as f32]));
        self.lay(pt, sheet, leg, fade, upto, id);
    }

    /// The same for points anywhere on the paper (a letter's, worked out at the hand's pace).
    #[allow(clippy::too_many_arguments)] // the paper, the points, whose, how faded, how far, which
    pub fn stroke_at(
        &mut self,
        pt: &mut Painter,
        sheet: &Sheet,
        points: &[[f32; 2]],
        leg: u8,
        fade: f32,
        upto: f32,
        id: u32,
    ) {
        self.pts.clear();
        self.pts.extend_from_slice(points);
        self.lay(pt, sheet, leg, fade, upto, id);
    }

    /// The stroke in `pts`: dipped again first if the load is low or the hand is new.
    fn lay(&mut self, pt: &mut Painter, sheet: &Sheet, leg: u8, fade: f32, upto: f32, id: u32) {
        if self.pts.is_empty() {
            return;
        }
        if self.leg != Some(leg) || self.load < REDIP {
            self.load = 1.0;
            self.leg = Some(leg);
        }
        let load = self.load;
        if self.pts.len() == 1 {
            self.load -= 0.01;
            if upto > 0.0 {
                // a dot: the nib set down and lifted, all blot
                let r = 1.0 + 0.5 * smooth(0.6, 1.0, load) + 0.2 * wobble(id, 931, 0);
                blot(pt, sheet, self.pts[0], [0.0, 1.0], r, fade, id);
            }
            return;
        }
        trace(&self.pts, &mut self.dabs);
        ink(&mut self.dabs, &mut self.load);
        if upto <= 0.0 {
            return;
        }
        let first = self.dabs[0];
        lay(pt, sheet, &self.dabs, upto, fade, id);
        let r = landing(&first, load, id);
        if r > 0.0 {
            blot(pt, sheet, first.p, first.dir, r, fade, id);
        }
        pools(pt, sheet, &self.dabs, upto, fade);
    }
}

/// The blot where the nib lands, if it leaves one (its radius, paper units; 0 for none). The drop pressed out
/// of the slit is the ink the nib carries: big just after a dip, on a pull toward the hand (which sets the
/// tines down hard) and when the hand rests before it moves; a nib already moving as it touches, half dry,
/// or pushed away, leaves none. How long the hand rests is its own, the same each time for the same stroke.
fn landing(first: &Dab, load: f32, id: u32) -> f32 {
    let still = smooth(14.0, 3.0, first.speed);
    let pull = first.dir[0] * PULL[0] + first.dir[1] * PULL[1];
    let down = smooth(-0.3, 0.9, pull);
    let fresh = smooth(0.5, 1.0, load);
    let rest = 0.5 + 0.5 * wobble(id, 930, 0);
    let wet = (0.45 * fresh + 0.35 * still + 0.2 * down) * (0.35 + 0.65 * rest);
    if wet < 0.3 {
        0.0
    } else {
        0.5 + 1.5 * (wet - 0.3)
    }
}

/// The blot: a drop pressed out of the slit as the tines touch, drawn on a little the way the nib goes off,
/// its edge soaking into the fibres when it is a big one.
fn blot(pt: &mut Painter, sheet: &Sheet, q: [f32; 2], dir: [f32; 2], r: f32, fade: f32, id: u32) {
    let d = sheet.drawing;
    let j = [BOIL * wobble(id, 901, d), BOIL * wobble(id, 902, d)];
    let c = [
        q[0] + dir[0] * 0.3 * r + j[0],
        q[1] + dir[1] * 0.3 * r + j[1],
    ];
    let px = sheet.scale();
    let ink = sheet.ink(1.0 - fade);
    pt.disc(sheet.px(c), r * px, 0.25 * px, ink);
    let tail = [c[0] + dir[0] * r * 0.9, c[1] + dir[1] * r * 0.9];
    pt.line(sheet.px(c), sheet.px(tail), r * 0.6 * px, 0.25 * px, ink);
    if r < 1.0 {
        return;
    }
    for k in 0..3u32 {
        let a = wobble(id, 910 + k, 0) * std::f32::consts::PI;
        let (s, co) = a.sin_cos();
        let from = [c[0] + co * r * 0.8, c[1] + s * r * 0.8];
        let len = r * (0.4 + 0.35 * (wobble(id, 920 + k, 0) + 1.0));
        let to = [from[0] + co * len, from[1] + s * len];
        pt.line(
            sheet.px(from),
            sheet.px(to),
            0.1 * px,
            0.25 * px,
            sheet.ink(0.55 - fade),
        );
    }
}

/// Where the ink pooled: at a sharp turn, and at a slow lift, a darker drop as wide as the line there.
fn pools(pt: &mut Painter, sheet: &Sheet, dabs: &[Dab], upto: f32, fade: f32) {
    let px = sheet.scale();
    let n = dabs.len();
    let mut i = 1;
    while i + 1 < n && dabs[i].span <= upto {
        let t = turn(dabs, i);
        if t > 0.55 && t >= turn(dabs, i - 1) && t >= turn(dabs, i + 1) {
            let d = dabs[i];
            pt.disc(
                sheet.px(d.p),
                d.w * 1.2 * px,
                0.3 * px,
                sheet.ink(1.0 - fade),
            );
            i += (2.5 / STEP) as usize;
        }
        i += 1;
    }
    let end = dabs[n - 1];
    if end.span <= upto && end.speed < 5.0 && end.dry < 0.5 {
        pt.disc(
            sheet.px(end.p),
            HALF * 0.75 * px,
            0.3 * px,
            sheet.ink(1.0 - fade),
        );
    }
}

/// The line itself, dab to dab: the nib's body, boiling between drawings; dry, laid in strands broken by the
/// paper's tooth (`strands`); wet, its edge soaking into the fibres.
fn lay(pt: &mut Painter, sheet: &Sheet, dabs: &[Dab], upto: f32, fade: f32, id: u32) {
    let d = sheet.drawing;
    let px = sheet.scale();
    let mut last: Option<([f32; 2], [f32; 2])> = None;
    let mut cell = [i32::MIN; 2];
    for dab in dabs.iter().take_while(|x| x.span <= upto) {
        let off = [
            BOIL * wander(id, 0, d, dab.s, KNOT),
            BOIL * wander(id, 1, d, dab.s, KNOT),
        ];
        let q = [dab.p[0] + off[0], dab.p[1] + off[1]];
        let w = dab.w * (1.0 + BOIL_W * wander(id, 2, d, dab.s, KNOT * 0.5));
        let n = [-dab.dir[1], dab.dir[0]];
        let ink = sheet.ink(dab.density - fade);
        let soft = (0.22 + 0.14 * dab.wet) * px;
        let (a, b) = last.unwrap_or((q, n));
        if dab.dry < 0.1 {
            pt.line(sheet.px(a), sheet.px(q), w * px, soft, ink);
        } else {
            strands(pt, sheet, (a, b), (q, n), w, dab.dry, ink);
        }
        let c = [q[0].floor() as i32, q[1].floor() as i32];
        if c != cell {
            cell = c;
            fibre(pt, sheet, q, n, w, dab, fade);
        }
        last = Some((q, n));
    }
}

/// A line laid with too little ink: the nib's width in three strands, each touching the paper only where its
/// tooth stands proud (finely, so the line goes scratchy and speckled rather than dashed), the middle starved
/// first where the tines spread wide, leaving their two rails.
fn strands(
    pt: &mut Painter,
    sheet: &Sheet,
    from: ([f32; 2], [f32; 2]),
    to: ([f32; 2], [f32; 2]),
    w: f32,
    dry: f32,
    ink: [f32; 4],
) {
    let d = sheet.drawing;
    let px = sheet.scale();
    let r = w * 0.4;
    let spread = smooth(0.55, 1.0, w);
    let shift = [0.7 * wobble(d, 31, 7), 0.7 * wobble(d, 32, 7)];
    for (j, side) in [-1.0f32, 0.0, 1.0].iter().enumerate() {
        let o = (w - r) * side;
        let a = [from.0[0] + from.1[0] * o, from.0[1] + from.1[1] * o];
        let b = [to.0[0] + to.1[0] * o, to.0[1] + to.1[1] * o];
        let t = [(b[0] + shift[0]) * 3.1, (b[1] + shift[1]) * 3.1];
        let starve = if j == 1 { 0.85 + 0.6 * spread } else { 0.85 };
        if tooth(t, 40 + j as u32) >= dry * starve - 0.08 {
            pt.line(sheet.px(a), sheet.px(b), r * px, 0.2 * px, ink);
        }
    }
}

/// A fibre of the paper the wet ink soaked along, out from the line's edge, where the paper has one.
fn fibre(pt: &mut Painter, sheet: &Sheet, q: [f32; 2], n: [f32; 2], w: f32, dab: &Dab, fade: f32) {
    let c = [q[0].floor() as i32, q[1].floor() as i32];
    let chance = (0.08 + 0.3 * dab.wet) * (1.0 - dab.dry);
    if grain(c, 51) > chance {
        return;
    }
    let side = if grain(c, 52) < 0.5 { -1.0 } else { 1.0 };
    let a = (grain(c, 53) - 0.5) * 1.6;
    let (s, co) = a.sin_cos();
    let dir = [(n[0] * co - n[1] * s) * side, (n[0] * s + n[1] * co) * side];
    let len = (0.25 + 0.8 * grain(c, 54)) * (0.6 + 0.6 * dab.wet);
    let from = [q[0] + dir[0] * w * 0.8, q[1] + dir[1] * w * 0.8];
    let to = [from[0] + dir[0] * len, from[1] + dir[1] * len];
    let px = sheet.scale();
    let ink = sheet.ink(dab.density * 0.45 - fade);
    pt.line(sheet.px(from), sheet.px(to), 0.07 * px, 0.22 * px, ink);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn traced(pts: &[[f32; 2]]) -> Vec<Dab> {
        let mut out = Vec::new();
        trace(pts, &mut out);
        let mut load = 1.0;
        ink(&mut out, &mut load);
        out
    }

    #[test]
    fn the_nib_spreads_pulled_down_and_slow_and_closes_pushed_up_and_fast() {
        // a slow pull down the paper against a fast push up it
        let down: Vec<[f32; 2]> = (0..12).map(|i| [100.0, 40.0 + 3.5 * i as f32]).collect();
        let up: Vec<[f32; 2]> = (0..4).map(|i| [100.0, 120.0 - 14.0 * i as f32]).collect();
        let mid = |d: &[Dab]| d[d.len() / 2].w;
        let (wd, wu) = (mid(&traced(&down)), mid(&traced(&up)));
        assert!(wd > 2.0 * wu, "down {wd} up {wu}");
        // it lands narrower than it runs, and lifts to a hairline
        let d = traced(&down);
        assert!(d[0].w < mid(&d) && d[d.len() - 1].w < 0.5 * mid(&d));
    }

    #[test]
    fn a_long_stroke_runs_dry_and_the_penman_dips_again() {
        let long: Vec<[f32; 2]> = (0..80).map(|i| [20.0 + 2.8 * i as f32, 128.0]).collect();
        let mut dabs = Vec::new();
        trace(&long, &mut dabs);
        let mut load = 1.0;
        ink(&mut dabs, &mut load);
        assert!(
            dabs[0].dry == 0.0 && dabs[dabs.len() - 1].dry > 0.3,
            "{load}"
        );
        assert!(load < REDIP, "the next stroke starts with a dip");
    }

    #[test]
    fn the_nib_lands_with_a_blot_only_when_it_rests_wet() {
        let at = |dir: [f32; 2], speed: f32| Dab {
            dir,
            speed,
            ..Dab::default()
        };
        // set down still on a fresh dip and pulled toward the hand: a blot, and a big one
        let still = (0..8).map(|id| landing(&at(PULL, 2.0), 1.0, id));
        assert!(
            still.clone().all(|r| r > 0.0),
            "{:?}",
            still.collect::<Vec<_>>()
        );
        // already moving, pushed away, half dry: none
        let push = [-PULL[0], -PULL[1]];
        assert!((0..8).all(|id| landing(&at(push, 20.0), 0.5, id) == 0.0));
        // eight quick rays on a fresh dip, each its own way: some blot, some don't, not all alike
        let rays: Vec<f32> = (0..8u32)
            .map(|k| {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                landing(&at([a.cos(), a.sin()], 20.0), 1.0 - 0.05 * k as f32, k)
            })
            .collect();
        assert!(
            rays.contains(&0.0) && rays.iter().any(|&r| r > 0.0),
            "{rays:?}"
        );
    }

    #[test]
    fn the_same_points_ink_the_same_line_and_the_drawings_differ_a_little() {
        let a = wander(3, 0, 1, 7.3, 5.0);
        assert_eq!(a, wander(3, 0, 1, 7.3, 5.0));
        assert_ne!(a, wander(3, 0, 2, 7.3, 5.0));
        assert!(a.abs() <= 1.0);
        let t = tooth([12.3, 45.6], 40);
        assert!((0.0..=1.0).contains(&t) && t == tooth([12.3, 45.6], 40));
    }
}
