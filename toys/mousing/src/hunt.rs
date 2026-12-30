//! The hunt: a red fox on a snowy meadow in South Bohemia and the vole moving about under the snow.
//!
//! What the fox does, after Červený et al. (*Biology Letters*, 2011): it hears the vole under the snow,
//! crouches, leaps high and dives nose first. Of 592 leaps watched, those aimed about 20° east of magnetic
//! north caught 73% of the time, those aimed the opposite way 60%, and the rest 18%. The authors' guess
//! (not proven) is a rangefinder: the field seen as a shade that sits at a fixed place ahead when the fox
//! faces that line, so that where the sound and the shade meet the fox knows the distance. Here, facing
//! that line, the fox gets that shade: a faint ring on the snow where the leap will land (switch 0), and
//! its catch reaches further. Snow hides the vole (switch 1): off, the vole runs on bare ground in sight.
//!
//! The game: a touch turns the fox toward it; held, the fox crouches deeper and the leap grows; let go and
//! it leaps. A quick tap is a step instead. Each vole caught is a knot in the yarn; three misses and the
//! light goes, the knots come out, and the next touch hunts again.

use crate::wool::Rng;

pub const RULES: [&str; 2] = ["The fox feels north", "Snow hides the vole"];

/// The line the leaps succeed along: about 20° east of magnetic north (radians, a bearing).
pub const AXIS: f64 = 20.0 * std::f64::consts::PI / 180.0;
/// How near the line a leap must face to see the shade.
pub const ON_AXIS: f64 = 16.0 * std::f64::consts::PI / 180.0;
/// The shortest and longest leap (m), and how long a crouch takes to reach the longest (s).
pub const LMIN: f64 = 0.3;
pub const LMAX: f64 = 3.4;
pub const RAMP: f64 = 1.8;
/// A crouch held this long springs by itself.
pub const HOLD_MAX: f64 = 3.0;
/// A touch let go sooner than this is a step, not a leap.
pub const TAP: f64 = 0.18;
/// How near the vole the nose must land (m): by ear alone, and with the shade.
pub const R_EAR: f64 = 0.3;
pub const R_SHADE: f64 = 0.46;
/// Misses before the light goes.
pub const MISSES: u32 = 3;

/// The leap's length after a crouch held `h` seconds.
pub fn leap_len(h: f64) -> f64 {
    // the crouch deepens steadily: twice as long a hold, twice as much more leap
    // (it starts once the touch is too long for a tap)
    LMIN + (LMAX - LMIN) * ((h - TAP) / RAMP).clamp(0.0, 1.0)
}

/// The crouch that gives a leap of `len` (inverse of `leap_len`).
pub fn hold_for(len: f64) -> f64 {
    let v = ((len - LMIN) / (LMAX - LMIN)).clamp(0.0, 1.0);
    TAP + RAMP * v
}

/// The flight's time for a leap of `len` m (s).
pub fn flight(len: f64) -> f64 {
    0.42 + 0.11 * len
}

/// The angle from `a` to `b`, −π..π.
pub fn turn(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(std::f64::consts::TAU);
    if d > std::f64::consts::PI {
        d - std::f64::consts::TAU
    } else {
        d
    }
}

/// The bearing (0 north, clockwise) from `a` to `b`.
pub fn bearing(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).atan2(b[1] - a[1])
}

/// The unit step along a bearing.
pub fn ahead(h: f64) -> [f64; 2] {
    [h.sin(), h.cos()]
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    /// standing, listening
    Idle,
    /// a short trot toward a tap
    Step {
        from: [f64; 2],
        to: [f64; 2],
        t: f64,
    },
    /// crouched, for `held` seconds
    Crouch { held: f64 },
    /// in the air: from, to, how far through (0..1), the whole flight (s)
    Air {
        from: [f64; 2],
        to: [f64; 2],
        u: f64,
        time: f64,
    },
    /// nose in the snow
    Dive { t: f64, caught: bool },
    /// up again, with the vole or a nose of snow
    Up { t: f64, caught: bool },
}

pub struct Fox {
    pub p: [f64; 2],
    /// the way it faces (a bearing), and the way it is turning to
    pub heading: f64,
    pub want: f64,
    pub pose: Pose,
    /// where the ears point, relative to the head (radians)
    pub ears: f64,
}

pub struct Vole {
    pub p: [f64; 2],
    /// its way under the snow (a bearing) and how long this run or this stillness lasts
    pub dir: f64,
    pub left: f64,
    pub moving: bool,
    /// it bolts after a near miss
    pub bolt: f64,
    /// how much the snow above it trembles now (0..1)
    pub twitch: f64,
    /// in the fox's mouth
    pub taken: bool,
    /// a new vole comes after a catch (s to wait)
    pub wait: f64,
    /// where it has just been: the snow heaved along its run (newest last), and when the next is laid
    pub trail: [[f64; 2]; TRAIL],
    pub trail_n: usize,
    trail_t: f64,
}

/// The marks of a vole's run kept in the snow.
pub const TRAIL: usize = 10;

/// What the hunt says to the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Crouch,
    Leap { len: f64, shade: bool },
    Land { pan: f64 },
    Catch { knots: u32 },
    Miss { pan: f64 },
    Step { pan: f64 },
    Best { knots: u32 },
    Dusk,
    Dawn,
}

/// A hole a dive left in the snow.
#[derive(Clone, Copy)]
pub struct Hole {
    pub p: [f64; 2],
    pub turn: f64,
    pub seed: u64,
    /// seconds since the dive: the snow sifts back into it and it is gone in `HOLE_LIFE`
    pub age: f64,
}

/// How long a dive's hole stays in the snow (s): only the last dive's is plain, so an old hole is never
/// taken for the stir.
pub const HOLE_LIFE: f64 = 4.0;

impl Hole {
    /// How far the snow has filled it: 0 fresh, 1 half filled, 2 a faint dent.
    pub fn stage(&self) -> u64 {
        if self.age < 1.6 {
            0
        } else if self.age < 2.8 {
            1
        } else {
            2
        }
    }
}

/// The fox's own player in the attract mode: listens, turns, crouches as long as it guesses, leaps.
struct Ai {
    wait: f64,
    /// how far out its guess at the distance is this time (m)
    hold: f64,
}

pub struct Hunt {
    pub fox: Fox,
    pub vole: Vole,
    pub on: [bool; 2],
    /// voles caught this round (knots in the yarn), the most ever (the button), misses this round
    pub knots: u32,
    pub best: u32,
    pub misses: u32,
    pub holes: Vec<Hole>,
    pub events: Vec<Event>,
    /// the fox hunts by itself until a finger joins in, and again once left alone a while
    pub attract: bool,
    pub idle: f64,
    /// the light going down and coming up between rounds (s since it began)
    pub night: Option<f64>,
    /// the meadow's half extent (m) the fox and vole keep inside
    pub bounds: [f64; 2],
    rng: Rng,
    ai: Ai,
    /// a held finger: the point it is at (m)
    pub finger: Option<[f64; 2]>,
    holes_made: u64,
    /// the held beat at a catch: the meadow stands still this much longer (s)
    pub beat: f64,
    /// the vole just caught, its knot on its way to the yarn: where it was taken and seconds since
    pub prize: Option<([f64; 2], f64)>,
    /// the best round as it stood when this round began: the button sewn on the yarn stays put all round
    pub mark: u32,
    /// seconds since the last miss (a ball of wool dropped off the yarn)
    pub since_miss: f64,
    /// whether this round is a finger's, so its catches can be the best (the fox hunting by itself sets
    /// no mark)
    pub counts: bool,
    /// the round is the info card's demo's (its ghost finger's): played, never the best
    pub demo: bool,
    /// the leap in the air was the finger's (a leap the fox took by itself, landing after a finger took
    /// over, neither hangs a vole nor drops a ball)
    own: bool,
}

/// The beat the meadow holds still on a catch (s): six frames on ones.
pub const BEAT: f64 = 0.25;
/// How long the knot takes to fly from the fox's jaws to the yarn (s), and how long it is shown at all.
pub const PRIZE_FLY: f64 = 0.7;
pub const PRIZE: f64 = 1.5;

/// Seconds left alone before the fox hunts by itself again.
const ATTRACT_AFTER: f64 = 14.0;
/// The night between rounds (s).
const NIGHT: f64 = 2.2;
/// The most holes kept in the snow.
const MAX_HOLES: usize = 14;

impl Hunt {
    pub fn new(seed: u64) -> Hunt {
        let mut h = Hunt {
            fox: Fox {
                p: [-0.4, -1.6],
                heading: AXIS,
                want: AXIS,
                pose: Pose::Idle,
                ears: 0.0,
            },
            vole: Vole {
                p: [0.6, 0.6],
                dir: 0.0,
                left: 1.0,
                moving: true,
                bolt: 0.0,
                twitch: 0.0,
                taken: false,
                wait: 0.0,
                trail: [[0.0; 2]; TRAIL],
                trail_n: 0,
                trail_t: 0.0,
            },
            on: [true, true],
            knots: 0,
            best: 0,
            misses: 0,
            holes: Vec::with_capacity(MAX_HOLES),
            events: Vec::with_capacity(16),
            attract: true,
            idle: 0.0,
            night: None,
            bounds: [2.6, 6.0],
            rng: Rng::new(seed),
            ai: Ai {
                wait: 0.8,
                hold: 0.0,
            },
            finger: None,
            holes_made: 0,
            beat: 0.0,
            prize: None,
            mark: 0,
            since_miss: 10.0,
            counts: false,
            demo: false,
            own: false,
        };
        h.spawn();
        h.vole.p = [0.5, 0.7];
        h
    }

    /// The meadow the glass shows: the fox and the vole keep a margin inside it, below the yarn.
    pub fn set_bounds(&mut self, half: [f64; 2]) {
        self.bounds = [(half[0] - 0.55).max(1.0), (half[1] - 1.4).max(1.5)];
        let b = self.bounds;
        self.fox.p = clamp_in(self.fox.p, b);
        self.vole.p = clamp_in(self.vole.p, b);
    }

    fn spawn(&mut self) {
        let reach = 1.3 + (0.12 * self.knots as f64).min(1.4);
        let b = self.bounds;
        let mut p = self.fox.p;
        for _ in 0..12 {
            // a fox off to one side of the glass hears the next one toward the middle
            let home = bearing(self.fox.p, [0.0, -0.3]);
            let off = dist(self.fox.p, [0.0, -0.3]);
            let a = if off > 0.9 {
                home + self.rng.signed() * 1.3
            } else {
                self.rng.unit() * std::f64::consts::TAU
            };
            let d = reach + self.rng.unit() * 0.9;
            let q = [self.fox.p[0] + a.sin() * d, self.fox.p[1] + a.cos() * d];
            p = q;
            if q[0].abs() < b[0] && q[1].abs() < b[1] {
                break;
            }
        }
        self.vole = Vole {
            p: clamp_in(p, b),
            dir: self.rng.unit() * std::f64::consts::TAU,
            left: 0.6 + self.rng.unit(),
            moving: true,
            bolt: 0.0,
            twitch: 0.0,
            taken: false,
            wait: 0.0,
            trail: [[0.0; 2]; TRAIL],
            trail_n: 0,
            trail_t: 0.0,
        };
    }

    /// Whether a leap facing `h` is along the line (and the switch lets the fox feel it).
    pub fn shade(&self, h: f64) -> bool {
        self.on[0]
            && (turn(h, AXIS).abs() < ON_AXIS
                || turn(h, AXIS + std::f64::consts::PI).abs() < ON_AXIS)
    }

    /// The leap's length now, if crouched.
    pub fn crouch_len(&self) -> Option<f64> {
        match self.fox.pose {
            Pose::Crouch { held } => Some(leap_len(held)),
            _ => None,
        }
    }

    /// Whether the fox can be told what to do (not in the air or the snow, not in the night).
    fn ready(&self) -> bool {
        self.night.is_none() && matches!(self.fox.pose, Pose::Idle | Pose::Step { .. })
    }

    /// A finger came down at `w` (m); `demo`, the info card's ghost finger, whose round is played and
    /// hung on the yarn but never kept as the best.
    pub fn down(&mut self, w: [f64; 2], demo: bool) {
        self.idle = 0.0;
        if self.attract || (self.demo && !demo) {
            // the finger takes over the fox's hunt (or the demo's) as it is: the same vole, a clean yarn
            self.attract = false;
            self.counts = !demo;
            self.demo = demo;
            self.knots = 0;
            self.misses = 0;
            self.mark = self.best;
            if !matches!(self.fox.pose, Pose::Air { .. }) {
                self.fox.pose = Pose::Idle;
            }
            if self.vole.taken {
                self.spawn();
            }
        } else if demo {
            // the demo played in a finger's round: from here the round is the demo's
            self.demo = true;
            self.counts = false;
        }
        if self.night.is_some() {
            // a touch in the night brings the morning at once
            self.dawn();
        }
        if !self.ready() {
            return;
        }
        self.finger = Some(w);
        self.aim(w);
        self.fox.pose = Pose::Crouch { held: 0.0 };
        self.events.push(Event::Crouch);
    }

    /// The finger moved: the fox turns after it.
    pub fn moved(&mut self, w: [f64; 2]) {
        if self.finger.is_some() {
            self.finger = Some(w);
            self.idle = 0.0;
            self.aim(w);
        }
    }

    /// The finger was taken (the app sent away, Reduce Motion turned on, a pinch): no leap, the fox
    /// stands up out of its crouch.
    pub fn cancel(&mut self) {
        if self.finger.take().is_some() && matches!(self.fox.pose, Pose::Crouch { .. }) {
            self.fox.pose = Pose::Idle;
        }
    }

    /// The finger lifted.
    pub fn up(&mut self, w: [f64; 2]) {
        if self.finger.take().is_none() {
            return;
        }
        if let Pose::Crouch { held } = self.fox.pose {
            if held < TAP {
                // a tap: a few steps toward it
                let d = dist(self.fox.p, w).min(1.1);
                let to = clamp_in(add(self.fox.p, scale(ahead(self.fox.want), d)), self.bounds);
                self.fox.pose = Pose::Step {
                    from: self.fox.p,
                    to,
                    t: 0.0,
                };
                self.events.push(Event::Step { pan: self.pan(to) });
            } else {
                self.leap(held);
            }
        }
    }

    /// The fox turns to `w`; near enough the vole's rustle, its ears put it right on.
    fn aim(&mut self, w: [f64; 2]) {
        let mut b = bearing(self.fox.p, w);
        if dist(self.fox.p, w) < 0.15 {
            return;
        }
        let v = bearing(self.fox.p, self.vole.p);
        let heard = self.vole.twitch > 0.05 || !self.on[1];
        if heard && turn(b, v).abs() < 0.22 {
            b = v;
        }
        self.fox.want = b;
    }

    fn leap(&mut self, held: f64) {
        let len = leap_len(held);
        self.own = !self.attract;
        let shade = self.shade(self.fox.heading);
        let to = clamp_in(
            add(self.fox.p, scale(ahead(self.fox.heading), len)),
            [self.bounds[0] + 0.3, self.bounds[1] + 0.3],
        );
        self.fox.pose = Pose::Air {
            from: self.fox.p,
            to,
            u: 0.0,
            time: flight(len),
        };
        self.events.push(Event::Leap { len, shade });
    }

    fn new_round(&mut self) {
        self.counts = !self.attract;
        self.demo = false;
        self.mark = self.best;
        self.knots = 0;
        self.misses = 0;
        self.night = None;
        self.spawn();
    }

    fn dawn(&mut self) {
        self.night = None;
        self.new_round();
        self.events.push(Event::Dawn);
    }

    /// Where on the stereo stage a point is, −1 west to 1 east of the fox's ears... or of the glass.
    pub fn pan(&self, p: [f64; 2]) -> f64 {
        (p[0] / self.bounds[0].max(1.0)).clamp(-1.0, 1.0)
    }

    pub fn run(&mut self, dt: f64) {
        if self.beat > 0.0 {
            // the catch held: nothing moves for a few frames
            self.beat -= dt;
            return;
        }
        self.since_miss += dt;
        for hole in &mut self.holes {
            hole.age += dt;
        }
        self.holes.retain(|h| h.age < HOLE_LIFE);
        if let Some((_, a)) = self.prize.as_mut() {
            *a += dt;
            if *a > PRIZE {
                self.prize = None;
            }
        }
        self.idle += dt;
        if !self.attract && self.idle > ATTRACT_AFTER && self.finger.is_none() && self.ready() {
            self.attract = true;
            self.new_round();
        }
        if let Some(n) = self.night.as_mut() {
            *n += dt;
            if *n > NIGHT {
                self.dawn();
            }
        }
        self.run_vole(dt);
        self.run_fox(dt);
        if self.attract {
            self.run_ai(dt);
        }
    }

    fn run_vole(&mut self, dt: f64) {
        let b = self.bounds;
        let v = &mut self.vole;
        if v.taken {
            v.wait -= dt;
            if v.wait <= 0.0 && matches!(self.fox.pose, Pose::Idle) {
                self.spawn();
            }
            return;
        }
        v.left -= dt;
        let hurry = 1.0 + 0.09 * self.knots as f64;
        if v.left <= 0.0 {
            v.moving = !v.moving;
            v.left = if v.moving {
                (0.7 + self.rng.unit() * 0.9) * hurry.sqrt()
            } else {
                (0.5 + self.rng.unit() * 1.4) * hurry.sqrt()
            };
            v.dir += self.rng.signed() * 1.4;
        }
        let speed = if v.bolt > 0.0 {
            0.9
        } else if v.moving {
            (0.16 * hurry).min(0.5)
        } else {
            0.0
        };
        v.bolt = (v.bolt - dt).max(0.0);
        let step = scale(ahead(v.dir), speed * dt);
        let q = add(v.p, step);
        if q[0].abs() > b[0] || q[1].abs() > b[1] {
            // the edge of the meadow: it turns back in
            v.dir += std::f64::consts::PI * 0.7;
        }
        v.p = clamp_in(q, b);
        let target = if speed > 0.0 { 1.0 } else { 0.0 };
        v.twitch += (target - v.twitch) * (dt * 10.0).min(1.0);
        // a moving vole heaves the snow along its run; a still one lets the marks go, oldest first
        v.trail_t -= dt;
        if v.trail_t <= 0.0 {
            v.trail_t = 0.12;
            if speed > 0.0 {
                if v.trail_n == TRAIL {
                    v.trail.rotate_left(1);
                    v.trail_n -= 1;
                }
                v.trail[v.trail_n] = v.p;
                v.trail_n += 1;
            } else if v.trail_n > 0 {
                v.trail.rotate_left(1);
                v.trail_n -= 1;
            }
        }
    }

    fn run_fox(&mut self, dt: f64) {
        // the head turns quickly toward where it's wanted
        let d = turn(self.fox.heading, self.fox.want);
        let rate = if matches!(self.fox.pose, Pose::Air { .. }) {
            0.0
        } else {
            9.0
        };
        self.fox.heading =
            (self.fox.heading + d * (dt * rate).min(1.0)).rem_euclid(std::f64::consts::TAU);
        // the ears follow the rustle
        let v = bearing(self.fox.p, self.vole.p);
        let ear = if self.vole.twitch > 0.1 {
            turn(self.fox.heading, v).clamp(-0.6, 0.6)
        } else {
            0.0
        };
        self.fox.ears += (ear - self.fox.ears) * (dt * 6.0).min(1.0);
        match self.fox.pose {
            Pose::Idle => {}
            Pose::Step { from, to, t } => {
                let t = t + dt;
                let u = (t / 0.45).min(1.0);
                self.fox.p = [
                    from[0] + (to[0] - from[0]) * u,
                    from[1] + (to[1] - from[1]) * u,
                ];
                self.fox.pose = if u >= 1.0 {
                    Pose::Idle
                } else {
                    Pose::Step { from, to, t }
                };
            }
            Pose::Crouch { held } => {
                let held = held + dt;
                self.fox.pose = Pose::Crouch { held };
                if held > HOLD_MAX {
                    self.finger = None;
                    self.leap(held);
                }
            }
            Pose::Air { from, to, u, time } => {
                let u = u + dt / time;
                if u >= 1.0 {
                    self.fox.p = to;
                    self.land();
                } else {
                    self.fox.p = [
                        from[0] + (to[0] - from[0]) * u,
                        from[1] + (to[1] - from[1]) * u,
                    ];
                    self.fox.pose = Pose::Air { from, to, u, time };
                }
            }
            Pose::Dive { t, caught } => {
                let t = t + dt;
                self.fox.pose = if t > 0.55 {
                    Pose::Up { t: 0.0, caught }
                } else {
                    Pose::Dive { t, caught }
                };
            }
            Pose::Up { t, caught } => {
                let t = t + dt;
                if !caught && t < 0.3 {
                    // out of the empty hole backwards, so it shows: nothing in it
                    let back = scale(ahead(self.fox.heading), -1.3 * dt);
                    self.fox.p = clamp_in(add(self.fox.p, back), self.bounds);
                }
                self.fox.pose = if t > 1.0 {
                    Pose::Idle
                } else {
                    Pose::Up { t, caught }
                };
                if t > 1.0 && !caught && self.misses >= MISSES {
                    self.night = Some(0.0);
                    self.events.push(Event::Dusk);
                }
            }
        }
    }

    fn land(&mut self) {
        let nose = add(self.fox.p, scale(ahead(self.fox.heading), 0.2));
        let reach = if self.shade(self.fox.heading) {
            R_SHADE
        } else {
            R_EAR
        };
        let caught = !self.vole.taken && dist(nose, self.vole.p) < reach;
        // a leap scores in the round it was taken in: the fox's own, landing in a finger's round, doesn't
        let scores = self.attract || self.own;
        self.holes_made += 1;
        if self.holes.len() >= MAX_HOLES {
            self.holes.remove(0);
        }
        self.holes.push(Hole {
            p: self.fox.p,
            turn: self.fox.heading,
            seed: self.holes_made.wrapping_mul(7919),
            age: 0.0,
        });
        let pan = self.pan(self.fox.p);
        self.events.push(Event::Land { pan });
        if caught {
            self.vole.taken = true;
            self.vole.wait = 0.4;
            if scores {
                self.knots += 1;
            }
            self.events.push(Event::Catch { knots: self.knots });
            if self.counts && self.own && self.knots > self.best {
                self.best = self.knots;
                self.events.push(Event::Best { knots: self.knots });
            }
        } else {
            // (left to itself the fox never loses the light: the attract mode shows the hunt, not its end)
            if scores && (!self.attract || self.misses + 1 < MISSES) {
                self.misses += 1;
            }
            if scores {
                self.since_miss = 0.0;
            }
            self.events.push(Event::Miss { pan });
            // a near miss: it heard that, and runs
            if dist(nose, self.vole.p) < 1.0 {
                self.vole.bolt = 0.7;
                self.vole.moving = true;
                self.vole.left = 0.9;
                self.vole.dir = bearing(self.fox.p, self.vole.p);
            }
        }
        if caught {
            self.beat = BEAT;
            if scores {
                self.prize = Some((nose, 0.0));
            }
        } else if !self.vole.taken {
            // it heard that: wherever it is, the snow over it heaves as it runs
            self.vole.moving = true;
            self.vole.left = self.vole.left.max(0.8);
        }
        self.fox.pose = Pose::Dive { t: 0.0, caught };
    }

    /// Where the vole will be `dt` seconds on, if it keeps going.
    fn vole_in(&self, dt: f64) -> [f64; 2] {
        let v = &self.vole;
        let speed = if v.bolt > 0.0 {
            0.9
        } else if v.moving {
            0.16
        } else {
            0.0
        };
        clamp_in(
            add(v.p, scale(ahead(v.dir), speed * dt.min(v.left.max(0.0)))),
            self.bounds,
        )
    }

    fn run_ai(&mut self, dt: f64) {
        match self.fox.pose {
            Pose::Idle if self.night.is_none() && !self.vole.taken => {
                self.ai.wait -= dt;
                let d = dist(self.fox.p, self.vole.p);
                if self.ai.wait <= 0.0
                    && self.vole.twitch > 0.5
                    && !(LMIN + 0.5..LMAX - 0.3).contains(&d)
                {
                    // too near to leap, or too far: a few steps to a good distance
                    let away = if d < LMIN + 0.5 { -1.0 } else { 1.0 };
                    let to = add(
                        self.fox.p,
                        scale(ahead(bearing(self.fox.p, self.vole.p)), 0.9 * away),
                    );
                    let to = clamp_in(to, self.bounds);
                    self.fox.want = bearing(self.fox.p, self.vole.p);
                    self.fox.pose = Pose::Step {
                        from: self.fox.p,
                        to,
                        t: 0.0,
                    };
                    self.events.push(Event::Step { pan: self.pan(to) });
                    self.ai.wait = 0.3;
                } else if self.ai.wait <= 0.0 && self.vole.twitch > 0.5 {
                    // its guess at the distance: mostly good, sometimes well out
                    self.ai.hold = if self.rng.unit() < 0.3 {
                        0.75 * self.rng.signed().signum()
                    } else {
                        0.08 * self.rng.signed()
                    };
                    self.fox.pose = Pose::Crouch { held: 0.0 };
                    self.events.push(Event::Crouch);
                }
            }
            Pose::Crouch { held } if self.finger.is_none() => {
                let len = leap_len(held);
                let there = self.vole_in(flight(len) + 0.05);
                self.fox.want = bearing(self.fox.p, there);
                let need = (dist(self.fox.p, there) - 0.2 + self.ai.hold).clamp(LMIN, LMAX - 0.05);
                let facing = turn(self.fox.heading, self.fox.want).abs() < 0.08;
                if held > 0.25 && facing && len >= need {
                    self.leap(held);
                    self.ai.wait = 0.3 + self.rng.unit() * 0.8;
                }
            }
            _ => {}
        }
    }
}

pub fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn scale(a: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] * k, a[1] * k]
}

pub fn clamp_in(p: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let x = if p[0].is_finite() { p[0] } else { 0.0 };
    let y = if p[1].is_finite() { p[1] } else { 0.0 };
    [x.clamp(-b[0], b[0]), y.clamp(-b[1], b[1])]
}

#[cfg(test)]
#[path = "hunt_tests.rs"]
mod tests;
