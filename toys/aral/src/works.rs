//! The works on the rivers: each canal's head on its river, its straight cut through the sand to its fields
//! (cotton along the Amu Darya in Karakalpakstan, rice along the Syr Darya at Kazaly), and the Kokaral dike
//! across the strait between the Small Aral and the Large. Laid out once from the map, in cells; and what
//! a finger touches of them.

use crate::map::{Map, View};
use crate::sea::{CANALS, TAKES};

#[derive(Clone, Debug)]
pub struct Canal {
    /// Where it leaves the river (an index into the river's course), its head and its end (cells).
    pub at: usize,
    pub head: [f32; 2],
    pub end: [f32; 2],
    /// The field's axes: along the canal and across it (unit, cells).
    pub out: [f32; 2],
    pub across: [f32; 2],
}

pub struct Works {
    /// Amu's canals, then Syr's.
    pub canals: [Vec<Canal>; 2],
    /// The dike: its middle and the unit along it (cells), its length (cells).
    pub dike: ([f32; 2], [f32; 2], f32),
}

fn norm(v: [f32; 2]) -> [f32; 2] {
    let l = v[0].hypot(v[1]);
    if l < 1e-6 || !l.is_finite() {
        [1.0, 0.0]
    } else {
        [v[0] / l, v[1] / l]
    }
}

/// Distance from `p` to the segment `a`–`b`.
pub fn to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

impl Works {
    pub fn new(map: &Map) -> Works {
        // where along each river its canals leave it: the Amu's by the row they leave at, the Syr's by the
        // column
        let amu = Self::lay(map, 0, &[808.0, 752.0, 700.0, 650.0], 1, 25.0);
        let syr = Self::lay(map, 1, &[392.0, 371.0, 359.0], 0, 22.0);
        Works {
            canals: [amu, syr],
            dike: Self::dike(map),
        }
    }

    fn lay(map: &Map, r: usize, marks: &[f32], axis: usize, len: f32) -> Vec<Canal> {
        let course = &map.rivers[r];
        let mut out = Vec::with_capacity(CANALS[r]);
        if course.len() < 3 {
            return out;
        }
        for (i, &m) in marks.iter().enumerate().take(CANALS[r]) {
            let k = (1..course.len() - 1)
                .min_by(|&a, &b| {
                    (course[a][axis] - m)
                        .abs()
                        .total_cmp(&(course[b][axis] - m).abs())
                })
                .unwrap_or(1);
            let t = norm([
                course[k + 1][0] - course[k - 1][0],
                course[k + 1][1] - course[k - 1][1],
            ]);
            let n = [-t[1], t[0]];
            let head = course[k];
            // alternate sides, but never out onto the old seabed or off the map's shown part
            let first = if i % 2 == 0 { 1.0 } else { -1.0 };
            let good = |s: f32| {
                let e = [head[0] + n[0] * s * len, head[1] + n[1] * s * len];
                let far = [e[0] + n[0] * s * 10.0, e[1] + n[1] * s * 10.0];
                map.basin_at(e).is_none()
                    && map.basin_at(far).is_none()
                    && (48.0..402.0).contains(&far[0])
                    && (125.0..870.0).contains(&far[1])
            };
            let s = if good(first) || !good(-first) {
                first
            } else {
                -first
            };
            let out_dir = [n[0] * s, n[1] * s];
            out.push(Canal {
                at: k,
                head,
                end: [head[0] + out_dir[0] * len, head[1] + out_dir[1] * len],
                out: out_dir,
                across: t,
            });
        }
        out
    }

    /// The dike lies across the strait: square to the line from the Small Aral's water to the Large's, near
    /// where the data puts it.
    fn dike(map: &Map) -> ([f32; 2], [f32; 2], f32) {
        let c = map.dike;
        let (mut n, mut e) = (([0.0f32; 2], 0.0f32), ([0.0f32; 2], 0.0f32));
        for dy in -14..=14 {
            for dx in -14..=14 {
                let p = [c[0] + dx as f32, c[1] + dy as f32];
                if map.height(p) > 45.0 {
                    continue;
                }
                match map.basin_at(p) {
                    Some(0) => n = ([n.0[0] + p[0], n.0[1] + p[1]], n.1 + 1.0),
                    Some(2) => e = ([e.0[0] + p[0], e.0[1] + p[1]], e.1 + 1.0),
                    _ => {}
                }
            }
        }
        let across = if n.1 > 0.0 && e.1 > 0.0 {
            norm([e.0[0] / e.1 - n.0[0] / n.1, e.0[1] / e.1 - n.0[1] / n.1])
        } else {
            [0.6, 0.8]
        };
        (c, [-across[1], across[0]], 15.0)
    }

    /// What each reach of river `r` carries (km3 a year), course point by point: the river's own at its
    /// entry, less each open canal's take after its head.
    pub fn flows(&self, r: usize, natural: f64, open: &[bool], course: usize, out: &mut Vec<f32>) {
        out.clear();
        let mut q = natural;
        for k in 0..course {
            for (c, canal) in self.canals[r].iter().enumerate() {
                if canal.at == k && open.get(c).copied().unwrap_or(false) {
                    q -= TAKES[r];
                }
            }
            out.push(q.max(0.0) as f32);
        }
    }

    /// The canal a finger at `p` (px) touches: its head, its cut or its fields.
    pub fn canal_at(&self, view: &View, p: [f32; 2]) -> Option<(usize, usize)> {
        let reach = view.pt(24.0);
        let mut best = None;
        for (r, list) in self.canals.iter().enumerate() {
            for (c, k) in list.iter().enumerate() {
                let field = [k.end[0] + k.out[0] * 8.0, k.end[1] + k.out[1] * 8.0];
                let d = to_segment(p, view.px(k.head), view.px(field));
                if d < reach && best.is_none_or(|(_, _, b)| d < b) {
                    best = Some((r, c, d));
                }
            }
        }
        best.map(|(r, c, _)| (r, c))
    }

    pub fn on_dike(&self, view: &View, p: [f32; 2]) -> bool {
        let (c, along, len) = self.dike;
        let a = view.px([c[0] - along[0] * len * 0.5, c[1] - along[1] * len * 0.5]);
        let b = view.px([c[0] + along[0] * len * 0.5, c[1] + along[1] * len * 0.5]);
        to_segment(p, a, b) < view.pt(26.0)
    }
}
