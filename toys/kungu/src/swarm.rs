//! The flies inked as an inker draws smoke: the columns' thickness read from where the puffs are on this
//! drawing, then laid down as pen work: streaks of hatching that run the way the flies are going (up the
//! column, bent by the wind, curling at the head), a second streak and a cross-hatch where it is thick, a
//! broken outline round its edge, and specks for the flies near enough to be seen one by one. Every
//! drawing does this afresh from the flies' places, so the smoke boils as McCay's backgrounds did.

use crate::ink::{Pen, Sheet};
use crate::lake::Fly;

/// The tone grid's cell (points).
const CELL: f64 = 6.5;

/// The tone of each cell and the way its flies go, kept between drawings so nothing allocates per frame.
#[derive(Default)]
pub struct Tone {
    w: usize,
    h: usize,
    cell: f64,
    tone: Vec<f32>,
    flow: Vec<[f32; 2]>,
    tmp: Vec<f32>,
}

impl Tone {
    fn fit(&mut self, sheet: &Sheet) {
        self.cell = CELL * sheet.ppp;
        let w = (sheet.size[0] / self.cell).ceil() as usize + 1;
        let h = (sheet.size[1] / self.cell).ceil() as usize + 1;
        if w != self.w || h != self.h {
            self.w = w;
            self.h = h;
            self.tone = vec![0.0; w * h];
            self.flow = vec![[0.0; 2]; w * h];
            self.tmp = vec![0.0; w * h];
        }
        self.tone.fill(0.0);
        self.flow.fill([0.0; 2]);
    }

    /// Reads the flies into the grid: each puff lays its share of darkness (thinner the nearer it is, as
    /// it spreads over more of the sheet) and its heading.
    fn read(&mut self, sheet: &Sheet, flies: &[Fly]) {
        self.fit(sheet);
        for f in flies.iter().filter(|f| f.alive) {
            let q = sheet.px(f.p);
            let gx = q[0] / self.cell;
            let gy = q[1] / self.cell;
            if gx < 0.0 || gy < 0.0 || gx >= (self.w - 1) as f64 || gy >= (self.h - 1) as f64 {
                continue;
            }
            // a puff fades in as it leaves the water and out at the end of its life
            let life = f.life.max(0.1);
            let fade = (f.age / 1.2).min(1.0) * ((life - f.age) / 2.5).clamp(0.0, 1.0);
            let wgt = (0.5 * (50.0 / f.p[2].max(5.0)).powf(0.9)) as f32 * fade;
            let (i, j) = (gx as usize, gy as usize);
            let (u, v) = ((gx - i as f64) as f32, (gy - j as f64) as f32);
            let dir = [f.v[0] as f32, -2.5];
            for (di, dj, k) in [
                (0, 0, (1.0 - u) * (1.0 - v)),
                (1, 0, u * (1.0 - v)),
                (0, 1, (1.0 - u) * v),
                (1, 1, u * v),
            ] {
                let c = (j + dj) * self.w + i + di;
                self.tone[c] += wgt * k;
                self.flow[c][0] += dir[0] * wgt * k;
                self.flow[c][1] += dir[1] * wgt * k;
            }
        }
        self.soften();
    }

    /// One pass of a small blur, then the darkness as ink's coverage (0..1).
    fn soften(&mut self) {
        let (w, h) = (self.w, self.h);
        for j in 0..h {
            for i in 0..w {
                let mut s = self.tone[j * w + i] * 4.0;
                let mut n = 4.0;
                for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let (x, y) = (i as i64 + di, j as i64 + dj);
                    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                        s += self.tone[y as usize * w + x as usize];
                        n += 1.0;
                    }
                }
                self.tmp[j * w + i] = 1.0 - (-s / n * 1.6).exp();
            }
        }
        std::mem::swap(&mut self.tone, &mut self.tmp);
    }

    fn at(&self, i: usize, j: usize) -> f32 {
        self.tone[j * self.w + i]
    }
}

/// Inks the flies on the sheet.
pub fn draw(pen: &mut Pen, tone: &mut Tone, flies: &[Fly]) {
    let sheet = pen.sheet;
    tone.read(&sheet, flies);
    streaks(pen, tone);
    outline(pen, tone);
    specks(pen, &sheet, flies);
}

/// The hatching: a streak along the flies' way in every cell with any thickness, more where thicker.
fn streaks(pen: &mut Pen, tone: &Tone) {
    let cell = tone.cell;
    for j in 0..tone.h - 1 {
        for i in 0..tone.w - 1 {
            let t = tone.at(i, j) as f64;
            if t < 0.1 {
                continue;
            }
            let fl = tone.flow[j * tone.w + i];
            let l = ((fl[0] * fl[0] + fl[1] * fl[1]) as f64).sqrt().max(1e-6);
            let d = [fl[0] as f64 / l, fl[1] as f64 / l];
            let n = [-d[1], d[0]];
            let c = [
                (i as f64 + 0.5 + pen.rng.signed() * 0.35) * cell,
                (j as f64 + 0.5 + pen.rng.signed() * 0.35) * cell,
            ];
            let len = cell * (0.75 + 0.5 * t);
            let strokes = if t > 0.62 {
                3
            } else if t > 0.32 {
                2
            } else {
                1
            };
            for k in 0..strokes {
                let o = (k as f64 - (strokes - 1) as f64 * 0.5) * cell * 0.34;
                let m = [c[0] + n[0] * o, c[1] + n[1] * o];
                let a = [m[0] - d[0] * len * 0.5, m[1] - d[1] * len * 0.5];
                let b = [m[0] + d[0] * len * 0.5, m[1] + d[1] * len * 0.5];
                pen.stroke_px(a, b, 0.55 + 0.5 * t);
            }
            if t > 0.8 {
                // cross-hatched where the column is thickest
                let x = [d[0] * 0.5 + n[0] * 0.87, d[1] * 0.5 + n[1] * 0.87];
                let h = cell * 0.5;
                pen.stroke_px(
                    [c[0] - x[0] * h, c[1] - x[1] * h],
                    [c[0] + x[0] * h, c[1] + x[1] * h],
                    0.6,
                );
            }
        }
    }
}

/// The column's edge, where it thins to nothing: marching squares on the tone at a low level, the pen
/// lifting now and then so it reads as a drawn edge rather than a traced one.
fn outline(pen: &mut Pen, tone: &Tone) {
    const LEVEL: f32 = 0.16;
    let cell = tone.cell;
    for j in 0..tone.h - 1 {
        for i in 0..tone.w - 1 {
            let v = [
                tone.at(i, j),
                tone.at(i + 1, j),
                tone.at(i + 1, j + 1),
                tone.at(i, j + 1),
            ];
            let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            let mut pts = [[0.0f64; 2]; 4];
            let mut n = 0;
            for e in 0..4 {
                let (a, b) = (v[e], v[(e + 1) % 4]);
                if (a < LEVEL) != (b < LEVEL) {
                    let t = ((LEVEL - a) / (b - a)) as f64;
                    let (ca, cb): ([f64; 2], [f64; 2]) = (corners[e], corners[(e + 1) % 4]);
                    pts[n] = [
                        (i as f64 + ca[0] + (cb[0] - ca[0]) * t) * cell,
                        (j as f64 + ca[1] + (cb[1] - ca[1]) * t) * cell,
                    ];
                    n += 1;
                }
            }
            if n >= 2 && pen.rng.unit() > 0.18 {
                pen.stroke_px(pts[0], pts[1], 0.75);
            }
            if n == 4 && pen.rng.unit() > 0.18 {
                pen.stroke_px(pts[2], pts[3], 0.75);
            }
        }
    }
}

/// The flies near enough to be seen as flies: a speck each; farther out, a few at the smoke's edges.
fn specks(pen: &mut Pen, sheet: &Sheet, flies: &[Fly]) {
    for (k, f) in flies.iter().enumerate().filter(|(_, f)| f.alive) {
        let near = f.p[2] < 160.0;
        if !near && k % 5 != 0 {
            continue;
        }
        let q = sheet.px(f.p);
        if q[0] < 0.0 || q[1] < 0.0 || q[0] > sheet.size[0] || q[1] > sheet.size[1] {
            continue;
        }
        let r = if near { 0.75 } else { 0.5 } * sheet.ppp * (0.7 + 0.5 * pen.rng.unit());
        let j = [pen.rng.signed() * 2.0, pen.rng.signed() * 2.0];
        pen.dot([q[0] + j[0], q[1] + j[1]], r);
    }
}
