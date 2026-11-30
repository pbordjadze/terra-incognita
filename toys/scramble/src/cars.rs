//! The cars: on the two streets through the crossing, both ways, kept to the left as Japan drives. They
//! go one street at a time while their light is green, and queue at the stop line while people cross.
//! Drawn, not measured: a car every few seconds, at a city crawl, as plotted boxes.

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
/// How far short of the first crosswalk's paint a car stops (m), the paint's half width (m), and how far
/// a lane keeps from the middle of its street (m).
const STOP: f32 = 2.5;
const PAINT: f32 = 3.0;
const KEEP: f32 = 2.2;
/// How far past its line a car looks for people still crossing before it starts (m): its own crosswalk
/// and the near half of the crossing; one still on the far side it stops for when it comes to them.
const LOOKS: f32 = 22.0;
/// How far inside the road a car's middle must be for it to be on its street (m).
const ON_ROAD: f32 = 0.8;
/// A car comes along each way every so many seconds (drawn).
const EVERY: f32 = 8.0;
/// The cars' turn is shared between the two streets, one at a time (drawn): the green goes to the
/// other street once this street has had it this long (s) or has no one ready to go, and no car starts
/// over its line in the turn's last seconds (s), so the crossing is clear before people walk.
const HOLD: f32 = 10.0;
const AMBER: f32 = 4.0;
/// How near its line a car is ready to go (m).
const READY: f32 = 30.0;

pub struct Car {
    /// its way (a lane and a direction), how far along (m), its speed (m/s)
    way: usize,
    s: f32,
    v: f32,
}

pub struct Cars {
    pub cars: Vec<Car>,
    /// each way: where it starts, its direction, its length, where a car's front stops (along it, m)
    ways: Vec<(V2, V2, f32, f32)>,
    /// each way: how far along it a car is past the other street's lanes (m)
    past: Vec<f32>,
    due: Vec<f32>,
    rng: Rng,
    /// which street has the green (0 or 1), since when (s), and each way's path clear of crossers
    turn: usize,
    since: f32,
    clear: Vec<bool>,
}

/// Whether anyone is still crossing in a way's path just beyond its stop line: a car short of the line
/// waits for them even on green, as drivers must yield to people on a crosswalk.
fn someone_crossing(crowd: &Crowd, a: V2, d: V2, stop: f32) -> bool {
    crowd.walkers.iter().any(|p| {
        if p.stage != Stage::Cross {
            return false;
        }
        let q = sub(p.p, a);
        let along = dot(q, d) - stop;
        (0.0..LOOKS).contains(&along) && dot(q, [-d[1], d[0]]).abs() < WIDE + 0.8
    })
}

impl Cars {
    pub fn new(site: &Site) -> Cars {
        let m = site.middle();
        let mut ways = Vec::new();
        for l in &site.lanes {
            for (a, b) in [(l.a, l.b), (l.b, l.a)] {
                let d = unit(sub(b, a));
                let left = [-d[1], d[0]];
                let a = add(a, mul(left, KEEP));
                let long = len(sub(b, a));
                // the stretch of the way that is road, through the middle: where cars begin and end
                let mid = dot(sub(m, a), d);
                let on = |s: f32| site.road.depth(add(a, mul(d, s))) > ON_ROAD;
                let mut s0 = mid;
                while s0 > 0.0 && on(s0 - 0.5) {
                    s0 -= 0.5;
                }
                let mut s1 = mid;
                while s1 < long && on(s1 + 0.5) {
                    s1 += 0.5;
                }
                // the stop line: short of the first painted crosswalk the way comes to
                let mut stop = mid;
                let mut s = s0;
                while s < mid {
                    let p = add(a, mul(d, s + LONG * 0.5));
                    let paint = site.crosswalks.iter().filter(|c| c.marked).any(|c| {
                        let (ca, cb) = (c.a, c.b);
                        let cd = sub(cb, ca);
                        let t = (dot(sub(p, ca), cd) / dot(cd, cd)).clamp(0.0, 1.0);
                        len(sub(p, add(ca, mul(cd, t)))) < PAINT
                    });
                    if paint {
                        // where the front stops
                        stop = s + LONG * 0.5 - STOP;
                        break;
                    }
                    s += 0.25;
                }
                let start = add(a, mul(d, s0));
                ways.push((start, d, s1 - s0, stop - s0));
            }
        }
        let due = (0..ways.len()).map(|i| i as f32 * 1.1).collect();
        // where each way crosses the other street's: the farthest of those crossings, and a car's width
        let past = ways
            .iter()
            .enumerate()
            .map(|(i, &(a, d, _, stop))| {
                let cross = |u: V2, v: V2| u[0] * v[1] - u[1] * v[0];
                ways.iter()
                    .enumerate()
                    .filter(|(j, _)| j / 2 != i / 2)
                    .map(|(_, &(b, e, _, _))| cross(sub(b, a), e) / cross(d, e))
                    .fold(stop, f32::max)
                    + WIDE
            })
            .collect();
        Cars {
            cars: Vec::new(),
            ways,
            past,
            due,
            rng: Rng::new(29),
            turn: 0,
            since: 0.0,
            clear: Vec::new(),
        }
    }

    /// Hands the green between the streets: to the other when this one has had it long enough or has
    /// no one ready, and the other has. Returns whether cars may start over their lines at all now.
    fn lights(&mut self, signal: &Signal, crowd: &Crowd, t: f32) -> bool {
        self.clear.clear();
        for &(a, d, _, stop) in &self.ways {
            self.clear.push(!someone_crossing(crowd, a, d, stop));
        }
        let open = signal.phase == crate::signal::Phase::Cars
            && signal.age(t) < crate::signal::CARS_S - AMBER;
        if !open {
            return false;
        }
        let mut ready = [false; 2];
        for c in &self.cars {
            let stop = self.ways[c.way].3;
            let to_line = stop - c.s - LONG * 0.5;
            if (-0.5..READY).contains(&to_line) && self.clear[c.way] {
                ready[c.way / 2] = true;
            }
        }
        let (cur, other) = (self.turn, 1 - self.turn);
        if (!ready[cur] || t - self.since > HOLD) && ready[other] {
            self.turn = other;
            self.since = t;
        }
        true
    }

    /// Sets the cars' clock back by `by` seconds.
    pub fn shift(&mut self, by: f32) {
        self.since -= by;
    }

    /// Whether a car of another street is over its line and not yet past where it crosses this
    /// street's lanes.
    fn box_busy(&self, way: usize) -> bool {
        self.cars.iter().any(|c| {
            let stop = self.ways[c.way].3;
            c.way / 2 != way / 2
                && c.s + LONG * 0.5 >= stop + 0.5
                && c.s - LONG * 0.5 < self.past[c.way]
        })
    }

    pub fn step(&mut self, signal: &Signal, crowd: &Crowd, t: f32, dt: f32) {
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
        let open = self.lights(signal, crowd, t);
        let n = self.cars.len();
        for i in 0..n {
            let (w, s) = (self.cars[i].way, self.cars[i].s);
            let stop = self.ways[w].3;
            let mut room = f32::MAX;
            let (a, d, _, _) = self.ways[w];
            let short = s + LONG * 0.5 < stop + 0.5;
            let go = open && w / 2 == self.turn && self.clear[w] && !self.box_busy(w);
            if short && !go {
                room = stop - s - LONG * 0.5;
            }
            // and for anyone in the road ahead of it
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
