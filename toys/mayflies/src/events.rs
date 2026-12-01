//! What comes for the flies: a fish rising out of the river to snap one (asp and chub take insects off
//! the surface; any predatory fish, as the sources say), a gull swooping through them, and the finger's
//! shade on the water, under which they lose the river's shine and climb (Kriska's water-seeking flight)
//! and before which the females flying upstream stop and come down to lay (his bridge finding). These
//! run on the real clock, not the evening's.

use crate::evening::{hash, lerp, smooth, Rng};
use crate::swarm::{Form, Swarm};
use crate::view::View;

/// A fish's leap, a gull's pass, a ring alone (the fish switched off): seconds.
pub const FISH_S: f64 = 1.25;
pub const GULL_S: f64 = 1.7;
/// How long their rings spread after (s).
pub const RINGS_S: f64 = 3.2;
const MAX: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Fish,
    Gull,
    Plop,
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub what: What,
    pub t0: f64,
    /// Where (world): a fish's leap's middle at the water, a gull's lowest point.
    pub at: [f64; 3],
    /// +1 leaping or flying to the right.
    pub dir: f64,
    pub target: Option<usize>,
    pub snapped: bool,
    pub key: u64,
}

impl Event {
    pub fn age(&self, t: f64) -> f64 {
        t - self.t0
    }
    fn alive(&self, t: f64) -> bool {
        let a = self.age(t);
        a >= 0.0
            && a < match self.what {
                What::Gull => GULL_S,
                _ => FISH_S + RINGS_S,
            }
    }
    /// The fish's leap, 0..1 (past 1 it's back under).
    pub fn leap(&self, t: f64) -> f64 {
        self.age(t) / FISH_S
    }
    /// Where the fish is (its head's way, its body's turn) at leap u.
    pub fn fish_at(&self, u: f64) -> ([f64; 3], f64) {
        let half = 0.32;
        let x = self.at[0] + self.dir * half * (2.0 * u - 1.0);
        let y = 0.42 * (1.0 - (2.0 * u - 1.0).powi(2)) - 0.08;
        let slope = -0.42 * 4.0 * (2.0 * u - 1.0) / (2.0 * half);
        ([x, y, self.at[2]], slope.atan())
    }
    /// The gull: where it is at pass u (0..1), from up one side, down through the point, up the other.
    pub fn gull_at(&self, u: f64) -> [f64; 3] {
        let k = 2.0 * u - 1.0;
        [
            self.at[0] - self.dir * 4.5 * k,
            self.at[1] + 2.6 * k * k,
            self.at[2] + 1.5 * k,
        ]
    }
}

/// The finger's shade on the water: where (world x, z), how wide (m) and how strong (0..1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Shade {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub k: f64,
}

impl Shade {
    /// A fly's place with the shade on it: over the shade they climb, seeking the river; females on their
    /// way upstream stop at its downstream edge and come down to lay.
    pub fn bend(
        &self,
        i: usize,
        p: [f64; 3],
        form: Form,
        upstream: bool,
    ) -> ([f64; 3], Option<f64>) {
        if self.k <= 0.001 || !matches!(form, Form::Flying { .. }) {
            return (p, None);
        }
        let near_z = smooth(self.r * 2.2, self.r * 1.0, (p[2] - self.z).abs());
        let edge = self.x - self.r;
        if upstream && p[0] > edge - 0.5 && near_z > 0.0 {
            let past = (p[0] - edge).max(0.0);
            let k = self.k * near_z;
            let held = [
                lerp(p[0], edge - 0.3 * hash(i as u64, 3), k),
                lerp(
                    p[1],
                    0.15 + 0.6 * hash(i as u64, 4),
                    k * smooth(0.0, 3.0, past),
                ),
                p[2],
            ];
            let laying = (k * smooth(0.5, 4.0, past) > 0.5).then(|| (past * 0.7).fract());
            return (held, laying);
        }
        let d = ((p[0] - self.x).powi(2) + (p[2] - self.z).powi(2) * 0.5).sqrt();
        let w = self.k * smooth(self.r * 1.25, self.r * 0.45, d);
        let climb = w * (15.0 + 15.0 * hash(i as u64, 9));
        ([p[0], p[1] + climb * w, p[2]], None)
    }
}

pub struct Events {
    pub list: Vec<Event>,
    rng: Rng,
    next_key: u64,
    /// When the next fish rises by itself (s).
    next_rise: f64,
}

impl Events {
    pub fn new() -> Events {
        Events {
            list: Vec::new(),
            rng: Rng::new(0xF15),
            next_key: 1,
            next_rise: 1.2,
        }
    }

    fn push(&mut self, mut e: Event) {
        self.list.retain(|x| x.alive(e.t0));
        if self.list.len() >= MAX {
            self.list.remove(0);
        }
        e.key = self.next_key;
        self.next_key += 1;
        self.list.push(e);
    }

    /// A tap on the water: a fish rises there, to the nearest fly low over it (or only a ring, with no fish).
    pub fn tap_water(
        &mut self,
        swarm: &Swarm,
        s: f64,
        t: f64,
        (x, z): (f64, f64),
        fish: bool,
        view: &View,
    ) {
        let target = if fish {
            nearest(swarm, s, [x, 0.3, z], 2.0 + z * 0.08, view)
        } else {
            None
        };
        let at = target
            .and_then(|i| swarm.pose(i, s, view))
            .map_or([x, 0.0, z], |p| [p.p[0], 0.0, p.p[2]]);
        let dir = if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
        self.push(Event {
            what: if fish { What::Fish } else { What::Plop },
            t0: t,
            at,
            dir,
            target,
            snapped: false,
            key: 0,
        });
    }

    /// A tap in the air: a gull swoops through the point, taking the fly nearest it on the screen.
    pub fn tap_air(&mut self, swarm: &Swarm, s: f64, t: f64, pt: [f64; 2], view: &View) {
        let at = view.at_depth(pt, 7.0);
        let mut best = None;
        let mut bd = 110.0;
        for i in 0..swarm.flies.len() {
            if let Some(p) = swarm.pose(i, s, view) {
                if let Some((q, _)) = view.project(p.p) {
                    let d = (q[0] - pt[0]).hypot(q[1] - pt[1]);
                    if d < bd {
                        bd = d;
                        best = Some(i);
                    }
                }
            }
        }
        let dir = if pt[0] < view.cx { 1.0 } else { -1.0 };
        self.push(Event {
            what: What::Gull,
            t0: t,
            at: [at[0], at[1].max(0.6), at[2]],
            dir,
            target: best,
            snapped: false,
            key: 0,
        });
    }

    /// A fish rising by itself to a fly low over the water, now and then, more often the thicker they are.
    fn rise(&mut self, swarm: &Swarm, s: f64, t: f64, low: usize, view: &View) -> u32 {
        if !swarm.on[crate::swarm::FISH] || low <= 8 || t < self.next_rise {
            return 0;
        }
        let rate = 0.9 + 1.4 * (low as f64 / 300.0).min(1.0);
        self.next_rise = t + (-self.rng.f().max(1e-6).ln()) / rate;
        let n = swarm.flies.len();
        for _ in 0..12 {
            let i = (self.rng.f() * n as f64) as usize % n;
            let Some(p) = swarm.pose(i, s, view) else {
                continue;
            };
            let seen = view
                .project(p.p)
                .is_some_and(|(q, _)| view.on_screen(q, -20.0));
            if p.p[1] < 0.7 && p.p[2] > 2.5 && p.p[2] < 30.0 && seen {
                self.tap_water(swarm, s, t, (p.p[0], p.p[2]), true, view);
                return 1;
            }
        }
        0
    }

    /// Fish rising by themselves where the flies are thick over the water; the snaps.
    /// Returns what happened this frame for the sound: (fish leapt, a fly taken).
    pub fn update(
        &mut self,
        swarm: &mut Swarm,
        s: f64,
        t: f64,
        low: usize,
        view: &View,
    ) -> (u32, u32) {
        let fish = self.rise(swarm, s, t, low, view);
        if !swarm.on[crate::swarm::FISH] {
            // no fish in the river: the leaps and their rings go with them
            self.list.retain(|e| e.what != What::Fish);
        }
        let mut taken = 0;
        for e in &mut self.list {
            let snap_at = match e.what {
                What::Fish => 0.48 * FISH_S,
                What::Gull => 0.5 * GULL_S,
                What::Plop => f64::INFINITY,
            };
            if e.snapped || e.age(t) < snap_at {
                continue;
            }
            e.snapped = true;
            let fly = e.target.and_then(|i| swarm.flies.get_mut(i));
            if let Some(f) = fly.filter(|f| f.gone > s) {
                f.gone = s;
                taken += 1;
            }
        }
        self.list.retain(|e| e.alive(t));
        if self.next_rise > t + 30.0 {
            self.next_rise = t + 1.0;
        }
        (fish, taken)
    }
}

impl Default for Events {
    fn default() -> Self {
        Events::new()
    }
}

/// The fly in the air nearest a point, within `reach` metres.
fn nearest(swarm: &Swarm, s: f64, at: [f64; 3], reach: f64, view: &View) -> Option<usize> {
    let mut best = None;
    let mut bd = reach;
    for i in 0..swarm.flies.len() {
        if let Some(p) = swarm.pose(i, s, view) {
            if !matches!(p.form, Form::Flying { .. } | Form::Spent { .. }) || p.p[1] > 1.2 {
                continue;
            }
            let d = ((p.p[0] - at[0]).powi(2) + (p.p[2] - at[2]).powi(2)).sqrt();
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
    }
    best
}
