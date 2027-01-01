//! The reader's own constellation: the toys they loved (the heart in the toy's reaction control) or kept coming
//! back to (opened on `RETURNS` days or more) are joined on the Earth by a faint gold hairline, light to
//! light along the Earth's curve, as a star atlas joins a constellation's stars. Among 160 lights the ones
//! that are theirs are found again at a glance, and the shape is no one else's. Drawn under the lights.

use toy_kit::paint::Painter;
use toy_kit::{Globe, LonLat};

use super::Life;
use crate::tally::Tallies;

/// Opened on this many days or more: kept, as a loved toy is.
pub const RETURNS: usize = 3;
/// The hairline's gold (the new mark's, a little paler: the reader's own, not the app's news).
const GOLD: [f32; 3] = [0.98, 0.84, 0.52];
/// Each arc drawn in this many pieces (a quarter of the Earth's round smoothly).
const PIECES: usize = 24;

impl Life {
    /// The reader's kept toys, from their tallies, in the order the line visits them: from the first on the
    /// map, each time to the nearest not yet joined (so the shape is a path, never a web, and the same for
    /// the same toys).
    pub fn keep(&mut self, tallies: &Tallies) {
        let kept: Vec<usize> = (0..self.doors.len())
            .filter(|&i| {
                tallies.toys.get(self.doors[i].id).is_some_and(|t| {
                    t.reaction.feel == Some(toy_kit::chrome::Feel::Love) || t.days.len() >= RETURNS
                })
            })
            .collect();
        let mut path = Vec::with_capacity(kept.len());
        let mut left = kept;
        if !left.is_empty() {
            path.push(left.remove(0));
        }
        while !left.is_empty() {
            let from = self.at(*path.last().unwrap());
            let (k, _) = left
                .iter()
                .enumerate()
                .map(|(k, &i)| (k, arc(from, self.at(i))))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            path.push(left.remove(k));
        }
        self.kept = path;
        self.pick_dozen();
    }

    /// The line, into the painter (pixels: `k` a point); `fade` dims it with the lights.
    pub(super) fn paint_kept(&self, p: &mut Painter, globe: &Globe, k: f64, fade: f64) {
        let kf = k as f32;
        // (quieter under an open fan, whose spokes are the thing then)
        let dim = if self.fan.is_some() { 0.3 } else { 1.0 };
        for w in self.kept.windows(2) {
            // (a stretch to a light that has no place in the wing shown fades with it)
            let seen = self.seen[w[0]].min(self.seen[w[1]]);
            if seen < 0.01 {
                continue;
            }
            let (a, b) = (self.at(w[0]), self.at(w[1]));
            let (pa, pb) = (xyz(a), xyz(b));
            let mut last: Option<([f64; 2], f64)> = None;
            for s in 0..=PIECES {
                let q = slerp(pa, pb, s as f64 / PIECES as f64);
                let ll = LonLat::new(q[1].atan2(q[0]).to_degrees(), q[2].asin().to_degrees());
                let here = globe.project(ll);
                if let Some((p0, f0)) = last {
                    let f = f0.min(here.1);
                    if f > 0.05 {
                        // (faint toward the rim, so the line goes round the Earth rather than ending)
                        let al = (0.75 * (f / 0.35).min(1.0) * dim * fade * seen) as f32;
                        p.line(
                            [(p0[0] * k) as f32, (p0[1] * k) as f32],
                            [(here.0[0] * k) as f32, (here.0[1] * k) as f32],
                            0.8 * kf,
                            0.7,
                            [GOLD[0], GOLD[1], GOLD[2], al],
                        );
                    }
                }
                last = Some(here);
            }
        }
    }
}

/// The point on the unit sphere at (lon, lat) degrees, in the same frame as `LonLat::new` gives back from it
/// (x toward lon 0, y toward lon 90, z north).
fn xyz(ll: [f64; 2]) -> [f64; 3] {
    let (lo, la) = (ll[0].to_radians(), ll[1].to_radians());
    [la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]
}

/// The angle between two places (radians).
fn arc(a: [f64; 2], b: [f64; 2]) -> f64 {
    let (p, q) = (xyz(a), xyz(b));
    (p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
        .clamp(-1.0, 1.0)
        .acos()
}

fn slerp(a: [f64; 3], b: [f64; 3], u: f64) -> [f64; 3] {
    let d = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    let w = d.acos();
    if w < 1e-6 {
        return a;
    }
    let (sa, sb) = (((1.0 - u) * w).sin() / w.sin(), (u * w).sin() / w.sin());
    let q = [
        a[0] * sa + b[0] * sb,
        a[1] * sa + b[1] * sb,
        a[2] * sa + b[2] * sb,
    ];
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
    [q[0] / n, q[1] / n, q[2] / n]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tally::Tally;

    #[test]
    fn the_loved_and_the_returned_to_are_joined_in_a_path_and_nothing_else() {
        let mut life = Life::new();
        let mut t = Tallies::default();
        let id = |i: usize| life.doors[i].id.to_string();
        let loved = Tally {
            reaction: toy_kit::Reaction {
                feel: Some(toy_kit::chrome::Feel::Love),
                laggy: false,
            },
            ..Default::default()
        };
        t.toys.insert(id(3), loved);
        t.toys.insert(
            id(9),
            Tally {
                days: vec![1, 2, 3],
                ..Default::default()
            },
        );
        t.toys.insert(
            id(12),
            Tally {
                days: vec![1, 2],
                ..Default::default()
            },
        );
        t.toys.insert(id(20), loved_meh());
        life.keep(&t);
        let mut k = life.kept.clone();
        k.sort_unstable();
        assert_eq!(k, vec![3, 9]);
        assert_eq!(life.kept[0], 3, "from the first on the map");
        // the frame on the unit sphere is LonLat's own
        let p = xyz([40.0, 10.0]);
        let back = LonLat::new(p[1].atan2(p[0]).to_degrees(), p[2].asin().to_degrees());
        assert!((back.lon - 40.0).abs() < 1e-9 && (back.lat - 10.0).abs() < 1e-9);
    }

    fn loved_meh() -> Tally {
        Tally {
            reaction: toy_kit::Reaction {
                feel: Some(toy_kit::chrome::Feel::Meh),
                laggy: false,
            },
            ..Default::default()
        }
    }
}
