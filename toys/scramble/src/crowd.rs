//! The crowd: Helbing and Molnár's social force model (Phys. Rev. E 51, 4282, 1995), with their numbers.
//! Each walker accelerates toward the speed and direction it wants (relaxing in τ = 0.5 s) and is pushed
//! off everyone near by a repulsion that falls off over σ = 0.3 m (V⁰ = 2.1 m²/s²); what lies behind it
//! counts half (c = 0.5, outside a 200° field of sight). Desired speeds are Gaussian, 1.34 ± 0.26 m/s,
//! capped at 1.3 times their own.
//!
//! Stepping aside is Karamouzas, Skinner and Guy's anticipation (Phys. Rev. Lett. 113, 238701, 2014): a
//! walker feels whoever it would run into if both kept on as they are, and the sooner the collision the
//! harder, E = k/τ² · e^(−τ/τ₀) with τ₀ ≈ 3 s; in their simulations, too, lanes formed by themselves.
//!
//! Nobody is told to form lanes. Walkers come in along the sidewalks, bank up behind the kerb while the
//! cars go, cross to the corner they want when every light turns, and leave along a sidewalk.

use crate::grid::Grid;
use crate::signal::Signal;
use crate::site::{add, dot, len, mul, sub, unit, Site, Way, V2};
use crate::trail::{self, Point, Trail};

/// The model's numbers (Helbing & Molnár 1995).
const TAU: f32 = 0.5;
const V0: f32 = 2.1;
const SIGMA: f32 = 0.3;
/// Anticipation's horizon (s, Karamouzas et al.), its strength (m²/s², tuned here), the two walkers' radii
/// together (m, drawn), the strongest push it gives (m/s²), and how far ahead a walker looks (m).
const TAU0: f32 = 3.0;
const K_TTC: f32 = 1.5;
const RADII: f32 = 0.5;
const TTC_MOST: f32 = 4.0;
const FORESIGHT: f32 = 5.0;
const BEHIND: f32 = 0.5;
/// cos of half the 200° field of sight
const SIGHT: f32 = -0.173_648_18;
const SPEED: (f32, f32) = (1.34, 0.26);
/// Beyond this no one is felt (m): the repulsion is under 1% of its strength there.
pub const REACH: f32 = 3.2;
/// The small random swerves the model allows for (m/s²; drawn).
const JITTER: f32 = 0.25;
/// How many arrive each second, across the four corners (drawn: about a thousand a crossing, SOURCES.md).
pub const ARRIVALS: f32 = 10.0;
pub const MOST: usize = 1500;
/// A side crossing's share of the trips from a corner (each side; the diagonal takes the rest), and how
/// deep behind the kerb the waiting crowd reaches (m): both drawn.
const SIDE_SHARE: f32 = 0.3;
const WAIT_DEEP: f32 = 4.5;
/// How far either side of a crosswalk's middle a crosser keeps to (m; drawn).
const WIDE: f32 = 3.4;
/// Past this far from the crossing a walker leaving is gone (m).
const GONE: f32 = 62.0;
/// How far a step may put a walker back on the pavement (m): the kerb is felt, not jumped; and how far
/// from the crossing's middle the kerbs hold (m): beyond, people cross the side streets as they come.
const KERB_STEP: f32 = 0.25;
const KERBS_HOLD: f32 = 42.0;
/// How near the far kerb a crosser has arrived (m): the crowd waiting there may not let it closer; and
/// how much longer than its own pace a crossing is reckoned to take in a crowd, to start it at all.
const ARRIVED: f32 = 3.0;
const ASHORE: f32 = 8.0;
const SLACK: f32 = 1.25;
/// For how long after the walk begins everyone at the kerb starts across, however slow (s).
const FRESH: f32 = 4.0;
/// How far into its crossing (a share of it) a crosser still turns back when the light ends.
const TURN_BACK: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// along a sidewalk to the kerb
    In,
    /// at the kerb, the light against them
    Wait,
    /// over the crossing, the pen down
    Cross,
    /// away along a sidewalk
    Out,
    /// the reader's own, under the finger
    Yours,
}

#[derive(Clone, Debug)]
pub struct Walker {
    pub p: V2,
    pub v: V2,
    pub v0: f32,
    pub stage: Stage,
    pub way: Way,
    /// where it is going now
    pub goal: V2,
    /// its sidewalk out: near the corner, then far along it
    pub out: [V2; 2],
    /// the kerb it waits at (a point on it, and its normal away from the road)
    pub kerb: V2,
    pub kerb_n: V2,
    /// where it stands while it waits: behind the kerb, in the crowd
    pub spot: V2,
    /// how far to one side of the crosswalk's middle it keeps (m)
    pub side: f32,
    /// its pen (0 red, 1 blue: which way it crosses; 2 the reader's black), and where the pen has been
    pub pen: u8,
    pub trail: Trail,
    /// its stride's phase (0..1)
    pub gait: f32,
    /// on a sidewalk: 0 making for its near point, 1 past it
    pub leg: u8,
    pub gone: bool,
}

/// The rules a switch turns.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// step aside: the repulsion along the other's coming step (off: only where the other stands)
    pub step_aside: bool,
    /// wait for the light (off: people cross as they come, whatever the light)
    pub wait: bool,
}

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn normal(&mut self) -> f32 {
        let u = self.unit().max(1e-6);
        let v = self.unit();
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }
}

pub struct Crowd {
    pub walkers: Vec<Walker>,
    pub rules: Rules,
    /// the crowd's own clock (s)
    pub now: f32,
    grid: Grid,
    rng: Rng,
    due: f32,
    force: Vec<V2>,
}

/// Helbing and Molnár's push off another walker `r` away (`rl` its length).
fn repel(r: V2, rl: f32) -> V2 {
    mul(r, V0 / SIGMA * (-rl / SIGMA).exp() / rl)
}

/// Karamouzas, Skinner and Guy's push off another `x` away, closing at relative velocity `v` (mine less
/// theirs): the gradient of k/τ² · e^(−τ/τ₀) in the time τ until we would touch; none if we never would.
fn anticipate(x: V2, v: V2) -> V2 {
    let a = dot(v, v);
    let b = dot(x, v);
    let c = dot(x, x) - RADII * RADII;
    if a < 1e-4 || b >= 0.0 {
        return [0.0; 2];
    }
    if c < 0.0 {
        // already touching: straight apart, as hard as it gets
        return mul(unit(x), TTC_MOST);
    }
    let d = b * b - a * c;
    if d <= 0.0 {
        return [0.0; 2];
    }
    let sd = d.sqrt();
    let tau = ((-b - sd) / a).max(0.05);
    if tau > 3.0 * TAU0 {
        return [0.0; 2];
    }
    let k = K_TTC * (-tau / TAU0).exp() / (tau * tau) * (2.0 / tau + 1.0 / TAU0);
    let grad = mul(add(v, mul(sub(mul(v, b), mul(x, a)), 1.0 / sd)), 1.0 / a);
    let f = mul(grad, -k);
    let l = len(f);
    if l > TTC_MOST {
        mul(f, TTC_MOST / l)
    } else {
        f
    }
}

/// One walker on to its next stage, or its next leg, if it has come far enough.
fn advance(w: &mut Walker, site: &Site, go: bool) {
    let d = len(sub(w.goal, w.p));
    match w.stage {
        // along the sidewalk to its near end, then to the kerb
        Stage::In if w.leg == 0 && d < 3.0 => {
            w.leg = 1;
            w.goal = w.spot;
        }
        Stage::In if w.leg == 1 && d < 2.5 => {
            w.stage = if go { Stage::Cross } else { Stage::Wait };
        }
        Stage::Wait if go => w.stage = Stage::Cross,
        Stage::Cross if over(w, site) => {
            w.stage = Stage::Out;
            w.leg = 0;
            w.goal = w.out[0];
        }
        Stage::Out if w.leg == 0 && d < 3.0 => {
            w.leg = 1;
            w.goal = w.out[1];
        }
        Stage::Out if (w.leg == 1 && d < 2.5) || len(w.p) > GONE => w.gone = true,
        _ => {}
    }
}

/// Whether a crosser is over: near its far kerb, or on the pavement near its far end with its way out
/// clear (not an island it passed on the way).
fn over(w: &Walker, site: &Site) -> bool {
    let (_, e) = site.ends(w.way);
    let ashore = len(sub(w.p, e)) < ASHORE && on_foot(site, w.p, w.out[0]);
    ashore || dot(sub(w.p, e), w.kerb_n) < ARRIVED
}

/// The push on `w` off `o` (none beyond `reach`). `moving`: `w` is walking and steps aside, so it feels
/// what is coming as well.
fn pair(w: &Walker, o: &Walker, reach: f32, moving: bool, heading: V2) -> Option<V2> {
    let r = sub(w.p, o.p);
    let rl = len(r);
    if rl > reach || rl < 1e-4 {
        return None;
    }
    let mut fab = if rl < REACH { repel(r, rl) } else { [0.0; 2] };
    if moving {
        fab = add(fab, anticipate(r, sub(w.v, o.v)));
    }
    // the reader's walker shoulders through: others give way to it more than it to them
    if o.stage == Stage::Yours {
        fab = mul(fab, 2.2);
    }
    // a waiting crowd lets those passing along the pavement, or arriving from the crossing, through it
    // (drawn)
    if o.stage == Stage::Wait && matches!(w.stage, Stage::In | Stage::Out | Stage::Cross) {
        fab = mul(fab, PARTS);
    }
    // whoever is outside the field of sight (behind) counts for less
    let seen = dot(heading, mul(r, -1.0 / rl)) >= SIGHT;
    Some(mul(fab, if seen { 1.0 } else { BEHIND }))
}

/// Whoever is not crossing keeps to the pavement: a walker in the road is put back toward its edge (a
/// little each step) and stops walking into it. The crossers and the reader's walker go where they like.
fn keep_off_road(w: &mut Walker, site: &Site, middle: V2) {
    if matches!(w.stage, Stage::Cross | Stage::Yours) {
        return;
    }
    if w.stage != Stage::Wait && len(sub(w.p, middle)) > KERBS_HOLD {
        return;
    }
    // one landed on an island steps off it across the side street's mouth to its sidewalk
    if w.stage == Stage::Out && w.leg == 0 && !on_foot(site, w.p, w.goal) {
        return;
    }
    let Some(out) = site.road.out(w.p) else {
        return;
    };
    let l = len(out);
    w.p = add(w.p, mul(out, l.min(KERB_STEP) / l));
    let n = mul(out, 1.0 / l);
    let into = dot(w.v, n);
    if into < 0.0 {
        w.v = sub(w.v, mul(n, into));
    }
}

/// How much of a waiting walker's push one passing through the crowd feels (drawn).
const PARTS: f32 = 0.4;

/// Whether the straight way from `a` to `b` is all pavement.
fn on_foot(site: &Site, a: V2, b: V2) -> bool {
    (0..=8).all(|k| site.road.depth(add(a, mul(sub(b, a), k as f32 / 8.0))) < 0.0)
}

/// Whether a crosser is still in the first part of its crossing (from `s` to `e`), near enough to turn
/// back when the light ends.
fn near_side(w: &Walker, s: V2, e: V2) -> bool {
    -dot(sub(w.p, s), w.kerb_n) < TURN_BACK * len(sub(e, s))
}

/// A point off the road: moved along `away` until it is on the pavement (and a little more).
fn pavement(site: &Site, p: V2, away: V2) -> V2 {
    let mut p = p;
    for _ in 0..60 {
        if site.road.depth(p) < -0.4 {
            break;
        }
        p = add(p, mul(away, 0.5));
    }
    p
}

/// Which pen a crossing takes: one for each way along an axis turned a little off north-east, so that no
/// crosswalk (the diagonals included) has both its directions in one colour.
fn pen_of(dir: V2) -> u8 {
    if dot(dir, [1.0, 0.4]) > 0.0 {
        0
    } else {
        1
    }
}

impl Crowd {
    pub fn new(seed: u64) -> Crowd {
        Crowd {
            walkers: Vec::with_capacity(MOST),
            rules: Rules {
                step_aside: true,
                wait: true,
            },
            now: 0.0,
            grid: Grid::new(-110.0, -110.0, 220.0, REACH),
            rng: Rng::new(seed),
            due: 0.0,
            force: Vec::new(),
        }
    }

    /// A trip: from a corner, to another, by its crosswalk.
    fn trip(&mut self, site: &Site, from: usize) -> Way {
        let pick = self.rng.unit();
        // the two diagonals take a large share, the scramble being the shortcut it is (drawn: no
        // source counts the shares)
        let to = if pick < SIDE_SHARE {
            (from + 1) % 4
        } else if pick < 2.0 * SIDE_SHARE {
            (from + 3) % 4
        } else {
            (from + 2) % 4
        };
        site.way(from, to).unwrap_or(Way {
            walk: 0,
            back: false,
        })
    }

    /// Someone new on a sidewalk of corner `from`; or, `waiting`, already at the kerb.
    pub fn arrive(&mut self, site: &Site, from: usize, waiting: bool) {
        if self.walkers.len() >= MOST {
            return;
        }
        let way = self.trip(site, from);
        let (s, e) = site.ends(way);
        let along = unit(sub(e, s));
        let n = mul(along, -1.0);
        let t = [-along[1], along[0]];
        let side = self.rng.range(-2.6, 2.6);
        let kerb = add(s, mul(t, side));
        // where it would stand waiting: a crowd behind the kerb, deeper the more of it, fanning out
        let deep = self.rng.range(0.3, 1.2) + self.rng.unit().powf(0.8) * WAIT_DEEP;
        let fan = self.rng.range(-1.0, 1.0) * deep * 0.45;
        let spot = pavement(site, add(add(kerb, mul(n, deep)), mul(t, fan)), n);
        let pick = |rng: &mut Rng, c: usize| {
            let arms = &site.corners[c].arms;
            arms[(rng.unit() * arms.len() as f32) as usize % arms.len()]
        };
        let arm_in = pick(&mut self.rng, from);
        let to = site.crosswalks[way.walk].corner_at(!way.back);
        let arm_out = pick(&mut self.rng, to);
        let jitter = [self.rng.range(-1.5, 1.5), self.rng.range(-1.5, 1.5)];
        let (p, stage, goal) = if waiting {
            (spot, Stage::Wait, spot)
        } else {
            let p = add(mul(add(arm_in[0], arm_in[1]), 0.5), jitter);
            let away = unit(sub(arm_in[0], arm_in[1]));
            (
                pavement(site, p, [-away[1], away[0]]),
                Stage::In,
                add(arm_in[0], jitter),
            )
        };
        let v0 = (SPEED.0 + SPEED.1 * self.rng.normal()).clamp(0.7, 2.1);
        self.walkers.push(Walker {
            p,
            v: [0.0, 0.0],
            v0,
            stage,
            way,
            goal,
            out: [add(arm_out[0], jitter), add(arm_out[1], jitter)],
            kerb,
            kerb_n: n,
            spot,
            side,
            pen: pen_of(along),
            trail: Trail::default(),
            gait: self.rng.unit(),
            leg: 0,
            gone: false,
        });
    }

    /// The reader's own walker, set down at `p`.
    pub fn yours(&mut self, p: V2) {
        self.release();
        self.walkers.push(Walker {
            p,
            v: [0.0, 0.0],
            v0: 1.7,
            stage: Stage::Yours,
            way: Way {
                walk: 0,
                back: false,
            },
            goal: p,
            out: [p, p],
            kerb: p,
            kerb_n: [0.0, 1.0],
            spot: p,
            side: 0.0,
            pen: 2,
            trail: Trail::default(),
            gait: 0.0,
            leg: 1,
            gone: false,
        });
    }

    /// Lets the reader's walker go on alone: on in the way it was walking, off along that line.
    pub fn release(&mut self) {
        for w in &mut self.walkers {
            if w.stage == Stage::Yours {
                let d = if len(w.v) > 0.2 {
                    unit(w.v)
                } else {
                    [0.0, 1.0]
                };
                w.stage = Stage::Out;
                w.leg = 1;
                w.out = [w.p, add(w.p, mul(d, 150.0))];
                w.goal = w.out[1];
            }
        }
    }

    /// Moves everyone on by `dt` seconds under the lights.
    pub fn step(&mut self, site: &Site, signal: &Signal, dt: f32) {
        self.now += dt;
        self.spawn(site, dt);
        self.stages(site, signal);
        self.forces(signal);
        let middle = site.middle();
        for (w, f) in self.walkers.iter_mut().zip(&self.force) {
            w.v = add(w.v, mul(*f, dt));
            let cap = 1.3 * w.v0;
            let s = len(w.v);
            if s > cap {
                w.v = mul(w.v, cap / s);
            }
            w.p = add(w.p, mul(w.v, dt));
            // at the kerb, the light against them: no one steps into the road (and one turned back
            // is eased off it)
            if w.stage == Stage::Wait {
                let into = dot(sub(w.p, w.kerb), w.kerb_n);
                if into < 0.0 {
                    w.p = sub(w.p, mul(w.kerb_n, into.max(-KERB_STEP)));
                    let vn = dot(w.v, w.kerb_n);
                    if vn < 0.0 {
                        w.v = sub(w.v, mul(w.kerb_n, vn));
                    }
                }
            }
            keep_off_road(w, site, middle);
            w.gait = (w.gait + len(w.v) * dt / 1.4).fract();
        }
        self.plot();
        self.walkers.retain(|w| !w.gone);
    }

    fn spawn(&mut self, site: &Site, dt: f32) {
        self.due += ARRIVALS * dt;
        while self.due >= 1.0 {
            self.due -= 1.0;
            let from = (self.rng.unit() * 4.0) as usize % 4;
            self.arrive(site, from, false);
        }
    }

    /// Who moves on to what: kerb, crossing, sidewalk, gone.
    fn stages(&mut self, site: &Site, signal: &Signal) {
        let walk = signal.go();
        // the walk and its flashing are over: whoever has not yet stepped off the kerb stays on it, and
        // whoever is still in the first part of the crossing turns back to it
        let over = signal.stop_lamp();
        let left = signal.left(self.now);
        // as the walk begins everyone at the kerb goes, the slow too
        let fresh = walk && signal.age(self.now) < FRESH;
        let heed = self.rules.wait;
        for w in &mut self.walkers {
            let was = w.stage;
            // later, no one heeding the lights starts a crossing they could not finish before it ends
            let (s, e) = site.ends(w.way);
            let go = !heed
                || fresh
                || (walk && SLACK * (len(sub(e, w.p)).max(len(sub(e, s)))) / w.v0 < left);
            advance(w, site, go);
            if over && heed && w.stage == Stage::Cross && (w.leg == 0 || near_side(w, s, e)) {
                w.stage = Stage::Wait;
                w.goal = w.spot;
            }
            if w.stage == Stage::Cross {
                // for the far kerb, wherever across the crosswalk it has come to be (so a step aside
                // holds), within the crosswalk's width
                let (_, e) = site.ends(w.way);
                let t = [w.kerb_n[1], -w.kerb_n[0]];
                let across = dot(sub(w.p, e), t).clamp(-WIDE, WIDE);
                w.goal = add(add(e, mul(t, across)), mul(w.kerb_n, -2.0));
            }
            // the pen comes down at the near kerb (`plot`) on a fresh trail; it lifts at the far one
            if was != Stage::Cross && w.stage == Stage::Cross {
                w.leg = 0;
                w.trail.clear();
            }
        }
    }

    /// Each walker's pull toward where it is going and the pushes off the others.
    fn forces(&mut self, signal: &Signal) {
        self.grid.fill(self.walkers.iter().map(|w| w.p));
        let n = self.walkers.len();
        self.force.clear();
        self.force.resize(n, [0.0, 0.0]);
        let ahead = self.rules.step_aside;
        // the walk flashing, people hurry; the cars' light on, whoever is still out there hurries more
        let hurry = match signal.phase {
            crate::signal::Phase::Walk => 1.0,
            crate::signal::Phase::Flash => 1.25,
            _ => 1.4,
        };
        for i in 0..n {
            let w = &self.walkers[i];
            let to = sub(w.goal, w.p);
            let e = unit(to);
            let mut want = w.v0;
            if matches!(w.stage, Stage::Wait) {
                want *= (len(to) / 1.5).min(1.0) * 0.6;
            } else if w.stage == Stage::Cross {
                want *= hurry;
            }
            let f = mul(sub(mul(e, want), w.v), 1.0 / TAU);
            let heading = if len(w.v) > 0.1 { unit(w.v) } else { e };
            // a walker standing at the kerb looks no further than its elbows
            let moving = ahead && len(w.v) > 0.3;
            let reach = if moving { FORESIGHT } else { REACH };
            let mut push = [0.0f32, 0.0];
            self.grid.near(w.p, reach, |j| {
                if j == i {
                    return;
                }
                if let Some(fab) = pair(w, &self.walkers[j], reach, moving, heading) {
                    push = add(push, fab);
                }
            });
            if w.stage == Stage::Yours {
                push = mul(push, 0.35);
            }
            if !ahead && w.stage == Stage::Cross {
                // no one steps aside: whoever is in the way is only slowed for, or stopped behind
                push = mul(heading, dot(push, heading));
            }
            let jitter = [self.rng.normal() * JITTER, self.rng.normal() * JITTER];
            self.force[i] = add(add(f, push), jitter);
        }
    }

    /// The pens: a point on a crosser's trail wherever it has gone far enough since the last.
    fn plot(&mut self) {
        let now = self.now;
        for w in &mut self.walkers {
            let yours = w.stage == Stage::Yours;
            if !(yours || w.stage == Stage::Cross) {
                continue;
            }
            // a crosser's pen comes down only as it steps off the kerb
            if !yours && w.leg == 0 {
                if dot(sub(w.p, w.kerb), w.kerb_n) >= 0.0 {
                    continue;
                }
                w.leg = 1;
            }
            let step = if yours {
                trail::STEP_YOURS
            } else {
                trail::STEP
            };
            let far = w.trail.last().is_none_or(|q| len(sub(w.p, q.at)) >= step);
            if far {
                w.trail.push(Point { at: w.p, t: now });
            }
        }
    }

    /// Steers the reader's walker toward the finger.
    pub fn lead(&mut self, to: V2) {
        for w in &mut self.walkers {
            if w.stage == Stage::Yours {
                w.goal = to;
            }
        }
    }

    /// Sets the crowd's clock back by `by` seconds, its trails' times with it.
    pub fn shift(&mut self, by: f32) {
        self.now -= by;
        self.walkers.iter_mut().for_each(|w| w.trail.shift(by));
    }

    /// How many are waiting at the kerbs, and crossing.
    pub fn counts(&self) -> (usize, usize) {
        let wait = self
            .walkers
            .iter()
            .filter(|w| w.stage == Stage::Wait)
            .count();
        let cross = self
            .walkers
            .iter()
            .filter(|w| w.stage == Stage::Cross)
            .count();
        (wait, cross)
    }
}
