//! The flytraps' visitors. Most of what a wild flytrap catches walks in: ants, spiders, small beetles
//! (Youngsteadt et al. 2018, at the Green Swamp); flies land now and then; the sweat bees that pollinate it
//! work the flowers on their tall stalk, out of the traps' reach, and are almost never caught. Each walks
//! with a little randomness, drawn to the nectar along the traps' rims; a foot that bends a trigger hair
//! touches it. Shut in, a small one may slip out between the teeth (Darwin 1875); a bigger one struggles,
//! and its struggling is what the trap counts.

use crate::scene::{self, V3};
use crate::trap::{self, Trap, HAIRS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ant,
    Spider,
    Beetle,
    Fly,
    Bee,
}

impl Kind {
    /// Body length (cm), walking speed (cm/s), how likely it is to slip out of a loosely shut trap.
    pub fn size(self) -> f32 {
        match self {
            Kind::Ant => 0.72,
            Kind::Spider => 1.0,
            Kind::Beetle => 1.1,
            Kind::Fly => 0.9,
            Kind::Bee => 0.9,
        }
    }
    fn speed(self) -> f32 {
        match self {
            Kind::Ant => 1.1,
            Kind::Spider => 0.75,
            Kind::Beetle => 0.45,
            Kind::Fly => 0.6,
            Kind::Bee => 0.5,
        }
    }
    fn slips(self) -> f32 {
        match self {
            Kind::Ant => 0.85,
            Kind::Fly => 0.35,
            Kind::Spider => 0.05,
            Kind::Beetle => 0.3,
            Kind::Bee => 0.5,
        }
    }
}

/// Where a bug is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    /// On the sand at (x, z).
    Ground { x: f32, z: f32 },
    /// Along trap `trap`'s petiole, `u` from the heart (0) to the trap (1).
    Petiole { trap: usize, u: f32 },
    /// On a lobe's inner face (or inside the shut trap).
    Lobe {
        trap: usize,
        lobe: usize,
        s: f32,
        rho: f32,
    },
    /// Squeezing out between the teeth, `u` of the way from inside to free.
    Slipping {
        trap: usize,
        lobe: usize,
        s: f32,
        u: f32,
    },
    /// Flying.
    Air { p: V3, v: V3 },
    /// At the flowers (the bee), circling `a`.
    Flower { a: f32 },
}

pub struct Bug {
    pub kind: Kind,
    pub on: On,
    /// Heading on its surface (radians; on a lobe, 0 along +s).
    pub heading: f32,
    pub speed: f32,
    /// The legs' stride, advancing with distance walked.
    pub gait: f32,
    /// Walking (else pausing), until when.
    pub walking: bool,
    pub until: f32,
    /// Leaving the plant (heading back to the ground and away).
    pub leaving: bool,
    /// Shut in a trap: its next struggle; dead (digested); a dry husk.
    pub caught: bool,
    pub next_struggle: f32,
    pub dead: bool,
    pub husk: bool,
    /// The hair it is standing on, so one step is one touch.
    pub on_hair: Option<(usize, usize, usize)>,
    /// Gone off the screen, to be dropped.
    pub gone: bool,
    /// Fading out (a husk blown off), 1 → 0.
    pub fade: f32,
    /// The trap it is making for.
    pub goal: usize,
    /// A place on its lobe (s, ρ) it walks straight for, if any (the opening's spider, to its hair).
    pub aim: Option<[f32; 2]>,
}

/// A touch a bug gave: trap, lobe, hair.
pub type Touch = (usize, usize, usize);

pub struct Rng(pub u32);

impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

impl Bug {
    pub fn new(kind: Kind, on: On, goal: usize) -> Bug {
        Bug {
            kind,
            on,
            heading: 0.0,
            speed: kind.speed(),
            gait: 0.0,
            walking: true,
            until: 0.0,
            leaving: false,
            caught: false,
            next_struggle: 0.0,
            dead: false,
            husk: false,
            on_hair: None,
            gone: false,
            fade: 1.0,
            goal,
            aim: None,
        }
    }

    /// Where it is, which way it faces and which way is up for it.
    pub fn place(&self, traps: &[Trap], t: f32) -> (V3, V3, V3) {
        match self.on {
            On::Ground { x, z } => (
                [x, 0.04, z],
                [self.heading.sin(), 0.0, -self.heading.cos()],
                [0.0, 1.0, 0.0],
            ),
            On::Petiole { trap, u } => {
                let leaf = &traps[trap].leaf;
                let a = leaf.heart;
                let b = leaf.neck();
                let p = scene::add(scene::mul(a, 1.0 - u), scene::mul(b, u));
                let p = scene::add(p, [0.0, 0.12 + 0.05 * (u * 3.0).sin(), 0.0]);
                let f = scene::norm(scene::sub(b, a));
                let f = if self.leaving { scene::mul(f, -1.0) } else { f };
                (p, f, [0.0, 1.0, 0.0])
            }
            On::Lobe { trap, lobe, s, rho } => {
                let tr = &traps[trap];
                let fr = tr.frame();
                let (p, n) = tr.lobe_point(&fr, lobe, s, rho);
                let (p2, _) = tr.lobe_point(
                    &fr,
                    lobe,
                    (s + 0.05 * self.heading.cos()).clamp(-1.0, 1.0),
                    (rho + 0.05 * self.heading.sin()).clamp(0.0, 1.0),
                );
                let f = scene::norm(scene::sub(p2, p));
                (scene::madd(p, n, 0.06), f, n)
            }
            On::Slipping { trap, lobe, s, u } => {
                let tr = &traps[trap];
                let fr = tr.frame();
                let (inside, n) = tr.lobe_point(&fr, lobe, s, 0.7);
                let (rim, _) = tr.lobe_point(&fr, lobe, s, 1.0);
                // out past the teeth's tips, then down the trap's outside
                let free = scene::madd(scene::madd(rim, fr.u, 0.35), n, -0.25);
                let p = if u < 0.6 {
                    let k = u / 0.6;
                    scene::add(scene::mul(inside, 1.0 - k), scene::mul(rim, k))
                } else {
                    let k = (u - 0.6) / 0.4;
                    scene::add(scene::mul(rim, 1.0 - k), scene::mul(free, k))
                };
                let f = scene::norm(scene::sub(free, inside));
                (p, f, n)
            }
            On::Air { p, v } => (p, scene::norm(v), [0.0, 1.0, 0.0]),
            On::Flower { a } => {
                let c = crate::FLOWERS;
                let bob = (t * 7.0).sin() * 0.15;
                (
                    [
                        c[0] + 1.3 * a.cos(),
                        c[1] + 0.4 + bob + 0.3 * (a * 2.0).sin(),
                        c[2] + 0.8 * a.sin(),
                    ],
                    [-a.sin(), 0.0, a.cos()],
                    [0.0, 1.0, 0.0],
                )
            }
        }
    }

    /// Whether it has wings to leave by.
    pub fn flier(&self) -> bool {
        matches!(self.kind, Kind::Fly | Kind::Bee)
    }

    pub fn flying(&self) -> bool {
        matches!(self.on, On::Air { .. } | On::Flower { .. })
    }
}

/// Ground beyond which a bug is off the screen.
const EDGE_X: f32 = 13.0;

/// Walks every bug a step; returns the hairs touched.
pub fn step(bugs: &mut [Bug], traps: &[Trap], rng: &mut Rng, t: f32, dt: f32) -> Vec<Touch> {
    let mut touches = Vec::new();
    for b in bugs.iter_mut() {
        if b.gone || b.dead {
            continue;
        }
        if b.husk {
            continue;
        }
        if !b.flying() && t > b.until {
            // walk a while, pause a while: ants hardly pause, spiders often
            let pause = match b.kind {
                Kind::Ant => 0.12,
                Kind::Spider => 0.45,
                Kind::Beetle => 0.3,
                _ => 0.35,
            };
            b.walking = b.caught || rng.f() > pause;
            b.until = t + rng.range(0.4, 1.6);
        }
        match b.on {
            On::Ground { x, z } => ground(b, traps, rng, x, z, dt),
            On::Petiole { trap, u } => petiole(b, traps, trap, u, dt),
            On::Lobe { trap, lobe, s, rho } => {
                if let Some(tc) = lobe_walk(b, traps, rng, t, dt, (trap, lobe, s, rho)) {
                    touches.push(tc);
                }
            }
            On::Slipping { trap, lobe, s, u } => {
                let u = u + dt / 1.6;
                if u >= 1.0 {
                    let fr = traps[trap].frame();
                    let (rim, _) = traps[trap].lobe_point(&fr, lobe, s, 1.0);
                    b.on = On::Ground {
                        x: rim[0],
                        z: rim[2],
                    };
                    b.caught = false;
                    b.leaving = true;
                    b.heading = if rim[0] < 0.0 { -1.6 } else { 1.6 };
                    b.speed = b.kind.speed() * 1.5;
                } else {
                    b.on = On::Slipping { trap, lobe, s, u };
                }
            }
            On::Air { p, v } => fly(b, traps, rng, t, dt, p, v),
            On::Flower { a } => {
                b.on = On::Flower {
                    a: a + dt * (0.6 + 0.4 * (t * 0.5).sin()),
                };
            }
        }
    }
    touches
}

fn ground(b: &mut Bug, traps: &[Trap], rng: &mut Rng, x: f32, z: f32, dt: f32) {
    let goal = &traps[b.goal.min(traps.len() - 1)];
    let heart = goal.leaf.heart;
    if !b.leaving {
        // steer for the heart of the goal's rosette, wandering
        let want = (heart[0] - x).atan2(-(heart[2] - z));
        let mut d = want - b.heading;
        while d > std::f32::consts::PI {
            d -= std::f32::consts::TAU;
        }
        while d < -std::f32::consts::PI {
            d += std::f32::consts::TAU;
        }
        b.heading += d * (dt * 1.5).min(1.0) + rng.range(-1.0, 1.0) * dt * 2.0;
        let dist = ((heart[0] - x).powi(2) + (heart[2] - z).powi(2)).sqrt();
        if dist < 0.5 && goal.grown > 0.9 {
            b.on = On::Petiole {
                trap: b.goal,
                u: 0.0,
            };
            return;
        }
    } else {
        b.heading += rng.range(-1.0, 1.0) * dt * 1.5;
    }
    let v = if b.walking { b.speed } else { 0.0 };
    let (nx, nz) = (x + b.heading.sin() * v * dt, z - b.heading.cos() * v * dt);
    b.gait += v * dt / b.kind.size();
    if nx.abs() > EDGE_X || !(-8.0..=30.0).contains(&nz) {
        b.gone = true;
    }
    b.on = On::Ground { x: nx, z: nz };
}

fn petiole(b: &mut Bug, traps: &[Trap], trap: usize, u: f32, dt: f32) {
    let len = traps[trap].leaf.petiole.max(0.5);
    let v = if b.walking { b.speed } else { 0.0 };
    b.gait += v * dt / b.kind.size();
    if b.leaving {
        let u = u - v * dt / len;
        if u <= 0.0 {
            let h = traps[trap].leaf.heart;
            b.on = On::Ground { x: h[0], z: h[2] };
            b.heading = traps[trap].leaf.heading + std::f32::consts::PI * 0.8;
        } else {
            b.on = On::Petiole { trap, u };
        }
    } else {
        let u = u + v * dt / len;
        if u >= 1.0 {
            if traps[trap].is_open() {
                b.on = On::Lobe {
                    trap,
                    lobe: (b.gait as usize) & 1,
                    s: -0.92,
                    rho: 0.15,
                };
                b.heading = 0.2;
            } else {
                // shut: nothing for it here; back down and on to another
                b.leaving = true;
                b.on = On::Petiole { trap, u: 1.0 };
            }
        } else {
            b.on = On::Petiole { trap, u };
        }
    }
}

/// Shut in: struggle against the walls, now and then bending a hair.
fn struggle(b: &mut Bug, rng: &mut Rng, t: f32, dt: f32, trap: usize) -> Option<Touch> {
    if t >= b.next_struggle && !b.dead {
        b.next_struggle = t + rng.range(0.9, 2.1);
        let hair = (rng.f() * 3.0) as usize % 3;
        let lobe = (rng.f() * 2.0) as usize % 2;
        b.heading = rng.range(0.0, std::f32::consts::TAU);
        b.gait += 2.0;
        return Some((trap, lobe, hair));
    }
    b.gait += dt * 3.0;
    None
}

/// Where a walker on a lobe turns: out toward the rim's nectar, at a hair it aims for, or home.
fn steer(b: &mut Bug, rng: &mut Rng, dt: f32, (s, rho): (f32, f32), (half_l, w): (f32, f32)) {
    // nectar along the rim draws them outward; the hairs sit in the middle
    let rim_pull = if rho < 0.78 { 1.3 } else { -0.1 };
    let out_dir = std::f32::consts::FRAC_PI_2;
    let d = (out_dir - b.heading)
        .sin()
        .atan2((out_dir - b.heading).cos());
    b.heading += d * rim_pull * dt + rng.range(-1.0, 1.0) * dt * 3.0;
    if let Some(a) = b.aim {
        b.heading = ((a[1] - rho) * w).atan2((a[0] - s) * half_l);
        b.walking = true;
    }
    if b.leaving {
        // back toward the hinge's end and the petiole
        let want = (-0.1f32).atan2(-1.0);
        b.heading += (want - b.heading).sin() * dt * 3.0;
    }
}

fn lobe_walk(
    b: &mut Bug,
    traps: &[Trap],
    rng: &mut Rng,
    t: f32,
    dt: f32,
    at: (usize, usize, f32, f32),
) -> Option<Touch> {
    let (trap, lobe, mut s, mut rho) = at;
    let tr = &traps[trap];
    let half_l = 0.5 * tr.leaf.length;
    let w = tr.leaf.width;
    if b.caught {
        return struggle(b, rng, t, dt, trap);
    }
    if !tr.is_open() {
        return None;
    }
    if b.kind == Kind::Fly && t > b.until + 3.0 && rng.f() < dt * 0.25 {
        // a fly that has walked a while takes off again
        let (p, _, n) = b.place(traps, t);
        b.on = On::Air {
            p,
            v: scene::add(scene::mul(n, 6.0), [rng.range(-6.0, 6.0), 4.0, 0.0]),
        };
        return None;
    }
    let v = if b.walking { b.speed } else { 0.0 };
    steer(b, rng, dt, (s, rho), (half_l, w));
    let rmax = trap::lobe_rim(s).max(0.2);
    s += b.heading.cos() * v * dt / half_l;
    rho += b.heading.sin() * v * dt / (w * rmax);
    b.gait += v * dt / b.kind.size();
    if rho > 0.97 {
        rho = 0.97;
        b.heading = -b.heading;
    }
    if rho < 0.04 {
        rho = 0.04;
        b.heading = -b.heading;
    }
    if s.abs() > 0.93 {
        if b.leaving && s < 0.0 {
            b.on = On::Petiole { trap, u: 1.0 };
            return None;
        }
        s = s.clamp(-0.93, 0.93);
        b.heading = std::f32::consts::PI - b.heading;
    }
    // most visits end with nectar and no capture (Davis et al. 2019: low capture rates in the Green Swamp)
    if rng.f() < dt * 0.09 {
        b.leaving = true;
    }
    b.on = On::Lobe { trap, lobe, s, rho };
    // a foot on a hair: one touch as it steps on, none while it stands
    let mut on = None;
    for (i, h) in HAIRS.iter().enumerate() {
        let ds = (s - h[0]) * half_l;
        let dr = (rho - h[1]) * w * trap::lobe_rim(h[0]);
        let reach = 0.5 * b.kind.size() + 0.05;
        if ds * ds + dr * dr < reach * reach * 0.36 {
            on = Some((trap, lobe, i));
        }
    }
    let touched = (on.is_some() && on != b.on_hair && b.walking)
        .then_some(on)
        .flatten();
    b.on_hair = on;
    touched
}

fn fly(b: &mut Bug, traps: &[Trap], rng: &mut Rng, t: f32, dt: f32, p: V3, v: V3) {
    let goal = &traps[b.goal.min(traps.len() - 1)];
    let fr = goal.frame();
    let mut v = v;
    if !b.leaving && goal.is_open() {
        // home on the goal trap's rim, zigzagging as flies do
        let (target, _) = goal.lobe_point(&fr, b.goal & 1, 0.2, 0.92);
        let to = scene::sub(target, p);
        let dist = scene::dot(to, to).sqrt();
        if dist < 0.25 {
            b.on = On::Lobe {
                trap: b.goal,
                lobe: b.goal & 1,
                s: 0.2,
                rho: 0.92,
            };
            b.until = t + rng.range(2.0, 5.0);
            b.heading = -1.4;
            return;
        }
        let want = scene::mul(scene::norm(to), (dist * 3.0).clamp(1.5, 14.0));
        v = scene::add(v, scene::mul(scene::sub(want, v), (dt * 2.5).min(1.0)));
        v = scene::add(
            v,
            [
                rng.range(-1.0, 1.0) * 40.0 * dt,
                rng.range(-1.0, 1.0) * 25.0 * dt,
                rng.range(-1.0, 1.0) * 30.0 * dt,
            ],
        );
    } else {
        b.leaving = true;
        v = scene::add(v, [rng.range(-1.0, 1.0) * 20.0 * dt, 8.0 * dt, 0.0]);
    }
    let p = scene::madd(p, v, dt);
    b.gait += dt * 30.0;
    if p[0].abs() > 16.0 || p[1] > 18.0 || p[2] < -15.0 || p[2] > 40.0 {
        b.gone = true;
    }
    b.on = On::Air { p, v };
}

/// The trap `trap` snapped: what was on its lobes is shut in, or (on the rim) knocked away.
pub fn snapped(
    bugs: &mut [Bug],
    traps: &[Trap],
    trap: usize,
    rng: &mut Rng,
    t: f32,
) -> Option<usize> {
    let mut caught = None;
    for (i, b) in bugs.iter_mut().enumerate() {
        if let On::Lobe { trap: tr, rho, .. } = b.on {
            // a husk left from the last meal (or anything gone) isn't prey
            if tr != trap || b.caught || b.husk || b.dead || b.gone {
                continue;
            }
            if rho > 0.9 || caught.is_some() {
                // on the rim as the lobes swing: flung off, or away on the wing
                b.leaving = true;
                b.on = if b.flier() {
                    let (p, _, n) = b.place(traps, t);
                    On::Air {
                        p,
                        v: scene::add(scene::mul(n, 7.0), [rng.range(-5.0, 5.0), 6.0, -2.0]),
                    }
                } else {
                    On::Petiole { trap, u: 1.0 }
                };
                continue;
            }
            b.caught = true;
            b.next_struggle = t + rng.range(0.6, 1.4);
            caught = Some(i);
        }
    }
    caught
}

/// A loosely shut trap's prey may slip out between the teeth: true if it did.
pub fn try_slip(b: &mut Bug, rng: &mut Rng, teeth: bool, dt: f32) -> bool {
    if !b.caught || b.dead {
        return false;
    }
    let chance = if teeth { b.kind.slips() } else { 0.0 };
    // most that get out do so in the first seconds
    if rng.f() < chance * dt * 0.6 {
        if let On::Lobe { trap, lobe, s, .. } = b.on {
            b.on = On::Slipping {
                trap,
                lobe,
                s: s.clamp(-0.6, 0.6),
                u: 0.0,
            };
            return true;
        }
    }
    false
}
