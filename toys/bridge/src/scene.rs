//! The bridge drawn in iron-gall ink on the sheet pinned above the harmonograph: the view along the
//! Millennium Bridge's centre span from its south pier, north across the Thames to St Paul's, whose south
//! front the bridge was laid out to frame. Every line is a pen's: straight strokes, perspective by hand,
//! hatching for shade. The deck and the walkers on it are drawn where the model has them this moment; the
//! sway is drawn many times larger than it was (SOURCES.md: about 75 mm at the span's quarter points).

use crate::crowd::{Crowd, Walker, HALF_WIDTH, SPAN};
use toy_kit::paint::Painter;

/// The deck's sway as drawn, times the real one (75 mm reads as nothing at this distance).
pub const EXAG: f64 = 34.0;
/// A walker's own sideways sway, m, and how much larger than life it is drawn, so his step shows
/// beside the deck's (exaggerated) sway.
const BODY_SWAY: f64 = 0.16;
const LEAN_EXAG: f64 = 3.0;

/// The eye: high on the south bank by the bridge's foot, looking down along it to St Paul's.
const EYE_S: f64 = -60.0;
const EYE_H: f64 = 12.0;
/// The north span's end at the bank (81 m past the north pier), and St Paul's dome beyond it.
const NORTH_END: f64 = SPAN + 81.0;
const DOME_S: f64 = NORTH_END + 255.0;

/// Iron-gall ink, a little brown.
pub const INK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// Where the drawing lies on the screen, px.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f64,
    pub ppp: f64,
    /// focal length, px; the centre line; the horizon's height
    pub f: f64,
    pub cx: f64,
    pub yh: f64,
    /// the sheet's bottom, where the drawing fades out
    pub bottom: f64,
}

impl View {
    pub fn new(w: f64, ppp: f64, top: f64, bottom: f64) -> View {
        let tall = bottom - top;
        // the deck's near end reaches the sheet's bottom; St Paul's cross sits well under its top
        let f = (w * 1.45).min(tall * 1.6);
        View {
            w,
            ppp,
            f,
            cx: w * 0.5,
            yh: top + tall * 0.38,
            bottom,
        }
    }

    /// A point of the world (across m, along m from the south pier, up m from the deck) on the screen.
    pub fn p(&self, x: f64, s: f64, y: f64) -> Option<[f32; 2]> {
        let z = s - EYE_S;
        if z < 1.0 {
            return None;
        }
        Some([
            (self.cx + self.f * x / z) as f32,
            (self.yh + self.f * (EYE_H - y) / z) as f32,
        ])
    }

    /// Pixels a metre at distance along `s`.
    pub fn scale(&self, s: f64) -> f64 {
        self.f / (s - EYE_S).max(1.0)
    }
}

/// A pen: lines of a width that falls off with distance, in one ink.
pub struct Pen<'a> {
    pub p: &'a mut Painter,
    pub v: View,
    pub ink: [f32; 4],
}

impl Pen<'_> {
    /// A stroke `w` points wide (half-width in px), soft only at its edge.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f64) {
        let r = (w * self.v.ppp * 0.5).max(0.35) as f32;
        let soft = (0.6 * self.v.ppp) as f32;
        let mut c = self.ink;
        // a line finer than the nib is lighter, not thinner
        if r < 0.6 {
            c[3] *= r / 0.6;
        }
        self.p.line(a, b, r.max(0.6), soft, c);
    }

    /// A straight line between two points of the world, `r` px half-wide (no perspective thinning).
    pub fn seg(&mut self, a: [f64; 3], b: [f64; 3], r: f64, c: [f32; 4]) {
        if let (Some(p), Some(q)) = (self.v.p(a[0], a[1], a[2]), self.v.p(b[0], b[1], b[2])) {
            let soft = (0.6 * self.v.ppp) as f32;
            let mut c = c;
            let r = r as f32;
            if r < 0.6 {
                c[3] *= r / 0.6;
            }
            self.p.line(p, q, r.max(0.6), soft, c);
        }
    }

    /// A line through the world, cut into pieces so its perspective is right, skipping what is behind.
    pub fn world(&mut self, a: [f64; 3], b: [f64; 3], w: f64, pieces: usize) {
        let mut last: Option<[f32; 2]> = None;
        for i in 0..=pieces {
            let t = i as f64 / pieces as f64;
            let q = [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ];
            let here = self.v.p(q[0], q[1], q[2]);
            if let (Some(l), Some(h)) = (last, here) {
                let k = (self.v.scale(q[1]) / 60.0).clamp(0.35, 1.6);
                self.line(l, h, w * k);
            }
            last = here;
        }
    }
}

/// The cables' height above the deck at `s` (m): high at the piers, sagging 2.3 m between them.
fn cable_y(s: f64) -> f64 {
    let (a, b) = if s < 0.0 {
        (-108.0, 0.0)
    } else if s < SPAN {
        (0.0, SPAN)
    } else {
        (SPAN, NORTH_END)
    };
    let u = ((s - a) / (b - a)).clamp(0.0, 1.0);
    0.6 - 2.3 * 4.0 * u * (1.0 - u) * ((b - a) / SPAN).min(1.0)
}

/// Draws the whole view: the far bank and St Paul's, the river, the bridge as the deck sways now, and
/// the walkers.
pub fn draw(pen: &mut Pen, crowd: &Crowd) {
    city(pen);
    river(pen);
    bridge(pen, crowd);
    // the walkers, far to near so the nearer stand over the farther
    let mut order: Vec<&Walker> = crowd.walkers.iter().collect();
    order.sort_by(|a, b| b.s.total_cmp(&a.s));
    for w in order {
        walker(pen, crowd, w);
    }
}

/// The deck's drawn offset at `s` (m across).
fn sway(crowd: &Crowd, s: f64) -> f64 {
    crowd.deck(s) * EXAG
}

fn bridge(pen: &mut Pen, crowd: &Crowd) {
    let near = -40.0;
    let step = 3.0;
    // the deck's two edges, its handrails and the cables, piece by piece along its length
    let mut s = near;
    while s < NORTH_END {
        let s2 = (s + step).min(NORTH_END);
        let (o1, o2) = (sway(crowd, s), sway(crowd, s2));
        for side in [-1.0, 1.0] {
            let e = side * HALF_WIDTH;
            pen.world([e + o1, s, 0.0], [e + o2, s2, 0.0], 1.6, 1);
            pen.world([e + o1, s, 1.15], [e + o2, s2, 1.15], 1.1, 1);
            let c = side * (HALF_WIDTH + 1.4);
            pen.world([c + o1, s, cable_y(s)], [c + o2, s2, cable_y(s2)], 0.9, 1);
        }
        s = s2;
    }
    // the arms that carry the deck on the cables every 8 m, and the rail's posts between
    let mut s = -8.0;
    while s < NORTH_END {
        let o = sway(crowd, s);
        let near_k = (pen.v.scale(s) / 40.0).clamp(0.3, 1.5);
        for side in [-1.0, 1.0] {
            let e = side * HALF_WIDTH;
            let c = side * (HALF_WIDTH + 1.4);
            pen.world([e + o, s, -0.25], [c + o, s, cable_y(s) - 0.1], 1.2, 1);
            if s < 90.0 {
                pen.world([e + o, s, 0.0], [e + o, s, 1.15], 0.8 * near_k, 1);
            }
        }
        s += 8.0;
    }
    // the deck's ribs across it, faint, every 4 m
    let mut s = near + 2.0;
    while s < NORTH_END {
        let o = sway(crowd, s);
        pen.world([-HALF_WIDTH + o, s, 0.0], [HALF_WIDTH + o, s, 0.0], 0.45, 1);
        s += 4.0;
    }
    // the deck's underside in shade: hatching along the near edge
    for i in 0..40 {
        let s = near + i as f64 * 2.5;
        let o = sway(crowd, s);
        for side in [-1.0, 1.0] {
            let e = side * HALF_WIDTH;
            pen.world([e + o, s, -0.05], [e + o - side * 0.1, s, -0.45], 0.7, 1);
        }
    }
    pier(pen, SPAN, sway(crowd, SPAN));
}

/// A river pier: the low Y whose arms reach out under the cables either side.
fn pier(pen: &mut Pen, s: f64, o: f64) {
    let foot = -7.5;
    let fork = -2.6;
    pen.world([-0.8, s, foot], [-0.6, s, fork], 2.0, 4);
    pen.world([0.8, s, foot], [0.6, s, fork], 2.0, 4);
    for side in [-1.0, 1.0] {
        let tip = side * (HALF_WIDTH + 1.6);
        pen.world(
            [side * 0.6, s, fork],
            [tip + o, s, cable_y(s) - 0.2],
            2.2,
            4,
        );
        pen.world(
            [side * 0.2, s, fork - 0.6],
            [tip + o, s, cable_y(s) - 0.7],
            1.4,
            4,
        );
    }
    // its shade side, hatched
    for k in 0..6 {
        let y = foot + k as f64 * 0.8;
        pen.world([0.3, s, y], [0.75, s, y + 0.5], 0.6, 1);
    }
}

/// The Thames: short strokes of ripple across it, closer and finer toward the far bank.
fn river(pen: &mut Pen) {
    let water = -6.5;
    let mut s = -30.0;
    let mut k = 0u32;
    while s < NORTH_END - 4.0 {
        let z = s - EYE_S;
        for j in 0..10u32 {
            let h = hash(k * 31 + j);
            let x0 = (h - 0.5) * 2.0 * (20.0 + z * 0.75);
            if x0.abs() < HALF_WIDTH + 4.0 {
                continue;
            }
            let len = (1.5 + 4.0 * hash(k * 17 + j * 5 + 1)) * z / 50.0;
            let dip = 0.0012 * z * hash(k + j * 3);
            pen.world([x0, s, water], [x0 + len * 0.5, s, water + dip], 0.5, 1);
            pen.world(
                [x0 + len * 0.5, s, water + dip],
                [x0 + len, s, water],
                0.5,
                1,
            );
        }
        s += 1.5 + z * 0.045;
        k += 1;
    }
    // the far bank's river wall
    pen.world(
        [-220.0, NORTH_END + 6.0, -5.0],
        [-8.0, NORTH_END + 6.0, -5.0],
        1.1,
        8,
    );
    pen.world(
        [8.0, NORTH_END + 6.0, -5.0],
        [220.0, NORTH_END + 6.0, -5.0],
        1.1,
        8,
    );
    pen.world(
        [-220.0, NORTH_END + 6.0, -6.2],
        [-8.0, NORTH_END + 6.0, -6.2],
        0.5,
        8,
    );
    pen.world(
        [8.0, NORTH_END + 6.0, -6.2],
        [220.0, NORTH_END + 6.0, -6.2],
        0.5,
        8,
    );
}

/// The north bank: the buildings either side of Peter's Hill, and St Paul's at the end of it.
fn city(pen: &mut Pen) {
    let d0 = NORTH_END + 25.0;
    for (x0, x1, top, k) in [
        (-190.0, -126.0, 17.0, 1u32),
        (-118.0, -56.0, 21.0, 2),
        (-48.0, -16.0, 15.0, 3),
        (16.0, 46.0, 16.0, 4),
        (54.0, 112.0, 20.0, 5),
        (120.0, 190.0, 16.0, 6),
    ] {
        block(pen, x0, x1, top, d0 + 12.0 * hash(k), k);
    }
    st_pauls(pen);
}

/// A City block seen from the river: its front, the side that faces the bridge in shade, a cornice and
/// rows of windows.
fn block(pen: &mut Pen, x0: f64, x1: f64, top: f64, d: f64, k: u32) {
    let deep = 18.0;
    pen.world([x0, d, 0.0], [x0, d, top], 0.9, 1);
    pen.world([x1, d, 0.0], [x1, d, top], 0.9, 1);
    pen.world([x0 - 0.6, d, top], [x1 + 0.6, d, top], 1.1, 1);
    pen.world([x0, d, top - 1.6], [x1, d, top - 1.6], 0.5, 1);
    // the side toward the bridge, going back, hatched
    let near = if x0 > 0.0 { x0 } else { x1 };
    pen.world([near, d, top], [near, d + deep, top], 0.8, 2);
    for i in 0..9 {
        let u = (i as f64 + 0.5) / 9.0;
        pen.world(
            [near, d + deep * u, 0.0],
            [near, d + deep * u, top - 1.0],
            0.45,
            1,
        );
    }
    // the windows: short upright ticks in rows
    let rows = ((top - 4.0) / 3.6) as i32;
    for r in 0..rows {
        let y = 2.5 + r as f64 * 3.6;
        let mut x = x0 + 2.5 + 1.5 * hash(k);
        while x < x1 - 2.0 {
            pen.world([x, d, y], [x, d, y + 1.6], 0.55, 1);
            x += 3.2;
        }
    }
}

/// St Paul's from the south: the dome on its colonnaded drum, the lantern and cross, the west towers.
fn st_pauls(pen: &mut Pen) {
    let s = DOME_S;
    let base = 18.0;
    // the body of the church, its upper wall and the south transept's front with its pediment
    pen.world(
        [-110.0, s + 10.0, base - 6.0],
        [-110.0, s + 10.0, base + 24.0],
        1.0,
        1,
    );
    pen.world(
        [-110.0, s + 10.0, base + 24.0],
        [80.0, s + 10.0, base + 24.0],
        1.0,
        1,
    );
    pen.world([-24.0, s, base - 6.0], [-24.0, s, base + 30.0], 1.0, 1);
    pen.world([24.0, s, base - 6.0], [24.0, s, base + 30.0], 1.0, 1);
    pen.world([-25.0, s, base + 30.0], [25.0, s, base + 30.0], 1.1, 1);
    pen.world([-25.0, s, base + 30.0], [0.0, s, base + 38.0], 1.0, 1);
    pen.world([0.0, s, base + 38.0], [25.0, s, base + 30.0], 1.0, 1);
    // the transept's portico: six columns, the shade between them
    for i in 0..6 {
        let x = -15.0 + i as f64 * 6.0;
        pen.world([x, s - 4.0, base - 6.0], [x, s - 4.0, base + 12.0], 0.9, 1);
        pen.world(
            [x + 1.4, s - 4.0, base - 4.0],
            [x + 1.4, s - 4.0, base + 10.0],
            0.4,
            1,
        );
    }
    pen.world(
        [-17.0, s - 4.0, base + 12.0],
        [17.0, s - 4.0, base + 12.0],
        1.0,
        1,
    );
    west_towers(pen, s, base);
    // the drum: the colonnade's columns, the balustrade above and the attic
    let drum0 = base + 32.0;
    let drum1 = drum0 + 16.0;
    let r = 21.0;
    pen.world([-r, s, drum0], [r, s, drum0], 1.2, 1);
    pen.world([-r, s, drum1], [r, s, drum1], 1.2, 1);
    for i in 0..15 {
        let a = std::f64::consts::PI * (i as f64 + 0.5) / 15.0;
        let x = -r * a.cos();
        pen.world([x, s, drum0], [x, s, drum1], 0.9, 1);
        // the shade behind the columns on the east side
        if x > 4.0 {
            pen.world([x + 0.8, s, drum0 + 1.0], [x + 0.8, s, drum1 - 1.0], 0.5, 1);
        }
    }
    let attic = drum1 + 7.0;
    let r2 = 16.5;
    pen.world([-r2, s, drum1], [-r2, s, attic], 1.0, 1);
    pen.world([r2, s, drum1], [r2, s, attic], 1.0, 1);
    pen.world([-r2, s, attic], [r2, s, attic], 1.1, 1);
    // the dome: its outline, its ribs, closer and darker on its shaded east side
    let top = attic + 24.0;
    arc(pen, [0.0, s, attic], r2, top - attic, 1.4);
    for k in 1..12 {
        let u = k as f64 / 12.0;
        let x0 = -r2 + 2.0 * r2 * u;
        let mut last = None;
        for i in 0..=10 {
            let v = i as f64 / 10.0;
            let y = attic + (top - attic) * v;
            let w = (1.0 - v * v).sqrt();
            let q = [x0 * w, s, y];
            if let Some(l) = last {
                pen.world(l, q, if x0 > 3.0 { 0.75 } else { 0.4 }, 1);
            }
            last = Some(q);
        }
    }
    // the lantern, the golden ball and the cross
    let l0 = top - 1.0;
    let l1 = l0 + 14.0;
    pen.world([-3.0, s, l0], [-3.0, s, l1], 1.0, 1);
    pen.world([3.0, s, l0], [3.0, s, l1], 1.0, 1);
    pen.world([1.5, s, l0 + 1.0], [1.5, s, l1 - 1.0], 0.5, 1);
    pen.world([-3.6, s, l1], [3.6, s, l1], 1.0, 1);
    arc(pen, [0.0, s, l1], 2.4, 3.5, 0.9);
    if let Some(c) = pen.v.p(0.0, s, l1 + 5.0) {
        let r = (1.2 * pen.v.scale(s)) as f32;
        let w = (0.4 * pen.v.ppp) as f32;
        let ink = pen.ink;
        pen.p.ring(c, r, w, 0.5, ink);
    }
    pen.world([0.0, s, l1 + 6.2], [0.0, s, l1 + 11.0], 1.0, 1);
    pen.world([-1.6, s, l1 + 9.4], [1.6, s, l1 + 9.4], 1.0, 1);
}

/// The west front's two towers, Wren's: a square plinth with a great round window
/// (the clock in the south-west one; the north-west one's, behind it, isn't seen), a belfry ringed with paired columns
/// standing out at the corners, a lead cap curving in and out to a little lantern and a gilt
/// pineapple. The north-west tower stands behind the south-west, seen past its shoulder.
fn west_towers(pen: &mut Pen, s: f64, base: f64) {
    for (x, d, clock) in [(-121.0, s + 4.0, false), (-100.0, s - 30.0, true)] {
        let t = base + 38.0;
        // the square plinth and the cornice over it
        for e in [-6.0, 6.0] {
            pen.world([x + e, d, base + 20.0], [x + e, d, t], 0.9, 1);
        }
        pen.world([x - 7.0, d, t], [x + 7.0, d, t], 1.0, 1);
        pen.world([x - 6.0, d, t - 1.5], [x + 6.0, d, t - 1.5], 0.5, 1);
        if clock {
            ring(pen, [x, d, base + 30.0], 3.0, 3.0, 0.7);
            pen.world([x, d, base + 30.0], [x, d, base + 32.2], 0.5, 1);
            pen.world([x, d, base + 30.0], [x + 1.5, d, base + 30.4], 0.5, 1);
        }
        // the belfry: a round-headed opening between pairs of columns, its entablature broken
        // forward over each pair
        let b = t + 13.0;
        for e in [-5.5, -4.2, 4.2, 5.5] {
            pen.world([x + e, d, t], [x + e, d, b], 0.6, 1);
        }
        for e in [-1.0, 1.0] {
            pen.world([x + 6.2 * e, d, b + 1.2], [x + 3.6 * e, d, b + 1.2], 0.9, 1);
        }
        pen.world([x - 3.6, d, b], [x + 3.6, d, b], 0.7, 1);
        for e in [-1.8, 1.8] {
            pen.world([x + e, d, t + 2.0], [x + e, d, t + 8.0], 0.5, 1);
        }
        arc(pen, [x, d, t + 8.0], 1.8, 2.0, 0.5);
        // the cap: out, then in, to the lantern's neck; the lantern; the pineapple and its stalk
        ogee(pen, [x, d, b + 1.2], 6.0, 12.0);
        pen.world([x - 1.2, d, b + 13.2], [x - 1.2, d, b + 16.5], 0.6, 1);
        pen.world([x + 1.2, d, b + 13.2], [x + 1.2, d, b + 16.5], 0.6, 1);
        pen.world([x - 2.0, d, b + 16.5], [x + 2.0, d, b + 16.5], 0.7, 1);
        ring(pen, [x, d, b + 19.2], 1.7, 2.7, 0.8);
        pen.world([x, d, b + 21.9], [x, d, b + 24.0], 0.6, 1);
    }
}

/// A lead cap's outline from its foot (`c`, `w` half wide) to a narrow neck `h` above: an ogee.
fn ogee(pen: &mut Pen, c: [f64; 3], w: f64, h: f64) {
    let n = 12;
    for side in [-1.0, 1.0] {
        let mut last = None;
        for i in 0..=n {
            let u = i as f64 / n as f64;
            let half = 0.9
                + (w - 0.9) * (1.0 - u * u * (3.0 - 2.0 * u))
                + 0.9 * (std::f64::consts::PI * u).sin();
            let q = [c[0] + side * half, c[1], c[2] + h * u];
            if let Some(l) = last {
                pen.world(l, q, 0.8, 1);
            }
            last = Some(q);
        }
    }
}

/// A whole ellipse about `c`, upright on the river's side of a building.
fn ring(pen: &mut Pen, c: [f64; 3], rx: f64, ry: f64, w: f64) {
    let n = 18;
    let mut last = None;
    for i in 0..=n {
        let a = std::f64::consts::TAU * i as f64 / n as f64;
        let q = [c[0] + rx * a.cos(), c[1], c[2] + ry * a.sin()];
        if let Some(l) = last {
            pen.world(l, q, w, 1);
        }
        last = Some(q);
    }
}

/// A half ellipse standing on `c` (its half width `rx`, height `ry`), as a dome's outline.
fn arc(pen: &mut Pen, c: [f64; 3], rx: f64, ry: f64, w: f64) {
    let n = 20;
    let mut last = None;
    for i in 0..=n {
        let a = std::f64::consts::PI * i as f64 / n as f64;
        let q = [c[0] - rx * a.cos(), c[1], c[2] + ry * a.sin()];
        if let Some(l) = last {
            pen.world(l, q, w, 1);
        }
        last = Some(q);
    }
}

/// One walker: a few pen strokes, swaying with his own step and standing on the deck where it is now.
fn walker(pen: &mut Pen, crowd: &Crowd, w: &Walker) {
    let s = w.s;
    let k = pen.v.scale(s);
    if k < 1.5 {
        return;
    }
    // the middle distance thinned, so the figures there stay apart and don't merge into a mass
    let keep = ((k - 1.5) / 14.0).clamp(0.25, 1.0);
    if hash(w.seed ^ 0x9e37) > keep {
        return;
    }
    let deck = sway(crowd, s);
    // his sideways lean with each step, drawn larger than life as the sway is (out of step, each to his own
    // beat; in step, the near ones lean together with the deck)
    let lean = if w.held {
        0.0
    } else {
        w.theta.sin() * BODY_SWAY * LEAN_EXAG
    };
    let x = w.lane + deck;
    let tall = 1.55 + 0.3 * hash(w.seed);
    let hip = [x + lean * 0.6, s, tall * 0.5];
    let neck = [x + lean, s, tall * 0.84];
    let head = [x + lean * 1.05, s, tall * 0.92];
    // stroke widths from his height on the page: a nib can't draw finer than itself
    let px = tall * k;
    let limb = (px * 0.022).max(0.45 * pen.v.ppp);
    let coat = (px * 0.05).max(0.55 * pen.v.ppp);
    // the far ones fainter, as a pen sketch leaves the distance light
    let mut c = pen.ink;
    c[3] = (0.15 + px / (45.0 * pen.v.ppp)).min(0.95) as f32;
    // legs: apart at each footfall, crossing between; wide when the deck throws him about
    let stride = (w.theta * 2.0).sin() * 0.2;
    let wide = if w.held {
        0.3
    } else {
        0.08 + 0.5 * crowd.deck(s).abs()
    };
    pen.seg(hip, [x - wide, s - stride * w.dir, 0.0], limb, c);
    pen.seg(hip, [x + wide, s + stride * w.dir, 0.0], limb, c);
    pen.seg(hip, neck, coat, c);
    // arms: out for balance at the rail, swinging otherwise
    for side in [-1.0, 1.0] {
        let hand = if w.held {
            [neck[0] + side * 0.5, s, neck[2] - 0.15]
        } else {
            [neck[0] + side * 0.2, s, hip[2] + 0.02]
        };
        pen.seg(
            [neck[0] + side * 0.1, s, neck[2] - 0.04],
            hand,
            limb * 0.8,
            c,
        );
    }
    if let Some(q) = pen.v.p(head[0], s, head[2]) {
        let r = (0.1 * k).max(0.8 * pen.v.ppp) as f32;
        pen.p.disc(q, r, 0.6, c);
    }
    // a hat now and then
    if w.seed.is_multiple_of(5) {
        pen.seg(
            [head[0] - 0.15, s, head[2] + 0.09],
            [head[0] + 0.15, s, head[2] + 0.09],
            limb,
            c,
        );
    }
}

/// A number in 0..1 from `k`.
pub fn hash(k: u32) -> f64 {
    let mut x = k.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f64 / 65536.0
}

/// The deck's drawn offset at the span's quarter point, px, for the anchors.
pub fn deck_pt(v: &View, crowd: &Crowd, s: f64) -> [f64; 2] {
    let o = crowd.deck(s) * EXAG;
    let q = v.p(o, s, 0.0).unwrap_or([0.0, 0.0]);
    [q[0] as f64 / v.ppp, q[1] as f64 / v.ppp]
}
