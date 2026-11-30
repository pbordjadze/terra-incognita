//! Drawing the moss and its water, in Lye's manner: a leaf a ringed outline (two lines round its margin), its
//! costa a double line running out into the hair point, and its cells a field of small rings, each dotted
//! with the chloroplasts it still holds, so a cell sucked empty is a ring with nothing in it. The water's
//! edge is drawn as Lye drew the edges of his forms: three lines, one inside the other. A drop lands as
//! rings spreading.

use crate::ink::{runs, Pen};
use crate::moss::{kind, Kind, Moss, BASE_U, CELL_UM, COSTA_S};
use crate::water::{Water, CELL, LENS_S};
use crate::world::{dist, mix, smooth};

/// What a creature's body covers, so the moss's marks under it are left out (an animator doesn't draw
/// through a body): centres and radii (µm).
pub type Cover<'a> = &'a [([f32; 2], f32)];

fn covered(cover: Cover, p: [f32; 2]) -> bool {
    cover.iter().any(|(c, r)| dist(*c, p) < *r)
}

pub fn moss(pen: &mut Pen, moss: &Moss, cover: Cover) {
    for k in 0..moss.leaves.len() {
        leaf(pen, moss, k, cover);
    }
}

fn leaf(pen: &mut Pen, moss: &Moss, k: usize, cover: Cover) {
    let leaf = &moss.leaves[k];
    let seed = 1000 + k as u32 * 7919;
    let shows = |p: [f32; 2]| moss.shows(k, p) && !covered(cover, p);
    let n = 48;
    // the blade lies over the water's marks: paper along it first
    for i in 0..n {
        let (u0, u1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let w = leaf.half_at(0.5 * (u0 + u1)) * 0.97;
        if w > 1.0 {
            pen.blank(leaf.centre(u0), leaf.centre(u1), w);
        }
    }
    let mut edge = [[0.0f32; 2]; 2 * 48 + 1];
    // the margin: up one side, round the tip, down the other; and a second line just inside it
    for (ring, inset) in [(0u32, 1.0f32), (1, 0.9)] {
        for i in 0..=n {
            let u = i as f32 / n as f32;
            edge[i] = leaf.point(u, inset);
            edge[2 * n - i] = leaf.point(u, -inset);
        }
        runs(
            pen,
            &edge,
            if ring == 0 { 1.8 } else { 0.8 },
            mix(seed, ring),
            shows,
        );
    }
    // the costa, a double line, running out past the tip as a hair point
    let mut c = [[0.0f32; 2]; 41];
    for s in [-1.0f32, 1.0] {
        for (i, q) in c.iter_mut().enumerate() {
            let u = 0.97 * i as f32 / 40.0;
            *q = leaf.point(u, s * COSTA_S * 0.8);
        }
        runs(pen, &c, 0.75, mix(seed, 10 + (s > 0.0) as u32), shows);
    }
    let (t, _) = leaf.frame(1.0);
    let tip = leaf.centre(0.985);
    let mut hair = [[0.0f32; 2]; 9];
    for (i, q) in hair.iter_mut().enumerate() {
        let a = i as f32 / 8.0 * leaf.len * 0.16;
        let sway = (i as f32 * 0.9).sin() * 4.0;
        *q = [
            tip[0] + t[0] * a - t[1] * sway,
            tip[1] + t[1] * a + t[0] * sway,
        ];
    }
    runs(pen, &hair, 0.6, mix(seed, 20), shows);
    cells(pen, moss, k, cover);
}

fn cells(pen: &mut Pen, moss: &Moss, k: usize, cover: Cover) {
    let leaf = &moss.leaves[k];
    let seed = 50_000 + k as u32 * 104_729;
    for row in &leaf.rows {
        let half = leaf.half_at(row.u);
        let cw = 2.0 * half / row.cols as f32;
        let cl = row.du * leaf.len;
        for j in 0..row.cols as usize {
            let s = -1.0 + (j as f32 + 0.5) * 2.0 / row.cols as f32;
            let p = leaf.point(row.u, s);
            if !pen.seen(p, cl) || !moss.shows(k, p) || covered(cover, p) {
                continue;
            }
            let i = row.start as usize + j;
            let mark = mix(seed, i as u32);
            match kind(row.u, s) {
                Kind::Costa => {
                    // the costa's long narrow cells: a stroke each
                    if j % 2 == 0 && row.u > 0.02 {
                        let q = leaf.point(row.u + row.du * 0.7, s);
                        pen.line(&[p, q], 0.45, mark);
                    }
                }
                Kind::Hyaline => {
                    let (t, _) = leaf.frame(row.u);
                    let ang = t[1].atan2(t[0]);
                    pen.loop_(p, cl * 0.42, cw.min(cl) * 0.4, ang, 0.4, mark);
                }
                Kind::Green => {
                    let (t, _) = leaf.frame(row.u);
                    let cell = (p, cw.min(cl) * 0.5, t[1].atan2(t[0]));
                    green(pen, cell, leaf.open_at(row.u), leaf.cells[i], mark)
                }
            }
        }
    }
    let _ = (BASE_U, CELL_UM);
}

/// A green cell: its wall a small ring, and inside it a dot for each chloroplast it still holds. As the
/// leaf dries (`open` falls) the ring pinches to a slit across the leaf, the cell shrivelled.
fn green(pen: &mut Pen, (p, r, along): ([f32; 2], f32, f32), open: f32, full: f32, mark: u32) {
    // cells are not stamped: each its own size (fixed from drawing to drawing, as the cell is)
    let r = r * (0.72 + 0.3 * crate::world::h(mark ^ 0x9E11));
    if crate::world::h(mark ^ 0x3A11) > 0.62 {
        // no wall drawn: only its chloroplasts, a dotted fill
    } else if open > 0.92 {
        pen.ring(p, r * 0.82, 0.45, mark);
    } else {
        let thin = 0.25 + 0.75 * open;
        pen.loop_(p, r * 0.82 * thin, r * 0.82, along, 0.45, mark);
    }
    let r = r * (0.4 + 0.6 * open);
    let dots = (full * 3.0).ceil() as u32;
    for d in 0..dots.min(3) {
        let a = pen.r(mark, 60 + d) * std::f32::consts::TAU;
        let o = r * 0.38 * pen.r(mark, 70 + d);
        let size = 0.75 + 0.55 * (full * 3.0 - d as f32).clamp(0.0, 1.0);
        pen.dot(
            [p[0] + a.cos() * o, p[1] + a.sin() * o],
            size,
            mix(mark, 80 + d),
        );
    }
}

/// The water's edge: three lines, the film's edge itself bolder, one just inside, one just outside; and
/// the film itself between the leaves stippled, a dot at a time as Lye filled his forms, thick at its edge.
pub fn water(
    pen: &mut Pen,
    water: &Water,
    moss: &Moss,
    cover: Cover,
    segs: &mut Vec<([f32; 2], u32, [f32; 2], u32)>,
) {
    stipple(pen, water, moss, cover);
    for (level, w, ring) in [(0.5f32, 1.15f32, 0u32), (0.24, 0.6, 2)] {
        segs.clear();
        water.contour(level, segs);
        for &(a, ia, b, ib) in segs.iter() {
            if !pen.seen(a, 40.0) {
                continue;
            }
            // each end wobbles by its own grid edge, so neighbours still meet
            let j = |p: [f32; 2], id: u32| {
                let m = mix(id, ring);
                [
                    p[0] + (pen.r(m, 1) - 0.5) * 9.0,
                    p[1] + (pen.r(m, 2) - 0.5) * 9.0,
                ]
            };
            let (pa, pb) = (j(a, ia), j(b, ib));
            pen.plain(pa, pb, w);
        }
    }
    lenses(pen, water);
}

/// The film between the leaves: a dot in some of the squares of a grid, each wandering inside its square
/// from drawing to drawing, more of them where the film is deep.
fn stipple(pen: &mut Pen, water: &Water, moss: &Moss, cover: Cover) {
    const STEP: f32 = 38.0;
    let (nx, ny) = (
        (water.gw as f32 * CELL / STEP).ceil() as u32,
        (water.gh as f32 * CELL / STEP).ceil() as u32,
    );
    for j in 0..ny {
        for i in 0..nx {
            let mark = mix(0x5717, j * 4099 + i);
            let p = [
                (i as f32 + pen.r(mark, 1)) * STEP,
                (j as f32 + pen.r(mark, 2)) * STEP,
            ];
            // thick along the film's edge (its meniscus), thin over the open film
            let w = water.at(p);
            let deep = 0.85 * smooth(0.3, 0.5, w) * (1.0 - smooth(0.55, 0.8, w))
                + 0.1 * smooth(0.5, 0.9, w);
            if pen.r(mark, 3) > deep || moss.top(p).is_some() || covered(cover, p) {
                continue;
            }
            pen.dot(p, 0.55 + 0.35 * pen.r(mark, 4), mix(mark, 5));
        }
    }
}

/// Each drop: its rings spreading, fewer as it settles into the film; on landing, a spray of dots.
fn lenses(pen: &mut Pen, water: &Water) {
    for (n, l) in water.lenses.iter().enumerate() {
        let r = l.radius();
        let fade = 1.0 - l.age / LENS_S;
        let rings = (1.0 + 2.0 * fade).round() as u32;
        let seed = mix(0xD80B, (l.at[0] * 7.0 + l.at[1] * 13.0) as u32 ^ n as u32);
        for i in 0..rings {
            let k = 1.0 - 0.17 * i as f32;
            pen.loop_(
                l.at,
                r * k,
                r * k * 0.97,
                0.0,
                if i == 0 { 1.3 } else { 0.7 },
                mix(seed, i),
            );
        }
        if l.age < 0.25 {
            for i in 0..14u32 {
                let a = i as f32 / 14.0 * std::f32::consts::TAU + pen.r(seed, 200 + i) * 0.4;
                let o = r * (1.05 + 0.5 * pen.r(seed, 220 + i)) + l.age * 300.0;
                pen.dot(
                    [l.at[0] + a.cos() * o, l.at[1] + a.sin() * o],
                    1.1,
                    mix(seed, 240 + i),
                );
            }
        }
    }
}
