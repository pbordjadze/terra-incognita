//! The weavers that people fly: yours, and each friend's on their own phone. A tap gives yours an errand
//! (fetch a straw from the grass and push it in where you tapped; peck the genet; fly to a place and
//! call), and a friend's errands come as their taps arrive, so both phones see each friend's weaver fly
//! the same way. Each weaver has its own ink, by seat, the same on every phone.

use crate::day::arc;
use crate::nest;
use std::collections::VecDeque;

/// What a weaver was asked to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    /// a straw for the nest at this point
    Build([f64; 2]),
    /// a peck at the genet
    Mob,
    /// a short flight to a place, and a call
    Visit([f64; 2]),
}

/// What a weaver has just done, for the nest, the genet and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Done {
    Pushed([f64; 2]),
    Pecked,
    Called([f64; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    /// resting where it is
    Rest,
    /// flying from `a` to `b`, from `t0` for `dur`; then `next`
    Fly {
        a: [f64; 2],
        b: [f64; 2],
        t0: f64,
        dur: f64,
        bow: f64,
        next: Next,
    },
    /// doing something on the spot until `until`
    Busy {
        at: [f64; 2],
        until: f64,
        then: Next,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Next {
    Pull([f64; 2]),
    Push([f64; 2]),
    Peck,
    Call([f64; 2]),
    Home,
    /// up over the crown, then off the page
    Away,
    Rest,
}

/// Flight speed, world units a second (quicker than life, for the game).
const SPEED: f64 = 1.5;
/// How long a straw takes to work in, and each leg of a leaving friend's flight (s).
const PUSH: f64 = 0.5;
const LEAVING: f64 = 1.3;
const MOST_JOBS: usize = 3;

#[derive(Clone, Debug)]
pub struct Weaver {
    /// whose: the straw owner it inks with (1.. = seat + 1)
    pub owner: u8,
    pub at: [f64; 2],
    pub dir: f64,
    pub carrying: bool,
    pub home: [f64; 2],
    leg: Leg,
    /// errands waiting, each with the moment it was asked (shared clock)
    jobs: VecDeque<(Job, f64)>,
    /// when it last came to rest (shared clock): a waiting errand starts from then, or from its asking
    free_at: f64,
    /// its last flight home after an errand: when it set off, and from where
    went_home: Option<(f64, [f64; 2])>,
    /// when it came onto the page, and when it began to leave (local time)
    pub came: f64,
    pub going: Option<f64>,
    /// where the genet's head is, for a peck in flight
    pub genet: Option<[f64; 2]>,
    /// whether it is asleep in its chamber
    pub asleep: bool,
}

/// Each weaver's own chamber: the friends' spread from the middle.
pub fn home_chamber(owner: u8) -> usize {
    nest::ORDER[(owner.max(1) as usize - 1) % 4]
}

pub fn home_perch(owner: u8) -> [f64; 2] {
    perch(home_chamber(owner))
}

/// The perch by chamber `k`'s door.
pub fn perch(k: usize) -> [f64; 2] {
    let d = nest::door(k);
    [d[0] + 0.022, d[1] - 0.012]
}

/// Where the weaver of chamber `k` flies at dawn, out of its door and up onto the branches over the nest.
pub fn dawn_perch(k: usize) -> [f64; 2] {
    let d = nest::door(k);
    [d[0] * 1.15 + 0.03, nest::CENTRE[1] + nest::RY + 0.09]
}

impl Weaver {
    /// A weaver already home (yours, alone) or coming in from the page's edge (a friend).
    pub fn new(owner: u8, t: f64, from_edge: bool) -> Weaver {
        let home = home_perch(owner);
        let mut w = Weaver {
            owner,
            at: home,
            dir: 1.0,
            carrying: false,
            home,
            leg: Leg::Rest,
            jobs: VecDeque::with_capacity(MOST_JOBS + 1),
            free_at: t,
            went_home: None,
            came: if from_edge { t } else { t - 10.0 },
            going: None,
            genet: None,
            asleep: false,
        };
        if from_edge {
            let side = if owner.is_multiple_of(2) { 1.0 } else { -1.0 };
            w.at = [0.75 * side, 1.35];
            w.leg = fly(w.at, home, t, 0.08, Next::Rest);
        }
        w
    }

    /// An errand, asked at `at` on the shared clock (the owner's tap, wherever it is heard): it starts
    /// then, or when the weaver comes to rest, so every phone flies it the same way.
    pub fn ask(&mut self, job: Job, at: f64) {
        if self.going.is_some() || !at.is_finite() {
            return;
        }
        // heard late, an errand asked before it set off home: on its owner's phone it never went home,
        // so here it doesn't either
        let home = match self.leg {
            Leg::Fly {
                next: Next::Rest, ..
            }
            | Leg::Rest => self.went_home,
            _ => None,
        };
        if let Some((t0, a)) = home {
            if at <= t0 && self.jobs.is_empty() {
                self.leg = Leg::Rest;
                self.at = a;
                self.free_at = t0;
            }
        }
        self.went_home = None;
        if self.jobs.len() >= MOST_JOBS {
            self.jobs.pop_front();
        }
        self.jobs.push_back((job, at));
        self.asleep = false;
    }

    /// The shared clock moved under it (a phone joining a room takes the keeper's): its times move too.
    pub fn shift(&mut self, dt: f64) {
        self.free_at += dt;
        self.came += dt;
        if let Some(g) = &mut self.going {
            *g += dt;
        }
        for j in &mut self.jobs {
            j.1 += dt;
        }
        match &mut self.leg {
            Leg::Fly { t0, .. } => *t0 += dt,
            Leg::Busy { until, .. } => *until += dt,
            Leg::Rest => {}
        }
    }

    pub fn busy(&self) -> bool {
        !self.jobs.is_empty() || !matches!(self.leg, Leg::Rest)
    }

    /// Off the page: up out of the nest and over the crown, slowly enough to be seen, then away.
    pub fn leave(&mut self, t: f64) {
        if self.going.is_none() {
            self.going = Some(t);
            self.jobs.clear();
            self.asleep = false;
            self.carrying = false;
            let side = self.side();
            self.leg = Leg::Fly {
                a: self.at,
                b: [0.18 * side, 1.3],
                t0: t,
                dur: LEAVING,
                bow: 0.1,
                next: Next::Away,
            };
        }
    }

    fn side(&self) -> f64 {
        if self.owner.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        }
    }

    /// Gone wholly off the page.
    pub fn gone(&self, t: f64) -> bool {
        self.going.is_some_and(|g| t - g > 2.0 * LEAVING) && matches!(self.leg, Leg::Rest)
    }

    /// How much of its straw is still in its bill (1 carried, falling to 0 as it is worked in).
    pub fn straw_left(&self, t: f64) -> f64 {
        match self.leg {
            Leg::Busy {
                until,
                then: Next::Push(_),
                ..
            } => ((until - t) / PUSH).clamp(0.0, 1.0),
            _ if self.carrying => 1.0,
            _ => 0.0,
        }
    }

    /// Home for the night: into its chamber.
    pub fn bed(&mut self, t: f64) {
        if self.going.is_some() || self.asleep {
            return;
        }
        self.jobs.clear();
        if self.near(self.home) {
            self.asleep = true;
            self.leg = Leg::Rest;
            self.free_at = t;
        } else if !matches!(
            self.leg,
            Leg::Fly {
                next: Next::Home,
                ..
            }
        ) {
            self.leg = fly(self.at, self.home, t, 0.06, Next::Home);
        }
    }

    pub fn wake(&mut self) {
        self.asleep = false;
    }

    fn near(&self, p: [f64; 2]) -> bool {
        nest::dist2(self.at, p) < 1e-5
    }

    /// The weaver at time `t` (the shared clock); what it finished is pushed to `done`.
    pub fn run(&mut self, t: f64, done: &mut Vec<Done>) {
        for _ in 0..6 {
            match self.leg {
                Leg::Rest => {
                    let Some((job, at)) = self.jobs.pop_front() else {
                        return;
                    };
                    self.start(job, self.free_at.max(at).min(t));
                }
                Leg::Fly {
                    a,
                    b,
                    t0,
                    dur,
                    bow,
                    next,
                } => {
                    // a peck follows the genet as it moves
                    let b = match (next, self.genet) {
                        (Next::Peck, Some(s)) => [s[0] + 0.02, s[1] + 0.015],
                        _ => b,
                    };
                    let f = ((t - t0) / dur.max(1e-3)).clamp(0.0, 1.0);
                    self.at = arc(a, b, f, bow);
                    if (b[0] - a[0]).abs() > 1e-4 {
                        self.dir = (b[0] - a[0]).signum();
                    }
                    if f < 1.0 {
                        return;
                    }
                    // the next leg begins when this one ended, not at this frame: the same at any rate
                    self.arrive(next, t0 + dur.max(1e-3));
                }
                Leg::Busy { at, until, then } => {
                    self.at = at;
                    if let Next::Push(_) = then {
                        // working the straw in: a tug and a shove, on twos
                        let k = ((t * 12.0).floor() as i64 % 2) as f64;
                        self.at = [at[0] - 0.004 * k * self.dir, at[1] + 0.006 * k];
                    }
                    if t < until {
                        return;
                    }
                    self.finish(then, until, done);
                }
            }
        }
    }

    fn start(&mut self, job: Job, t: f64) {
        match job {
            Job::Build(p) => {
                // the grass below, a little toward where it is going
                // (a little to one side by the place's own hash, so every phone picks the same tuft)
                let h =
                    nest::mix((p[0] * 1.0e4) as i32 as u32 ^ ((p[1] * 1.0e4) as i32 as u32) << 7);
                let gx = (p[0] * 0.7 + self.at[0] * 0.3 + 0.1 * (nest::unit(h) - 0.5))
                    .clamp(-0.46, 0.46);
                let grass = [gx, 0.005];
                if self.carrying {
                    self.leg = fly(self.at, p, t, 0.08, Next::Push(p));
                } else {
                    self.leg = fly(self.at, grass, t, 0.08, Next::Pull(p));
                }
            }
            Job::Mob => {
                let to = self.genet.unwrap_or(self.at);
                self.leg = fly(self.at, to, t, 0.03, Next::Peck);
                if let Leg::Fly { dur, .. } = &mut self.leg {
                    *dur = dur.min(0.45);
                }
            }
            Job::Visit(p) => {
                self.leg = fly(self.at, p, t, 0.06, Next::Call(p));
            }
        }
    }

    fn arrive(&mut self, next: Next, t: f64) {
        match next {
            Next::Pull(p) => {
                self.leg = Leg::Busy {
                    at: [self.at[0], 0.017],
                    until: t + 0.18,
                    then: Next::Pull(p),
                };
                self.carrying = true;
            }
            Next::Push(p) => {
                self.leg = Leg::Busy {
                    at: [p[0], p[1] - 0.012],
                    until: t + PUSH,
                    then: Next::Push(p),
                };
            }
            Next::Peck => {
                self.leg = Leg::Busy {
                    at: self.at,
                    until: t + 0.12,
                    then: Next::Peck,
                };
            }
            Next::Call(p) => {
                self.leg = Leg::Busy {
                    at: p,
                    until: t + 0.5,
                    then: Next::Call(p),
                };
            }
            Next::Home => {
                self.at = self.home;
                self.leg = Leg::Rest;
                self.free_at = t;
                self.asleep = true;
            }
            Next::Away => {
                let side = self.side();
                self.leg = Leg::Fly {
                    a: self.at,
                    b: [0.95 * side, 1.6],
                    t0: t,
                    dur: LEAVING,
                    bow: 0.05,
                    next: Next::Rest,
                };
            }
            Next::Rest => {
                self.leg = Leg::Rest;
                self.free_at = t;
            }
        }
    }

    fn finish(&mut self, then: Next, t: f64, done: &mut Vec<Done>) {
        match then {
            Next::Pull(p) => {
                self.leg = fly(self.at, p, t, 0.1, Next::Push(p));
            }
            Next::Push(p) => {
                self.carrying = false;
                done.push(Done::Pushed(p));
                self.rest_or_home(t);
            }
            Next::Peck => {
                done.push(Done::Pecked);
                self.rest_or_home(t);
            }
            Next::Call(p) => {
                done.push(Done::Called(p));
                self.rest_or_home(t);
            }
            Next::Home | Next::Away | Next::Rest => {
                self.leg = Leg::Rest;
                self.free_at = t;
            }
        }
    }

    fn rest_or_home(&mut self, t: f64) {
        if self.jobs.is_empty() {
            self.leg = fly(self.at, self.home, t, 0.05, Next::Rest);
            self.went_home = Some((t, self.at));
        } else {
            self.leg = Leg::Rest;
            self.free_at = t;
        }
    }

    /// Whether it is in the air now.
    pub fn flying(&self) -> bool {
        matches!(self.leg, Leg::Fly { .. })
    }
}

fn fly(a: [f64; 2], b: [f64; 2], t: f64, bow: f64, next: Next) -> Leg {
    let d = nest::dist2(a, b).sqrt();
    Leg::Fly {
        a,
        b,
        t0: t,
        dur: (d / SPEED).clamp(0.12, 1.2),
        bow,
        next,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_brings_a_straw() {
        let mut w = Weaver::new(1, 0.0, false);
        let p = nest::CENTRE;
        w.ask(Job::Build(p), 0.0);
        let mut done = Vec::new();
        let mut t = 0.0;
        while t < 4.0 && done.is_empty() {
            w.run(t, &mut done);
            t += 1.0 / 60.0;
        }
        assert_eq!(done, vec![Done::Pushed(p)]);
        assert!(t < 2.5, "{t}");
    }

    #[test]
    fn a_friend_flies_in_and_away() {
        let mut w = Weaver::new(2, 0.0, true);
        let mut done = Vec::new();
        w.run(3.0, &mut done);
        assert!(nest::dist2(w.at, w.home) < 1e-9);
        w.leave(3.0);
        w.run(4.0, &mut done);
        assert!(!w.gone(4.0));
        w.run(4.4, &mut done);
        w.run(7.0, &mut done);
        assert!(w.gone(7.0));
    }
}
