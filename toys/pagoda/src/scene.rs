//! One frame's stencils: the pagoda as the quake has moved it, its pillar through the open middle bay, the
//! scale of magnitudes beside it with Japan's quakes and the players' marks, the smoked drum's record, and
//! the payoff's numerals. Everything is cut in the sheet's pixels (`View`), half the screen's.

use crate::building::{BODY, FLOOR, GAP, ROOF, STOREYS, TOP};
use crate::cut::{mon, number, number_width, Knife, BLACK, CLEAR, RED};
use crate::quake::{Phase, Quake, DRUM, HISTORY, M_HIGH, M_LOW, REBUILD_STEP, WARN};

/// The sways drawn this many times what the model's metres are, so a phone shows them.
pub const SWAY: f32 = 2.2;
/// How long a knock's burst stays cut (s).
pub const BURST: f32 = 0.2;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub size: [f32; 2],
    /// px a metre, and the platform's top centre (px)
    pub s: f32,
    pub base: [f32; 2],
}

impl View {
    pub fn new(size: [f32; 2]) -> View {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let s = (size[1] * 0.6 / TOP).min(size[0] * 0.62 / 16.0).max(0.01);
        View {
            size,
            s,
            base: [size[0] * 0.55, size[1] * 0.79],
        }
    }
    /// A point of the pagoda's world (m, x right, y up from the platform) in px.
    pub fn px(&self, x: f32, y: f32) -> [f32; 2] {
        [self.base[0] + x * self.s, self.base[1] - y * self.s]
    }
    /// The scale's line (px across) and a magnitude's height on it (px down).
    pub fn scale_x(&self) -> f32 {
        (self.base[0] - 9.2 * self.s).max(self.size[0] * 0.06)
    }
    pub fn scale_y(&self, m: f32) -> f32 {
        let t = ((m - M_LOW) / (M_HIGH - M_LOW)).clamp(-0.05, 1.05);
        self.base[1] - t * TOP * self.s
    }
    /// The smoked drum's strip: its top and bottom (px).
    pub fn drum(&self) -> [f32; 2] {
        let top = self.base[1] + 4.2 * self.s;
        [top, (top + 2.6 * self.s).min(self.size[1] * 0.965)]
    }
}

/// A knock's burst, cut red where the storey met the pillar.
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    pub storey: usize,
    pub side: f32,
    pub speed: f32,
    pub age: f32,
}

/// How each storey stands now: its sway (m, drawn), and if it has come down, where it lies.
#[derive(Clone, Copy, Debug, Default)]
struct Pose {
    x: [f32; STOREYS],
    /// down: each storey's slide sideways, drop and turn
    off: [[f32; 3]; STOREYS],
    /// whether a storey is there at all (a rebuild sets them back one by one)
    there: [bool; STOREYS],
    ground: f32,
    pillar: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pose(q: &Quake) -> Pose {
    let mut p = Pose {
        ground: q.ground * SWAY,
        pillar: q.b.q * SWAY,
        there: [true; STOREYS],
        ..Default::default()
    };
    for i in 0..STOREYS {
        p.x[i] = q.b.x[i] * SWAY;
    }
    let fell = match q.phase {
        Phase::Felled { t } => Some(t),
        Phase::Payoff { .. } if q.damage >= 1.0 => Some(10.0),
        Phase::Rebuild { .. } => Some(10.0),
        _ => None,
    };
    if let Some(t) = fell {
        for i in 0..STOREYS {
            // the top lets go first, each storey after the one above it
            let u = ease((t - (STOREYS - 1 - i) as f32 * 0.16) / 0.9);
            let side = q.fell_side * if i % 2 == 0 { 1.0 } else { -0.6 };
            let lie = 0.9 + i as f32 * 1.1;
            p.off[i] = [
                side * u * (2.5 + i as f32 * 1.8),
                -u * (FLOOR[i] - lie * 0.4).max(0.0),
                side * u * (0.5 + 0.25 * i as f32),
            ];
        }
    }
    if let Phase::Rebuild { t } = q.phase {
        for i in 0..STOREYS {
            let set = t > REBUILD_STEP * (i as f32 + 1.0);
            p.there[i] = set;
            if set {
                p.off[i] = [0.0; 3];
            }
        }
    }
    p
}

/// A point of storey `i`'s own drawing (m: x across its centre, y up from the platform) placed as the
/// storey stands now: sheared with the sway from its floor (moved with the storey below) to its roof.
fn place(v: &View, p: &Pose, i: usize, x: f32, y: f32) -> [f32; 2] {
    let below = if i == 0 { 0.0 } else { p.x[i - 1] };
    let f0 = FLOOR[i];
    let f1 = FLOOR[i + 1];
    let u = ((y - f0) / (f1 - f0)).clamp(0.0, 1.0);
    let sway = below + (p.x[i] - below) * u.min(0.62) / 0.62;
    let [dx, dy, turn] = p.off[i];
    // turned about the storey's middle as it comes down
    let (cx, cy) = (0.0, (f0 + f1) * 0.5);
    let (sx, sy) = (x - cx, y - cy);
    let (c, s) = (turn.cos(), turn.sin());
    let (rx, ry) = (sx * c - sy * s + cx, sx * s + sy * c + cy);
    v.px(rx + sway + dx + p.ground, ry + dy)
}

/// The pillar's middle at height `y` (m).
fn pillar_x(p: &Pose, y: f32) -> f32 {
    let h = (y / FLOOR[STOREYS]).clamp(0.0, 1.4);
    p.ground + p.pillar * h.powf(1.6)
}

pub struct Frame<'a> {
    pub v: View,
    pub q: &'a Quake,
    pub bursts: &'a [Burst],
}

/// Cuts the whole frame: red first, then black over it, then the holes.
pub fn cut(k: &mut Knife, f: &Frame) {
    let p = pose(f.q);
    let v = &f.v;
    reds(k, f, &p);
    ground(k, v, &p);
    if f.q.on[0] {
        pillar(k, v, &p);
    }
    for i in 0..STOREYS {
        if p.there[i] {
            storey(k, v, &p, i, f.q);
        }
    }
    spire(k, v, &p, f.q.on[0]);
    banner(k, v, &p, f.q);
    tiles(k, v, f.q);
    scale(k, f);
    drum(k, v, f.q);
    numerals(k, f);
}

/// The red stencil: the storeys' walls (the vermilion of the posts and the plaster between drawn as one),
/// the knocks' bursts.
fn reds(k: &mut Knife, f: &Frame, p: &Pose) {
    let v = &f.v;
    for i in 0..STOREYS {
        if !p.there[i] {
            continue;
        }
        let w = BODY[i] * 0.5;
        let y0 = FLOOR[i] + if i == 0 { 0.0 } else { 0.7 };
        let y1 = FLOOR[i] + (FLOOR[i + 1] - FLOOR[i]) * 0.56;
        let open = GAP + 0.38;
        for side in [-1.0f32, 1.0] {
            let (a, b) = (side * open, side * w);
            let q = [
                place(v, p, i, a, y0),
                place(v, p, i, b, y0),
                place(v, p, i, b, y1),
                place(v, p, i, a, y1),
            ];
            k.fill(&q, RED);
        }
    }
    for b in f.bursts {
        if !p.there[b.storey] || f.q.down() {
            continue;
        }
        let i = b.storey;
        let y = FLOOR[i] + (FLOOR[i + 1] - FLOOR[i]) * 0.32;
        let c = place(v, p, i, -b.side * (GAP + 0.38), y);
        let n = 5 + (b.speed * 4.0).min(5.0) as usize;
        let len = v.s * (0.9 + b.speed.min(2.0) * 1.1) * (1.0 - b.age / BURST * 0.5);
        for r in 0..n {
            let a = r as f32 / n as f32 * std::f32::consts::TAU + b.side;
            let d = [a.cos(), a.sin()];
            k.line(
                [c[0] + d[0] * len * 0.3, c[1] + d[1] * len * 0.3],
                [c[0] + d[0] * len, c[1] + d[1] * len],
                v.s * 0.13,
                RED,
            );
        }
    }
}

/// The ground and the stone platform, moved by the quake; the earth under it hatched.
fn ground(k: &mut Knife, v: &View, p: &Pose) {
    let g = p.ground;
    let tiers = [(-1.7, -0.85, 10.6), (-0.85, 0.0, 8.6)];
    for (y0, y1, w) in tiers {
        let q = [
            v.px(g - w, y0),
            v.px(g + w, y0),
            v.px(g + w * 0.98, y1),
            v.px(g - w * 0.98, y1),
        ];
        k.fill(&q, BLACK);
    }
    // the platform's stone courses, cut clear
    for (y, w) in [(-1.28, 10.2), (-0.42, 8.3)] {
        k.line(v.px(g - w, y), v.px(g + w, y), v.s * 0.06, CLEAR);
    }
    let y = v.base[1] + 1.7 * v.s;
    k.line([0.0, y], [v.size[0], y], v.s * 0.16, BLACK);
    // the earth: short strokes of the knife in rows, moving with the ground
    let rows = 3;
    for r in 0..rows {
        let yy = y + (r as f32 + 0.8) * v.s * 0.75;
        let mut x = -v.s + (g * v.s).rem_euclid(v.s * 1.6) - (r as f32 * 0.5 * v.s);
        while x < v.size[0] + v.s {
            k.line([x, yy], [x + v.s * 0.6, yy + v.s * 0.18], v.s * 0.07, BLACK);
            x += v.s * 1.6;
        }
    }
}

/// The central pillar, free of the storeys: one hinoki trunk on its foundation stone up to the spire.
fn pillar(k: &mut Knife, v: &View, p: &Pose) {
    let n = 8;
    let top = FLOOR[STOREYS] + 0.6;
    let r = 0.34 * v.s;
    for s in 0..n {
        let y0 = -0.4 + (top + 0.4) * s as f32 / n as f32;
        let y1 = -0.4 + (top + 0.4) * (s + 1) as f32 / n as f32;
        k.line(
            v.px(pillar_x(p, y0), y0),
            v.px(pillar_x(p, y1), y1),
            r,
            BLACK,
        );
    }
    // its foundation stone, cut clear in the platform
    k.line(
        v.px(p.ground - 0.9, -0.25),
        v.px(p.ground + 0.9, -0.25),
        v.s * 0.22,
        CLEAR,
    );
}

/// One storey: its frame of beams and posts round the red walls, a railing, the bracket sets, the roof
/// with its wide eaves, and a bronze bell hung at each eave's tip.
fn storey(k: &mut Knife, v: &View, p: &Pose, i: usize, q: &Quake) {
    let damage = q.damage;
    let w = BODY[i] * 0.5;
    let f0 = FLOOR[i];
    let f1 = FLOOR[i + 1];
    let y0 = f0 + if i == 0 { 0.0 } else { 0.7 };
    let y1 = f0 + (f1 - f0) * 0.56;
    let line = v.s * 0.17;
    let open = GAP + 0.38;
    let pl = |x: f32, y: f32| place(v, p, i, x, y);
    // the frame: sill and lintel, the corner posts and the posts at the open middle bay
    for side in [-1.0f32, 1.0] {
        k.line(pl(side * w, y0), pl(side * w, y1), line, BLACK);
        k.line(pl(side * open, y0), pl(side * open, y1), line * 0.8, BLACK);
        k.line(pl(side * open, y0), pl(side * w, y0), line, BLACK);
        k.line(pl(side * open, y1), pl(side * w, y1), line * 1.2, BLACK);
        let mid = (open + w) * 0.5;
        k.line(pl(side * mid, y0), pl(side * mid, y1), line * 0.55, BLACK);
    }
    if i > 0 {
        // the railing round the balcony
        let rw = w + 0.7;
        k.line(pl(-rw, f0 + 0.55), pl(rw, f0 + 0.55), line * 0.7, BLACK);
        for s in 0..7 {
            let x = -rw + rw * 2.0 * s as f32 / 6.0;
            k.line(pl(x, f0 + 0.05), pl(x, f0 + 0.55), line * 0.45, BLACK);
        }
    }
    // the bracket sets under the eaves, stepping out: the joints. Strained near what they hold they go
    // red from the eaves' ends inwards, and at the edge of breaking they flash (three times a second)
    let hot = ((q.danger() - WARN) / (1.0 - WARN)).clamp(0.0, 1.0);
    let reds = (hot * 4.0).ceil() as usize;
    let flash = hot >= 0.9 && (q.t * 6.0) as i64 % 2 == 0;
    for s in 0..7usize {
        let x = (-w - 0.6) + (w + 0.6) * 2.0 * s as f32 / 6.0;
        let out = 3 - s.abs_diff(3);
        if out < reds && !flash {
            k.disc(pl(x, y1 - 0.1), v.s * 0.62, RED);
        } else {
            k.disc(pl(x, y1 - 0.1), v.s * 0.36, BLACK);
        }
    }
    roof(k, v, p, i);
    if i == 0 {
        mokoshi(k, v, p);
    }
    // cracks once the joints begin to break
    if damage > 0.2 + 0.15 * i as f32 && damage < 1.0 {
        let a = pl(-w * 0.8, y0 + 0.4);
        let b = pl(-w * 0.5, (y0 + y1) * 0.5);
        let c = pl(-w * 0.75, y1 - 0.3);
        k.line(a, b, line * 0.5, BLACK);
        k.line(b, c, line * 0.5, BLACK);
    }
}

fn roof(k: &mut Knife, v: &View, p: &Pose, i: usize) {
    let f1 = FLOOR[i + 1];
    let y1 = FLOOR[i] + (f1 - FLOOR[i]) * 0.56;
    let r = ROOF[i] * 0.5;
    let up = if i + 1 < STOREYS {
        BODY[i + 1] * 0.5
    } else {
        1.1
    };
    let top = if i + 1 < STOREYS { f1 } else { f1 + 0.4 };
    let eave = y1 + 0.25;
    let curve = |t: f32| eave + 0.85 + (top - eave - 0.85) * (t * t * 0.55 + t * 0.45);
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(26);
    // the underside from the wall out to the left tip, drooping, the tip turned up, the long slope in to
    // the next storey, and back out to the right
    pts.push(place(v, p, i, -BODY[i] * 0.5 - 0.1, y1 - 0.15));
    pts.push(place(v, p, i, -r * 0.75, eave - 0.2));
    pts.push(place(v, p, i, -r, eave - 0.05));
    pts.push(place(v, p, i, -r - 0.3, eave + 1.0));
    for s in 0..=8 {
        let t = s as f32 / 8.0;
        // the roof's surface sags between its edge and its ridge: the curve of a tiled roof
        pts.push(place(v, p, i, -r + (r - up) * t, curve(t)));
    }
    for s in (0..=8).rev() {
        let t = s as f32 / 8.0;
        pts.push(place(v, p, i, r - (r - up) * t, curve(t)));
    }
    pts.push(place(v, p, i, r + 0.3, eave + 1.0));
    pts.push(place(v, p, i, r, eave - 0.05));
    pts.push(place(v, p, i, r * 0.75, eave - 0.2));
    pts.push(place(v, p, i, BODY[i] * 0.5 + 0.1, y1 - 0.15));
    k.fill(&pts, BLACK);
    // the tiles' rows, cut fine through the roof
    for s in 0..3 {
        let t = s as f32 / 3.0 + 0.08;
        let y = curve(t) - 0.35;
        let x = r - (r - up) * t - 0.5;
        k.line(
            place(v, p, i, -x, y),
            place(v, p, i, x, y),
            v.s * 0.05,
            CLEAR,
        );
    }
    // the bells at the eaves' tips, swinging with the storey
    let swing = (-p.x[i] * 0.6).clamp(-0.9, 0.9);
    for side in [-1.0f32, 1.0] {
        let tip = place(v, p, i, side * (r + 0.1), eave + 0.2);
        let len = v.s * 0.75;
        let end = [tip[0] + swing.sin() * len, tip[1] + swing.cos() * len];
        k.line(tip, end, v.s * 0.05, BLACK);
        k.disc(end, v.s * 0.26, BLACK);
    }
}

/// The skirt roof (mokoshi) round the lowest storey, Hōryū-ji's own: a pent roof on posts of its own,
/// lower and wider than the storey's walls.
fn mokoshi(k: &mut Knife, v: &View, p: &Pose) {
    let y = 3.1;
    let r = 6.4;
    let wall = BODY[0] * 0.5;
    let pts = [
        place(v, p, 0, -r, y - 0.25),
        place(v, p, 0, -r - 0.15, y + 0.3),
        place(v, p, 0, -wall, y + 1.15),
        place(v, p, 0, wall, y + 1.15),
        place(v, p, 0, r + 0.15, y + 0.3),
        place(v, p, 0, r, y - 0.25),
    ];
    k.fill(&pts, BLACK);
    // its own posts, outside the walls
    for side in [-1.0f32, 1.0] {
        for x in [r - 0.6, wall + 0.9] {
            k.line(
                place(v, p, 0, side * x, 0.0),
                place(v, p, 0, side * x, y - 0.2),
                v.s * 0.12,
                BLACK,
            );
        }
    }
}

/// The spire, carried by the pillar's top: its base, the nine rings, the flame and the jewel, and the
/// four sickles on the top roof.
fn spire(k: &mut Knife, v: &View, p: &Pose, has_pillar: bool) {
    let base = FLOOR[STOREYS] + 0.4;
    let x = |y: f32| {
        if has_pillar {
            pillar_x(p, y)
        } else {
            p.ground + p.x[STOREYS - 1] + p.off[STOREYS - 1][0]
        }
    };
    let drop = if has_pillar {
        0.0
    } else {
        p.off[STOREYS - 1][1]
    };
    if !p.there[STOREYS - 1] && !has_pillar {
        return;
    }
    let pt = |xx: f32, y: f32| v.px(x(y) + xx, y + drop);
    k.fill(
        &[
            pt(-1.3, base),
            pt(1.3, base),
            pt(1.0, base + 0.9),
            pt(-1.0, base + 0.9),
        ],
        BLACK,
    );
    k.line(pt(0.0, base), pt(0.0, TOP - 0.6), v.s * 0.16, BLACK);
    for r in 0..9 {
        let y = base + 1.6 + r as f32 * 0.62;
        let w = 1.05 - r as f32 * 0.04;
        k.line(pt(-w, y), pt(w, y), v.s * 0.13, BLACK);
    }
    let fy = base + 1.6 + 9.0 * 0.62 + 0.3;
    for side in [-1.0f32, 1.0] {
        k.line(
            pt(side * 0.2, fy),
            pt(side * 0.9, fy + 0.9),
            v.s * 0.12,
            BLACK,
        );
        k.line(
            pt(side * 0.9, fy + 0.9),
            pt(side * 0.4, fy + 1.6),
            v.s * 0.1,
            BLACK,
        );
    }
    k.disc(pt(0.0, TOP - 0.35), v.s * 0.36, BLACK);
    // the sickles, set on the top roof against lightning, so it is told
    for side in [-1.0f32, 1.0] {
        let a = pt(side * 0.5, base + 0.95);
        let b = pt(side * 1.5, base + 1.5);
        let c = pt(side * 1.75, base + 1.15);
        k.line(a, b, v.s * 0.07, BLACK);
        k.line(b, c, v.s * 0.07, BLACK);
    }
}

fn tiles(k: &mut Knife, v: &View, q: &Quake) {
    for t in &q.tiles {
        let c = v.px(t.p[0], t.p[1] + 0.15);
        let a = if t.down { 0.2 } else { t.spin * q.t as f32 };
        let d = [a.cos() * v.s * 0.32, a.sin() * v.s * 0.32];
        k.line(
            [c[0] - d[0], c[1] - d[1]],
            [c[0] + d[0], c[1] + d[1]],
            v.s * 0.14,
            BLACK,
        );
    }
}

/// The scale of magnitudes: whole steps numbered, Japan's quakes notched in red with their years, the
/// players' marks, and the needle of the quake going on now.
fn scale(k: &mut Knife, f: &Frame) {
    let v = &f.v;
    let x = v.scale_x();
    let line = v.s * 0.12;
    k.line([x, v.scale_y(M_LOW)], [x, v.scale_y(M_HIGH)], line, BLACK);
    let dh = v.s * 1.25;
    for m in 5..=9 {
        let y = v.scale_y(m as f32);
        k.line([x - v.s * 0.9, y], [x, y], line, BLACK);
        let t = format!("{m}");
        let w = number_width(dh, &t);
        number(k, [x - v.s * 1.3 - w, y - dh * 0.5], dh, &t, BLACK);
    }
    // the players' marks are placed first, so the years can stand clear of them
    let mut placed: [[f32; 2]; 4] = [[f32::MAX; 2]; 4];
    for (n, mark) in f.q.marks.iter().enumerate().take(4) {
        let y = v.scale_y(mark.m);
        // marks that would cover one another stand side by side, out from the line, then below
        let (mut cx, mut cy) = (x - v.s * 0.1, y);
        let left = v.s * 1.6;
        while placed
            .iter()
            .any(|p| (p[0] - cx).abs() < v.s * 2.4 && (p[1] - cy).abs() < v.s * 2.4)
        {
            cx -= v.s * 2.8;
            if cx < left {
                cx = x - v.s * 0.1;
                cy += v.s * 2.5;
            }
        }
        placed[n] = [cx, cy];
    }
    years(k, f, &placed);
    for (n, mark) in f.q.marks.iter().enumerate().take(4) {
        let y = v.scale_y(mark.m);
        let c = placed[n];
        if (c[1] - y).abs() > 1.0 {
            k.line([c[0], y], c, v.s * 0.08, BLACK);
        }
        if f.q.best().is_some_and(|b| f.q.marks[b] == *mark) {
            k.disc(c, v.s * 1.5, RED);
        }
        mon(k, c, v.s * 0.95, mark.who, BLACK);
        if mark.felled {
            k.line(
                [c[0] - v.s * 1.2, c[1] + v.s * 1.0],
                [c[0] + v.s * 1.2, c[1] - v.s * 1.0],
                v.s * 0.2,
                BLACK,
            );
        }
    }
    let a = v.s * 0.75;
    let tip = |y: f32| {
        [
            [x + line, y],
            [x + line + a * 1.05, y - a * 0.7],
            [x + line + a * 1.05, y + a * 0.7],
        ]
    };
    match f.q.phase {
        Phase::Playing { .. } | Phase::Felled { .. } | Phase::Payoff { .. } => {
            k.fill(&tip(v.scale_y(f.q.m.max(M_LOW))), RED);
        }
        // Japan's quake playing now: a still, hollow pointer at its notch, so it never reads as a live score
        Phase::History { quake, .. } => {
            let (_, hm) = HISTORY[quake % HISTORY.len()];
            let p = tip(v.scale_y(hm));
            for i in 0..3 {
                k.line(p[i], p[(i + 1) % 3], v.s * 0.06, BLACK);
            }
        }
        _ => {}
    }
}

/// Japan's quakes notched in red on the scale with their years; a year that would touch the one below goes
/// a little up, and one a player's mark would cover stands out past the mark.
fn years(k: &mut Knife, f: &Frame, marks: &[[f32; 2]]) {
    let v = &f.v;
    let x = v.scale_x();
    let line = v.s * 0.12;
    let yh = v.s * 0.62;
    let mut last = f32::MAX;
    let mut sorted = HISTORY;
    sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
    // the one of Japan's quakes playing now is told on the scale itself (the pointer at it), its year
    // underlined in red, so it reads as history, not as anyone's score
    let now = f.q.history().map(|(year, _)| year);
    for &(year, m) in &sorted {
        let y = v.scale_y(m);
        let ty = (y - yh * 0.5).min(last - yh * 1.8);
        last = ty;
        let t = format!("{year}");
        let w = number_width(yh, &t);
        let mut tx = x + v.s * 1.05;
        for c in marks.iter().filter(|c| c[0] < f32::MAX) {
            let r = v.s * 1.55;
            if (ty + yh * 0.5 - c[1]).abs() < r + yh * 0.5 && tx < c[0] + r {
                tx = tx.max(c[0] + r + v.s * 0.15);
            }
        }
        k.line([x, y], [x + v.s * 0.8, y], line * 0.8, RED);
        if tx > x + v.s * 1.1 {
            k.line(
                [x + v.s * 0.8, y],
                [tx - v.s * 0.1, ty + yh * 0.5],
                line * 0.5,
                RED,
            );
        }
        number(k, [tx, ty], yh, &t, BLACK);
        if now == Some(year) {
            k.line(
                [tx - v.s * 0.05, ty + yh * 1.13],
                [tx + v.s * 0.05 + w, ty + yh * 1.13],
                line * 0.7,
                RED,
            );
        }
    }
}

/// The smoked drum: soot on paper, the pen's line scratched through it.
fn drum(k: &mut Knife, v: &View, q: &Quake) {
    let [y0, y1] = v.drum();
    let (x0, x1) = (v.size[0] * 0.05, v.size[0] * 0.95);
    k.fill(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], BLACK);
    let mid = (y0 + y1) * 0.5;
    let amp = (y1 - y0) * 0.45;
    let dx = (x1 - x0 - v.s) / DRUM as f32;
    // the drum's trace is the joints' strain: the red lines across it are what they hold
    let at = |i: usize| {
        let a = (q.drum[i] / 1.15).clamp(-1.0, 1.0);
        [x0 + v.s * 0.5 + i as f32 * dx, mid - a * amp]
    };
    for side in [-1.0f32, 1.0] {
        let y = mid - side * amp / 1.15;
        let mut x = x0 + v.s * 0.3;
        while x < x1 - v.s * 0.6 {
            k.line([x, y], [x + v.s * 0.55, y], v.s * 0.09, RED);
            x += v.s * 0.95;
        }
    }
    for i in 1..DRUM {
        k.line(at(i - 1), at(i), v.s * 0.07, CLEAR);
    }
    k.disc(at(DRUM - 1), v.s * 0.2, RED);
}

/// The magnitude in big numerals: the quake going on, live, at the top, and the payoff in the middle of
/// the frame, then flying down to its mark.
fn numerals(k: &mut Knife, f: &Frame) {
    let v = &f.v;
    let q = f.q;
    match q.phase {
        Phase::Playing { .. } => {
            let h = v.s * 3.2;
            let t = format!("{:.1}", q.m);
            let w = number_width(h, &t);
            let sky = (v.base[1] - TOP * v.s) * 0.5;
            let c = [v.size[0] * 0.5 + v.s * 1.4, sky.max(h * 0.6)];
            mon(
                k,
                [c[0] - w * 0.5 - h * 0.45, c[1]],
                h * 0.2,
                q.who(),
                BLACK,
            );
            number(k, [c[0] - w * 0.5, c[1] - h * 0.5], h, &t, RED);
        }
        Phase::Payoff { t } => payoff(k, f, t),
        _ => {}
    }
}

fn payoff(k: &mut Knife, f: &Frame, t: f32) {
    let v = &f.v;
    let q = f.q;
    // the live numerals grow big in the sky over the spire, hold, then shrink down onto the scale
    let fly = ease((t - 1.9) / 0.8);
    let grow = ease(t / 0.35);
    let h = v.s * (3.2 + 3.4 * grow) * (1.0 - fly * 0.82);
    let text = format!("{:.1}", q.m);
    let w = number_width(h, &text);
    let sky = (v.base[1] - TOP * v.s) * 0.5;
    let home = [v.size[0] * 0.5 + v.s * 1.4, sky.max(h * 0.6)];
    let mark = [v.scale_x() + v.s * 3.0, v.scale_y(q.m)];
    let c = [
        home[0] + (mark[0] - home[0]) * fly,
        home[1] + (mark[1] - home[1]) * fly,
    ];
    let felled = q.damage >= 1.0;
    let best = !felled && q.marks.iter().filter(|m| !m.felled).all(|m| m.m <= q.m);
    let mc = [c[0] - w * 0.5 - h * 0.45, c[1]];
    if best {
        k.disc(mc, h * 0.34, RED);
    }
    mon(k, mc, h * 0.2, q.who_was(), BLACK);
    if felled {
        k.line(
            [mc[0] - h * 0.26, mc[1] + h * 0.22],
            [mc[0] + h * 0.26, mc[1] - h * 0.22],
            h * 0.035,
            BLACK,
        );
    }
    let ink = if felled { BLACK } else { RED };
    number(k, [c[0] - w * 0.5, c[1] - h * 0.5], h, &text, ink);
}

/// The best standing quake's banner (a nobori, as temples fly them): a red cloth on its pole beside the
/// pagoda, the player's mon on it, swinging with the ground.
fn banner(k: &mut Knife, v: &View, p: &Pose, q: &Quake) {
    let Some(b) = q.best() else {
        return;
    };
    let who = q.marks[b].who;
    let x = 9.9;
    // the banner sways with the ground but eases to a stop before the frame's right edge
    let room = ((v.size[0] - v.base[0]) / v.s - x - 0.8).max(0.1);
    let g = if p.ground > 0.0 {
        room * (p.ground / room).tanh()
    } else {
        p.ground
    };
    let top = 9.6;
    k.line(v.px(g + x, -0.9), v.px(g + x, top), v.s * 0.14, BLACK);
    k.line(
        v.px(g + x, top - 0.3),
        v.px(g + x - 1.9, top - 0.3),
        v.s * 0.1,
        BLACK,
    );
    // the cloth hangs from its crossbar and stirs with the ground's sway
    let lean = (-p.ground * 0.4).clamp(-0.6, 0.6);
    let cloth = [
        v.px(g + x - 0.15, top - 0.3),
        v.px(g + x - 1.9, top - 0.3),
        v.px(g + x - 1.9 + lean, 2.6),
        v.px(g + x - 0.15 + lean * 0.6, 2.6),
    ];
    k.fill(&cloth, RED);
    let c = v.px(g + x - 1.02 + lean * 0.4, top - 2.1);
    mon(k, c, v.s * 0.6, who, BLACK);
    // the winning quake's magnitude written down the cloth, as a nobori is written: one figure under another
    let m = (q.marks[b].m * 10.0).round() as i32;
    let h = v.s * 1.15;
    let cx = g + x - 1.02 + lean * 0.5;
    for (d, bottom) in [(m / 10, top - 4.5), (m % 10, top - 6.5)] {
        let c = v.px(cx, bottom);
        let t = format!("{}", d.clamp(0, 9));
        let w = number_width(h, &t);
        number(k, [c[0] - w * 0.5, c[1] - h], h, &t, BLACK);
    }
    k.disc(v.px(cx, top - 4.95), v.s * 0.14, BLACK);
}
