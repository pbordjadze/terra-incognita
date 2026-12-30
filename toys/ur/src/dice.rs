//! The four dice: regular tetrahedra, two of each one's four corners inlaid with a white point, as the
//! dice found with the boards at Ur were (Finkel 2007: "two corners are distinguished by inlaid points
//! which provide the score when they fall uppermost"). They are thrown as real bodies: each a rigid
//! tetrahedron with its own spin, falling under gravity onto the floor, bouncing off it, off the edges of
//! the thrower's side and off each other, rolling over its edges and coming to rest on a face, one corner
//! up. The throw is the inlaid corners that come up: nothing decides it but the tumble.
//!
//! Units are the screen's points (about a millimetre each on a phone), seconds and a mass of one.

/// A die's edge (points).
pub const EDGE: f64 = 25.0;
/// Gravity (points a second squared): a real 9.8 m/s² at a point a millimetre.
const G: f64 = 9800.0;
/// The physics' step (seconds).
const STEP: f64 = 1.0 / 720.0;
/// How springy the floor and walls are, and how they grip.
const BOUNCE: f64 = 0.32;
const GRIP: f64 = 0.45;

pub type V3 = [f64; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// A rotation as a unit quaternion (w, x, y, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat(pub [f64; 4]);

impl Quat {
    pub const ONE: Quat = Quat([1.0, 0.0, 0.0, 0.0]);

    pub fn rotate(&self, v: V3) -> V3 {
        let [w, x, y, z] = self.0;
        let u = [x, y, z];
        let t = mul(cross(u, v), 2.0);
        add(add(v, mul(t, w)), cross(u, t))
    }

    /// Turned on by an angular velocity `w` for `dt`.
    fn turned(&self, w: V3, dt: f64) -> Quat {
        let [a, b, c, d] = self.0;
        let (x, y, z) = (w[0] * 0.5 * dt, w[1] * 0.5 * dt, w[2] * 0.5 * dt);
        let q = [
            a - b * x - c * y - d * z,
            b + x * a + y * d - z * c,
            c + y * a + z * b - x * d,
            d + z * a + x * c - y * b,
        ];
        let n = (q.iter().map(|v| v * v).sum::<f64>()).sqrt().max(1e-12);
        Quat([q[0] / n, q[1] / n, q[2] / n, q[3] / n])
    }

    /// A rotation of `angle` about a unit `axis`.
    pub fn about(axis: V3, angle: f64) -> Quat {
        let (s, c) = (angle * 0.5).sin_cos();
        let n = len(axis).max(1e-12);
        Quat([c, axis[0] / n * s, axis[1] / n * s, axis[2] / n * s])
    }

    fn whole(&self) -> bool {
        self.0.iter().all(|v| v.is_finite())
    }
}

/// The corners of a die in its own frame, about its centre: 0 and 1 are the inlaid ones.
pub fn corners() -> [V3; 4] {
    let k = EDGE / (2.0 * std::f64::consts::SQRT_2);
    [[k, k, k], [k, -k, -k], [-k, k, -k], [-k, -k, k]]
}

/// Whether corner `i` is inlaid.
pub fn marked(i: usize) -> bool {
    i < 2
}

/// One die.
#[derive(Clone, Copy, Debug)]
pub struct Die {
    /// Its centre: across, down the screen (points), and height above the floor.
    pub at: V3,
    pub turn: Quat,
    pub v: V3,
    pub w: V3,
    /// Seconds it has lain still.
    pub still: f64,
    pub resting: bool,
}

impl Die {
    fn new(at: [f64; 2], turn: Quat) -> Die {
        let mut d = Die {
            at: [at[0], at[1], 0.0],
            turn,
            v: [0.0; 3],
            w: [0.0; 3],
            still: 0.0,
            resting: true,
        };
        d.settle_on_floor();
        d
    }

    /// Its corners where they are now.
    pub fn world(&self) -> [V3; 4] {
        corners().map(|c| add(self.at, self.turn.rotate(c)))
    }

    /// The corner highest now.
    pub fn top(&self) -> usize {
        let w = self.world();
        (0..4)
            .max_by(|&a, &b| w[a][2].total_cmp(&w[b][2]))
            .unwrap_or(0)
    }

    /// Lowers it so its lowest corner touches the floor.
    pub fn settle_on_floor(&mut self) {
        let low = self
            .world()
            .iter()
            .map(|c| c[2])
            .fold(f64::INFINITY, f64::min);
        self.at[2] -= low;
    }

    /// Turns it so it lies exactly on the face under corner `top`'s opposite, that corner up.
    fn lie_with_up(&mut self, top: usize) {
        let up = self.turn.rotate(corners()[top]);
        let want = [0.0, 0.0, 1.0];
        let axis = cross(up, want);
        let s = len(axis);
        let ang = (dot(up, want) / len(up).max(1e-9)).clamp(-1.0, 1.0).acos();
        if s > 1e-9 {
            let q = Quat::about(axis, ang);
            let r = mul_q(q, self.turn);
            self.turn = r;
        }
        self.settle_on_floor();
    }

    /// One step under gravity, the floor and the walls `[x0, y0, x1, y1]`; the strongest knock it took.
    fn step(&mut self, walls: [f64; 4], dt: f64) -> f64 {
        if self.resting {
            return 0.0;
        }
        self.v[2] -= G * dt;
        self.at = add(self.at, mul(self.v, dt));
        self.turn = self.turn.turned(self.w, dt);
        let mut knock: f64 = 0.0;
        let inertia = EDGE * EDGE / 20.0;
        for c in corners() {
            let r = self.turn.rotate(c);
            let p = add(self.at, r);
            let planes: [(V3, f64); 5] = [
                ([0.0, 0.0, 1.0], -p[2]),
                ([1.0, 0.0, 0.0], walls[0] - p[0]),
                ([-1.0, 0.0, 0.0], p[0] - walls[2]),
                ([0.0, 1.0, 0.0], walls[1] - p[1]),
                ([0.0, -1.0, 0.0], p[1] - walls[3]),
            ];
            for (n, depth) in planes {
                if depth <= 0.0 {
                    continue;
                }
                // out of the floor or wall
                self.at = add(self.at, mul(n, depth));
                let vp = add(self.v, cross(self.w, r));
                let vn = dot(vp, n);
                if vn >= 0.0 {
                    continue;
                }
                let rn = cross(r, n);
                let jn = -(1.0 + BOUNCE) * vn / (1.0 + dot(rn, rn) / inertia);
                let mut j = mul(n, jn);
                // friction against the slide, at most the grip
                let vt = sub(vp, mul(n, vn));
                let st = len(vt);
                if st > 1e-6 {
                    let t = mul(vt, -1.0 / st);
                    let rt = cross(r, t);
                    let jt = (st / (1.0 + dot(rt, rt) / inertia)).min(GRIP * jn);
                    j = add(j, mul(t, jt));
                }
                self.v = add(self.v, j);
                self.w = add(self.w, mul(cross(r, j), 1.0 / inertia));
                knock = knock.max(jn);
            }
        }
        // the floor's drag on a die rolling about on it
        if self.at[2] < EDGE * 0.6 {
            let k = (-3.0 * dt).exp();
            self.w = mul(self.w, k);
            self.v[0] *= k;
            self.v[1] *= k;
        }
        // lying on a face (three corners down) and barely moving: the contacts' chatter is not a roll
        let flat = corners()
            .iter()
            .filter(|c| self.at[2] + self.turn.rotate(**c)[2] < 1.2)
            .count()
            >= 3;
        let slow = (len(self.v) < 25.0 && len(self.w) < 2.5)
            || (flat && len(self.v) < 70.0 && len(self.w) < 14.0);
        self.still = if slow { self.still + dt } else { 0.0 };
        if self.still > 0.12 || !self.whole() {
            self.come_to_rest();
        }
        knock
    }

    fn come_to_rest(&mut self) {
        if !self.whole() {
            self.at = [self.at[0].clamp(-1e5, 1e5), 0.0, 0.0];
            if !self.at[0].is_finite() {
                self.at[0] = 0.0;
            }
            self.at[1] = 0.0;
            self.turn = Quat::ONE;
        }
        let top = self.top();
        self.lie_with_up(top);
        self.v = [0.0; 3];
        self.w = [0.0; 3];
        self.resting = true;
    }

    fn whole(&self) -> bool {
        self.at
            .iter()
            .chain(self.v.iter())
            .chain(self.w.iter())
            .all(|x| x.is_finite())
            && self.turn.whole()
    }
}

fn mul_q(a: Quat, b: Quat) -> Quat {
    let [a0, a1, a2, a3] = a.0;
    let [b0, b1, b2, b3] = b.0;
    Quat([
        a0 * b0 - a1 * b1 - a2 * b2 - a3 * b3,
        a0 * b1 + a1 * b0 + a2 * b3 - a3 * b2,
        a0 * b2 - a1 * b3 + a2 * b0 + a3 * b1,
        a0 * b3 + a1 * b2 - a2 * b1 + a3 * b0,
    ])
}

/// What the dice did in a step, for the sound: each knock's die, strength (a velocity, points a second) and
/// whether it was against another die.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knock {
    pub die: usize,
    pub hard: f64,
    pub other: bool,
    pub at: [f64; 2],
}

/// The four dice.
#[derive(Clone, Debug)]
pub struct Dice {
    pub d: [Die; 4],
    /// Where they may roll: `[x0, y0, x1, y1]` (points).
    pub walls: [f64; 4],
    left: f64,
    seed: u64,
    pub knocks: Vec<Knock>,
    /// Seconds since the throw (to force a stop if they somehow never settle).
    pub flying: f64,
}

impl Dice {
    pub fn new(seed: u64) -> Dice {
        let mut d = Dice {
            d: [Die::new([0.0, 0.0], Quat::ONE); 4],
            walls: [0.0, 0.0, 400.0, 400.0],
            left: 0.0,
            seed: seed | 1,
            knocks: Vec::with_capacity(32),
            flying: 0.0,
        };
        d.gather([200.0, 200.0], 0.0);
        d
    }

    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Every die at rest.
    pub fn resting(&self) -> bool {
        self.d.iter().all(|d| d.resting)
    }

    /// The throw they show: the inlaid corners uppermost.
    pub fn score(&self) -> u8 {
        self.d.iter().filter(|d| marked(d.top())).count() as u8
    }

    /// Laid in a little cluster about `at`, each on a face turned at random, `spin` the cluster's turn.
    pub fn gather(&mut self, at: [f64; 2], spin: f64) {
        for i in 0..4 {
            let a = spin + i as f64 * std::f64::consts::FRAC_PI_2 + 0.4 * self.rand();
            let r = EDGE * 0.95;
            let p = [at[0] + r * a.cos(), at[1] + r * a.sin()];
            let face = (self.rand() * 4.0) as usize % 4;
            let turn = Quat::about([0.0, 0.0, 1.0], self.rand() * std::f64::consts::TAU);
            let mut d = Die::new(p, turn);
            d.lie_with_up(face);
            d.turn = mul_q(
                Quat::about([0.0, 0.0, 1.0], self.rand() * std::f64::consts::TAU),
                d.turn,
            );
            d.settle_on_floor();
            self.d[i] = d;
        }
    }

    /// Carried, as they lie, so their middle is at `at`: each keeps its face and its place among the others
    /// (the table relaid while a throw is read, so the dice still show the throw being played).
    pub fn shift_to(&mut self, at: [f64; 2]) {
        let n = self.d.len() as f64;
        let mid = self
            .d
            .iter()
            .fold([0.0, 0.0], |m, d| [m[0] + d.at[0] / n, m[1] + d.at[1] / n]);
        self.carry([at[0] - mid[0], at[1] - mid[1]]);
        for d in self.d.iter_mut() {
            d.v = [0.0; 3];
            d.w = [0.0; 3];
        }
    }

    /// Picked up in a hand at `at`, `lift` points up, jostling as the hand moves.
    pub fn hold(&mut self, at: [f64; 2], lift: f64, t: f64) {
        for (i, d) in self.d.iter_mut().enumerate() {
            let a = t * 9.0 + i as f64 * 1.7;
            let r = EDGE * 0.75;
            d.at = [
                at[0] + r * (i as f64 * 1.571 + 0.3 * a.sin()).cos(),
                at[1] + r * (i as f64 * 1.571 + 0.3 * a.cos()).sin(),
                lift + 4.0 * (a * 1.3).sin(),
            ];
            d.turn = d
                .turn
                .turned([a.sin() * 3.0, a.cos() * 3.0, 1.0], 1.0 / 60.0);
            d.resting = true;
        }
    }

    /// Thrown from where they are with the hand's velocity `v` (points a second, across and down).
    pub fn throw(&mut self, v: [f64; 2]) {
        let speed = v[0].hypot(v[1]);
        // a tap is a gentle toss; the fastest flick is held to what the table can take
        let k = if speed < 300.0 {
            300.0 / speed.max(1e-6)
        } else if speed > 2600.0 {
            2600.0 / speed
        } else {
            1.0
        };
        let dir = if speed < 1e-6 {
            [0.0, -1.0]
        } else {
            [v[0] / speed, v[1] / speed]
        };
        let s = speed * k;
        for i in 0..4 {
            let spread = 0.25 * (self.rand() - 0.5);
            let (c, sn) = (spread.cos(), spread.sin());
            let d2 = [dir[0] * c - dir[1] * sn, dir[0] * sn + dir[1] * c];
            let ds = s * (0.8 + 0.35 * self.rand());
            let up = 260.0 + 340.0 * self.rand();
            let w = [
                (self.rand() - 0.5) * 70.0,
                (self.rand() - 0.5) * 70.0,
                (self.rand() - 0.5) * 30.0,
            ];
            let d = &mut self.d[i];
            d.v = [d2[0] * ds, d2[1] * ds, up];
            d.w = w;
            d.at[2] = d.at[2].max(EDGE);
            d.resting = false;
            d.still = 0.0;
        }
        self.flying = 0.0;
    }

    /// Runs the throw on by `dt` (fixed steps; a long gap is cut short).
    pub fn run(&mut self, dt: f64) {
        if self.resting() {
            return;
        }
        self.flying += dt;
        self.left += dt.clamp(0.0, 0.1);
        while self.left >= STEP {
            self.left -= STEP;
            for i in 0..4 {
                let k = self.d[i].step(self.walls, STEP);
                if k > 120.0 {
                    let at = [self.d[i].at[0], self.d[i].at[1]];
                    self.knock(Knock {
                        die: i,
                        hard: k,
                        other: false,
                        at,
                    });
                }
            }
            self.collide();
        }
        if self.flying > 4.0 {
            for d in self.d.iter_mut() {
                if !d.resting {
                    d.come_to_rest();
                }
            }
        }
    }

    fn knock(&mut self, k: Knock) {
        if self.knocks.len() < 32 {
            self.knocks.push(k);
        }
    }

    /// The dice against each other: as balls of the size of their middles, pushed apart.
    fn collide(&mut self) {
        let r = EDGE * 0.62;
        for i in 0..4 {
            for j in i + 1..4 {
                let dpos = sub(self.d[j].at, self.d[i].at);
                let dist = len(dpos);
                if dist >= 2.0 * r || dist < 1e-6 {
                    continue;
                }
                let n = mul(dpos, 1.0 / dist);
                let push = (2.0 * r - dist) * 0.5;
                let (a, b) = (self.d[i].resting, self.d[j].resting);
                self.d[i].at = sub(self.d[i].at, mul(n, push));
                self.d[j].at = add(self.d[j].at, mul(n, push));
                let rel = dot(sub(self.d[j].v, self.d[i].v), n);
                if rel < 0.0 {
                    let j_imp = -(1.0 + BOUNCE) * rel * 0.5;
                    self.d[i].v = sub(self.d[i].v, mul(n, j_imp));
                    self.d[j].v = add(self.d[j].v, mul(n, j_imp));
                    // a knock sets a lying die going again, with a little spin
                    for (k, was) in [(i, a), (j, b)] {
                        if was && j_imp > 30.0 {
                            self.d[k].resting = false;
                            self.d[k].still = 0.0;
                        }
                        self.d[k].w = add(
                            self.d[k].w,
                            [n[1] * 0.02 * j_imp, -n[0] * 0.02 * j_imp, 0.0],
                        );
                    }
                    if j_imp > 60.0 {
                        let at = [self.d[i].at[0], self.d[i].at[1]];
                        self.knock(Knock {
                            die: i,
                            hard: j_imp,
                            other: true,
                            at,
                        });
                    }
                }
                for k in [i, j] {
                    if self.d[k].resting {
                        self.d[k].settle_on_floor();
                    }
                }
            }
        }
    }

    /// Slides every die by `by` (points), lying as they lie: carried across the table to the next thrower.
    pub fn carry(&mut self, by: [f64; 2]) {
        for d in self.d.iter_mut() {
            d.at[0] += by[0];
            d.at[1] += by[1];
        }
    }

    /// Kept inside the walls and whole (a resize moved the walls, or a save was junk).
    pub fn keep_in(&mut self) {
        let w = self.walls;
        for d in self.d.iter_mut() {
            if !d.whole() {
                d.come_to_rest();
            }
            d.at[0] = d.at[0].clamp(
                w[0] + EDGE * 0.6,
                (w[2] - EDGE * 0.6).max(w[0] + EDGE * 0.6),
            );
            d.at[1] = d.at[1].clamp(
                w[1] + EDGE * 0.6,
                (w[3] - EDGE * 0.6).max(w[1] + EDGE * 0.6),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thrown(seed: u64, v: [f64; 2]) -> Dice {
        let mut d = Dice::new(seed);
        d.walls = [0.0, 0.0, 390.0, 360.0];
        d.gather([195.0, 250.0], 0.3);
        d.throw(v);
        let mut t = 0.0;
        while !d.resting() && t < 6.0 {
            d.run(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        d
    }

    #[test]
    fn a_die_at_rest_has_one_corner_straight_up() {
        let d = thrown(3, [200.0, -900.0]);
        assert!(d.resting());
        for die in &d.d {
            let w = die.world();
            let top = die.top();
            // the other three on the floor
            for (i, c) in w.iter().enumerate() {
                if i != top {
                    assert!(c[2].abs() < 0.5, "{c:?}");
                }
            }
            // the top corner over the middle of its face
            let t = w[top];
            assert!((t[0] - die.at[0]).abs() < 0.5 && (t[1] - die.at[1]).abs() < 0.5);
            assert!(
                die.at[0] >= 0.0 && die.at[0] <= 390.0 && die.at[1] >= 0.0 && die.at[1] <= 360.0
            );
        }
    }

    #[test]
    fn they_settle_within_seconds() {
        for seed in 1..30 {
            let mut d = Dice::new(seed);
            d.walls = [0.0, 0.0, 390.0, 360.0];
            d.gather([195.0, 250.0], 0.0);
            d.throw([(seed as f64 * 97.0) % 600.0 - 300.0, -1500.0]);
            let mut t = 0.0;
            while !d.resting() {
                d.run(1.0 / 60.0);
                t += 1.0 / 60.0;
                assert!(t < 4.5, "seed {seed}");
            }
        }
    }

    #[test]
    fn each_corner_comes_up_about_as_often() {
        // a fair die: over many throws each of its four corners up about a quarter of the time, so the
        // throw's scores come out near 1, 4, 6, 4, 1 in sixteen
        let mut ups = [0u32; 4];
        let mut scores = [0u32; 5];
        let n = 400;
        for seed in 0..n {
            let a = seed as f64 * 0.37;
            let d = thrown(seed + 11, [900.0 * a.cos(), -900.0 * a.sin().abs() - 500.0]);
            for die in &d.d {
                ups[die.top()] += 1;
            }
            scores[d.score() as usize] += 1;
        }
        let total = (n * 4) as f64;
        for u in ups {
            let share = u as f64 / total;
            assert!((share - 0.25).abs() < 0.06, "{ups:?}");
        }
        // two marked of four: half the corners up are inlaid
        let marked_up = (ups[0] + ups[1]) as f64 / total;
        assert!((marked_up - 0.5).abs() < 0.06, "{ups:?}");
        assert!(scores[2] > scores[0] && scores[2] > scores[4], "{scores:?}");
    }

    #[test]
    fn junk_comes_to_rest() {
        let mut d = Dice::new(1);
        d.d[0].at = [f64::NAN, 3.0, 1.0];
        d.d[0].resting = false;
        d.run(0.05);
        d.keep_in();
        assert!(d.d.iter().all(|x| x.whole()));
    }
}
#[cfg(test)]
/// A throw really turns them over: most come up on a corner other than the one they lay on.
mod tumble {
    use super::*;
    #[test]
    fn they_tumble() {
        let mut changed = 0;
        let mut n = 0;
        for seed in 0..100u64 {
            let mut d = Dice::new(seed + 5);
            d.walls = [0.0, 0.0, 390.0, 360.0];
            d.gather([195.0, 250.0], 0.3);
            let before: Vec<usize> = d.d.iter().map(|x| x.top()).collect();
            d.throw([300.0, -1200.0]);
            while !d.resting() {
                d.run(1.0 / 60.0);
            }
            for (i, x) in d.d.iter().enumerate() {
                n += 1;
                changed += (x.top() != before[i]) as u32;
            }
        }
        eprintln!("changed {changed} of {n}");
        assert!(changed as f64 / n as f64 > 0.6);
    }
}
