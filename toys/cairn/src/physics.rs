//! Stones as rigid bodies under gravity, with friction: a stone rests where its weight finds support (its
//! centre of mass over the span its contacts make) and rolls off where it doesn't. Seen from the side, so in
//! two dimensions: each stone a convex polygon, the ground and the cairn's built core fixed polygons.
//!
//! Sequential impulses in the manner of Erin Catto's Box2D Lite (GDC 2006): contacts found by the separating
//! axis, the incident edge clipped against the reference face (two points at most), each contact's normal
//! impulse kept positive and its friction within mu times it, the impulses carried from step to step (warm
//! starting) so a stack stands still. Everything in f64 and in a fixed order, so the same stones dropped the
//! same way come to rest the same way on the same build. A stone that has been still for a moment sleeps and
//! is held where it lies until something moving touches it: what a link carries stays exactly where it was.

/// The most corners a stone has.
pub const CORNERS: usize = 10;
/// Gravity (m/s²).
pub const G: f64 = 9.81;
/// The step (s): 120 a second.
pub const STEP: f64 = 1.0 / 120.0;
const ITERATIONS: usize = 12;
/// Overlap allowed before the solver pushes apart (m), and the share of the rest it corrects a step.
const SLOP: f64 = 0.002;
const BIAS: f64 = 0.2;
/// The fastest the solver pushes overlapping stones apart (m/s): stones a link put inside each other come
/// out gently rather than fly.
const MAX_PUSH: f64 = 0.4;
/// Contacts are kept from this far apart (m), so a resting stone's contact doesn't flicker.
const SKIN: f64 = 0.004;
/// Granite's density (kg/m³).
pub const DENSITY: f64 = 2650.0;
/// Speeds a stone is still at (m/s, rad/s), and how long it must be still to sleep (s).
const STILL_V: f64 = 0.012;
const STILL_W: f64 = 0.04;
const SLEEP_AFTER: f64 = 0.5;
/// Granite on granite: rough (a coefficient of static friction near 0.7) and a dull clack.
pub const MU: f64 = 0.7;
const BOUNCE: f64 = 0.08;
/// The speed (m/s) a stone of the same weight must come in at to knock a sleeping one out of its place
/// (a stone let fall a hand's breadth onto it doesn't; one thrown or come down from higher does).
const KNOCK_V: f64 = 2.0;
/// The fastest anything goes (m/s, rad/s): a guard against a link's junk.
const MAX_V: f64 = 12.0;
const MAX_W: f64 = 40.0;

pub type V2 = [f64; 2];

#[inline]
fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}
#[inline]
fn add(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}
#[inline]
fn mul(a: V2, k: f64) -> V2 {
    [a[0] * k, a[1] * k]
}
#[inline]
fn dot(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
#[inline]
fn cross(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
/// w × r for a spin w.
#[inline]
fn spin(w: f64, r: V2) -> V2 {
    [-w * r[1], w * r[0]]
}
#[inline]
pub fn rot(a: f64, v: V2) -> V2 {
    let (s, c) = a.sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1]]
}

/// A convex outline, counter-clockwise, about its centre of mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub n: usize,
    pub v: [V2; CORNERS],
    /// each edge's outward normal (edge i runs from v[i] to v[i+1])
    pub nrm: [V2; CORNERS],
    /// the farthest corner from the centre (m)
    pub r: f64,
    /// area (m²) and the second moment about the centre (m⁴)
    pub area: f64,
    pub second: f64,
}

impl Shape {
    /// The outline through `pts` (counter-clockwise and convex: `stones::hull` makes them so), moved to
    /// put its centre of mass at the origin. None for fewer than three corners or no area.
    pub fn new(pts: &[V2]) -> Option<(Shape, V2)> {
        let n = pts.len().min(CORNERS);
        if n < 3 {
            return None;
        }
        let (mut area, mut cx, mut cy) = (0.0, 0.0, 0.0);
        for i in 0..n {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let c = cross(a, b);
            area += c * 0.5;
            cx += (a[0] + b[0]) * c;
            cy += (a[1] + b[1]) * c;
        }
        if area.is_nan() || area <= 1e-6 {
            return None;
        }
        let centre = [cx / (6.0 * area), cy / (6.0 * area)];
        let mut v = [[0.0; 2]; CORNERS];
        for i in 0..n {
            v[i] = sub(pts[i], centre);
        }
        let mut nrm = [[0.0; 2]; CORNERS];
        let mut second = 0.0;
        let mut r: f64 = 0.0;
        for i in 0..n {
            let (a, b) = (v[i], v[(i + 1) % n]);
            let e = sub(b, a);
            let l = dot(e, e).sqrt().max(1e-9);
            nrm[i] = [e[1] / l, -e[0] / l];
            let c = cross(a, b);
            second += c * (dot(a, a) + dot(a, b) + dot(b, b)) / 12.0;
            r = r.max(dot(a, a).sqrt());
        }
        Some((
            Shape {
                n,
                v,
                nrm,
                r,
                area,
                second,
            },
            centre,
        ))
    }
}

/// A stone (or a fixed piece of the hill).
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub shape: Shape,
    pub p: V2,
    pub a: f64,
    pub v: V2,
    pub w: f64,
    inv_m: f64,
    inv_i: f64,
    pub fixed: bool,
    pub asleep: bool,
    still: f64,
    /// a push on it this step (N), at its centre, and a turn (N·m): the wind
    pub force: V2,
    pub torque: f64,
}

impl Body {
    /// A loose stone of `shape`, `depth` thick (m) into the picture.
    pub fn stone(shape: Shape, p: V2, a: f64, depth: f64) -> Body {
        let m = shape.area * depth * DENSITY;
        let i = shape.second * depth * DENSITY;
        Body {
            shape,
            p,
            a,
            v: [0.0; 2],
            w: 0.0,
            inv_m: 1.0 / m.max(1e-6),
            inv_i: 1.0 / i.max(1e-9),
            fixed: false,
            asleep: false,
            still: 0.0,
            force: [0.0; 2],
            torque: 0.0,
        }
    }
    /// A piece of the hill that never moves.
    pub fn fixed(shape: Shape, p: V2, a: f64) -> Body {
        Body {
            inv_m: 0.0,
            inv_i: 0.0,
            fixed: true,
            asleep: true,
            ..Body::stone(shape, p, a, 1.0)
        }
    }
    pub fn mass(&self) -> f64 {
        if self.inv_m > 0.0 {
            1.0 / self.inv_m
        } else {
            f64::INFINITY
        }
    }
    /// A corner in the world.
    pub fn corner(&self, i: usize) -> V2 {
        add(self.p, rot(self.a, self.shape.v[i % self.shape.n]))
    }
    fn normal(&self, i: usize) -> V2 {
        rot(self.a, self.shape.nrm[i])
    }
    /// Whether it moves in the solver now (not fixed, not asleep).
    fn moving(&self) -> bool {
        !self.fixed && !self.asleep
    }
    pub fn wake(&mut self) {
        if !self.fixed {
            self.asleep = false;
            self.still = 0.0;
        }
    }
    /// Its lowest point (m).
    pub fn bottom(&self) -> f64 {
        (0..self.shape.n)
            .map(|i| self.corner(i)[1])
            .fold(f64::INFINITY, f64::min)
    }
    pub fn top(&self) -> f64 {
        (0..self.shape.n)
            .map(|i| self.corner(i)[1])
            .fold(f64::NEG_INFINITY, f64::max)
    }
    pub fn speed(&self) -> f64 {
        dot(self.v, self.v).sqrt() + self.w.abs() * self.shape.r
    }
}

/// One point of a contact.
#[derive(Clone, Copy, Debug, Default)]
struct Point {
    /// where on each body (from its centre, world axes)
    ra: V2,
    rb: V2,
    sep: f64,
    /// which corner and face made it, to carry its impulse to the next step
    id: u32,
    pn: f64,
    pt: f64,
    mass_n: f64,
    mass_t: f64,
    bias: f64,
}

/// Two bodies touching: the normal from a to b and up to two points.
#[derive(Clone, Copy, Debug)]
struct Contact {
    a: usize,
    b: usize,
    n: V2,
    pts: [Point; 2],
    len: usize,
    mu: f64,
}

/// A hit loud enough to hear: where, how hard (the impulse, N·s) and the smaller stone's size (m).
#[derive(Clone, Copy, Debug)]
pub struct Knock {
    pub at: V2,
    pub impulse: f64,
    pub size: f64,
}

/// The stones and the hill.
#[derive(Clone, Debug)]
pub struct World {
    pub bodies: Vec<Body>,
    contacts: Vec<Contact>,
    last: Vec<Contact>,
    /// the hits since the sound last took them
    pub knocks: Vec<Knock>,
    /// friction between stones (`MU`; the switch's "off" is near none)
    pub mu: f64,
    /// whether the stones at rest are wedged (`wake_touched`); not while the hill's walkers' cairn is first
    /// laid, whose stones jostle into place
    pub wedged: bool,
}

/// The edge of `a` with the greatest separation from `b`, and that separation.
fn max_separation(a: &Body, b: &Body) -> (usize, f64) {
    let mut best = (0, f64::NEG_INFINITY);
    for i in 0..a.shape.n {
        let n = a.normal(i);
        let v = a.corner(i);
        let mut s = f64::INFINITY;
        for j in 0..b.shape.n {
            s = s.min(dot(n, sub(b.corner(j), v)));
        }
        if s > best.1 {
            best = (i, s);
        }
    }
    best
}

/// The points of segment `[p, q]` (with their ids) kept on the inner side of the plane `dot(n, x) <= off`.
fn clip(seg: [(V2, u32); 2], n: V2, off: f64, edge: u32) -> Option<[(V2, u32); 2]> {
    let d0 = dot(n, seg[0].0) - off;
    let d1 = dot(n, seg[1].0) - off;
    let mut out = [seg[0]; 2];
    let mut len = 0;
    for (s, d) in [(seg[0], d0), (seg[1], d1)] {
        if d <= 0.0 && len < 2 {
            out[len] = s;
            len += 1;
        }
    }
    if d0 * d1 < 0.0 && len < 2 {
        let k = d0 / (d0 - d1);
        let p = add(seg[0].0, mul(sub(seg[1].0, seg[0].0), k));
        out[len] = (p, edge | 0x8000);
        len += 1;
    }
    (len == 2).then_some(out)
}

/// The contact between bodies `ia` and `ib`, if they touch (Box2D's polygon-polygon manifold).
fn collide(a: &Body, b: &Body, ia: usize, ib: usize) -> Option<Contact> {
    let d = sub(b.p, a.p);
    let reach = a.shape.r + b.shape.r + SKIN;
    if dot(d, d) > reach * reach {
        return None;
    }
    let (ea, sa) = max_separation(a, b);
    if sa > SKIN {
        return None;
    }
    let (eb, sb) = max_separation(b, a);
    if sb > SKIN {
        return None;
    }
    // the reference face: a's unless b's separates clearly more (a tolerance keeps it from flickering)
    let (rf, inc, edge, flip) = if sb > sa + 0.1 * SLOP {
        (b, a, eb, true)
    } else {
        (a, b, ea, false)
    };
    let n = rf.normal(edge);
    // the incident edge: the face of the other most against n
    let mut ie = 0;
    let mut least = f64::INFINITY;
    for i in 0..inc.shape.n {
        let k = dot(n, inc.normal(i));
        if k < least {
            least = k;
            ie = i;
        }
    }
    let seg = [
        (inc.corner(ie), ie as u32),
        (inc.corner(ie + 1), ((ie + 1) % inc.shape.n) as u32),
    ];
    let v1 = rf.corner(edge);
    let v2 = rf.corner(edge + 1);
    let t = {
        let e = sub(v2, v1);
        let l = dot(e, e).sqrt().max(1e-12);
        mul(e, 1.0 / l)
    };
    let e16 = (edge as u32) << 8;
    let seg = clip(seg, mul(t, -1.0), -dot(t, v1), e16)?;
    let seg = clip(seg, t, dot(t, v2), e16 | 0x40)?;
    let front = dot(n, v1);
    let mut c = Contact {
        a: ia,
        b: ib,
        n: if flip { mul(n, -1.0) } else { n },
        pts: [Point::default(); 2],
        len: 0,
        mu: MU,
    };
    for (p, id) in seg {
        let sep = dot(n, p) - front;
        if sep <= SKIN {
            // the point midway between the two surfaces
            let at = sub(p, mul(n, sep * 0.5));
            let flag = if flip { 0x10000 } else { 0 };
            c.pts[c.len] = Point {
                ra: sub(at, a.p),
                rb: sub(at, b.p),
                sep,
                id: id | e16 | flag,
                ..Point::default()
            };
            c.len += 1;
        }
    }
    (c.len > 0).then_some(c)
}

impl Default for World {
    fn default() -> World {
        World {
            bodies: Vec::new(),
            contacts: Vec::new(),
            last: Vec::new(),
            knocks: Vec::new(),
            mu: MU,
            wedged: true,
        }
    }
}

impl World {
    pub fn add(&mut self, b: Body) -> usize {
        self.bodies.push(b);
        self.bodies.len() - 1
    }

    /// Whether everything that moves is asleep.
    pub fn settled(&self) -> bool {
        self.bodies.iter().all(|b| b.fixed || b.asleep)
    }

    /// Forgets what the solver carried (after bodies are taken out or put back).
    pub fn forget(&mut self) {
        self.contacts.clear();
        self.last.clear();
    }

    /// Takes out the bodies `keep` says no to, keeping the others' order.
    pub fn retain(&mut self, keep: impl Fn(&Body) -> bool) {
        self.bodies.retain(keep);
        self.forget();
    }

    /// Whether a body at this pose would overlap anything (by more than a hair).
    pub fn overlaps(&self, b: &Body) -> bool {
        self.overlaps_except(b, usize::MAX)
    }

    /// The same, leaving body `skip` out (the body itself, moved).
    pub fn overlaps_except(&self, b: &Body, skip: usize) -> bool {
        self.bodies.iter().enumerate().any(|(i, o)| {
            i != skip
                && collide(o, b, i, usize::MAX)
                    .is_some_and(|c| c.pts[..c.len].iter().any(|p| p.sep < -0.003))
        })
    }

    /// One step of `STEP` seconds.
    pub fn step(&mut self) {
        let dt = STEP;
        let n = self.bodies.len();
        // the touches: pairs with at least one body moving
        self.contacts.clear();
        for i in 0..n {
            for j in (i + 1)..n {
                let (bi, bj) = (&self.bodies[i], &self.bodies[j]);
                if !bi.moving() && !bj.moving() {
                    continue;
                }
                if let Some(mut c) = collide(bi, bj, i, j) {
                    c.mu = self.mu;
                    self.contacts.push(c);
                }
            }
        }
        self.wake_touched();
        // forces: gravity and the wind
        for b in self.bodies.iter_mut().filter(|b| b.moving()) {
            b.v[1] -= G * dt;
            b.v = add(b.v, mul(b.force, b.inv_m * dt));
            b.w += b.torque * b.inv_i * dt;
        }
        self.prepare(dt);
        for _ in 0..ITERATIONS {
            for k in 0..self.contacts.len() {
                self.solve(k);
            }
        }
        for b in self.bodies.iter_mut().filter(|b| b.moving()) {
            let s = dot(b.v, b.v).sqrt();
            if !(s.is_finite()) {
                b.v = [0.0; 2];
            } else if s > MAX_V {
                b.v = mul(b.v, MAX_V / s);
            }
            b.w = if b.w.is_finite() {
                b.w.clamp(-MAX_W, MAX_W)
            } else {
                0.0
            };
            b.p = add(b.p, mul(b.v, dt));
            b.a += b.w * dt;
            if b.a.abs() > 1e3 {
                b.a = b.a.rem_euclid(std::f64::consts::TAU);
            }
            let quiet = dot(b.v, b.v) < STILL_V * STILL_V && b.w.abs() < STILL_W;
            b.still = if quiet { b.still + dt } else { 0.0 };
            if b.still > SLEEP_AFTER {
                b.asleep = true;
                b.v = [0.0; 2];
                b.w = 0.0;
            }
            b.force = [0.0; 2];
            b.torque = 0.0;
        }
        std::mem::swap(&mut self.contacts, &mut self.last);
    }

    /// A sleeping stone wakes when what holds it up moves (a moving stone under it, or pressed into it), or
    /// when a moving one knocks it hard: a stone set down on it, or one rolling gently against it, leaves it
    /// where it lies, wedged as a cairn's stones are by the ones in front and behind that a side view
    /// doesn't hold.
    fn wake_touched(&mut self) {
        for k in 0..self.contacts.len() {
            let c = self.contacts[k];
            let (a, b) = (&self.bodies[c.a], &self.bodies[c.b]);
            if a.fixed || b.fixed || a.asleep == b.asleep {
                continue;
            }
            let (mover, sleeper, up) = if a.asleep {
                (b, c.a, mul(c.n, -1.0))
            } else {
                (a, c.b, c.n)
            };
            // (`up`: from the moving stone toward the sleeping one)
            let wake = if up[1] > 0.3 || !self.wedged {
                // it rests on the moving one
                mover.speed() > 0.06 || c.pts[..c.len].iter().any(|p| p.sep < -0.004)
            } else {
                mover.mass() * dot(mover.v, up) > self.bodies[sleeper].mass() * KNOCK_V
            };
            if wake {
                self.bodies[sleeper].wake();
            }
        }
    }

    fn prepare(&mut self, dt: f64) {
        for k in 0..self.contacts.len() {
            let mut c = self.contacts[k];
            let (a, b) = (self.bodies[c.a], self.bodies[c.b]);
            let (ma, ia) = if a.moving() {
                (a.inv_m, a.inv_i)
            } else {
                (0.0, 0.0)
            };
            let (mb, ib) = if b.moving() {
                (b.inv_m, b.inv_i)
            } else {
                (0.0, 0.0)
            };
            let t = [c.n[1], -c.n[0]];
            let old = self.last.iter().find(|o| o.a == c.a && o.b == c.b).copied();
            for p in c.pts[..c.len].iter_mut() {
                let rna = cross(p.ra, c.n);
                let rnb = cross(p.rb, c.n);
                p.mass_n = 1.0 / (ma + mb + ia * rna * rna + ib * rnb * rnb).max(1e-12);
                let rta = cross(p.ra, t);
                let rtb = cross(p.rb, t);
                p.mass_t = 1.0 / (ma + mb + ia * rta * rta + ib * rtb * rtb).max(1e-12);
                p.bias = (-BIAS / dt * (p.sep + SLOP).min(0.0)).min(MAX_PUSH);
                let dv = sub(add(b.v, spin(b.w, p.rb)), add(a.v, spin(a.w, p.ra)));
                let vn = dot(dv, c.n);
                if vn < -0.5 {
                    p.bias = p.bias.max(-BOUNCE * vn);
                }
                // the impulse it had last step, carried on
                if let Some(o) = old {
                    if let Some(q) = o.pts[..o.len].iter().find(|q| q.id == p.id) {
                        p.pn = q.pn;
                        p.pt = q.pt;
                    }
                }
                let imp = add(mul(c.n, p.pn), mul(t, p.pt));
                self.apply(c.a, c.b, p.ra, p.rb, imp);
            }
            self.contacts[k] = c;
        }
    }

    fn apply(&mut self, ia: usize, ib: usize, ra: V2, rb: V2, imp: V2) {
        if self.bodies[ia].moving() {
            let a = &mut self.bodies[ia];
            a.v = sub(a.v, mul(imp, a.inv_m));
            a.w -= a.inv_i * cross(ra, imp);
        }
        if self.bodies[ib].moving() {
            let b = &mut self.bodies[ib];
            b.v = add(b.v, mul(imp, b.inv_m));
            b.w += b.inv_i * cross(rb, imp);
        }
    }

    fn solve(&mut self, k: usize) {
        let mut c = self.contacts[k];
        let t = [c.n[1], -c.n[0]];
        for i in 0..c.len {
            let p = c.pts[i];
            let (a, b) = (&self.bodies[c.a], &self.bodies[c.b]);
            let dv = sub(add(b.v, spin(b.w, p.rb)), add(a.v, spin(a.w, p.ra)));
            // normal: never pulling
            let vn = dot(dv, c.n);
            let d = p.mass_n * (-vn + p.bias);
            let pn = (p.pn + d).max(0.0);
            let dpn = pn - p.pn;
            c.pts[i].pn = pn;
            self.apply(c.a, c.b, p.ra, p.rb, mul(c.n, dpn));
            // friction: within mu of the normal's push
            let (a, b) = (&self.bodies[c.a], &self.bodies[c.b]);
            let dv = sub(add(b.v, spin(b.w, p.rb)), add(a.v, spin(a.w, p.ra)));
            let vt = dot(dv, t);
            let most = c.mu * pn;
            let pt = (p.pt - p.mass_t * vt).clamp(-most, most);
            let dpt = pt - p.pt;
            c.pts[i].pt = pt;
            self.apply(c.a, c.b, p.ra, p.rb, mul(t, dpt));
        }
        self.contacts[k] = c;
    }

    /// The hits of the last step loud enough to hear (a stone landing, a stone rolling into another).
    pub fn listen(&mut self) {
        for c in &self.last {
            let (a, b) = (&self.bodies[c.a], &self.bodies[c.b]);
            for p in &c.pts[..c.len] {
                // a new contact's first push is the landing; a resting one's is its weight
                if p.pn * (1.0 / STEP) > 6.0 * G * a.mass().min(b.mass()) && self.knocks.len() < 32
                {
                    self.knocks.push(Knock {
                        at: add(a.p, p.ra),
                        impulse: p.pn,
                        size: a.shape.r.min(b.shape.r),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(h: f64) -> Shape {
        Shape::new(&[[-h, -h], [h, -h], [h, h], [-h, h]]).unwrap().0
    }

    fn floor(w: &mut World) {
        let s = Shape::new(&[[-5.0, -1.0], [5.0, -1.0], [5.0, 0.0], [-5.0, 0.0]])
            .unwrap()
            .0;
        w.add(Body::fixed(s, [0.0, -0.5], 0.0));
    }

    #[test]
    fn a_stone_dropped_on_the_ground_comes_to_rest_on_it() {
        let mut w = World::default();
        floor(&mut w);
        w.add(Body::stone(square(0.1), [0.0, 0.5], 0.3, 0.15));
        for _ in 0..1200 {
            w.step();
        }
        let b = w.bodies[1];
        assert!(b.asleep, "{b:?}");
        assert!((b.bottom() - 0.0).abs() < 0.01, "{}", b.bottom());
    }

    #[test]
    fn a_stack_of_three_stands_and_an_overhang_falls() {
        let mut w = World::default();
        floor(&mut w);
        for k in 0..3 {
            w.add(Body::stone(
                square(0.1),
                [0.01 * k as f64, 0.1 + 0.2 * k as f64],
                0.0,
                0.15,
            ));
        }
        for _ in 0..1500 {
            w.step();
        }
        assert!(w.settled());
        assert!(w.bodies[3].p[1] > 0.45, "{:?}", w.bodies[3].p);
        // a stone hung two thirds over the edge of the top one falls off
        w.add(Body::stone(square(0.1), [0.15, 0.71], 0.0, 0.15));
        for _ in 0..1500 {
            w.step();
        }
        assert!(w.bodies[4].p[1] < 0.3, "{:?}", w.bodies[4].p);
    }

    #[test]
    fn the_same_drop_rests_the_same_way() {
        let run = || {
            let mut w = World::default();
            floor(&mut w);
            for k in 0..6 {
                w.add(Body::stone(
                    square(0.08 + 0.01 * k as f64),
                    [0.05 * k as f64, 0.3 + 0.3 * k as f64],
                    0.2 * k as f64,
                    0.15,
                ));
            }
            for _ in 0..2000 {
                w.step();
            }
            w.bodies.iter().map(|b| (b.p, b.a)).collect::<Vec<_>>()
        };
        assert_eq!(format!("{:?}", run()), format!("{:?}", run()));
    }
}
