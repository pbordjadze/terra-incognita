//! Cars on Flagstaff's main roads (Interstates 40 and 17, Route 66, Milton Road: OpenStreetMap's motorways,
//! trunks and primaries), each with its two headlights throwing a short, low beam ahead: projectors on wheels.

/// A road: its points (m from the eye) and the distance along it to each.
pub struct Road {
    pts: Vec<[f32; 4]>,
    at: Vec<f32>,
}

impl Road {
    fn new(pts: Vec<[f32; 4]>) -> Road {
        let mut at = vec![0.0];
        for w in pts.windows(2) {
            let d = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
            at.push(at.last().copied().unwrap_or(0.0) + d);
        }
        Road { pts, at }
    }
    fn len(&self) -> f32 {
        self.at.last().copied().unwrap_or(0.0)
    }
    /// Where a car `s` metres along is, its heading (a unit vector, along the road's direction), and whether
    /// the eye sees it there.
    fn place(&self, s: f32) -> ([f32; 3], [f32; 2], bool) {
        let s = s.clamp(0.0, self.len());
        let i = self
            .at
            .partition_point(|&a| a <= s)
            .clamp(1, self.pts.len() - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let seg = (self.at[i] - self.at[i - 1]).max(1e-3);
        let f = ((s - self.at[i - 1]) / seg).clamp(0.0, 1.0);
        let p = [
            a[0] + (b[0] - a[0]) * f,
            a[1] + (b[1] - a[1]) * f,
            a[2] + (b[2] - a[2]) * f,
        ];
        let h = [(b[0] - a[0]) / seg, (b[1] - a[1]) / seg];
        (p, h, a[3] > 0.5 && b[3] > 0.5)
    }
}

pub struct Car {
    road: usize,
    s: f32,
    /// m/s, signed: which way along the road
    v: f32,
    pub at: [f32; 3],
    pub heading: [f32; 2],
    pub seen: bool,
}

pub struct Traffic {
    roads: Vec<Road>,
    pub cars: Vec<Car>,
    seed: u32,
}

/// Cars on the roads at once.
const CARS: usize = 9;

impl Traffic {
    pub fn new(roads: &[Vec<[f32; 4]>]) -> Traffic {
        // roads the eye can see and long enough to drive along, not too near
        let roads: Vec<Road> = roads
            .iter()
            .map(|r| Road::new(r.clone()))
            .filter(|r| r.len() > 600.0)
            .filter(|r| {
                r.pts
                    .iter()
                    .all(|p| (p[0] * p[0] + p[1] * p[1]).sqrt() > 800.0)
            })
            .collect();
        let mut t = Traffic {
            roads,
            cars: Vec::new(),
            seed: 0x0C4A_5EED,
        };
        for i in 0..CARS {
            if let Some(c) = t.spawn(i as f32 / CARS as f32) {
                t.cars.push(c);
            }
        }
        t
    }

    fn chance(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// A new car somewhere along a road (the longer roads more often), `along` the share of the way.
    fn spawn(&mut self, along: f32) -> Option<Car> {
        if self.roads.is_empty() {
            return None;
        }
        let total: f32 = self.roads.iter().map(Road::len).sum();
        let mut pick = self.chance() * total;
        let mut road = 0;
        for (i, r) in self.roads.iter().enumerate() {
            if pick < r.len() {
                road = i;
                break;
            }
            pick -= r.len();
        }
        let len = self.roads[road].len();
        let speed = 18.0 + 14.0 * self.chance();
        let v = if self.chance() < 0.5 { speed } else { -speed };
        let s = (along + 0.3 * self.chance()).fract() * len;
        let (at, h, seen) = self.roads[road].place(s);
        Some(Car {
            road,
            s,
            v,
            at,
            heading: [h[0] * v.signum(), h[1] * v.signum()],
            seen,
        })
    }

    pub fn step(&mut self, dt: f32) {
        let mut gone = Vec::new();
        for (i, c) in self.cars.iter_mut().enumerate() {
            let r = &self.roads[c.road];
            c.s += c.v * dt;
            if c.s < 0.0 || c.s > r.len() {
                gone.push(i);
                continue;
            }
            let (at, h, seen) = r.place(c.s);
            c.at = at;
            c.seen = seen;
            c.heading = [h[0] * c.v.signum(), h[1] * c.v.signum()];
        }
        for i in gone {
            let u = self.chance();
            if let Some(c) = self.spawn(u) {
                self.cars[i] = c;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_keeps_to_its_road_and_comes_back_when_it_leaves() {
        let road = vec![
            [-3000.0, 6000.0, -400.0, 1.0],
            [0.0, 6000.0, -400.0, 1.0],
            [3000.0, 6000.0, -400.0, 1.0],
        ];
        let mut t = Traffic::new(&[road]);
        assert_eq!(t.cars.len(), CARS);
        for _ in 0..2000 {
            t.step(0.1);
        }
        for c in &t.cars {
            assert!((c.at[1] - 6000.0).abs() < 1e-3 && c.at[0].abs() <= 3000.0 + 1e-3);
            assert!((c.heading[0].abs() - 1.0).abs() < 1e-3);
        }
    }
}
