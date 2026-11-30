//! Where the road is: the streets' centre lines with half their widths, and the junction between the
//! crosswalks' ends, as the data tool defines them (its kerbs are this road's outline). Laid on a grid of
//! how far inside the road each point is, so that the walkers keep to the pavement and the cars to the
//! road without asking every street each step.

use crate::site::{add, dot, len, mul, sub, V2};
use serde::Deserialize;

/// The grid: its spacing (m) and its cells a side, centred on the origin.
const CELL: f32 = 0.5;
const N: usize = 480;
const HALF: f32 = CELL * N as f32 * 0.5;
/// What the grid says beyond the streets it was drawn from (m): well outside.
const FAR: f32 = -50.0;

#[derive(Deserialize, Clone)]
pub struct Street {
    pub pts: Vec<V2>,
    pub half: f32,
}

#[derive(Default)]
pub struct Road {
    depth: Vec<f32>,
}

fn segment_distance(p: V2, a: V2, b: V2) -> f32 {
    let d = sub(b, a);
    let t = (dot(sub(p, a), d) / dot(d, d).max(1e-9)).clamp(0.0, 1.0);
    len(sub(p, add(a, mul(d, t))))
}

fn inside(p: V2, poly: &[V2]) -> bool {
    let mut hit = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
        {
            hit = !hit;
        }
    }
    hit
}

fn centre(i: usize) -> f32 {
    (i as f32 + 0.5) * CELL - HALF
}

fn cell(x: f32) -> usize {
    ((x + HALF) / CELL).clamp(0.0, (N - 1) as f32) as usize
}

impl Road {
    pub fn new(streets: &[Street], junction: &[V2]) -> Road {
        let mut depth = vec![FAR; N * N];
        let mut lay = |lo: V2, hi: V2, f: &dyn Fn(V2) -> f32| {
            for j in cell(lo[1])..=cell(hi[1]) {
                for i in cell(lo[0])..=cell(hi[0]) {
                    let v = f([centre(i), centre(j)]);
                    let c = &mut depth[j * N + i];
                    *c = c.max(v);
                }
            }
        };
        for s in streets {
            for w in s.pts.windows(2) {
                let r = s.half + 1.0;
                let lo = [w[0][0].min(w[1][0]) - r, w[0][1].min(w[1][1]) - r];
                let hi = [w[0][0].max(w[1][0]) + r, w[0][1].max(w[1][1]) + r];
                lay(lo, hi, &|p| s.half - segment_distance(p, w[0], w[1]));
            }
        }
        if junction.len() > 2 {
            let lo = junction
                .iter()
                .fold([f32::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
            let hi = junction
                .iter()
                .fold([f32::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
            lay(lo, hi, &|p| {
                let near = (0..junction.len())
                    .map(|k| segment_distance(p, junction[k], junction[(k + 1) % junction.len()]))
                    .fold(f32::MAX, f32::min);
                if inside(p, junction) {
                    near
                } else {
                    -near
                }
            });
        }
        Road { depth }
    }

    /// How far inside the road a point is (m; negative on the pavement), between the grid's points.
    pub fn depth(&self, p: V2) -> f32 {
        if self.depth.is_empty() {
            return FAR;
        }
        let x = ((p[0] + HALF) / CELL - 0.5).clamp(0.0, (N - 2) as f32);
        let y = ((p[1] + HALF) / CELL - 0.5).clamp(0.0, (N - 2) as f32);
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let at = |i: usize, j: usize| self.depth[j * N + i];
        let top = at(i, j) * (1.0 - fx) + at(i + 1, j) * fx;
        let bottom = at(i, j + 1) * (1.0 - fx) + at(i + 1, j + 1) * fx;
        top * (1.0 - fy) + bottom * fy
    }

    /// The way out of the road from a point in it, as far as the edge; none on the pavement.
    pub fn out(&self, p: V2) -> Option<V2> {
        let d = self.depth(p);
        if d <= 0.0 {
            return None;
        }
        let e = CELL;
        let g = [
            self.depth([p[0] + e, p[1]]) - self.depth([p[0] - e, p[1]]),
            self.depth([p[0], p[1] + e]) - self.depth([p[0], p[1] - e]),
        ];
        let l = len(g);
        if l < 1e-5 {
            return None;
        }
        Some(mul(g, -d / l))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_street_is_road_and_beside_it_is_not() {
        let r = Road::new(
            &[Street {
                pts: vec![[-20.0, 0.0], [20.0, 0.0]],
                half: 5.0,
            }],
            &[],
        );
        assert!(r.depth([0.0, 0.0]) > 4.5);
        assert!(r.depth([0.0, 8.0]) < -2.5);
        let o = r.out([0.0, 3.0]).unwrap();
        assert!(o[1] > 1.5 && o[0].abs() < 0.1);
    }
}
