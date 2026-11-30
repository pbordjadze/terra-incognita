//! A grid of cells for finding who is near whom without asking everyone: the walkers sorted by cell
//! (a counting sort, every step), then only the cells within reach looked in.

use crate::site::V2;

pub struct Grid {
    x0: f32,
    y0: f32,
    cell: f32,
    n: usize,
    /// each cell's first index into `order`, and one past the last cell's
    start: Vec<u32>,
    order: Vec<u32>,
    of: Vec<u32>,
    /// where each cell's next point goes while sorting (kept, not made anew each step)
    next: Vec<u32>,
}

impl Grid {
    /// A square of `size` metres from (x0, y0), in cells of `cell` metres.
    pub fn new(x0: f32, y0: f32, size: f32, cell: f32) -> Grid {
        let n = (size / cell).ceil() as usize;
        Grid {
            x0,
            y0,
            cell,
            n,
            start: vec![0; n * n + 1],
            order: Vec::new(),
            of: Vec::new(),
            next: vec![0; n * n + 1],
        }
    }

    fn at(&self, p: V2) -> (usize, usize) {
        let cx = ((p[0] - self.x0) / self.cell).floor();
        let cy = ((p[1] - self.y0) / self.cell).floor();
        let m = (self.n - 1) as f32;
        (cx.clamp(0.0, m) as usize, cy.clamp(0.0, m) as usize)
    }

    /// Sorts the points into their cells.
    pub fn fill(&mut self, pts: impl Iterator<Item = V2>) {
        self.of.clear();
        for p in pts {
            let (x, y) = self.at(p);
            self.of.push((y * self.n + x) as u32);
        }
        self.start.iter_mut().for_each(|s| *s = 0);
        for &c in &self.of {
            self.start[c as usize + 1] += 1;
        }
        for i in 1..self.start.len() {
            self.start[i] += self.start[i - 1];
        }
        self.order.clear();
        self.order.resize(self.of.len(), 0);
        self.next.copy_from_slice(&self.start);
        for (i, &c) in self.of.iter().enumerate() {
            let k = &mut self.next[c as usize];
            self.order[*k as usize] = i as u32;
            *k += 1;
        }
    }

    /// Calls `f` with every point whose cell lies within `r` of `p` (a few may be farther).
    pub fn near(&self, p: V2, r: f32, mut f: impl FnMut(usize)) {
        let (ax, ay) = self.at([p[0] - r, p[1] - r]);
        let (bx, by) = self.at([p[0] + r, p[1] + r]);
        for y in ay..=by {
            let row = y * self.n;
            let (s, e) = (self.start[row + ax], self.start[row + bx + 1]);
            for k in s..e {
                f(self.order[k as usize] as usize);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_near_and_not_the_far() {
        let mut g = Grid::new(-10.0, -10.0, 20.0, 2.0);
        let pts = [[0.0, 0.0], [1.0, 0.5], [8.0, 8.0], [-9.5, 3.0]];
        g.fill(pts.iter().copied());
        let mut seen = Vec::new();
        g.near([0.2, 0.2], 2.0, |i| seen.push(i));
        seen.sort();
        assert_eq!(seen, vec![0, 1]);
    }
}
