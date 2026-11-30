//! The cars: on the two streets through the crossing, both ways, kept to the left as Japan drives. They
//! go while their light is green and queue at the stop line while people cross. Drawn, not measured: a
//! car every few seconds, at a city crawl, as plotted boxes.

use crate::crowd::{Crowd, Rng, Stage};
use crate::pen::Pens;
use crate::plot::prism;
use crate::signal::Signal;
use crate::site::{add, dot, len, mul, sub, unit, Site, V2};
use crate::view::View;
use toy_kit::paint::Painter;

/// A car's length and width, its body's top and its cabin's (m); its speed (m/s); the gap it keeps (m).
const LONG: f32 = 4.4;
const WIDE: f32 = 1.7;
const BODY: f32 = 0.95;
const ROOF: f32 = 1.45;
const SPEED: f32 = 8.0;
const GAP: f32 = 2.5;
/// How far from the crossing's middle the stop lines are (m), and how far a lane keeps from the middle of
/// its street (m).
const STOP: f32 = 21.0;
const KEEP: f32 = 2.2;
/// A car comes along each way every so many seconds (drawn).
const EVERY: f32 = 4.0;

pub struct Car {
    /// its way (a lane and a direction), how far along (m), its speed (m/s)
    way: usize,
    s: f32,
    v: f32,
}

pub struct Cars {
    pub cars: Vec<Car>,
    /// each way: where it starts, its direction, its length, where it stops
    ways: Vec<(V2, V2, f32, f32)>,
    due: Vec<f32>,
    rng: Rng,
}

impl Cars {
    pub fn new(site: &Site) -> Cars {
        let m = site.middle();
        let mut ways = Vec::new();
        for l in &site.lanes {
            for (a, b) in [(l.a, l.b), (l.b, l.a)] {
                let d = unit(sub(b, a));
                let left = [-d[1], d[0]];
                let start = add(a, mul(left, KEEP));
                let long = len(sub(b, a));
                let stop = dot(sub(m, start), d) - STOP;
                ways.push((start, d, long, stop));
            }
        }
        let due = (0..ways.len()).map(|i| i as f32 * 1.1).collect();
        Cars {
            cars: Vec::new(),
            ways,
            due,
            rng: Rng::new(29),
        }
    }

    pub fn step(&mut self, signal: &Signal, crowd: &Crowd, dt: f32) {
        let green = signal.phase == crate::signal::Phase::Cars;
        for (w, due) in self.due.iter_mut().enumerate() {
            *due -= dt;
            if *due <= 0.0 {
                let clear = self
                    .cars
                    .iter()
                    .all(|c| c.way != w || c.s > LONG + GAP + 1.0);
                if clear {
                    self.cars.push(Car {
                        way: w,
                        s: 0.0,
                        v: SPEED,
                    });
                }
                *due = EVERY * self.rng.range(0.6, 1.5);
            }
        }
        // each car: as fast as the one ahead allows, and stopped at the line unless its light is green
        // or it is already over
        let n = self.cars.len();
        for i in 0..n {
            let (w, s) = (self.cars[i].way, self.cars[i].s);
            let stop = self.ways[w].3;
            let mut room = f32::MAX;
            if !green && s < stop - 0.5 {
                room = stop - s - LONG * 0.5;
            }
            // and for anyone in the road ahead of it
            let (a, d, _, _) = self.ways[w];
            let front = add(a, mul(d, s + LONG * 0.5));
            for p in crowd.walkers.iter().filter(|p| p.stage == Stage::Cross) {
                let q = sub(p.p, front);
                let ahead = dot(q, d);
                if ahead > -0.5 && ahead < 9.0 && dot(q, [-d[1], d[0]]).abs() < WIDE {
                    room = room.min(ahead - 1.5);
                }
            }
            for j in 0..n {
                let o = &self.cars[j];
                if j != i && o.way == w && o.s > s {
                    room = room.min(o.s - s - LONG - GAP);
                }
            }
            let want = if room < 0.3 {
                0.0
            } else {
                SPEED.min((2.0 * 2.5 * room).sqrt())
            };
            let c = &mut self.cars[i];
            c.v += (want - c.v).clamp(-6.0 * dt, 2.5 * dt);
            c.s += c.v.max(0.0) * dt;
        }
        let ways = &self.ways;
        self.cars.retain(|c| c.s < ways[c.way].2);
    }

    /// Every car, as two plotted boxes, the farthest first.
    pub fn draw(&self, p: &mut Painter, pens: &Pens, v: &View) {
        let mut order: Vec<(f32, usize)> = self
            .cars
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let (a, d, _, _) = self.ways[c.way];
                let at = add(a, mul(d, c.s));
                (len(sub(at, [v.eye[0], v.eye[1]])), i)
            })
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, i) in order {
            let c = &self.cars[i];
            let (a, d, _, _) = self.ways[c.way];
            let at = add(a, mul(d, c.s));
            let side = [-d[1], d[0]];
            let rect = |l: f32, w: f32, shift: f32| -> [V2; 4] {
                let m = add(at, mul(d, shift));
                let (f, s) = (mul(d, l * 0.5), mul(side, w * 0.5));
                // anticlockwise from behind on the right
                [
                    sub(sub(m, f), s),
                    add(sub(m, s), f),
                    add(add(m, f), s),
                    add(sub(m, f), s),
                ]
            };
            prism(
                p,
                pens,
                v,
                None,
                &rect(LONG, WIDE, 0.0),
                [0.15, BODY],
                false,
            );
            prism(
                p,
                pens,
                v,
                None,
                &rect(LONG * 0.5, WIDE * 0.86, -0.3),
                [BODY, ROOF],
                false,
            );
        }
    }
}
