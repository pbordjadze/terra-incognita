//! What is drawn on each sheet: Monar Jonban from its courtyard, as a naturalist draughtsman of the
//! Kamal-ol-Molk school would draw it in pencil (Ahmadieh was one: `SOURCES.md`): the tomb's façade with
//! its deep pointed iwan in shadow, the blind arches either side, the brick coursing suggested in patches,
//! the two minarets on its corners with their diamond lattice of tiles, their timber belts and their open
//! lanterns, the caretaker up in the left one and the bell hung in the right, the courtyard's pines and a
//! few visitors looking up. Measurements are the paper's (`towers.rs`): the façade about 13.6 m wide and
//! 10 m high, the towers 9.2 m apart and 7.5 m tall, 1.4 m across at the foot and 0.9 m at the top.

use crate::pencil::Pencil;

/// The façade's half width and height (m).
pub const HALF: f64 = 6.8;
pub const ROOF: f64 = 10.0;
/// The towers' axes, 9.2 m apart.
pub const AXIS: f64 = 4.6;
/// A tower's height above the roof, to the top of its lantern.
pub const TALL: f64 = 7.5;
/// How much larger than life the sway is drawn: a 5 cm sway is a third of a degree, which no one would see
/// on a phone; drawn larger, as an animator would, it reads.
pub const SWAY_DRAWN: f64 = 14.0;
/// How much the building is foreshortened across: seen a little from the side, so the towers stand closer
/// on the screen and can be drawn larger.
pub const VIEW: f64 = 0.66;

/// What one sheet shows of the moving things.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// each tower's top displacement (m, real)
    pub x: [f64; 2],
    /// the caretaker: there or not, how hard he pushes, which way he leans (-1..1)
    pub keeper: bool,
    pub effort: f64,
    pub lean: f64,
    /// the bell's swing (rad), and how fresh its last stroke is (1 just struck, 0 long ago)
    pub bell: f64,
    pub ring: f64,
}

/// A tower's frame: its points (in the tower's own upright metres, x from its axis, y from the roof) to the
/// world, as its top is displaced. Drawn as a bending column standing on the roof: its foot stays put, it
/// bends more the higher up (a cantilever's curve), and its belts and lantern turn with the shaft where they
/// are. The towers themselves are drawn square on, though the building is seen a little from the side
/// (`VIEW`), as round towers look the same from anywhere.
#[derive(Clone, Copy)]
pub struct Frame {
    axis: f64,
    lean: f64,
}

impl Frame {
    pub fn new(i: usize, x: f64) -> Frame {
        Frame {
            axis: if i == 0 { -AXIS } else { AXIS },
            lean: (x * SWAY_DRAWN / TALL).clamp(-0.32, 0.32),
        }
    }
    pub fn at(&self, p: [f64; 2]) -> [f64; 2] {
        let h = p[1].max(0.0);
        let (d, slope, drop) = self.bend(h);
        let (s, c) = slope.atan().sin_cos();
        [
            self.axis + (d + p[0] * c) / VIEW,
            ROOF + h - drop - p[0] * s,
        ]
    }
    /// At a height up the tower: how far its centre line has moved across (m), its slope there, and how much
    /// lower it sits for the bend (the column keeps its length).
    fn bend(&self, h: f64) -> (f64, f64, f64) {
        let top = self.lean * TALL;
        let u = h / TALL;
        // the cantilever's curve, u²(3 - u)/2, carried on straight past the top
        let (shape, rate, sq) = if u <= 1.0 {
            (
                u * u * (3.0 - u) / 2.0,
                1.5 * u * (2.0 - u),
                3.0 * u.powi(3) - 2.25 * u.powi(4) + 0.45 * u.powi(5),
            )
        } else {
            (1.0 + 1.5 * (u - 1.0), 1.5, 1.2 + 2.25 * (u - 1.0))
        };
        let slope = top / TALL * rate;
        (top * shape, slope, 0.5 * top * top / TALL * sq)
    }
}

fn pointed(x: f64, y: f64, half: f64, spring: f64, apex: f64) -> bool {
    // a two-centred pointed arch: each side an arc whose centre sits on the springing line
    if y < spring {
        return x.abs() < half;
    }
    let rise = apex - spring;
    let c = (rise * rise - half * half) / (2.0 * half);
    let r = half + c;
    let dx = x.abs() + c;
    y < apex && dx * dx + (y - spring) * (y - spring) < r * r
}

/// The outline of a pointed arch, as points.
fn arch_points(cx: f64, half: f64, spring: f64, apex: f64, base: f64) -> Vec<[f64; 2]> {
    let rise = apex - spring;
    let c = (rise * rise - half * half) / (2.0 * half);
    let r = half + c;
    let top = ((rise) / r).asin();
    let mut pts = vec![[cx - half, base], [cx - half, spring]];
    let n = 12;
    for k in 0..=n {
        let a = std::f64::consts::PI - top * k as f64 / n as f64;
        pts.push([cx + c + r * a.cos(), spring + r * a.sin()]);
    }
    for k in (0..=n).rev() {
        let a = top * k as f64 / n as f64;
        pts.push([cx - c + r * a.cos(), spring + r * a.sin()]);
    }
    pts.push([cx + half, base]);
    pts
}

/// The tomb's façade (the pishtaq), the iwan and the blind arches.
pub fn facade(p: &mut Pencil) {
    // the iwan's shadow first: the vault deep, the back wall paler where the sky lights it
    let iwan = |w: [f64; 2]| pointed(w[0], w[1], 3.4, 5.0, 9.0);
    let deep = |w: [f64; 2]| 0.3 + 0.55 * ((w[1] - 1.5) / 6.0).clamp(0.0, 1.0);
    p.hatch([-3.4, 0.0], [3.4, 9.0], 1.05, 1.7, 1.0, &iwan, &deep);
    p.hatch([-3.4, 2.5], [3.4, 9.0], 2.3, 1.9, 1.0, &iwan, &|w| {
        0.7 * ((w[1] - 3.0) / 4.0).clamp(0.0, 1.0)
    });
    p.hatch([-3.4, 5.5], [3.4, 9.0], 0.25, 2.2, 0.9, &iwan, &|w| {
        0.5 * ((w[1] - 5.5) / 3.0).clamp(0.0, 1.0) * (0.6 + 0.4 * (w[0] / 3.4).max(0.0))
    });
    // the sun from the right leaves the vault's right side darkest
    p.hatch([0.0, 2.0], [3.4, 9.0], 1.6, 2.4, 0.9, &iwan, &|w| {
        0.4 * (w[0] / 3.4).clamp(0.0, 1.0)
    });
    // the back wall's door and windows, darker still
    let door = |w: [f64; 2]| pointed(w[0], w[1], 1.0, 2.2, 3.4);
    p.hatch([-1.0, 0.0], [1.0, 3.4], 1.3, 1.2, 1.0, &door, &|_| 0.9);
    p.hatch([-1.0, 0.0], [1.0, 3.4], 2.4, 1.4, 1.0, &door, &|_| 0.8);
    p.path(&arch_points(0.0, 1.0, 2.2, 3.4, 0.0), 1.1, 0.8);
    for cx in [-2.3, 2.3] {
        p.path(&arch_points(cx, 0.45, 3.0, 3.8, 1.8), 0.9, 0.7);
        for k in 0..4 {
            let y = 1.9 + k as f64 * 0.35;
            p.line([cx - 0.45, y], [cx + 0.45, y], 0.6, 0.45);
        }
        p.line([cx, 1.8], [cx, 3.7], 0.6, 0.45);
    }
    // the vault's ribs of muqarnas, a few curved lines
    for k in 0..5 {
        let y = 6.0 + k as f64 * 0.55;
        let h = 3.4 * (1.0 - ((y - 5.0) / 4.0).powi(2)).max(0.0).sqrt();
        let pts: Vec<[f64; 2]> = (0..=8)
            .map(|j| {
                let u = j as f64 / 8.0 * 2.0 - 1.0;
                [u * h * 0.85, y - 0.25 * (1.0 - u * u)]
            })
            .collect();
        p.path(&pts, 0.7, 0.5);
    }
    p.path(&arch_points(0.0, 3.4, 5.0, 9.0, 0.0), 1.5, 0.9);
    p.path(&arch_points(0.0, 3.55, 5.0, 9.2, 0.0), 0.8, 0.5);
    outline_and_frame(p);
    blind_arches(p);
    coursing(p);
}

fn outline_and_frame(p: &mut Pencil) {
    // the pishtaq's edges and parapet
    p.line([-HALF, 0.0], [-HALF, ROOF], 1.4, 0.85);
    p.line([HALF, 0.0], [HALF, ROOF], 1.4, 0.85);
    p.line([-HALF - 0.1, ROOF], [HALF + 0.1, ROOF], 1.4, 0.85);
    p.line([-HALF, ROOF - 0.35], [HALF, ROOF - 0.35], 0.8, 0.55);
    p.hatch(
        [-HALF, ROOF - 0.6],
        [HALF, ROOF - 0.35],
        1.3,
        1.6,
        0.9,
        &|_| true,
        &|_| 0.45,
    );
    // the façade's return on the left, out of the sun
    p.hatch(
        [-HALF, 0.0],
        [-HALF + 0.35, ROOF],
        1.35,
        1.8,
        0.9,
        &|_| true,
        &|_| 0.55,
    );
    // the frame round the arch, and its band of tiles
    for (a, dk) in [(4.0, 0.75), (3.75, 0.45)] {
        p.path(
            &[
                [-a, 0.0],
                [-a, 9.6 - (4.0 - a)],
                [a, 9.6 - (4.0 - a)],
                [a, 0.0],
            ],
            0.9,
            dk,
        );
    }
    // the spandrels' tiles: little eight-pointed stars as crosses, lightly
    for side in [-1.0, 1.0] {
        let mut y = 5.4;
        while y < 9.2 {
            let mut x = 0.3;
            while x < 3.7 {
                if !pointed(x, y, 3.65, 5.0, 9.2) {
                    let c = [side * x, y];
                    let r = 0.09;
                    p.line([c[0] - r, c[1]], [c[0] + r, c[1]], 0.5, 0.4);
                    p.line([c[0], c[1] - r], [c[0], c[1] + r], 0.5, 0.4);
                }
                x += 0.32;
            }
            y += 0.32;
        }
    }
    // the plinth and the step
    p.line([-HALF - 0.3, 0.0], [HALF + 0.3, 0.0], 1.4, 0.85);
    p.line([-HALF - 0.4, -0.25], [HALF + 0.4, -0.25], 0.9, 0.5);
}

fn blind_arches(p: &mut Pencil) {
    for side in [-1.0, 1.0] {
        let cx = side * 5.4;
        for (base, spring, apex) in [(0.7, 3.4, 4.3), (4.7, 7.4, 8.4)] {
            let inside = |w: [f64; 2]| pointed(w[0] - cx, w[1], 0.85, spring, apex) && w[1] > base;
            // the recess in shade on the side the sun doesn't reach (its left edge)
            p.hatch(
                [cx - 0.85, base],
                [cx + 0.85, apex],
                1.4,
                1.8,
                0.9,
                &inside,
                &|w| 0.25 + 0.4 * (1.0 - (w[0] - cx + 0.85) / 1.7).clamp(0.0, 1.0),
            );
            // the recess's head, in its own shadow
            p.hatch(
                [cx - 0.85, spring - 0.6],
                [cx + 0.85, apex],
                2.3,
                2.0,
                0.9,
                &inside,
                &|w| 0.5 * ((w[1] - spring + 0.6) / 1.2).clamp(0.0, 1.0),
            );
            p.path(&arch_points(cx, 0.85, spring, apex, base), 1.0, 0.75);
            p.line([cx - 0.85, base], [cx + 0.85, base], 0.9, 0.6);
        }
    }
}

/// The brick courses, suggested rather than counted: patches of short horizontal lines where the light
/// rakes across the wall.
fn coursing(p: &mut Pencil) {
    let mut y = 0.25;
    let mut row = 0;
    while y < ROOF - 0.4 {
        let mut x = -HALF + 0.1;
        while x < HALF - 0.1 {
            let len = 0.5 + 0.6 * p.rng.unit();
            let wall = |x: f64| {
                !pointed(x, y, 4.0, 9.6, 9.61)
                    && !pointed(x.abs() - 5.4, y, 0.9, 3.4, 4.4)
                    && !(pointed(x.abs() - 5.4, y, 0.9, 7.4, 8.5) && y > 4.6)
            };
            // patches: more near the façade's edges and foot, fewer high in the light
            let near = ((x.abs() - 4.0) / 2.8).clamp(0.0, 1.0);
            let keep = 0.18 + 0.5 * near + 0.25 * (1.0 - y / ROOF);
            if p.rng.unit() < keep && wall(x) && wall(x + len) {
                p.line([x, y], [x + len, y], 0.55, 0.32);
                // a header joint now and then
                if row % 2 == 0 && p.rng.unit() < 0.5 {
                    let jx = x + len * p.rng.unit();
                    p.line([jx, y], [jx, y + 0.14], 0.5, 0.28);
                }
            }
            x += len + 0.08 + 0.5 * p.rng.unit();
        }
        y += 0.14 * (1.0 + 0.6 * p.rng.unit());
        row += 1;
    }
}

/// Hatching in a tower's own upright metres (so its shading leans with it): `lo`..`hi` the region's box
/// there, `inside` and `dark` asked in the tower's metres too.
#[allow(clippy::too_many_arguments)] // a hatch's settings, as `Pencil::hatch` has them, and the tower
pub fn tower_hatch(
    p: &mut Pencil,
    f: Frame,
    lo: [f64; 2],
    hi: [f64; 2],
    angle: f64,
    gap: f64,
    inside: &dyn Fn([f64; 2]) -> bool,
    dark: &dyn Fn([f64; 2]) -> f64,
) {
    let inv = Inverse(f);
    let corners = [
        f.at(lo),
        f.at(hi),
        f.at([lo[0], hi[1]]),
        f.at([hi[0], lo[1]]),
    ];
    let wlo = [
        corners.iter().map(|c| c[0]).fold(f64::MAX, f64::min),
        corners.iter().map(|c| c[1]).fold(f64::MAX, f64::min),
    ];
    let whi = [
        corners.iter().map(|c| c[0]).fold(f64::MIN, f64::max),
        corners.iter().map(|c| c[1]).fold(f64::MIN, f64::max),
    ];
    p.hatch(
        wlo,
        whi,
        angle + 0.8 * f.lean,
        gap,
        0.9,
        &|w| inside(inv.at(w)),
        &|w| dark(inv.at(w)),
    );
}

/// The shaft's half width at a height above the roof: 1.3 m across at its foot, 0.9 m at its top.
fn shaft_half(h: f64) -> f64 {
    0.65 - 0.2 * ((h - DRUM) / (SHAFT_TOP - DRUM)).clamp(0.0, 1.0)
}

/// The drum's top and the shaft's top (tower metres above the roof).
const DRUM: f64 = 1.9;
const SHAFT_TOP: f64 = 6.35;

/// One minaret, leaning as its top is displaced: the drum on the roof with its door, the timber belts,
/// the shaft's lattice of tiles, the lantern and its cap.
pub fn minaret(p: &mut Pencil, f: Frame, who: Figure) {
    let line =
        |p: &mut Pencil, a: [f64; 2], b: [f64; 2], w: f64, d: f64| tower_line(p, f, a, b, w, d);
    // the drum, square, with its pointed door to the roof (the stair comes up through it)
    line(p, [-0.85, 0.0], [-0.85, DRUM], 1.3, 0.9);
    line(p, [0.85, 0.0], [0.85, DRUM], 1.3, 0.9);
    line(p, [-0.98, DRUM], [0.98, DRUM], 1.3, 0.9);
    line(p, [-0.98, DRUM - 0.12], [0.98, DRUM - 0.12], 0.8, 0.6);
    let door = |q: [f64; 2]| pointed(q[0], q[1], 0.34, 0.75, 1.35) && q[1] > 0.0;
    tower_hatch(
        p,
        f,
        [-0.85, 0.0],
        [0.85, DRUM],
        1.2,
        2.2,
        &|q| q[0] < -0.25 && !door(q),
        &|_| 0.35,
    );
    tower_hatch(p, f, [-0.34, 0.0], [0.34, 1.35], 1.15, 1.3, &door, &|_| {
        0.85
    });
    tower_hatch(p, f, [-0.34, 0.0], [0.34, 1.35], 2.2, 1.8, &door, &|_| 0.6);
    let pts: Vec<[f64; 2]> = arch_points(0.0, 0.34, 0.75, 1.35, 0.0)
        .iter()
        .map(|&q| f.at(q))
        .collect();
    p.path(&pts, 1.0, 0.85);
    // the shaft, the side away from the sun in shade, deepest at its edge
    let top = SHAFT_TOP;
    line(
        p,
        [-shaft_half(DRUM), DRUM],
        [-shaft_half(top), top],
        1.4,
        0.9,
    );
    line(
        p,
        [shaft_half(DRUM), DRUM],
        [shaft_half(top), top],
        1.4,
        0.9,
    );
    let in_shaft = |q: [f64; 2]| q[1] > DRUM && q[1] < top && q[0].abs() < shaft_half(q[1]);
    tower_hatch(p, f, [-0.7, DRUM], [0.7, top], 1.45, 1.7, &in_shaft, &|q| {
        let u = (q[0] / shaft_half(q[1]) + 1.0) * 0.5;
        (0.7 * (1.0 - u / 0.55).max(0.0)).powf(0.8) + 0.06 * (1.0 - u)
    });
    tower_hatch(p, f, [-0.7, DRUM], [0.7, top], 0.35, 2.2, &in_shaft, &|q| {
        let u = (q[0] / shaft_half(q[1]) + 1.0) * 0.5;
        0.45 * (1.0 - u / 0.3).max(0.0)
    });
    // the band of tiles at the shaft's foot: a zigzag between two rules
    let band = DRUM + 0.6;
    line(
        p,
        [-shaft_half(band), band],
        [shaft_half(band), band],
        0.9,
        0.65,
    );
    let n = 7;
    let hw = shaft_half(DRUM);
    for k in 0..n {
        let x = |u: f64| -hw + 2.0 * hw * (k as f64 + u) / n as f64;
        line(p, [x(0.0), DRUM + 0.1], [x(0.5), band - 0.1], 0.6, 0.55);
        line(p, [x(0.5), band - 0.1], [x(1.0), DRUM + 0.1], 0.6, 0.55);
    }
    lattice(p, f, band, top - 0.25);
    // the timber belts, their beam ends standing out of the brick
    for (y, reach) in [(band + 0.15, 1.3), (top - 0.12, 1.1)] {
        line(p, [-reach, y], [reach, y], 1.2, 0.85);
        line(p, [-reach, y - 0.1], [reach, y - 0.1], 0.8, 0.65);
        for s in [-1.0, 1.0] {
            line(p, [s * reach, y], [s * reach, y - 0.1], 1.0, 0.85);
        }
    }
    lantern(p, f, top, who);
}

/// The shaft's diamond lattice of brick and glazed tile: diagonals wrapping round the cylinder (so closer
/// together toward its edges), and in each diamond a tile, which in black and white reads dark.
fn lattice(p: &mut Pencil, f: Frame, from: f64, to: f64) {
    let rise = 0.3;
    let rows = ((to - from) / rise).floor() as usize;
    let cols = 5;
    let u = |k: f64| ((k / cols as f64) * std::f64::consts::PI - std::f64::consts::FRAC_PI_2).sin();
    for r in 0..rows {
        let y0 = from + r as f64 * rise;
        let y1 = y0 + rise;
        let o = 0.5 * (r % 2) as f64;
        let (w0, w1) = (shaft_half(y0), shaft_half(y1));
        for c in 0..=cols + 1 {
            let k = c as f64 - o;
            let a = [u(k.clamp(0.0, cols as f64)) * w0, y0];
            for dk in [0.5, -0.5] {
                let kb = k + dk;
                if (0.0..=cols as f64).contains(&kb) && (0.0..=cols as f64).contains(&k) {
                    p.line(f.at(a), f.at([u(kb) * w1, y1]), 0.6, 0.55);
                }
            }
            // the tile in the diamond above this point
            if (0.0..cols as f64).contains(&k) && r + 1 < rows {
                let mid = [u(k + 0.5) * (w0 + w1) * 0.5, y1];
                let side = (k + 0.5) / cols as f64;
                let size = 0.07 * (1.0 - (2.0 * side - 1.0).powi(2)).max(0.2).sqrt();
                p.circle(f.at(mid), size, 1.6, 0.75);
            }
        }
    }
}

/// Where the lantern opens (the tower's own metres above the roof): its foot, springing and apex. The
/// lantern is drawn a little larger than it is, so the caretaker in it can be seen.
pub const OPEN: [f64; 3] = [6.42, 7.0, 7.55];
const OPEN_HALF: f64 = 0.5;

/// The caretaker's head in the lantern (tower metres), leaning as he pushes, and its radius (drawn a little
/// large, as the lantern is).
pub fn keeper_head(lean: f64) -> [f64; 2] {
    [0.14 * lean, OPEN[0] + 0.66]
}
pub const HEAD: f64 = 0.21;

/// Who is in a lantern, kept light against its dark: the caretaker (his lean), the bell (its swing).
#[derive(Clone, Copy, Debug)]
pub enum Figure {
    Keeper(f64),
    Bell(f64),
    Nobody,
}

/// The bell's hook in its lantern (tower metres), and how far it swings as drawn.
pub const HOOK: [f64; 2] = [0.0, 7.27];
pub fn bell_tilt(angle: f64) -> f64 {
    (angle * 2.5).clamp(-1.0, 1.0)
}

fn in_figure(q: [f64; 2], who: Figure) -> bool {
    match who {
        Figure::Keeper(l) => in_keeper(q, l),
        Figure::Bell(_) => false,
        Figure::Nobody => false,
    }
}

fn in_keeper(q: [f64; 2], lean: f64) -> bool {
    let h = keeper_head(lean);
    let head = (q[0] - h[0]).powi(2) + (q[1] - h[1]).powi(2) < HEAD * HEAD;
    let body = q[1] < h[1] - 0.12 && (q[0] - h[0] * 0.6).abs() < 0.36;
    head || body
}

fn lantern(p: &mut Pencil, f: Frame, top: f64, who: Figure) {
    let line =
        |p: &mut Pencil, a: [f64; 2], b: [f64; 2], w: f64, d: f64| tower_line(p, f, a, b, w, d);
    let lt = top + 1.3;
    line(p, [-0.72, top], [-0.72, lt], 1.3, 0.9);
    line(p, [0.72, top], [0.72, lt], 1.3, 0.9);
    line(p, [-0.84, lt], [0.84, lt], 1.3, 0.9);
    line(p, [-0.84, lt - 0.1], [0.84, lt - 0.1], 0.8, 0.6);
    // the open arch the caretaker looks out of: dark inside, but for him
    let open = |w: [f64; 2]| {
        pointed(w[0], w[1], OPEN_HALF, OPEN[1], OPEN[2]) && w[1] > OPEN[0] && !in_figure(w, who)
    };
    let pts: Vec<[f64; 2]> = arch_points(0.0, OPEN_HALF, OPEN[1], OPEN[2], OPEN[0])
        .iter()
        .map(|&q| f.at(q))
        .collect();
    p.path(&pts, 1.1, 0.9);
    let box_lo = [-OPEN_HALF, OPEN[0]];
    let box_hi = [OPEN_HALF, OPEN[2]];
    if let Figure::Bell(_) = who {
        // the lantern is open both ways: behind the bell, the sky, shaded only under the cap
        tower_hatch(p, f, box_lo, box_hi, 1.15, 1.6, &open, &|q| {
            0.45 * ((q[1] - OPEN[1]) / (OPEN[2] - OPEN[1])).clamp(0.0, 1.0)
        });
    } else {
        tower_hatch(p, f, box_lo, box_hi, 1.15, 1.2, &open, &|_| 0.85);
        tower_hatch(p, f, box_lo, box_hi, 2.1, 1.5, &open, &|_| 0.7);
    }
    // the brick round it in shade on the left
    tower_hatch(
        p,
        f,
        [-0.62, top],
        [0.62, lt],
        1.4,
        1.9,
        &|q| q[0] < -0.2 && !open(q) && !pointed(q[0], q[1], OPEN_HALF, OPEN[1], OPEN[2]),
        &|_| 0.4,
    );
    // the cap: a small dome and its finial, shaded on its left
    let dome = |q: [f64; 2]| {
        let y = (q[1] - lt) / 0.62;
        let x = q[0] / 0.78;
        y > 0.0 && x * x + y * y < 1.0
    };
    let pts: Vec<[f64; 2]> = (0..=14)
        .map(|k| {
            let a = std::f64::consts::PI * k as f64 / 14.0;
            f.at([-0.78 * a.cos(), lt + 0.62 * a.sin()])
        })
        .collect();
    p.path(&pts, 1.3, 0.9);
    tower_hatch(
        p,
        f,
        [-0.78, lt],
        [0.78, lt + 0.62],
        1.3,
        1.8,
        &dome,
        &|q| 0.6 * (1.0 - (q[0] + 0.78) / 0.9).clamp(0.0, 1.0) + 0.12,
    );
    line(p, [0.0, lt + 0.62], [0.0, lt + 1.05], 1.1, 0.85);
    p.circle(f.at([0.0, lt + 0.85]), 0.07, 0.9, 0.85);
    for k in [-0.35, 0.0, 0.35] {
        line(p, [k * 1.6, lt], [k * 0.7, lt + 0.55], 0.6, 0.5);
    }
}

/// A straight line on a tower, drawn in pieces so it follows the tower's bend.
fn tower_line(p: &mut Pencil, f: Frame, a: [f64; 2], b: [f64; 2], w: f64, d: f64) {
    let n = (((b[1] - a[1]).abs() / 0.6).ceil() as usize).max(1);
    if n == 1 {
        p.line(f.at(a), f.at(b), w, d);
        return;
    }
    let pts: Vec<[f64; 2]> = (0..=n)
        .map(|k| {
            let t = k as f64 / n as f64;
            f.at([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
        })
        .collect();
    p.path(&pts, w, d);
}

/// The inverse of a tower's frame (for hatching in its own leaning coordinates).
#[derive(Clone, Copy)]
struct Inverse(Frame);

impl Inverse {
    fn at(&self, w: [f64; 2]) -> [f64; 2] {
        // a few steps of Newton's method, the frame near enough a turn at each height
        let f = self.0;
        let mut q = [(w[0] - f.axis) * VIEW, w[1] - ROOF];
        for _ in 0..3 {
            let g = f.at(q);
            let (ex, ey) = ((w[0] - g[0]) * VIEW, w[1] - g[1]);
            let (s, c) = f.bend(q[1].max(0.0)).1.atan().sin_cos();
            q[0] += ex * c - ey * s;
            q[1] += ex * s + ey * c;
        }
        q
    }
}
