//! Laying out the beach for a screen and its seats: the ring of males, each seat's in front of its player
//! and the beach's own spaced between; the mangrove roots in the ends of a long screen; the feeding pellets
//! by the burrows; the females inside.
use super::Beach;
use std::f32::consts::{PI, TAU};

/// A seat's male is this much bigger than the beach's own, so each player finds theirs at a glance.
pub const SEAT_SCALE: f32 = 1.45;

/// The rounded ring the males stand on: its middle and half-widths.
#[derive(Clone, Copy)]
struct Ring {
    mid: [f32; 2],
    r: [f32; 2],
}

impl Ring {
    /// The point `s` of the way round (0..1, from the right, clockwise on screen).
    fn point(&self, s: f32) -> [f32; 2] {
        let a = s * TAU;
        let (c, si) = (a.cos(), a.sin());
        [
            self.mid[0] + self.r[0] * c.signum() * c.abs().sqrt(),
            self.mid[1] + self.r[1] * si.signum() * si.abs().sqrt(),
        ]
    }

    /// How far round the ring is the point nearest `q`.
    fn nearest(&self, q: [f32; 2]) -> f32 {
        let samples = 720;
        let d = |s: f32| {
            let p = self.point(s);
            (p[0] - q[0]).hypot(p[1] - q[1])
        };
        (0..samples)
            .map(|k| k as f32 / samples as f32)
            .min_by(|&a, &b| d(a).total_cmp(&d(b)))
            .unwrap_or(0.0)
    }

    /// The length along the ring from `a` to `b`.
    fn arc(&self, a: f32, b: f32) -> f32 {
        let k = 24;
        (0..k)
            .map(|j| {
                let p = self.point(a + (b - a) * j as f32 / k as f32);
                let q = self.point(a + (b - a) * (j + 1) as f32 / k as f32);
                (q[0] - p[0]).hypot(q[1] - p[1])
            })
            .sum()
    }

    fn perimeter(&self) -> f32 {
        let [rx, ry] = self.r;
        TAU * ((rx * rx + ry * ry) * 0.5).sqrt() * 1.08
    }
}

impl Beach {
    /// The males on a ring round the screen, each seat's in front of its player, the beach's own between;
    /// the females inside; the feeding pellets by the burrows.
    pub(super) fn lay(&mut self, homes: &[([f32; 2], [f32; 2])], females: usize) {
        let [w, h] = self.size;
        let short = w.min(h);
        let u = self.u;
        let inset = (0.21 * short).clamp(2.4 * u, 4.2 * u);
        let mid = [w * 0.5, h * 0.5];
        // the males stand on a rounded ring round the middle, near the screen's edges, each seat's in front
        // of its player; the females walk the whole open mud inside, where everyone round the table sees
        let rx = (w * 0.5 - inset).max(u);
        let ry = (h * 0.5 - inset).max(u);
        self.ring = [rx, ry];
        let ring = Ring { mid, r: [rx, ry] };
        self.lay_males(ring, homes, inset);
        self.lay_roots(ry);
        self.lay_pellets();
        self.females.clear();
        for _ in 0..females {
            let (a, b) = (self.rand(), self.rand());
            let f = self.female_at([w * (0.3 + 0.4 * a), h * (0.3 + 0.4 * b)]);
            self.females.push(f);
        }
    }

    /// Each seat's male first, at the ring's point nearest the point in front of its player; then the
    /// beach's own males spaced through the gaps between them, never so close that two touch.
    fn lay_males(&mut self, ring: Ring, homes: &[([f32; 2], [f32; 2])], inset: f32) {
        let spacing = 4.4 * self.u;
        let mut seat_at: Vec<(f32, usize)> = homes
            .iter()
            .enumerate()
            .map(|(i, &(home, inward))| {
                let want = [home[0] + inward[0] * inset, home[1] + inward[1] * inset];
                (ring.nearest(want), i)
            })
            .collect();
        seat_at.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.males.clear();
        if seat_at.is_empty() {
            let n = (ring.perimeter() / spacing).round().max(2.0) as usize;
            for i in 0..n {
                self.add_male(ring.point(i as f32 / n as f32), ring.mid);
            }
        }
        for k in 0..seat_at.len() {
            let (s0, seat) = seat_at[k];
            let s1 = seat_at.get(k + 1).map_or(seat_at[0].0 + 1.0, |n| n.0);
            self.add_male(ring.point(s0), ring.mid);
            if let Some(m) = self.males.last_mut() {
                let inward = homes[seat].1;
                m.seat = Some(seat);
                m.face = inward[1].atan2(inward[0]);
                m.scale = SEAT_SCALE;
            }
            let gap = ring.arc(s0, s1);
            let least = usize::from(gap > 1.5 * spacing);
            let between = ((gap / spacing).round() as usize)
                .saturating_sub(1)
                .clamp(least, 8);
            for j in 0..between {
                let f = (j as f32 + 1.0 + (self.rand() - 0.5) * 0.3) / (between as f32 + 1.0);
                self.add_male(ring.point(s0 + (s1 - s0) * f), ring.mid);
            }
        }
    }

    /// The ends of a long screen beyond the ring: mangrove roots poking up through the mud, in clusters, as
    /// they come up round a tree's buried roots.
    fn lay_roots(&mut self, ry: f32) {
        let [w, h] = self.size;
        let u = self.u;
        let mid = [w * 0.5, h * 0.5];
        self.roots.clear();
        let room = h * 0.5 - ry;
        if room <= 2.5 * u {
            return;
        }
        for end in [-1.0f32, 1.0] {
            for _ in 0..3 {
                let cx = mid[0] + (self.rand() * 2.0 - 1.0) * (w * 0.45);
                let cy = mid[1] + end * (ry + 1.8 * u + self.rand() * (room - 1.4 * u).max(0.0));
                for _ in 0..(5 + (self.rand() * 9.0) as usize) {
                    let (a, r) = (self.rand() * TAU, self.rand().sqrt() * 2.4 * u);
                    let size = (0.07 + 0.08 * self.rand()) * u;
                    self.roots
                        .push(([cx + a.cos() * r, cy + a.sin() * r * 0.8], size));
                }
            }
        }
    }

    /// The feeding pellets: in a fan round each burrow's mouth, away from where he stands.
    fn lay_pellets(&mut self) {
        let u = self.u;
        self.pellets.clear();
        for i in 0..self.males.len() {
            let (b, d) = (self.males[i].burrow(u), self.males[i].dir());
            let k = 10 + (self.rand() * 14.0) as usize;
            for _ in 0..k {
                let a = d[1].atan2(d[0]) + PI + (self.rand() - 0.5) * 2.6;
                let r = (0.5 + self.rand() * self.rand() * 2.2) * u;
                let size = (0.045 + self.rand() * 0.045) * u;
                self.pellets
                    .push(([b[0] + a.cos() * r, b[1] + a.sin() * r], size));
            }
        }
    }
}
