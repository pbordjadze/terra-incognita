//! Where things are on the screen, and the setting: one drawing of the Basilica Julia's marble step seen
//! from above, the board cut into its middle slab, drawn once for the scene in pencil on paper (`ground`):
//! the stone's grey laid in and rubbed, its veins, joints, wear and the eraser's lifted highlights. The
//! board's points, the seats' places and the scale all come from `Layout`.

use crate::pencil::{Pencil, Rng};
use crate::rules::{Board, Variant, MIDDLE, RING};
use toy_kit::seats::{Seat, Seats};

/// Where everything goes for one screen (pixels unless named points).
#[derive(Clone, Debug)]
pub struct Layout {
    pub size: [f64; 2],
    pub ppp: f64,
    /// the board's middle and its size (the span of a noughts-and-crosses grid)
    pub centre: [f64; 2],
    pub span: f64,
    pub variant: Variant,
    /// the nine points
    pub pts: [[f64; 2]; 9],
    /// how near a finger must lift to a point to mean it (pixels)
    pub snap: f64,
    /// the seats, in points
    pub seats: Seats,
}

/// The wheel's radius, as a share of the span: its marks stay clear of the screen's sides.
pub const WHEEL: f64 = 0.4;

impl Layout {
    pub fn new(size: [f64; 2], ppp: f64, variant: Variant) -> Layout {
        let [w, h] = size;
        let span = (w * 0.8).min(h * 0.8).min(w.max(h) * 0.42);
        let centre = [w * 0.5, h * 0.5];
        let mut pts = [[0.0; 2]; 9];
        for (p, at) in pts.iter_mut().enumerate() {
            let d = [(p % 3) as f64 - 1.0, (p / 3) as f64 - 1.0];
            let k = match (variant.board, variant.moving) {
                (Board::Square, false) => [span / 3.0; 2],
                (Board::Square, true) => [span * 0.42; 2],
                (Board::Wheel, _) => {
                    let l = d[0].hypot(d[1]).max(1.0);
                    [span * WHEEL / l; 2]
                }
            };
            *at = [centre[0] + d[0] * k[0], centre[1] + d[1] * k[1]];
        }
        let snap = match (variant.board, variant.moving) {
            (Board::Square, false) => span / 6.0,
            _ => span * 0.19,
        };
        let pts_size = [w / ppp.max(0.1), h / ppp.max(0.1)];
        Layout {
            size,
            ppp,
            centre,
            span,
            variant,
            pts,
            snap,
            seats: Seats::facing(2, pts_size),
        }
    }

    /// The seat `i` (points).
    pub fn seat(&self, i: usize) -> &Seat {
        self.seats.seat(i)
    }

    /// A seat-local point (points) on the screen, in pixels.
    pub fn at(&self, seat: usize, q: [f64; 2]) -> [f64; 2] {
        let s = self.seat(seat).to_screen(q);
        [s[0] * self.ppp, s[1] * self.ppp]
    }

    /// How deep the seat's own ground is, from its edge to the board (points), and how wide.
    pub fn zone(&self, seat: usize) -> [f64; 2] {
        let s = self.seat(seat).size();
        let half = self.span * 0.5 / self.ppp + 18.0;
        [s[0], (s[1] - half).max(40.0)]
    }

    /// Whether a screen point (pixels) is on the board.
    pub fn on_board(&self, p: [f64; 2]) -> bool {
        let r = self.span * 0.5 + self.snap * 0.6;
        (p[0] - self.centre[0]).abs() < r && (p[1] - self.centre[1]).abs() < r
    }

    /// The point a finger at `p` (pixels) means, if it is near enough to one.
    pub fn point_at(&self, p: [f64; 2]) -> Option<u8> {
        let (i, d) = self
            .pts
            .iter()
            .enumerate()
            .map(|(i, q)| (i, (q[0] - p[0]).hypot(q[1] - p[1])))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        (d < self.snap).then_some(i as u8)
    }

    /// A little player's place: where it sits (pixels), its height (pixels) and the way it faces (the
    /// screen angle that turns something upright for its seat).
    pub fn player(&self, seat: usize, aside: f64) -> ([f64; 2], f64, f64) {
        let [across, deep] = self.zone(seat);
        let tall = (deep * 0.7).min(across * 0.38).min(180.0);
        let x = across * (0.5 + 0.32 * aside);
        let y = deep * 0.5 - tall * 0.5 + 6.0;
        (
            self.at(seat, [x, y]),
            tall * self.ppp,
            self.seat(seat).angle(),
        )
    }
}

/// The step, its board and the old scratches round it, all on the ground sheet.
pub fn ground(p: &mut Pencil, l: &Layout, seed: u64) {
    let [w, h] = l.size;
    let ppp = l.ppp;
    let mut r = Rng::new(seed ^ 0x57E9);
    tone(p, l, &mut r);
    veins(p, l, &mut r);
    joints(p, l, &mut r);
    step_edges(p, l, &mut r);
    cracks(p, l, &mut r);
    // the marble's cloudy surface, shaded lightly across in patches as a draughtsman lays it in
    let cloud = |q: [f64; 2]| {
        let (x, y) = (q[0] / w, q[1] / h);
        let v = (x * 5.1 + y * 2.3).sin() * (y * 6.7 - x * 1.9).cos()
            + 0.5 * (x * 11.0 - y * 7.0).sin();
        (0.02 + 0.03 * (v + 1.0)).max(0.0)
    };
    p.hatch([0.0, 0.0], [w, h], -0.75, 3.4, 0.7, &|_| true, &cloud);
    // worn pits and drilled holes
    for _ in 0..9 {
        let c = [r.unit() * w, h * (0.1 + 0.8 * r.unit())];
        if l.on_board(c)
            || (c[0] - l.centre[0]).abs() < l.span * 0.7
                && (c[1] - l.centre[1]).abs() < l.span * 0.7
        {
            continue;
        }
        // a pit worn into the marble: dark where its far wall is in shadow
        let rad = (2.0 + 3.5 * r.unit()) * ppp;
        p.hatch(
            [c[0] - rad, c[1] - rad],
            [c[0] + rad, c[1] + rad],
            0.8,
            1.4,
            0.7,
            &|q| (q[0] - c[0]).hypot(q[1] - c[1]) < rad,
            &|q| 0.2 + 0.4 * ((q[0] - c[0] + q[1] - c[1]) / (2.0 * rad) + 0.5).clamp(0.0, 1.0),
        );
    }
    old_scratches(p, l, &mut r);
    board(p, l);
    column_shadow(p, l);
    // grass and weeds in the joints at the step's edges
    for (y, down) in [(h * EDGE, false), (h * (1.0 - EDGE), true)] {
        let mut x = r.unit() * 30.0 * ppp;
        while x < w + 20.0 * ppp {
            let big = r.unit() < 0.3;
            tuft(
                p,
                [x, y],
                ppp * if big {
                    26.0 + 20.0 * r.unit()
                } else {
                    12.0 + 12.0 * r.unit()
                },
                &mut r,
                down,
            );
            x += (22.0 + 60.0 * r.unit()) * ppp;
        }
    }
}

/// The stone's tone, laid in first with the side of a soft pencil and rubbed smooth with a stump: Luna
/// marble gone grey with age and dirt, mottled, darker in the joints and towards the risers where feet
/// never polish it, worn pale round the board where hands and stones have rubbed it for centuries, and a
/// sheen lifted out with the eraser along the tread's wear.
fn tone(p: &mut Pencil, l: &Layout, r: &mut Rng) {
    let [w, h] = l.size;
    let ppp = l.ppp;
    let c = l.centre;
    let gap = 26.0 * ppp;
    let (top, foot) = (h * EDGE, h * (1.0 - EDGE));
    let mut y = top;
    while y < foot + gap * 0.5 {
        let mut x = -gap * 0.5 + r.unit() * gap * 0.5;
        while x < w + gap {
            let q = [x + r.signed() * gap * 0.3, y + r.signed() * gap * 0.3];
            let (u, v) = (q[0] / w, q[1] / h);
            let mottle = (u * 7.3 + v * 3.1).sin() * (v * 9.7 - u * 2.9).cos()
                + 0.6 * (u * 17.0 - v * 13.0 + 1.3).sin() * (v * 5.0).cos();
            let edge = ((q[1] - top).min(foot - q[1]) / (h * 0.14)).clamp(0.0, 1.0);
            let near = ((q[0] - c[0]).hypot((q[1] - c[1]) * 1.2) / (l.span * 0.8)).min(1.0);
            let dark = 0.15 + 0.05 * mottle + 0.12 * (1.0 - edge) - 0.04 * (1.0 - near * near);
            p.rub(q, 46.0, dark.max(0.03) * 0.5);
            x += gap;
        }
        y += gap;
    }
    // the sheen of the tread's polish, lifted out in long soft strokes of the eraser
    for k in 0..5 {
        let y0 = h * (0.16 + 0.17 * k as f64 + 0.05 * r.signed());
        let a = [w * (-0.1 + 0.3 * r.unit()), y0];
        let b = [w * (0.7 + 0.4 * r.unit()), y0 + h * 0.06 * r.signed()];
        p.lift(a, b, 26.0 + 34.0 * r.unit(), 0.12 + 0.1 * r.unit());
    }
}

/// The marble's veins: three long grey veins, each braided of two or three threads with the grey rubbed
/// out round them, and fine dark threads wandering between, a few branching.
fn veins(p: &mut Pencil, l: &Layout, r: &mut Rng) {
    let [w, h] = l.size;
    let ppp = l.ppp;
    for v in 0..11 {
        let major = v < 3;
        let mut at = [r.unit() * w, if v % 2 == 0 { -10.0 } else { h * r.unit() }];
        let mut a = 0.6 + r.signed() * 0.9 + if v % 3 == 0 { 1.4 } else { 0.0 };
        if v == 0 {
            // the great vein, across the middle slab and under the board
            at = [-20.0, l.centre[1] - l.span * 0.45];
            a = 0.62;
        }
        let dark = if major {
            0.32 + 0.14 * r.unit()
        } else {
            0.12 + 0.18 * r.unit()
        };
        let threads = if major { 3 } else { 1 };
        let spread: Vec<f64> = (0..threads).map(|_| r.signed() * 3.5 * ppp).collect();
        for _ in 0..90 {
            a += r.signed() * if major { 0.25 } else { 0.35 };
            let step = (14.0 + 18.0 * r.unit()) * ppp;
            let to = [at[0] + a.cos() * step, at[1] + a.sin() * step];
            let n = [-a.sin(), a.cos()];
            if major {
                p.rub_line(at, to, 10.0 + 8.0 * r.unit(), dark * 0.22);
            }
            for (k, o) in spread.iter().enumerate() {
                let o = o * (0.6 + 0.8 * r.unit());
                let thin = if k == 0 { 1.0 } else { 0.55 };
                p.stroke(
                    [at[0] + n[0] * o, at[1] + n[1] * o],
                    [to[0] + n[0] * o, to[1] + n[1] * o],
                    (0.7 + 1.3 * r.unit()) * thin,
                    dark * thin,
                );
            }
            if r.unit() < 0.06 {
                let b = a + r.signed() * 1.2;
                let tw = [to[0] + b.cos() * step * 2.0, to[1] + b.sin() * step * 2.0];
                p.stroke(to, tw, 0.6, dark * 0.7);
            }
            at = to;
            if at[0] < -40.0 || at[0] > w + 40.0 || at[1] > h + 40.0 || at[1] < -40.0 {
                break;
            }
        }
    }
}

/// The two joints where the middle slab, with the board cut in it, meets the slabs before and behind it:
/// a dark gap between two worn, chipped lips, a little moss and grass in it.
fn joints(p: &mut Pencil, l: &Layout, r: &mut Rng) {
    let [w, _] = l.size;
    let ppp = l.ppp;
    let off = l.span * 0.5 + 16.0 * ppp;
    for s in [-1.0, 1.0] {
        let y0 = l.centre[1] + s * off;
        let mut x = -10.0;
        let mut yy = y0;
        while x < w + 10.0 {
            let nx = x + (16.0 + 26.0 * r.unit()) * ppp;
            let ny = y0 + r.signed() * 3.5 * ppp;
            let gap = (1.6 + 1.4 * r.unit()) * ppp;
            let worn = r.unit() < 0.3;
            p.rub_line([x, yy], [nx, ny], 4.0, if worn { 0.12 } else { 0.22 });
            if !worn {
                p.line([x, yy - gap], [nx, ny - gap], 0.9, 0.45);
                p.line([x, yy + gap], [nx, ny + gap], 0.6, 0.28);
            }
            p.lift(
                [x, yy - gap - 2.0 * ppp],
                [nx, ny - gap - 2.0 * ppp],
                1.4,
                0.4,
            );
            if r.unit() < 0.3 {
                p.rub([nx, ny], 4.0 + 4.0 * r.unit(), 0.45);
            }
            if r.unit() < 0.12 {
                tuft(p, [nx, ny], ppp * (8.0 + 8.0 * r.unit()), r, s > 0.0);
            }
            x = nx;
            yy = ny;
        }
    }
}

/// How far in from the top and bottom of the screen the step's two edges lie (a share of the height).
pub const EDGE: f64 = 0.045;

/// The step's two long edges: the arris worn round and chipped, the riser beyond in shadow (below, the
/// drop to the next step down; above, the face of the next step up).
fn step_edges(p: &mut Pencil, l: &Layout, r: &mut Rng) {
    let [w, h] = l.size;
    let ppp = l.ppp;
    for (y, down) in [(h * EDGE, false), (h * (1.0 - EDGE), true)] {
        let s = if down { 1.0 } else { -1.0 };
        // the riser's shadow, cross-hatched dark, darkest at the arris
        let lo = if down { [0.0, y] } else { [0.0, 0.0] };
        let hi = if down { [w, h] } else { [w, y] };
        let dark = move |q: [f64; 2]| {
            let k = ((q[1] - y) * s / (h * EDGE)).clamp(0.0, 1.0);
            if down {
                0.55 - 0.25 * k
            } else {
                0.32 - 0.12 * k
            }
        };
        p.hatch(lo, hi, 0.8, 1.7, 0.9, &|_| true, &dark);
        p.hatch(lo, hi, -0.6, 2.4, 0.8, &|_| true, &move |q| dark(q) * 0.6);
        // the arris: a worn line, rounded, with bites chipped out of it
        let mut x = -10.0;
        let mut yy = y;
        while x < w + 10.0 {
            let nx = x + (20.0 + 30.0 * r.unit()) * ppp;
            let ny = y + r.signed() * 1.5 * ppp;
            p.line([x, yy], [nx, ny], 2.2, 0.75);
            p.line([x, yy - s * 2.5 * ppp], [nx, ny - s * 2.5 * ppp], 0.8, 0.3);
            if r.unit() < 0.35 {
                // a chip: a bite out of the edge, its broken face shaded
                let cw = (5.0 + 12.0 * r.unit()) * ppp;
                let cd = (3.0 + 6.0 * r.unit()) * ppp;
                let c0 = [x + 4.0 * ppp, yy];
                let pts = [
                    c0,
                    [c0[0] + cw * 0.3, yy - s * cd],
                    [c0[0] + cw * 0.75, yy - s * cd * 0.7],
                    [c0[0] + cw, yy],
                ];
                p.path(&pts, 1.1, 0.7);
                p.hatch(
                    [c0[0], yy.min(yy - s * cd)],
                    [c0[0] + cw, yy.max(yy - s * cd)],
                    0.9,
                    1.3,
                    0.7,
                    &|_| true,
                    &|_| 0.45,
                );
            }
            x = nx;
            yy = ny;
        }
    }
}

/// Cracks in the marble: jagged, dark, each with a lighter lip beside it and a branch or two.
fn cracks(p: &mut Pencil, l: &Layout, r: &mut Rng) {
    let [w, h] = l.size;
    let ppp = l.ppp;
    let starts = [
        ([w * 0.02, h * 0.3], 0.35),
        ([w * 0.7, h * (1.0 - EDGE)], -1.9),
        ([w * 0.98, h * 0.6], 2.9),
        ([w * 0.35, h * EDGE], 1.2),
    ];
    for (k, &(start, dir)) in starts.iter().enumerate() {
        let mut at = start;
        let mut a: f64 = dir;
        let steps = 10 + (r.unit() * 10.0) as usize;
        for _ in 0..steps {
            a += r.signed() * 0.7;
            let len = (8.0 + 14.0 * r.unit()) * ppp;
            let to = [at[0] + a.cos() * len, at[1] + a.sin() * len];
            if l.on_board(to) {
                break;
            }
            p.line(at, to, 1.3, 0.62);
            p.line(
                [at[0] + 1.6 * ppp, at[1] + 1.6 * ppp],
                [to[0] + 1.6 * ppp, to[1] + 1.6 * ppp],
                0.6,
                0.18,
            );
            if r.unit() < 0.2 {
                let b = a + r.signed() * 1.4;
                let tw = [to[0] + b.cos() * len * 1.5, to[1] + b.sin() * len * 1.5];
                p.path(
                    &[
                        to,
                        [
                            (to[0] + tw[0]) * 0.5 + r.signed() * 3.0 * ppp,
                            (to[1] + tw[1]) * 0.5,
                        ],
                        tw,
                    ],
                    0.8,
                    0.4,
                );
            }
            at = to;
            if k == 0 && at[0] > w * 0.08 {
                // the first stays near the side
                a += 0.5;
            }
        }
    }
}

/// The shadow of one of the basilica's piers lying across the step in the afternoon: a broad band, hatched
/// twice across, its edges soft where the sun's disc blurs them.
fn column_shadow(p: &mut Pencil, l: &Layout) {
    let [w, h] = l.size;
    // the band runs from the top right down to the left
    let dir = [-0.42f64, 1.0];
    let n = dir[0].hypot(dir[1]);
    let dir = [dir[0] / n, dir[1] / n];
    let nrm = [dir[1], -dir[0]];
    let o = [w * 0.98, -0.05 * h];
    let width = w * 0.36;
    let across = move |q: [f64; 2]| (q[0] - o[0]) * nrm[0] + (q[1] - o[1]) * nrm[1];
    let inside = move |q: [f64; 2]| {
        let a = across(q);
        a > -width * 0.5 && a < width * 0.5
    };
    let dark = move |q: [f64; 2]| {
        let a = (across(q) / (width * 0.5)).abs();
        0.22 * (1.0 - ((a - 0.75) / 0.25).clamp(0.0, 1.0))
    };
    p.hatch([0.0, 0.0], [w, h], 0.95, 2.6, 0.8, &inside, &dark);
    p.hatch([0.0, 0.0], [w, h], -0.35, 3.2, 0.7, &inside, &|q| {
        dark(q) * 0.7
    });
}

/// A tuft of grass grown in a joint between the slabs: blades of different lengths, bent, each a dark
/// line with a paler one beside it; now and then a little weed with broad leaves among them.
fn tuft(p: &mut Pencil, at: [f64; 2], size: f64, r: &mut Rng, down: bool) {
    let s = if down { -1.0 } else { 1.0 };
    for _ in 0..(6 + (r.unit() * 6.0) as usize) {
        let a = r.signed() * 1.0;
        let len = size * (0.4 + 0.8 * r.unit());
        let bend = r.signed() * 0.6;
        let mid = [at[0] + (a * 0.5).sin() * len * 0.5, at[1] + s * len * 0.5];
        let tip = [
            at[0] + (a + bend).sin() * len,
            at[1] + s * (a + bend).cos() * len * 0.85,
        ];
        let base = [at[0] + r.signed() * size * 0.1, at[1] - s * size * 0.06];
        p.path(&[base, mid, tip], 1.5, 0.7);
        p.path(
            &[[base[0] + 1.2, base[1]], [mid[0] + 1.5, mid[1]], tip],
            0.7,
            0.3,
        );
    }
    if r.unit() < 0.35 {
        for k in 0..3 {
            let a = -0.9 + 0.9 * k as f64;
            let len = size * 0.55;
            let tip = [at[0] + a.sin() * len, at[1] + s * a.cos() * len];
            let side = [-(tip[1] - at[1]) * 0.22, (tip[0] - at[0]) * 0.22];
            let m = [(at[0] + tip[0]) * 0.5, (at[1] + tip[1]) * 0.5];
            p.path(
                &[
                    at,
                    [m[0] + side[0], m[1] + side[1]],
                    tip,
                    [m[0] - side[0], m[1] - side[1]],
                    at,
                ],
                1.1,
                0.6,
            );
            p.line(at, tip, 0.6, 0.35);
        }
    }
}

/// Other idlers' marks on the same step, away from the board: a wheel ringed by an inscription in
/// capitals (as one on the Basilica's steps is), half worn away, and a corner of a grid of eight by eight.
fn old_scratches(p: &mut Pencil, l: &Layout, r: &mut Rng) {
    let [w, h] = l.size;
    let ppp = l.ppp;
    // the wheel, low on the left
    let c = [w * 0.16, h * 0.855];
    let rad = w * 0.11;
    let n = 40;
    for k in 0..n {
        if r.unit() < 0.3 {
            continue;
        }
        let a0 = k as f64 / n as f64 * std::f64::consts::TAU;
        let a1 = (k + 1) as f64 / n as f64 * std::f64::consts::TAU;
        p.groove(
            [c[0] + rad * a0.cos(), c[1] + rad * a0.sin()],
            [c[0] + rad * a1.cos(), c[1] + rad * a1.sin()],
            1.4,
            0.4,
        );
    }
    for k in 0..4 {
        let a = k as f64 * std::f64::consts::FRAC_PI_4;
        let d = [rad * a.cos(), rad * a.sin()];
        p.groove(
            [c[0] - d[0], c[1] - d[1]],
            [c[0] + d[0], c[1] + d[1]],
            1.2,
            0.32,
        );
    }
    // round its top, worn letters: SENATVS POPVLVS
    let words = "SENATVS POPVLVS";
    let n = words.chars().count();
    let ring = rad + 9.0 * ppp;
    let size = 9.5 * ppp;
    for (k, ch) in words.chars().enumerate() {
        let a = std::f64::consts::PI * (1.08 + 0.84 * k as f64 / (n - 1) as f64);
        let at = [c[0] + ring * a.cos(), c[1] + ring * a.sin()];
        let worn = 0.22 + 0.2 * r.unit();
        letter(p, ch, at, a + std::f64::consts::FRAC_PI_2, size, worn);
    }
    // a corner of a grid of eight by eight, high on the right, the rest of it worn off the edge
    let g0 = [w * 0.74, h * 0.085];
    let cell = 13.0 * ppp;
    for k in 0..=4 {
        let x = g0[0] + k as f64 * cell;
        let y = g0[1] + k as f64 * cell;
        let fade = 0.32 - 0.05 * k as f64;
        p.groove(
            [x, g0[1]],
            [x + r.signed() * ppp, g0[1] + cell * (4.0 - k as f64 * 0.6)],
            1.0,
            fade,
        );
        p.groove(
            [g0[0], y],
            [g0[0] + cell * (4.0 - k as f64 * 0.7), y + r.signed() * ppp],
            1.0,
            fade,
        );
    }
}

/// A capital cut in the stone with a point, as stonecutters' lettering is: straight strokes and a few
/// curves, `size` tall, upright along `angle`.
fn letter(p: &mut Pencil, ch: char, at: [f64; 2], angle: f64, size: f64, dark: f64) {
    use std::f64::consts::PI;
    let arc = |c: [f64; 2], rx: f64, ry: f64, a0: f64, a1: f64| -> Vec<[f64; 2]> {
        (0..=6)
            .map(|k| {
                let a = a0 + (a1 - a0) * k as f64 / 6.0;
                [c[0] + rx * a.cos(), c[1] + ry * a.sin()]
            })
            .collect()
    };
    // in a box 0..0.7 across, 0 (top)..1 (foot) down
    let strokes: Vec<Vec<[f64; 2]>> = match ch {
        'S' => {
            let mut s = arc([0.35, 0.27], 0.27, 0.23, -0.2 * PI, -PI);
            s.extend(arc([0.35, 0.27], 0.27, 0.23, PI, 0.5 * PI));
            s.extend(arc([0.35, 0.73], 0.29, 0.25, -0.5 * PI, 0.5 * PI));
            s.extend(arc([0.35, 0.73], 0.29, 0.25, 0.5 * PI, 0.85 * PI));
            vec![s]
        }
        'E' => vec![
            vec![[0.6, 0.0], [0.05, 0.0], [0.05, 1.0], [0.6, 1.0]],
            vec![[0.05, 0.5], [0.45, 0.5]],
        ],
        'N' => vec![vec![[0.05, 1.0], [0.05, 0.0], [0.65, 1.0], [0.65, 0.0]]],
        'A' => vec![
            vec![[0.0, 1.0], [0.35, 0.0], [0.7, 1.0]],
            vec![[0.15, 0.62], [0.55, 0.62]],
        ],
        'T' => vec![vec![[0.0, 0.0], [0.7, 0.0]], vec![[0.35, 0.0], [0.35, 1.0]]],
        'V' => vec![vec![[0.0, 0.0], [0.35, 1.0], [0.7, 0.0]]],
        'P' => {
            let mut s = vec![[0.05, 1.0], [0.05, 0.0], [0.35, 0.0]];
            s.extend(arc([0.35, 0.26], 0.26, 0.26, -0.5 * PI, 0.5 * PI));
            s.push([0.05, 0.52]);
            vec![s]
        }
        'O' => vec![arc([0.35, 0.5], 0.34, 0.5, 0.0, 2.0 * PI)],
        'L' => vec![vec![[0.05, 0.0], [0.05, 1.0], [0.6, 1.0]]],
        _ => vec![],
    };
    let (sn, cs) = angle.sin_cos();
    let place = |q: [f64; 2]| {
        let (x, y) = ((q[0] - 0.35) * size, (q[1] - 0.5) * size);
        [at[0] + cs * x - sn * y, at[1] + sn * x + cs * y]
    };
    for s in strokes {
        let pts: Vec<[f64; 2]> = s.iter().map(|&q| place(q)).collect();
        p.path(&pts, 1.3, dark);
        let lip: Vec<[f64; 2]> = pts
            .iter()
            .map(|q| [q[0] + p.ppp * 0.9, q[1] + p.ppp * 0.9])
            .collect();
        p.path(&lip, 0.6, dark * 0.4);
    }
}

/// The board scratched at the middle: a grid, the square with its lines, or the wheel.
fn board(p: &mut Pencil, l: &Layout) {
    let c = l.centre;
    let s = l.span;
    let deep = 5.0;
    let dark = 0.9;
    match (l.variant.board, l.variant.moving) {
        (Board::Square, false) => {
            for k in [-1.0, 1.0] {
                let x = c[0] + k * s / 6.0;
                let y = c[1] + k * s / 6.0;
                p.groove([x, c[1] - s * 0.5], [x, c[1] + s * 0.5], deep, dark);
                p.groove([c[0] - s * 0.5, y], [c[0] + s * 0.5, y], deep, dark);
            }
        }
        (Board::Square, true) => {
            let q = &l.pts;
            for w in RING.iter().zip(RING.iter().cycle().skip(1)) {
                p.groove(q[*w.0 as usize], q[*w.1 as usize], deep, dark);
            }
            for &o in &RING[..4] {
                let a = q[o as usize];
                let b = q[8 - o as usize];
                p.groove(a, b, deep, dark);
            }
        }
        (Board::Wheel, _) => {
            let rad = s * WHEEL;
            p.groove_circle(c, rad, deep, dark);
            for &o in &RING[..4] {
                p.groove(l.pts[o as usize], l.pts[8 - o as usize], deep, dark);
            }
        }
    }
    // where the lines cross, the cutter's point bit deeper (moving game's points)
    if l.variant.moving {
        for (i, q) in l.pts.iter().enumerate() {
            let rr = if i as u8 == MIDDLE { 3.0 } else { 2.4 };
            p.dab(*q, rr, 0.55);
        }
    }
}
