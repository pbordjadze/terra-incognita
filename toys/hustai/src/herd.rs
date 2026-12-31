//! The harem: one stallion, his mares and their foals on the steppe at Hustai, grazing until wolves come
//! out of the birch woods at dusk. Then the mares close into a ring with the foals inside, and the stallion
//! trots round the outside and charges any wolf that comes close (`SOURCES.md`: the Hustai foundation's
//! "impenetrable ring around the foals", San Diego Zoo's "the stallion trots around the circle and
//! charges"). A foal outside the ring is what the wolves look for (`wolves.rs`).
//!
//! The ground is metres: x to the right, z away from the camera, the herd's home at the origin.

use crate::wolves::{Pack, WState};

pub type V = [f64; 2];

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn mul(a: V, k: f64) -> V {
    [a[0] * k, a[1] * k]
}
pub fn len(a: V) -> f64 {
    a[0].hypot(a[1])
}
pub fn norm(a: V) -> V {
    let l = len(a);
    if l < 1e-9 {
        [0.0, 0.0]
    } else {
        mul(a, 1.0 / l)
    }
}
pub fn dist(a: V, b: V) -> f64 {
    len(sub(a, b))
}

/// A small fast generator (xorshift), seeded.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// The rules a switch turns off.
pub const RULES: [&str; 3] = [
    "Mares ring the foals",
    "Stallion charges",
    "Foals stay close",
];
pub const RING: usize = 0;
pub const CHARGE: usize = 1;
pub const CLOSE: usize = 2;

/// The ring's radius (m): six mares nose to tail.
pub const RING_R: f64 = 2.7;
/// How far out the stallion trots round it (m).
pub const PATROL_R: f64 = RING_R + 2.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Stallion,
    Mare,
    Foal,
}

#[derive(Clone, Debug)]
pub struct Horse {
    pub kind: Kind,
    pub p: V,
    pub v: V,
    /// which way the body faces (radians, 0 = +x)
    pub head: f64,
    /// the stride's phase (cycles) and the speed it is taken at, smoothed (m/s)
    pub phase: f64,
    pub speed: f64,
    /// 0 head up .. 1 head down in the grass
    pub graze: f64,
    /// where it is walking to while grazing, and when it next picks somewhere
    pub aim: V,
    pub next: f64,
    /// a foal's mother (an index into the horses)
    pub mother: usize,
    /// a foal cut out by the wolves: off the ground until a new one is born (seconds left)
    pub gone: f64,
    /// a foal being run down: the wolf after it
    pub chased: Option<usize>,
    /// the stallion's charge: the wolf he is after, and how long since he reared
    pub charge: Option<usize>,
    pub rear: f64,
    pub seed: u32,
}

impl Horse {
    fn new(kind: Kind, p: V, seed: u32) -> Horse {
        Horse {
            kind,
            p,
            v: [0.0, 0.0],
            head: (seed as f64 * 2.39).rem_euclid(std::f64::consts::TAU),
            phase: seed as f64 * 0.37,
            speed: 0.0,
            graze: 1.0,
            aim: p,
            next: 0.0,
            mother: 0,
            gone: 0.0,
            chased: None,
            charge: None,
            rear: 9.0,
            seed,
        }
    }
    pub fn here(&self) -> bool {
        self.gone <= 0.0
    }
    /// Walking, trotting, galloping: the top speed and how fast it gets there.
    fn top(&self) -> f64 {
        match self.kind {
            Kind::Foal => 7.0,
            _ => 9.0,
        }
    }
}

/// What the sound hears (one frame's worth).
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a hoof coming down: how hard (0..1), where (pan -1..1), how near (0..1)
    Hoof {
        vel: f32,
        pan: f32,
        near: f32,
        wolf: bool,
    },
    /// the mares' alarm snort as the ring closes
    Snort { pan: f32 },
    /// the stallion's squeal as he reaches a wolf
    Squeal { pan: f32 },
    /// a foal's call (cut out, or back with its mother)
    Whinny { pan: f32, high: bool },
    /// wolves howling in the wood before a raid
    Howl { voices: u8 },
    /// a wolf growling at a finger's touch
    Growl { pan: f32 },
    /// the stallion's hooves and teeth reaching a wolf, and its yelp
    Strike { pan: f32 },
    /// a wolf's yip as it darts in at the ring
    Yip { pan: f32 },
    /// a mare's low nicker to her foal
    Nicker { pan: f32 },
}

pub struct Herd {
    pub horses: Vec<Horse>,
    pub pack: Pack,
    pub on: [bool; 3],
    /// the ring's centre (the foals' middle, followed slowly) and how alarmed the herd is (0..1)
    pub c: V,
    pub alarm: f64,
    /// seconds the herd has seen no wolf near
    quiet: f64,
    /// where something startled the herd, and until when the stallion runs at it
    alert: Option<(V, f64)>,
    pub t: f64,
    pub rng: Rng,
    pub events: Vec<Event>,
    /// where the camera's ground point is, for the pan (x) of a sound
    pub ear: V,
}

/// A place kept on the set the camera sees.
fn clamp_home(p: V) -> V {
    let l = len(p);
    if l > 4.5 {
        mul(p, 4.5 / l)
    } else {
        p
    }
}

/// The harem's members: the stallion first, then the mares, then a foal for each of the first three.
const MARES: usize = 6;
const FOALS: usize = 3;

impl Herd {
    pub fn new(seed: u64) -> Herd {
        let mut rng = Rng::new(seed);
        let mut horses = vec![Horse::new(Kind::Stallion, [1.0, 4.5], 1)];
        for i in 0..MARES {
            let a = i as f64 * 1.05 + rng.signed() * 0.3;
            let r = 2.0 + rng.unit() * 2.5;
            horses.push(Horse::new(
                Kind::Mare,
                [a.cos() * r, a.sin() * r * 0.8],
                10 + i as u32,
            ));
        }
        for i in 0..FOALS {
            let m = 1 + i * 2;
            let mut f = Horse::new(Kind::Foal, add(horses[m].p, [0.9, -0.6]), 30 + i as u32);
            f.mother = m;
            horses.push(f);
        }
        Herd {
            horses,
            pack: Pack::new(),
            on: [true; 3],
            c: [0.0, 0.0],
            alarm: 0.0,
            quiet: 0.0,
            alert: None,
            t: 0.0,
            rng,
            events: Vec::new(),
            ear: [0.0, 0.0],
        }
    }

    pub fn pan(&self, p: V) -> f32 {
        ((p[0] - self.ear[0]) / 9.0).clamp(-1.0, 1.0) as f32
    }
    pub fn near(&self, p: V) -> f32 {
        (1.0 / (1.0 + 0.05 * dist(p, self.ear) * dist(p, self.ear) / 25.0)) as f32
    }

    /// The foals still with the herd.
    fn foals_here(&self) -> impl Iterator<Item = &Horse> {
        self.horses
            .iter()
            .filter(|h| h.kind == Kind::Foal && h.here() && h.chased.is_none())
    }

    /// The middle of the herd (of those here).
    pub fn middle(&self) -> V {
        let mut s = [0.0, 0.0];
        let mut n = 0.0;
        for h in self
            .horses
            .iter()
            .filter(|h| h.here() && h.chased.is_none())
        {
            s = add(s, h.p);
            n += 1.0;
        }
        if n > 0.0 {
            mul(s, 1.0 / n)
        } else {
            [0.0, 0.0]
        }
    }

    /// One step of `dt` seconds.
    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.sense(dt);
        let mut pack = std::mem::take(&mut self.pack);
        pack.run(self, dt);
        self.pack = pack;
        for i in 0..self.horses.len() {
            self.steer(i, dt);
        }
        self.separate(dt);
        for i in 0..self.horses.len() {
            self.stride(i, dt);
        }
        self.births(dt);
        self.talk(dt);
    }

    /// Something startles the herd at `at` (a touch): the mares close the ring round the foals at once
    /// and hold it a while, and the stallion rears and wheels round to face it.
    pub fn startle(&mut self, at: V) {
        self.alarm = 1.0;
        self.quiet = -3.0;
        let m = self.middle();
        self.events.push(Event::Snort { pan: self.pan(m) });
        let d = sub(at, self.c);
        let l = len(d).max(1e-6);
        let reach = l.min(PATROL_R + 2.5);
        self.alert = Some((add(self.c, mul(d, reach / l)), self.t + 2.2));
        let s = &mut self.horses[0];
        if s.here() {
            s.rear = 0.0;
            let d = sub(at, s.p);
            s.head = d[1].atan2(d[0]);
        }
    }

    /// The mares call to their foals now and then, more often while the wolves are about.
    fn talk(&mut self, dt: f64) {
        let rate = 0.03 + 0.05 * self.alarm.min(1.0);
        for i in 0..self.horses.len() {
            let (kind, here, p) = (self.horses[i].kind, self.horses[i].here(), self.horses[i].p);
            if kind == Kind::Mare && here && self.rng.unit() < rate * dt {
                let pan = self.pan(p);
                self.events.push(Event::Nicker { pan });
            }
        }
    }

    /// Wolves near or not: the alarm rises at once and falls after some quiet seconds.
    fn sense(&mut self, dt: f64) {
        let m = self.middle();
        let threat = self
            .pack
            .wolves
            .iter()
            .filter(|w| w.state.hunting())
            .any(|w| dist(w.p, m) < 17.0);
        if threat {
            self.quiet = 0.0;
            if self.alarm < 0.5 {
                self.events.push(Event::Snort { pan: self.pan(m) });
            }
            self.alarm = (self.alarm + dt * 2.5).min(1.0);
        } else {
            self.quiet += dt;
            if self.quiet > 4.0 {
                self.alarm = (self.alarm - dt * 0.3).max(0.0);
            }
        }
        // the ring forms round the foals, its centre following them slowly
        let mut s = [0.0, 0.0];
        let mut n = 0.0;
        for f in self.foals_here() {
            s = add(s, f.p);
            n += 1.0;
        }
        let target = if n > 0.0 { mul(s, 1.0 / n) } else { m };
        // the herd drifts home a little, so the camera keeps it
        let target = add(mul(target, 0.97), mul(m, 0.0));
        let k = 1.0 - (-dt / if self.alarm > 0.5 { 2.5 } else { 0.8 }).exp();
        self.c = add(self.c, mul(sub(target, self.c), k));
    }

    /// Where horse `i` wants to be and how fast, then turns and moves toward it.
    fn steer(&mut self, i: usize, dt: f64) {
        let h = &self.horses[i];
        if !h.here() {
            return;
        }
        let (aim, speed, face) = if let Some(w) = h.chased {
            self.flee_from(i, w)
        } else if self.alarm > 0.2 {
            match h.kind {
                Kind::Mare => self.ring_place(i),
                Kind::Foal => self.foal_alarmed(i),
                Kind::Stallion => self.patrol(i),
            }
        } else {
            self.grazing(i)
        };
        self.go(i, aim, speed, face, dt);
    }

    /// Moves horse `i` toward `aim` at up to `speed`, turning its body (to `face` when it has arrived).
    fn go(&mut self, i: usize, aim: V, speed: f64, face: Option<f64>, dt: f64) {
        let h = &mut self.horses[i];
        let to = sub(aim, h.p);
        let d = len(to);
        // arrive gently: slow down over the last metres
        let want = mul(norm(to), speed.min(d * 1.6).min(h.top()));
        let acc = if speed > 4.0 { 7.0 } else { 3.0 };
        let dv = sub(want, h.v);
        let k = (acc * dt / len(dv).max(1e-9)).min(1.0);
        h.v = add(h.v, mul(dv, k));
        h.p = add(h.p, mul(h.v, dt));
        let sp = len(h.v);
        // a horse turns its body to where it goes; standing, to `face`
        let goal = if sp > 0.35 {
            Some(h.v[1].atan2(h.v[0]))
        } else {
            face
        };
        if let Some(g) = goal {
            let mut dh = (g - h.head).rem_euclid(std::f64::consts::TAU);
            if dh > std::f64::consts::PI {
                dh -= std::f64::consts::TAU;
            }
            let rate = 1.2 + sp * 0.6;
            h.head += dh.clamp(-rate * dt, rate * dt);
        }
        let grazing = self.alarm < 0.2 && sp < 0.3 && h.chased.is_none();
        let g = if grazing { 1.0 } else { 0.0 };
        h.graze += (g - h.graze) * (1.0 - (-dt / 0.6).exp());
    }

    fn grazing(&mut self, i: usize) -> (V, f64, Option<f64>) {
        let t = self.t;
        let m = self.middle();
        let close = self.on[CLOSE];
        let h = &self.horses[i];
        if t >= h.next || dist(h.aim, h.p) > 14.0 {
            let (centre, reach) = match h.kind {
                Kind::Foal if close => (self.horses[h.mother].p, 1.8),
                // foals left to themselves wander and play far from the herd
                Kind::Foal => (m, 11.0),
                Kind::Stallion => (add(m, [0.0, 3.5]), 3.0),
                Kind::Mare => (mul(m, 0.8), 6.5),
            };
            let a = self.rng.unit() * std::f64::consts::TAU;
            let r = reach * self.rng.unit().sqrt();
            let pace = if h.kind == Kind::Foal { 3.0 } else { 6.0 };
            let next = t + self.rng.range(pace, pace * 2.0);
            let h = &mut self.horses[i];
            h.aim = add(centre, [a.cos() * r, a.sin() * r * 0.8]);
            h.next = next;
        }
        let h = &self.horses[i];
        let pace = if h.kind == Kind::Foal && !close {
            2.6
        } else {
            0.9
        };
        (h.aim, pace, None)
    }

    /// A mare's place on the ring: the slot in her own direction from the centre, so none cross.
    fn ring_place(&self, i: usize) -> (V, f64, Option<f64>) {
        let h = &self.horses[i];
        if !self.on[RING] {
            // no ring: every mare for herself, away from the nearest wolf
            return self.scatter(i);
        }
        let mut order: Vec<(f64, usize)> = self
            .horses
            .iter()
            .enumerate()
            .filter(|(_, m)| m.kind == Kind::Mare && m.here())
            .map(|(j, m)| {
                let d = sub(m.p, self.c);
                (d[1].atan2(d[0]) + j as f64 * 1e-6, j)
            })
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = order.len().max(1) as f64;
        let k = order.iter().position(|o| o.1 == i).unwrap_or(0) as f64;
        // the slots turn as one so that the ring keeps its first mare's angle
        let base = order.first().map(|o| o.0).unwrap_or(0.0);
        let a = base + k * std::f64::consts::TAU / n;
        let aim = add(self.c, [a.cos() * RING_R, a.sin() * RING_R]);
        // standing on the ring, side on: nose to tail round it
        let face = a + std::f64::consts::FRAC_PI_2;
        let speed = if dist(h.p, aim) > 1.5 { 4.5 } else { 1.5 };
        (aim, speed, Some(face))
    }

    fn scatter(&self, i: usize) -> (V, f64, Option<f64>) {
        let h = &self.horses[i];
        let m = self.middle();
        match self.pack.nearest(h.p) {
            // each runs from the wolf on her heels, but a herd stays a herd: back toward the others
            Some((w, d)) if d < 7.0 => {
                let away = norm(sub(h.p, w));
                (clamp_home(add(m, mul(away, 3.0))), 5.5, None)
            }
            _ => (clamp_home(m), 1.5, None),
        }
    }

    fn foal_alarmed(&self, i: usize) -> (V, f64, Option<f64>) {
        let h = &self.horses[i];
        if !self.on[RING] {
            // no ring to run into: it keeps to its mother's flank, slower than her
            let m = &self.horses[h.mother];
            return (add(m.p, mul(norm(m.v), -1.4)), 5.0, None);
        }
        let k = (h.seed % 3) as f64;
        let a = k * 2.1 + self.t * 0.1;
        let aim = add(self.c, [a.cos() * 0.7, a.sin() * 0.7]);
        let speed = if dist(h.p, aim) > 1.0 { 5.5 } else { 0.8 };
        (aim, speed, None)
    }

    /// The stallion: round the ring at a trot, or charging the nearest wolf that comes close.
    fn patrol(&mut self, i: usize) -> (V, f64, Option<f64>) {
        // startled: he runs out at whatever it was
        if let Some((at, until)) = self.alert {
            if self.t < until {
                return (at, 7.0, None);
            }
            self.alert = None;
        }
        if !self.on[CHARGE] {
            // he stands with the mares, head up, and lets the wolves be
            let h = &self.horses[i];
            let d = sub(h.p, self.c);
            let a = d[1].atan2(d[0]);
            let aim = add(self.c, [a.cos() * (RING_R + 1.3), a.sin() * (RING_R + 1.3)]);
            return (aim, 3.0, Some(a + std::f64::consts::FRAC_PI_2));
        }
        if let Some(w) = self.horses[i].charge {
            let wolf = &self.pack.wolves[w];
            // a nearer wolf at the ring takes his attention from a farther one
            let nearer = self
                .pack
                .nearest_hunter(self.c)
                .is_some_and(|(n, d)| n != w && d + 3.0 < dist(wolf.p, self.c));
            let gave_up = nearer || !wolf.state.hunting() || dist(wolf.p, self.c) > PATROL_R + 5.5;
            if !gave_up {
                let lead = add(wolf.p, mul(wolf.v, 0.3));
                return (lead, 9.0, None);
            }
            self.horses[i].charge = None;
        }
        let h = &self.horses[i];
        let d = sub(h.p, self.c);
        let mut a = d[1].atan2(d[0]);
        // the nearest hunting wolf inside his reach: he goes for it
        if let Some((w, wd)) = self.pack.nearest_hunter(self.c) {
            // (not one between the herd and the lens: he runs at the wolves where he is seen)
            let seen = self.pack.wolves[w].p[1] > self.c[1] - 8.0;
            if wd < PATROL_R + 5.0 && h.rear > 1.2 && seen {
                self.horses[i].charge = Some(w);
                return (self.pack.wolves[w].p, 9.0, None);
            }
        }
        a += 0.9;
        let aim = add(self.c, [a.cos() * PATROL_R, a.sin() * PATROL_R]);
        (aim, 3.6, None)
    }

    fn flee_from(&self, i: usize, w: usize) -> (V, f64, Option<f64>) {
        let h = &self.horses[i];
        let wolf = &self.pack.wolves[w];
        let away = norm(sub(h.p, wolf.p));
        (add(h.p, mul(away, 8.0)), 6.4, None)
    }

    /// Bodies don't overlap: a push apart between any two closer than their sizes.
    fn separate(&mut self, dt: f64) {
        let n = self.horses.len();
        for i in 0..n {
            if !self.horses[i].here() {
                continue;
            }
            for j in i + 1..n {
                if !self.horses[j].here() {
                    continue;
                }
                let (a, b) = (&self.horses[i], &self.horses[j]);
                let small = a.kind == Kind::Foal || b.kind == Kind::Foal;
                let room = if small { 1.05 } else { 1.55 };
                let d = sub(a.p, b.p);
                let l = len(d);
                if l < room && l > 1e-6 {
                    let push = mul(d, (room - l) / l * (dt * 4.0).min(0.5));
                    self.horses[i].p = add(self.horses[i].p, push);
                    self.horses[j].p = sub(self.horses[j].p, push);
                }
            }
        }
    }

    /// The stride's phase moves on with the speed, and each hoof that comes down is heard.
    fn stride(&mut self, i: usize, dt: f64) {
        let (p, before, after, vel) = {
            let h = &mut self.horses[i];
            if !h.here() {
                return;
            }
            let sp = len(h.v);
            h.speed += (sp - h.speed) * (1.0 - (-dt / 0.25).exp());
            h.rear += dt;
            let small = if h.kind == Kind::Foal { 1.35 } else { 1.0 };
            let f = (0.5 + 0.2 * h.speed).min(2.3) * small;
            let before = h.phase;
            if h.speed > 0.12 {
                h.phase += f * dt;
            }
            let w = if h.kind == Kind::Foal { 0.4 } else { 1.0 };
            (h.p, before, h.phase, (0.2 + h.speed / 7.0).min(1.0) * w)
        };
        // two hooves a half stride (the gaits' pairs heard as one)
        if (before * 2.0).floor() != (after * 2.0).floor() && vel > 0.03 {
            let e = Event::Hoof {
                vel: vel as f32,
                pan: self.pan(p),
                near: self.near(p),
                wolf: false,
            };
            self.events.push(e);
        }
    }

    /// A foal the wolves took is gone; after a quiet while a new one is born beside its mother.
    fn births(&mut self, dt: f64) {
        let calm = self.alarm < 0.05;
        for i in 0..self.horses.len() {
            if self.horses[i].here() {
                continue;
            }
            if calm {
                self.horses[i].gone -= dt;
            }
            if self.horses[i].gone <= 0.0 {
                let m = self.horses[i].mother;
                let at = add(self.horses[m].p, [0.8, -0.5]);
                let h = &mut self.horses[i];
                h.p = at;
                h.v = [0.0, 0.0];
                h.aim = at;
                h.chased = None;
                h.gone = 0.0;
                let pan = self.pan(at);
                self.events.push(Event::Whinny { pan, high: true });
            }
        }
    }

    /// A foal run down: off the ground, a new one in time.
    pub fn take(&mut self, i: usize) {
        let pan = self.pan(self.horses[i].p);
        self.events.push(Event::Whinny { pan, high: true });
        let h = &mut self.horses[i];
        h.gone = 14.0;
        h.chased = None;
    }

    /// The hunters the horses see (for the pose of their heads).
    pub fn watching(&self, p: V) -> Option<V> {
        self.pack
            .wolves
            .iter()
            .filter(|w| w.state != WState::Off)
            .map(|w| w.p)
            .min_by(|a, b| dist(*a, p).total_cmp(&dist(*b, p)))
    }
}
