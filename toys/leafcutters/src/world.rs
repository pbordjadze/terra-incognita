//! The stage, seen from the side as the paper-cut films were (a figure moves across one flat plane,
//! never into it): the forest floor at La Selva with the colony's mound on the left and its tunnel
//! down to the fungus garden; the cleared trail along the floor to a fallen branch, up the branch, over
//! a second branch leaning on the first (fallen branches are part of most of La Selva's *Atta
//! cephalotes* trunk trails: Farji-Brener 2007), and up a sapling's stem to its leaves, where the ants
//! cut. Everything in points from the top left, laid out for the screen it is on.

/// One point of the trail: where, how far along from the fungus garden (points), and its way (unit,
/// toward the leaves).
#[derive(Clone, Copy, Debug, Default)]
pub struct Station {
    pub p: [f32; 2],
    pub s: f32,
    pub t: [f32; 2],
}

/// What a stretch of trail is (it decides what is drawn under the ants).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Tunnel,
    Floor,
    Branch,
    Stem,
}

/// The stage, for one screen.
#[derive(Clone, Debug)]
pub struct World {
    pub w: f32,
    pub h: f32,
    /// The floor's height (points from the top).
    pub floor: f32,
    /// The trail, a station every `STEP` points, from the fungus garden to the top of the stem.
    pub trail: Vec<Station>,
    /// Where each stretch begins (its distance along) and what it is.
    pub stretches: Vec<(f32, Ground)>,
    /// The fungus garden's chamber: its middle and its half size.
    pub garden: ([f32; 2], [f32; 2]),
    /// The mouth of the nest (where the tunnel meets the floor).
    pub mouth: [f32; 2],
    /// The two branches (each from its lower end to its upper), and the stem (foot to top).
    pub branches: [[[f32; 2]; 2]; 2],
    pub stem: [[f32; 2]; 2],
}

/// Points between stations.
pub const STEP: f32 = 2.0;

impl World {
    pub fn new(w: f32, h: f32) -> World {
        let w = w.max(200.0);
        let h = h.max(300.0);
        let floor = h * 0.79;
        let garden = (
            [w * 0.60, floor + (h - floor) * 0.62],
            [w * 0.17, (h - floor) * 0.24],
        );
        let mouth = [w * 0.20, floor];
        let low = [[w * 0.90, floor], [w * 0.09, h * 0.565]];
        let high = [[w * 0.09, h * 0.565], [w * 0.80, h * 0.345]];
        let stem = [[w * 0.80, h * 0.345], [w * 0.80, h * 0.13]];
        let mut legs: Vec<(Ground, Vec<[f32; 2]>)> = Vec::new();
        // the tunnel: out of the chamber's left, a curve up to the mouth
        let g = garden.0;
        let gw = garden.1[0];
        legs.push((
            Ground::Tunnel,
            vec![
                [g[0] - gw * 0.2, g[1]],
                [g[0] - gw * 1.05, g[1] - garden.1[1] * 0.3],
                [mouth[0] + w * 0.05, floor + (h - floor) * 0.35],
                [mouth[0], floor + 4.0],
                mouth,
            ],
        ));
        legs.push((Ground::Floor, vec![mouth, [low[0][0] - 8.0, floor]]));
        legs.push((Ground::Branch, vec![[low[0][0] - 8.0, floor], low[1]]));
        legs.push((Ground::Branch, vec![high[0], high[1]]));
        legs.push((Ground::Stem, vec![stem[0], stem[1]]));
        let mut trail = Vec::new();
        let mut stretches = Vec::new();
        let mut s = 0.0;
        for (ground, pts) in legs {
            stretches.push((s, ground));
            for seg in pts.windows(2) {
                let (a, b) = (seg[0], seg[1]);
                let d = [b[0] - a[0], b[1] - a[1]];
                let len = d[0].hypot(d[1]);
                if len < 1e-3 {
                    continue;
                }
                let t = [d[0] / len, d[1] / len];
                let n = (len / STEP).ceil() as usize;
                for k in 0..n {
                    let u = k as f32 / n as f32;
                    trail.push(Station {
                        p: [a[0] + d[0] * u, a[1] + d[1] * u],
                        s,
                        t,
                    });
                    s += len / n as f32;
                }
            }
        }
        if let Some(last) = trail.last().copied() {
            trail.push(Station {
                p: stem[1],
                s: last.s + STEP,
                t: last.t,
            });
        }
        let mut world = World {
            w,
            h,
            floor,
            trail,
            stretches,
            garden,
            mouth,
            branches: [low, high],
            stem,
        };
        world.soften();
        world
    }

    /// Rounds the trail's ways at its corners (an ant turns over a few of its lengths, not at once).
    fn soften(&mut self) {
        let n = self.trail.len();
        let src: Vec<[f32; 2]> = self.trail.iter().map(|s| s.t).collect();
        for i in 0..n {
            let mut t = [0.0, 0.0];
            for k in i.saturating_sub(4)..(i + 5).min(n) {
                t[0] += src[k][0];
                t[1] += src[k][1];
            }
            let l = t[0].hypot(t[1]).max(1e-6);
            self.trail[i].t = [t[0] / l, t[1] / l];
        }
    }

    /// The trail's length.
    pub fn len(&self) -> f32 {
        self.trail.last().map_or(0.0, |s| s.s)
    }

    pub fn is_empty(&self) -> bool {
        self.trail.is_empty()
    }

    /// The station at distance `s` along (clamped), interpolated.
    pub fn at(&self, s: f32) -> Station {
        let n = self.trail.len();
        if n == 0 {
            return Station::default();
        }
        let s = s.clamp(0.0, self.len());
        let i = ((s / STEP) as usize).min(n - 1);
        // stations are about STEP apart; walk to the right one
        let mut i = i.min(n - 1);
        while i + 1 < n && self.trail[i + 1].s <= s {
            i += 1;
        }
        while i > 0 && self.trail[i].s > s {
            i -= 1;
        }
        let a = self.trail[i];
        let Some(b) = self.trail.get(i + 1).copied() else {
            return a;
        };
        let u = ((s - a.s) / (b.s - a.s).max(1e-6)).clamp(0.0, 1.0);
        let t = [
            a.t[0] + (b.t[0] - a.t[0]) * u,
            a.t[1] + (b.t[1] - a.t[1]) * u,
        ];
        let l = t[0].hypot(t[1]).max(1e-6);
        Station {
            p: [
                a.p[0] + (b.p[0] - a.p[0]) * u,
                a.p[1] + (b.p[1] - a.p[1]) * u,
            ],
            s,
            t: [t[0] / l, t[1] / l],
        }
    }

    /// What the trail is at `s`.
    pub fn ground(&self, s: f32) -> Ground {
        let mut g = Ground::Tunnel;
        for &(from, what) in &self.stretches {
            if s >= from {
                g = what;
            }
        }
        g
    }

    /// Where the floor begins along the trail (the mouth of the nest).
    pub fn mouth_s(&self) -> f32 {
        self.stretches
            .iter()
            .find(|(_, g)| *g == Ground::Floor)
            .map_or(0.0, |(s, _)| *s)
    }

    /// The distance along of the trail point nearest `q`, and how far it is.
    pub fn nearest(&self, q: [f32; 2]) -> (f32, f32) {
        let mut best = (0.0, f32::MAX);
        for st in &self.trail {
            let d = (st.p[0] - q[0]).hypot(st.p[1] - q[1]);
            if d < best.1 {
                best = (st.s, d);
            }
        }
        best
    }

    /// Where a leaf let go at `q` comes to rest: the first stretch of trail above ground straight below
    /// it (it falls nearly straight), or else the nearest. Returns its distance along.
    pub fn landing(&self, q: [f32; 2]) -> f32 {
        let from = self.mouth_s();
        let to = self
            .stretches
            .iter()
            .find(|(_, g)| *g == Ground::Stem)
            .map_or(self.len(), |(s, _)| *s - 20.0);
        let mut best: Option<(f32, f32)> = None;
        for st in self.trail.iter().filter(|st| st.s >= from && st.s <= to) {
            let dx = (st.p[0] - q[0]).abs();
            if dx < 6.0 && st.p[1] >= q[1] - 4.0 {
                let dy = st.p[1] - q[1];
                if best.is_none_or(|(_, b)| dy < b) {
                    best = Some((st.s, dy));
                }
            }
        }
        match best {
            Some((s, _)) => s,
            None => {
                let q = [q[0], q[1].min(self.floor)];
                let mut near = (from, f32::MAX);
                for st in self.trail.iter().filter(|st| st.s >= from && st.s <= to) {
                    let d = (st.p[0] - q[0]).hypot((st.p[1] - q[1]) * 0.5);
                    if d < near.1 {
                        near = (st.s, d);
                    }
                }
                near.0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trail_runs_from_the_garden_up_to_the_leaves() {
        for (w, h) in [(393.0, 852.0), (1032.0, 1376.0), (320.0, 568.0)] {
            let wd = World::new(w, h);
            assert!(wd.len() > h);
            let a = wd.at(0.0);
            let b = wd.at(wd.len());
            assert!(a.p[1] > wd.floor && b.p[1] < h * 0.2);
            // stations never jump
            for pair in wd.trail.windows(2) {
                let d = (pair[1].p[0] - pair[0].p[0]).hypot(pair[1].p[1] - pair[0].p[1]);
                assert!(d < STEP * 1.6, "{d}");
            }
        }
    }

    #[test]
    fn a_leaf_lands_on_the_trail_below_it() {
        let wd = World::new(393.0, 852.0);
        let s = wd.landing([200.0, 100.0]);
        let st = wd.at(s);
        assert!((st.p[0] - 200.0).abs() < 8.0);
        assert!(st.p[1] > 100.0);
        assert_eq!(wd.ground(s), Ground::Branch);
    }
}
