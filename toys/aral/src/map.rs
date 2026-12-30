//! The map the toy is laid on: the ground and the old seabed in cells (`tools/toys/aral/build.py`, Web
//! Mercator, two zoom-8 tile pixels a cell, about 0.8 km), which basin each cell's water belongs to, the
//! rivers' lower courses and the places; and the view, which puts cells on the screen.

use crate::sea::Hyps;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Meta {
    pub grid: [u32; 2],
    pub levels: [f64; 3],
    pub area: std::collections::HashMap<String, Vec<f64>>,
    pub passes: std::collections::HashMap<String, f64>,
    pub rivers: std::collections::HashMap<String, Vec<[f32; 2]>>,
    pub places: std::collections::HashMap<String, [f32; 2]>,
}

pub struct Map {
    pub w: usize,
    pub h: usize,
    /// Height (m) and basin (0 none, 1..3) of each cell, row by row.
    pub elev: Vec<f32>,
    pub basin: Vec<u8>,
    pub hyps: Hyps,
    /// Amu, then Syr: each river's course from where it comes in to its 1960 mouth, in cells.
    pub rivers: [Vec<[f32; 2]>; 2],
    pub moynaq: [f32; 2],
    pub aralsk: [f32; 2],
    pub dike: [f32; 2],
}

impl Map {
    pub fn new(meta: &Meta, png: &[u8]) -> anyhow::Result<Map> {
        let px = toy_kit::gpu::textures::decode(png, 4)?;
        let (w, h) = (px.width as usize, px.height as usize);
        anyhow::ensure!(
            w as u32 == meta.grid[0] && h as u32 == meta.grid[1],
            "aral.png is not the grid aral.json names"
        );
        let mut elev = Vec::with_capacity(w * h);
        let mut basin = Vec::with_capacity(w * h);
        for c in px.data.as_chunks::<4>().0 {
            elev.push((c[0] as f32 * 256.0 + c[1] as f32) / 200.0 - 30.0);
            basin.push(((c[2] as u32 + 32) / 64).min(3) as u8);
        }
        let table = |k: &str| meta.area.get(k).cloned().unwrap_or_default();
        let hyps = Hyps::new(
            meta.levels[0],
            meta.levels[1].max(0.01),
            [table("1"), table("2"), table("3")],
            meta.passes.get("23").copied().unwrap_or(28.0),
        );
        let place = |k: &str| {
            meta.places
                .get(k)
                .copied()
                .unwrap_or([w as f32 * 0.5, h as f32 * 0.5])
        };
        let river = |k: &str| meta.rivers.get(k).cloned().unwrap_or_default();
        let mut map = Map {
            w,
            h,
            elev,
            basin,
            hyps,
            rivers: [river("amu"), river("syr")],
            moynaq: place("moynaq"),
            aralsk: place("aralsk"),
            dike: place("dam"),
        };
        // each river on across the seabed the sea has left, to the floor of the basin it feeds (the Amu the
        // eastern, the Syr the Small Aral), so that it reaches the water wherever the shore has walked
        for (r, b) in [(0, 2), (1, 0)] {
            let mut course = std::mem::take(&mut map.rivers[r]);
            map.on_to_floor(&mut course, b);
            map.rivers[r] = course;
        }
        Ok(map)
    }

    /// The lowest cell of basin `b`.
    fn floor_of(&self, b: usize) -> Option<[f32; 2]> {
        let mut best: Option<(usize, f32)> = None;
        for (i, (&e, &k)) in self.elev.iter().zip(&self.basin).enumerate() {
            if k as usize == b + 1 && best.is_none_or(|(_, m)| e < m) {
                best = Some((i, e));
            }
        }
        best.map(|(i, _)| [(i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5])
    }

    /// Carries a river's course on from its mouth to the floor of basin `b`: down the ground's fall, drawn
    /// toward the floor, two cells a step, as a channel across a dried delta wanders.
    fn on_to_floor(&self, course: &mut Vec<[f32; 2]>, b: usize) {
        let (Some(&last), Some(floor)) = (course.last(), self.floor_of(b)) else {
            return;
        };
        let mut p = last;
        let mut dir = match course.len() {
            0 | 1 => [0.0, 0.0],
            n => {
                let q = course[n - 2];
                let l = (p[0] - q[0]).hypot(p[1] - q[1]).max(1e-3);
                [(p[0] - q[0]) / l, (p[1] - q[1]) / l]
            }
        };
        for i in 0..240 {
            let to = [floor[0] - p[0], floor[1] - p[1]];
            let d = to[0].hypot(to[1]);
            if d < 3.0 {
                break;
            }
            let fall = self.downhill(p);
            let wander = ((i as f32) * 0.45 + p[0] * 0.05).sin() * 0.35;
            let mut v = [
                0.5 * fall[0] + 0.55 * to[0] / d + 0.45 * dir[0] - wander * to[1] / d,
                0.5 * fall[1] + 0.55 * to[1] / d + 0.45 * dir[1] + wander * to[0] / d,
            ];
            let l = v[0].hypot(v[1]).max(1e-3);
            v = [v[0] / l, v[1] / l];
            dir = v;
            p = [p[0] + v[0] * 2.0, p[1] + v[1] * 2.0];
            course.push(p);
        }
    }

    /// The field the map's shader reads: each cell's height and how much it belongs to each basin.
    pub fn cells(&self) -> Vec<[f32; 4]> {
        self.elev
            .iter()
            .zip(&self.basin)
            .map(|(&e, &b)| {
                let one = |k: u8| if b == k { 1.0 } else { 0.0 };
                [e, one(1), one(2), one(3)]
            })
            .collect()
    }

    fn at(&self, x: i64, y: i64) -> usize {
        let x = x.clamp(0, self.w as i64 - 1) as usize;
        let y = y.clamp(0, self.h as i64 - 1) as usize;
        y * self.w + x
    }

    /// The ground's height at a cell position (bilinear; off the map, the desert's).
    pub fn height(&self, c: [f32; 2]) -> f32 {
        if !(c[0].is_finite() && c[1].is_finite()) {
            return 100.0;
        }
        let (x, y) = (c[0] - 0.5, c[1] - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (ix, iy) = (x0 as i64, y0 as i64);
        let e = |dx, dy| self.elev[self.at(ix + dx, iy + dy)];
        let top = e(0, 0) * (1.0 - fx) + e(1, 0) * fx;
        let bot = e(0, 1) * (1.0 - fx) + e(1, 1) * fx;
        top * (1.0 - fy) + bot * fy
    }

    /// The basin a cell's water belongs to (0..3, as the sea's), or None above the 1960 sea.
    pub fn basin_at(&self, c: [f32; 2]) -> Option<usize> {
        if !(c[0].is_finite() && c[1].is_finite()) {
            return None;
        }
        match self.basin[self.at(c[0] as i64, c[1] as i64)] {
            0 => None,
            b => Some(b as usize - 1),
        }
    }

    /// The depth of water over a cell, given each basin's level (0 when dry).
    pub fn depth(&self, c: [f32; 2], level: &[f64; 3]) -> f32 {
        match self.basin_at(c) {
            Some(b) => (level[b] as f32 - self.height(c)).max(0.0),
            None => 0.0,
        }
    }

    /// Which way the ground falls at `c` (a unit step toward lower ground, cells).
    pub fn downhill(&self, c: [f32; 2]) -> [f32; 2] {
        let gx = self.height([c[0] + 1.5, c[1]]) - self.height([c[0] - 1.5, c[1]]);
        let gy = self.height([c[0], c[1] + 1.5]) - self.height([c[0], c[1] - 1.5]);
        let l = gx.hypot(gy);
        if l < 1e-4 || !l.is_finite() {
            return [0.0, 0.0];
        }
        [-gx / l, -gy / l]
    }
}

/// Where the map is on the screen: pixels a cell and the cell at the screen's centre.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub scale: f32,
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub ppp: f32,
}

/// The part of the map that must show (cells): the 1960 sea, the rivers' lower reaches and the canals.
const SHOW: [f32; 4] = [40.0, 112.0, 408.0, 880.0];

impl View {
    pub fn of(width: u32, height: u32, ppp: f64, grid: [usize; 2]) -> View {
        let size = [width.max(1) as f32, height.max(1) as f32];
        let (sw, sh) = (SHOW[2] - SHOW[0], SHOW[3] - SHOW[1]);
        // the whole of what must show, filling the screen's width on a phone
        let fit = (size[0] / sw).min(size[1] / sh);
        let cover = (size[0] / grid[0].max(1) as f32).max(size[1] / grid[1].max(1) as f32);
        let scale = fit.max(cover.min(fit * 1.6)).max(1e-3);
        let center = [(SHOW[0] + SHOW[2]) * 0.5, (SHOW[1] + SHOW[3]) * 0.5];
        View {
            scale,
            center,
            size,
            ppp: ppp.max(0.1) as f32,
        }
    }

    pub fn px(&self, c: [f32; 2]) -> [f32; 2] {
        [
            (c[0] - self.center[0]) * self.scale + self.size[0] * 0.5,
            (c[1] - self.center[1]) * self.scale + self.size[1] * 0.5,
        ]
    }

    pub fn cell(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.size[0] * 0.5) / self.scale + self.center[0],
            (p[1] - self.size[1] * 0.5) / self.scale + self.center[1],
        ]
    }

    /// Points to pixels: the pieces are cut to a size in points, whatever the map's scale.
    pub fn pt(&self, v: f32) -> f32 {
        v * self.ppp
    }
}
