//! The mud at low tide, its males and the females walking among them: the toy's rules.
//!
//! A male waves his big claw (a lift out to the side and up, a moment held, and down again: `wave_height`).
//! A female walking among them answers the first wave after a quiet moment: she turns toward that male and
//! walks to his burrow, and a rival who leads the next burst turns her toward him instead. A wave in the
//! quiet that follows a burst, or one that only follows another, she does not answer (Reaney et al. 2008:
//! females strongly preferred the male that waved first; Kahn et al. 2014: leaders and males waving out of
//! phase were preferred, those lagging behind the group were not). So every male tries to be first after
//! the quiet, his neighbours join in on hearing him, and the beach falls into bursts of waves together.
//! At his burrow she goes down into it, he steps aside and waves on, and she comes out again and walks on
//! (wandering females visit up to 20 males before choosing). At the end of the low tide the water comes
//! back; everyone goes down, and the last female goes into the burrow of the male she visited most and he
//! goes in after her.

use std::f32::consts::{PI, TAU};

/// The rules, as their switches name them.
pub const RULES: [&str; 3] = [
    "She goes to the first wave",
    "Neighbours join in",
    "Yellow claws",
];

/// A wave: the claw going up, held, coming down (seconds).
pub const RAISE: f32 = 0.26;
pub const HOLD: f32 = 0.16;
pub const LOWER: f32 = 0.36;
pub const CYCLE: f32 = RAISE + HOLD + LOWER;
/// A claw can go up again this long after it last went up.
pub const AGAIN: f32 = CYCLE + 0.06;
/// The quiet a wave must come after for a female to answer it: longer than a claw takes to go up again,
/// so a male waving as fast as he can never leads himself (seconds).
pub const QUIET: f32 = 1.05;
/// How long a female walks toward a male she answered before stopping to look again (seconds).
const PULL_S: f32 = 2.4;
/// Once she has turned to a male she walks on that long before another's lead can turn her (seconds), and
/// once this near his burrow (carapace widths) she goes on to it.
const COMMIT_S: f32 = 1.6;
const NEAR_U: f32 = 2.6;
/// A female's walk, in carapace widths a second: toward a male, and wandering.
const WALK: f32 = 2.1;
const AMBLE: f32 = 0.7;

/// The length everything is measured in: a male's carapace width, points.
pub fn unit(short: f32) -> f32 {
    (short / 390.0 * 30.0).clamp(22.0, 52.0)
}

/// How high a claw is (0 folded, 1 up) `s` seconds after it began to rise.
pub fn wave_height(s: f32) -> f32 {
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    if s < 0.0 || s >= CYCLE {
        0.0
    } else if s < RAISE {
        ease(s / RAISE)
    } else if s < RAISE + HOLD {
        1.0
    } else {
        1.0 - ease((s - RAISE - HOLD) / LOWER)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Male {
    pub pos: [f32; 2],
    /// The way he faces (radians, screen: 0 is +x).
    pub face: f32,
    /// His big claw is on his right.
    pub right: bool,
    /// The seat whose player he is, if any.
    pub seat: Option<usize>,
    /// Whether a finger plays him this round (else the beach does).
    pub human: bool,
    /// Seconds since his claw last began to go up.
    pub since: f32,
    /// When the beach will next wave him (its clock).
    next: f32,
    /// He heard another start a wave within the quiet (so he does not follow again this burst).
    heard: f32,
    /// His own steady pace, for when leading pays nothing (seconds a wave).
    pace: f32,
    /// How far down his burrow (0 out, 1 gone).
    pub down: f32,
    /// Going down (the tide) or not, and from when.
    pub hiding: bool,
    hide_at: f32,
    /// Stepped aside from his burrow's mouth for a visiting female (0..1).
    pub aside: f32,
    /// A female is in his burrow (he waves on, over her).
    pub visited: bool,
    /// Mud put back over his burrow (0..1): a pair sealed in.
    pub plug: f32,
    pub seed: f32,
}

impl Male {
    pub fn height(&self) -> f32 {
        wave_height(self.since)
    }
    pub fn dir(&self) -> [f32; 2] {
        [self.face.cos(), self.face.sin()]
    }
    /// His burrow's mouth, behind him.
    pub fn burrow(&self, u: f32) -> [f32; 2] {
        let d = self.dir();
        [self.pos[0] - d[0] * 1.15 * u, self.pos[1] - d[1] * 1.15 * u]
    }
    /// Where he is drawn: stepped aside from the mouth when a female goes in.
    pub fn at(&self, u: f32) -> [f32; 2] {
        let d = self.dir();
        let s = if self.right { -1.0 } else { 1.0 } * self.aside * 1.1 * u;
        [self.pos[0] - d[1] * s, self.pos[1] + d[0] * s]
    }
    fn ready(&self) -> bool {
        self.since >= AGAIN && self.down < 0.05
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Walk,
    /// Down the burrow of the male, since when.
    Visit(usize, f32),
    /// Going to a burrow out of the tide (and to stay).
    Hide(usize),
    /// Going to the male she chose, to stay.
    Stay(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Female {
    pub pos: [f32; 2],
    pub heading: f32,
    pub doing: Doing,
    /// The male she answered and how long she walks on toward him.
    target: usize,
    pull: f32,
    /// When she last saw a wave begin (the beach's clock).
    heard: f32,
    /// A male she has just visited, until when she passes him by.
    passed: (usize, f32),
    pub down: f32,
    /// Her legs' cycle.
    pub gait: f32,
    pub moving: f32,
    /// How long she has been down the chosen male's burrow at the end.
    inside: f32,
    step: f32,
    left_foot: bool,
}

/// A footprint: where, when, and the walker's heading.
#[derive(Clone, Copy, Debug, Default)]
pub struct Print {
    pub at: [f32; 2],
    pub t: f32,
    pub turn: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Said {
    /// A male began a wave; `lead`: a female answered it.
    Wave { male: usize, lead: bool },
    /// A female went down a male's burrow.
    Visit { male: usize },
    /// A pair sealed in at the end.
    Sealed { male: usize },
}

pub struct Beach {
    pub males: Vec<Male>,
    pub females: Vec<Female>,
    pub prints: Vec<Print>,
    next_print: usize,
    pub pellets: Vec<([f32; 2], f32)>,
    pub t: f32,
    pub on: [bool; 3],
    pub size: [f32; 2],
    pub u: f32,
    pub said: Vec<Said>,
    rng: u32,
    /// When the tide came.
    flood_t: f32,
    /// Mangrove roots (pneumatophores) standing up out of the mud: where and how thick (points).
    pub roots: Vec<([f32; 2], f32)>,
    /// The ring the males stand on (its half-widths, points): the females keep inside it.
    pub ring: [f32; 2],
    /// The male the last female stays with at the end, once chosen.
    pub chosen: Option<usize>,
}

const PRINTS: usize = 1400;

impl Beach {
    /// The mud for a screen of `size` points, its males round the seats `homes` (the points in front of each
    /// player, and the way in from there).
    pub fn new(size: [f32; 2], homes: &[([f32; 2], [f32; 2])], females: usize, seed: u32) -> Beach {
        let mut b = Beach {
            males: Vec::new(),
            females: Vec::new(),
            prints: Vec::with_capacity(PRINTS),
            next_print: 0,
            pellets: Vec::new(),
            t: 0.0,
            on: [true; 3],
            size,
            u: unit(size[0].min(size[1])),
            said: Vec::with_capacity(64),
            rng: seed | 1,
            chosen: None,
            ring: [1.0, 1.0],
            roots: Vec::new(),
            flood_t: 0.0,
        };
        b.lay(homes, females);
        b
    }

    pub fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The males on a ring round the screen, each seat's in front of its player, the beach's own between;
    /// the females inside; the feeding pellets by the burrows.
    fn lay(&mut self, homes: &[([f32; 2], [f32; 2])], females: usize) {
        let [w, h] = self.size;
        let short = w.min(h);
        let u = self.u;
        let inset = (0.21 * short).clamp(2.4 * u, 4.2 * u);
        let mid = [w * 0.5, h * 0.5];
        // the males stand on a rounded ring round the middle, its long way at most a little longer than its
        // short, so every seat's male is about as far from where the females walk
        let rx = (w * 0.5 - inset).max(u);
        let ry = (h * 0.5 - inset).max(u).min(rx * 1.15);
        let rx = rx.min(ry * 1.15);
        self.ring = [rx, ry];
        let point = |s: f32| -> [f32; 2] {
            let a = s * TAU;
            let (c, si) = (a.cos(), a.sin());
            [
                mid[0] + rx * c.signum() * c.abs().sqrt(),
                mid[1] + ry * si.signum() * si.abs().sqrt(),
            ]
        };
        let perim = TAU * ((rx * rx + ry * ry) * 0.5).sqrt() * 1.08;
        let n = (perim / (4.4 * u))
            .round()
            .clamp(homes.len().max(1) as f32 * 2.0, 26.0) as usize;
        self.males.clear();
        for i in 0..n {
            let s = (i as f32 + (self.rand() - 0.5) * 0.35) / n as f32;
            let p = point(s);
            self.add_male(p, mid);
        }
        // the ends of a long screen beyond the ring: mangrove roots poking up through the mud
        self.roots.clear();
        let room = h * 0.5 - ry;
        if room > 2.5 * u {
            for end in [-1.0f32, 1.0] {
                // in clusters, as they come up round a tree's buried roots
                for _ in 0..3 {
                    let cx = mid[0] + (self.rand() * 2.0 - 1.0) * (w * 0.45);
                    let cy =
                        mid[1] + end * (ry + 1.8 * u + self.rand() * (room - 1.4 * u).max(0.0));
                    for _ in 0..(5 + (self.rand() * 9.0) as usize) {
                        let (a, r) = (self.rand() * TAU, self.rand().sqrt() * 2.4 * u);
                        let size = (0.07 + 0.08 * self.rand()) * u;
                        self.roots
                            .push(([cx + a.cos() * r, cy + a.sin() * r * 0.8], size));
                    }
                }
            }
        }
        // each seat's male: on the ring straight in from its player, the nearest moved there
        for (s, &(_, inward)) in homes.iter().enumerate() {
            let (dx, dy) = (-inward[0], -inward[1]);
            let t = ((dx / rx).abs().powi(4) + (dy / ry).abs().powi(4)).powf(-0.25);
            let want = [mid[0] + dx * t, mid[1] + dy * t];
            let d = |m: &Male| (m.pos[0] - want[0]).hypot(m.pos[1] - want[1]);
            if let Some(i) = (0..self.males.len())
                .filter(|&i| self.males[i].seat.is_none())
                .min_by(|&a, &b| d(&self.males[a]).total_cmp(&d(&self.males[b])))
            {
                let m = &mut self.males[i];
                m.seat = Some(s);
                m.pos = want;
                m.face = inward[1].atan2(inward[0]);
            }
        }
        self.pellets.clear();
        for i in 0..self.males.len() {
            let (b, d) = (self.males[i].burrow(u), self.males[i].dir());
            let k = 10 + (self.rand() * 14.0) as usize;
            for _ in 0..k {
                // in a fan round the burrow's mouth, away from where he stands
                let a = d[1].atan2(d[0]) + PI + (self.rand() - 0.5) * 2.6;
                let r = (0.5 + self.rand() * self.rand() * 2.2) * u;
                let size = (0.045 + self.rand() * 0.045) * u;
                self.pellets
                    .push(([b[0] + a.cos() * r, b[1] + a.sin() * r], size));
            }
        }
        self.females.clear();
        for _ in 0..females {
            let (a, b) = (self.rand(), self.rand());
            let f = self.female_at([w * (0.3 + 0.4 * a), h * (0.3 + 0.4 * b)]);
            self.females.push(f);
        }
    }

    fn add_male(&mut self, p: [f32; 2], mid: [f32; 2]) {
        let u = self.u;
        let jit = (self.rand() - 0.5) * 0.9 * u;
        let to = [mid[0] - p[0], mid[1] - p[1]];
        let l = to[0].hypot(to[1]).max(1.0);
        let p = [p[0] + to[0] / l * jit, p[1] + to[1] / l * jit];
        let face = to[1].atan2(to[0]) + (self.rand() - 0.5) * 0.7;
        let m = Male {
            pos: p,
            face,
            right: self.rand() < 0.5,
            seat: None,
            human: false,
            since: self.rand() * 3.0,
            next: self.rand() * 1.5,
            heard: -10.0,
            pace: 1.5 + self.rand() * 0.9,
            down: 0.0,
            hiding: false,
            hide_at: 0.0,
            aside: 0.0,
            visited: false,
            plug: 0.0,
            seed: self.rand() * 100.0,
        };
        self.males.push(m);
    }

    fn female_at(&mut self, pos: [f32; 2]) -> Female {
        Female {
            pos,
            heading: self.rand() * TAU,
            doing: Doing::Walk,
            target: 0,
            pull: 0.0,
            heard: -10.0,
            passed: (usize::MAX, 0.0),
            down: 0.0,
            gait: self.rand(),
            moving: 0.0,
            inside: 0.0,
            step: 0.0,
            left_foot: false,
        }
    }

    /// The seat's player waves their male's claw (if it is down to go up again). True if it went up.
    pub fn wave_seat(&mut self, seat: usize) -> bool {
        let Some(i) = self.males.iter().position(|m| m.seat == Some(seat)) else {
            return false;
        };
        if !self.males[i].ready() {
            return false;
        }
        self.start_wave(i);
        true
    }

    pub fn seat_male(&self, seat: usize) -> Option<usize> {
        self.males.iter().position(|m| m.seat == Some(seat))
    }

    /// Male i's claw goes up now: every female near enough sees it, and the males near him hear it.
    fn start_wave(&mut self, i: usize) {
        let t = self.t;
        let short = self.size[0].min(self.size[1]);
        let (view, near) = (0.36 * short, 0.5 * short);
        self.males[i].since = 0.0;
        let p = self.males[i].pos;
        let lead = self.seen_by_females(i, view);
        self.said.push(Said::Wave { male: i, lead });
        if self.said.len() > 60 {
            self.said.drain(..30);
        }
        for j in 0..self.males.len() {
            if j == i {
                continue;
            }
            let q = self.males[j].pos;
            if (q[0] - p[0]).hypot(q[1] - p[1]) > near {
                continue;
            }
            let first = t - self.males[j].heard >= QUIET;
            self.males[j].heard = t;
            if !self.on[0] {
                continue;
            }
            let follow = self.on[1] && first && self.rand() < 0.82;
            let r = self.rand();
            let m = &mut self.males[j];
            m.next = if follow {
                // he heard a neighbour go first: he joins in, as fast as his eye and claw allow
                t + 0.1 + 0.2 * r
            } else {
                // he waits out the quiet, and goes as soon after it as he dares
                t + QUIET + 0.08 + 0.4 * r
            };
        }
    }

    /// Male i's wave as each female near enough sees it: she answers it if it is the first after a quiet
    /// moment (and she isn't already set on another, nor just come from him). Whether any answered.
    fn seen_by_females(&mut self, i: usize, view: f32) -> bool {
        let (t, u) = (self.t, self.u);
        let p = self.males[i].pos;
        let mut lead = false;
        for f in 0..self.females.len() {
            let fe = self.females[f];
            if (fe.pos[0] - p[0]).hypot(fe.pos[1] - p[1]) > view || fe.doing != Doing::Walk {
                continue;
            }
            let first = !self.on[0] || t - fe.heard >= QUIET;
            let passed = fe.passed.0 == i && t < fe.passed.1;
            let near = self.males.get(fe.target).is_some_and(|m| {
                fe.pull > 0.0 && (m.pos[0] - fe.pos[0]).hypot(m.pos[1] - fe.pos[1]) < NEAR_U * u
            });
            let committed = fe.pull > PULL_S - COMMIT_S || near;
            let fe = &mut self.females[f];
            fe.heard = t;
            if first && !passed && (!committed || fe.target == i) {
                fe.target = i;
                fe.pull = PULL_S * if self.on[2] { 1.0 } else { 0.4 };
                lead = true;
            }
        }
        lead
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        let t = self.t;
        let u = self.u;
        for i in 0..self.males.len() {
            let m = &mut self.males[i];
            m.since = (m.since + dt).min(100.0);
            let goal = if (m.hiding && t >= m.hide_at) || m.plug > 0.0 {
                1.0
            } else {
                0.0
            };
            m.down += (goal - m.down) * (dt * 3.0).min(1.0);
            let aside = if m.visited { 1.0 } else { 0.0 };
            m.aside += (aside - m.aside) * (dt * 5.0).min(1.0);
            if m.plug > 0.0 {
                m.plug = (m.plug + dt * 0.8).min(1.0);
            }
            let mut wave = false;
            if m.ready() && !(m.hiding && t >= m.hide_at) {
                if m.visited || self.chosen == Some(i) {
                    // a female at his burrow: he waves on, over and over
                    wave = true;
                } else if !m.human {
                    if !self.on[0] {
                        // nothing for being first: each at his own pace
                        if m.since >= m.pace {
                            wave = true;
                        }
                    } else if t >= m.next {
                        wave = true;
                    }
                }
            }
            if wave {
                let r = self.rand();
                self.males[i].next = t + QUIET + 0.1 + 0.4 * r;
                self.males[i].pace = 1.5 + 0.9 * self.rand();
                self.start_wave(i);
            }
        }
        for f in 0..self.females.len() {
            self.walk(f, dt);
        }
        let _ = u;
    }

    fn walk(&mut self, f: usize, dt: f32) {
        let jitter = self.rand() - 0.5;
        let mut fe = self.females[f];
        let speed = match fe.doing {
            Doing::Walk => self.wander(&mut fe, dt, jitter),
            Doing::Visit(i, since) => {
                self.visiting(&mut fe, i, since, jitter);
                0.0
            }
            Doing::Hide(i) | Doing::Stay(i) => self.going_down(&mut fe, i, dt),
        };
        self.stride(&mut fe, speed, dt);
        self.females[f] = fe;
    }

    /// Walking free: toward the male she answered while the pull lasts, else ambling. Her speed.
    fn wander(&mut self, fe: &mut Female, dt: f32, jitter: f32) -> f32 {
        let (t, u) = (self.t, self.u);
        fe.down += (0.0 - fe.down) * (dt * 4.0).min(1.0);
        let mut speed = AMBLE * u;
        let target = self.males.get(fe.target).copied();
        if let (true, Some(m)) = (fe.pull > 0.0, target) {
            fe.pull -= dt;
            let b = m.burrow(u);
            let to = [b[0] - fe.pos[0], b[1] - fe.pos[1]];
            turn_to(&mut fe.heading, to[1].atan2(to[0]), dt * 6.0);
            speed = WALK * u * if self.on[2] { 1.0 } else { 0.6 };
            if to[0].hypot(to[1]) < 0.55 * u && m.down < 0.2 && !m.visited {
                fe.doing = Doing::Visit(fe.target, t);
                fe.pull = 0.0;
                self.males[fe.target].visited = true;
                self.said.push(Said::Visit { male: fe.target });
            }
        } else {
            fe.heading += jitter * dt * 5.0;
        }
        let push = self.keep_off(fe);
        if push[0] != 0.0 || push[1] != 0.0 {
            turn_to(&mut fe.heading, push[1].atan2(push[0]), dt * 3.0);
        }
        speed
    }

    /// Which way to turn to keep off the screen's edges and out from under the males she isn't walking to.
    fn keep_off(&self, fe: &Female) -> [f32; 2] {
        let [w, h] = self.size;
        let u = self.u;
        let mut push = [0.0f32; 2];
        let d = [fe.pos[0] - w * 0.5, fe.pos[1] - h * 0.5];
        let r = ((d[0] / self.ring[0]).powi(4) + (d[1] / self.ring[1]).powi(4)).sqrt();
        if r > 0.55 && fe.pull <= 0.0 {
            push = [-d[0], -d[1]];
        }
        for (j, m) in self.males.iter().enumerate() {
            if fe.pull > 0.0 && j == fe.target {
                continue;
            }
            let d = [fe.pos[0] - m.pos[0], fe.pos[1] - m.pos[1]];
            let l = d[0].hypot(d[1]);
            if l < 1.8 * u && l > 1e-3 {
                push[0] += d[0] / l;
                push[1] += d[1] / l;
            }
        }
        push
    }

    /// Down his burrow a moment, then out again and on: she passes him by for a while.
    fn visiting(&mut self, fe: &mut Female, i: usize, since: f32, jitter: f32) {
        let s = self.t - since;
        fe.down = if s < 0.5 {
            s / 0.5
        } else if s < 1.7 {
            1.0
        } else {
            (1.0 - (s - 1.7) / 0.5).max(0.0)
        };
        if s > 2.2 {
            if let Some(m) = self.males.get_mut(i) {
                m.visited = false;
            }
            let b = self.males.get(i).map_or(fe.pos, |m| m.pos);
            let away = [fe.pos[0] - b[0], fe.pos[1] - b[1]];
            fe.heading = away[1].atan2(away[0]) + jitter;
            fe.passed = (i, self.t + 8.0);
            fe.doing = Doing::Walk;
            fe.pull = 0.0;
        }
    }

    /// Going down a burrow out of the tide, or to stay with the male she chose. Her speed.
    fn going_down(&mut self, fe: &mut Female, i: usize, dt: f32) -> f32 {
        let u = self.u;
        let Some(m) = self.males.get(i).copied() else {
            return 0.0;
        };
        let b = m.burrow(u);
        let to = [b[0] - fe.pos[0], b[1] - fe.pos[1]];
        let stay = matches!(fe.doing, Doing::Stay(_));
        if to[0].hypot(to[1]) > 0.4 * u {
            // the one who stays waits a moment as the others go down, then walks to him as he waves
            if stay && self.t < self.flood_t + 1.2 {
                return 0.0;
            }
            turn_to(&mut fe.heading, to[1].atan2(to[0]), dt * 8.0);
            return WALK * if stay { 1.0 } else { 1.5 } * u;
        }
        fe.down = (fe.down + dt * 1.6).min(1.0);
        if fe.down >= 1.0 {
            fe.inside += dt;
        }
        // he waves on over her a moment, then goes down after her
        if fe.inside > 1.6 && stay && m.plug == 0.0 {
            // he goes down after her and closes the burrow over them
            self.males[i].plug = 0.01;
            self.males[i].visited = false;
            self.said.push(Said::Sealed { male: i });
        }
        0.0
    }

    /// Her step: moved on, her legs' cycle, and a footprint left now and then.
    fn stride(&mut self, fe: &mut Female, speed: f32, dt: f32) {
        let (t, u) = (self.t, self.u);
        let [w, h] = self.size;
        if !fe.heading.is_finite() {
            fe.heading = 0.0;
        }
        fe.pos[0] = (fe.pos[0] + fe.heading.cos() * speed * dt).clamp(0.0, w);
        fe.pos[1] = (fe.pos[1] + fe.heading.sin() * speed * dt).clamp(0.0, h);
        fe.moving += ((speed / (WALK * u)).min(1.0) - fe.moving) * (dt * 6.0).min(1.0);
        fe.gait = (fe.gait + dt * speed / (1.6 * u)).fract();
        fe.step += speed * dt;
        if fe.step <= 0.28 * u || fe.down >= 0.5 {
            return;
        }
        fe.step = 0.0;
        fe.left_foot = !fe.left_foot;
        let side = if fe.left_foot { 0.45 } else { -0.45 } * u;
        let p = Print {
            at: [
                fe.pos[0] - fe.heading.sin() * side,
                fe.pos[1] + fe.heading.cos() * side,
            ],
            t,
            turn: fe.heading,
        };
        if self.prints.len() < PRINTS {
            self.prints.push(p);
        } else {
            self.prints[self.next_print] = p;
            self.next_print = (self.next_print + 1) % PRINTS;
        }
    }

    /// The tide comes: everyone goes down, the females to the nearest burrow, and the last female to
    /// `chosen`'s, where he waits for her, waving.
    pub fn flood(&mut self, chosen: Option<usize>) {
        self.chosen = chosen.filter(|&c| c < self.males.len());
        self.flood_t = self.t;
        let u = self.u;
        let mut stayer = None;
        if let Some(c) = self.chosen {
            let b = self.males[c].burrow(u);
            let d = |f: &Female| (f.pos[0] - b[0]).hypot(f.pos[1] - b[1]);
            stayer = (0..self.females.len())
                .min_by(|&a, &x| d(&self.females[a]).total_cmp(&d(&self.females[x])));
        }
        for f in 0..self.females.len() {
            let p = self.females[f].pos;
            let d = |m: &Male| (m.pos[0] - p[0]).hypot(m.pos[1] - p[1]);
            let near = (0..self.males.len())
                .filter(|&i| Some(i) != self.chosen)
                .min_by(|&a, &b| d(&self.males[a]).total_cmp(&d(&self.males[b])))
                .unwrap_or(0);
            self.females[f].doing = match (stayer == Some(f), self.chosen) {
                (true, Some(c)) => Doing::Stay(c),
                _ => Doing::Hide(near),
            };
        }
        for i in 0..self.males.len() {
            let m = &mut self.males[i];
            m.visited = false;
            if Some(i) != self.chosen {
                m.hiding = true;
            }
        }
        // one by one as the water reaches them
        for i in 0..self.males.len() {
            let r = self.rand();
            self.males[i].hide_at = self.t + 0.6 + 3.2 * r;
        }
    }

    /// The tide goes out: everyone comes up again, the footprints washed away.
    pub fn ebb(&mut self) {
        self.chosen = None;
        for m in &mut self.males {
            m.hiding = false;
            m.plug = 0.0;
            m.visited = false;
            m.aside = 0.0;
        }
        for f in 0..self.females.len() {
            let fe = &mut self.females[f];
            fe.doing = Doing::Walk;
            fe.pull = 0.0;
            fe.passed = (usize::MAX, 0.0);
            fe.inside = 0.0;
        }
        self.prints.clear();
        self.next_print = 0;
    }

    /// Who plays each seat's male: a finger, or the beach.
    pub fn set_humans(&mut self, human: &[bool]) {
        for m in &mut self.males {
            m.human = m.seat.and_then(|s| human.get(s).copied()).unwrap_or(false);
        }
    }

    pub fn set(&mut self, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        let t = self.t;
        for m in &mut self.males {
            m.next = m.next.min(t + QUIET);
        }
    }
}

/// Turns `a` toward `to` by at most `by` radians.
fn turn_to(a: &mut f32, to: f32, by: f32) {
    let d = (to - *a + PI).rem_euclid(TAU) - PI;
    *a += d.clamp(-by, by);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn homes(n: usize, size: [f32; 2]) -> Vec<([f32; 2], [f32; 2])> {
        let s = crate::game::Seats::facing(n, size);
        (0..n).map(|i| (s.seats[i].home, s.inward(i))).collect()
    }

    /// Left alone, the beach falls into bursts: most waves begin within a moment of another.
    #[test]
    fn the_beach_falls_into_step() {
        let size = [390.0, 844.0];
        let mut b = Beach::new(size, &homes(4, size), 2, 7);
        let mut starts = Vec::new();
        for _ in 0..(60.0 / 0.016) as usize {
            b.step(0.016);
            for s in b.said.drain(..) {
                if let Said::Wave { .. } = s {
                    starts.push(b.t);
                }
            }
        }
        let close = starts.windows(2).filter(|w| w[1] - w[0] < 0.35).count() as f32;
        assert!(
            close / starts.len() as f32 > 0.5,
            "{close} of {}",
            starts.len()
        );
    }

    /// Females visit males in a minute.
    #[test]
    fn females_visit() {
        let size = [1032.0, 1376.0];
        let mut b = Beach::new(size, &homes(6, size), 3, 3);
        let mut visits = 0;
        for _ in 0..(60.0 / 0.016) as usize {
            b.step(0.016);
            visits += b
                .said
                .drain(..)
                .filter(|s| matches!(s, Said::Visit { .. }))
                .count();
        }
        assert!(visits >= 4, "{visits} visits");
    }
}
