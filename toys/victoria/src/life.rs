//! The lilies' two nights and their beetles, on a day squeezed into eighty seconds.
//!
//! What the plant does (SOURCES.md): a bud opens at dusk, white, heating itself and smelling of
//! pineapple; scarab beetles (Cyclocephala) fly in from the flowers of the night before. It closes on them
//! and holds them through the day. The next dusk it opens again, pink, and lets them go, dusted with its
//! pollen, to that evening's white flowers; then it sinks. Each place on the lake holds one flower at a
//! time, so the places take turns: a new bud comes up the morning after its flower has gone.
//!
//! The day: dusk from 0 s (the openings), night from 29 s, dawn from 57 s (the closings), and the day
//! itself passed over in a dissolve from 70 s back to dusk at 80 s.

use crate::scene::{Rng, SLOTS};

/// The day's length, seconds.
pub const DAY: f32 = 80.0;
/// When the night's flowers start to sink, and dawn's closings.
const SINK_AT: f32 = 38.0;
const CLOSE_AT: f32 = 57.0;
const RISE_AT: f32 = 63.0;

/// How long each change takes, seconds.
const OPEN1_S: f32 = 9.0;
/// A tapped flower changes this much faster than one left to the clock, so the finger sees it answer.
const TAPPED_PACE: f32 = 2.5;
const OPEN2_S: f32 = 7.0;
const CLOSE_S: f32 = 6.0;
const SINK_S: f32 = 14.0;
const RISE_S: f32 = 7.0;
/// A petal's flood of paint, seconds.
pub const FLOOD_S: f32 = 0.55;

/// The rules as switches (the sheet): scent and warmth draw the beetles; the second night's pink; the
/// closing on the beetles at dawn.
pub const RULES: [&str; 3] = ["Warm and scented", "Turns pink", "Closes on them"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Coming up out of the water.
    Rising,
    Bud,
    /// The first dusk: opening white.
    Opening1,
    White,
    /// Dawn: closing round the beetles.
    Closing,
    Closed,
    /// The second dusk: opening pink.
    Opening2,
    Pink,
    Sinking,
    Gone,
}

/// Which paint a petal wears: none (bare cel, just inked), white, or the second night's pink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat {
    Bare,
    White,
    Pink,
}

/// One petal's paint: what it wore, what is flooding over it, and how far the flood has come (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wash {
    pub under: Coat,
    pub over: Coat,
    pub flood: f32,
}

impl Wash {
    fn set(&mut self, c: Coat) {
        if self.over == c && self.flood > 0.0 {
            return;
        }
        if self.flood >= 1.0 {
            self.under = self.over;
        }
        self.over = c;
        self.flood = if self.under == c { 1.0 } else { 0.0 };
    }
}

/// The petals of a flower, ring by ring from the outside: four sepals, then four whorls of petals.
pub const RINGS: [usize; 5] = [4, 12, 12, 10, 8];
pub const PETALS: usize = 46;

/// Where a petal's ring starts in the flat list.
pub fn ring_of(k: usize) -> (usize, usize) {
    let mut s = 0;
    for (r, n) in RINGS.iter().enumerate() {
        if k < s + n {
            return (r, k - s);
        }
        s += n;
    }
    (RINGS.len() - 1, 0)
}

#[derive(Clone, Debug)]
pub struct Flower {
    pub slot: usize,
    pub stage: Stage,
    /// The current change's progress, 0..1.
    pub p: f32,
    /// Seconds until the next change starts by itself (None: none due).
    pub wait: Option<f32>,
    pub petals: [Wash; PETALS],
    /// Beetles shut inside.
    pub inside: u32,
    /// How strongly it smells and warms (0..1).
    pub scent: f32,
    /// A seed for its little differences.
    pub seed: f32,
    /// How fast its change runs: a finger's tap hurries it.
    pub pace: f32,
}

impl Flower {
    fn new(slot: usize, stage: Stage, seed: f32) -> Flower {
        let coat = match stage {
            Stage::Rising | Stage::Bud | Stage::Gone => Coat::Bare,
            Stage::Opening2 | Stage::Pink | Stage::Sinking => Coat::Pink,
            _ => Coat::White,
        };
        let mut petals = [Wash {
            under: coat,
            over: coat,
            flood: 1.0,
        }; PETALS];
        // the sepals are painted from the start: the bud's armour
        for w in petals.iter_mut().take(RINGS[0]) {
            *w = Wash {
                under: Coat::White,
                over: Coat::White,
                flood: 1.0,
            };
        }
        Flower {
            slot,
            stage,
            p: 1.0,
            wait: None,
            petals,
            inside: 0,
            scent: 0.0,
            seed,
            pace: 1.0,
        }
    }
    pub fn is_white(&self) -> bool {
        matches!(self.stage, Stage::Opening1 | Stage::White)
            && !(self.stage == Stage::Opening1 && self.p < 0.25)
    }
    /// Whether it can be seen at all.
    pub fn shown(&self) -> bool {
        self.stage != Stage::Gone
    }
    fn change(&mut self, to: Stage) {
        self.stage = to;
        self.p = 0.0;
        self.wait = None;
        self.pace = 1.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// Shut in a flower.
    Inside(usize),
    /// Climbing out of a flower to its rim, 0..1.
    Climbing(usize, f32),
    /// Flying, toward a flower or (None) about the lake.
    Flying(Option<usize>),
    /// Spiralling down into a flower, 0..1.
    Diving(usize, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beetle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub doing: Doing,
    pub pollen: bool,
    /// Where it heads when no flower calls (metres), and when it picks another.
    pub roam: [f32; 3],
    pub roam_t: f32,
    pub seed: f32,
}

/// What happened this step, for the sound and the sparkles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A petal's flood finished: flower, petal, the coat it now wears.
    Filled(usize, usize, Coat),
    /// A flower began to open (true: the second night).
    Opens(usize, bool),
    Closes(usize),
    Sinks(usize),
    Rises(usize),
    TakeOff(usize),
    Lands(usize),
}

pub struct Life {
    pub flowers: Vec<Flower>,
    pub beetles: Vec<Beetle>,
    /// The time of day, 0..DAY.
    pub clock: f32,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    rng: Rng,
    released: f32,
}

impl Life {
    pub fn new(seed: u64) -> Life {
        let mut rng = Rng(seed | 1);
        let mut flowers = Vec::new();
        for (i, _) in SLOTS.iter().enumerate() {
            // tonight's buds at the even places, last night's flowers (closed, beetles inside) at the odd
            let stage = if i % 2 == 0 {
                Stage::Bud
            } else {
                Stage::Closed
            };
            let mut f = Flower::new(i, stage, rng.unit());
            if stage == Stage::Closed {
                f.inside = 3;
            }
            flowers.push(f);
        }
        let mut life = Life {
            flowers,
            beetles: Vec::new(),
            clock: DAY - 0.6,
            on: [true; 3],
            events: Vec::new(),
            rng,
            released: 0.0,
        };
        for i in 0..life.flowers.len() {
            for _ in 0..life.flowers[i].inside {
                let b = life.beetle_in(i);
                life.beetles.push(b);
            }
        }
        life
    }

    fn beetle_in(&mut self, i: usize) -> Beetle {
        let s = SLOTS[self.flowers[i].slot];
        Beetle {
            pos: [s.x, 0.1, s.z],
            vel: [0.0; 3],
            doing: Doing::Inside(i),
            pollen: true,
            roam: [s.x, 0.5, s.z],
            roam_t: 0.0,
            seed: self.rng.unit(),
        }
    }

    /// The flower's centre (metres): its place, at the height its stage holds it.
    pub fn centre(&self, i: usize) -> [f32; 3] {
        let f = &self.flowers[i];
        let s = SLOTS[f.slot];
        [s.x, crate::flower::height(f), s.z]
    }

    /// A finger on flower `i`: it goes on to what comes next, now.
    /// Whether a tap would move flower `i` on now.
    pub fn can_nudge(&self, i: usize) -> bool {
        self.flowers.get(i).is_some_and(|f| {
            f.p >= 1.0
                && matches!(
                    f.stage,
                    Stage::Bud | Stage::White | Stage::Closed | Stage::Pink
                )
        })
    }

    /// A flower already on its way (opening, closing, sinking) is hurried along by a touch; false if it
    /// already was, or is waiting.
    pub fn hurry(&mut self, i: usize) -> bool {
        match self.flowers.get_mut(i) {
            Some(f) if f.p < 1.0 && f.pace < TAPPED_PACE => {
                f.pace = TAPPED_PACE;
                true
            }
            _ => false,
        }
    }

    pub fn nudge(&mut self, i: usize) -> bool {
        let Some(f) = self.flowers.get(i) else {
            return false;
        };
        if f.p < 1.0 {
            return false;
        }
        let to = match f.stage {
            Stage::Bud => Stage::Opening1,
            Stage::White => Stage::Closing,
            Stage::Closed => Stage::Opening2,
            Stage::Pink => Stage::Sinking,
            _ => return false,
        };
        self.begin(i, to);
        self.flowers[i].pace = TAPPED_PACE;
        true
    }

    fn begin(&mut self, i: usize, to: Stage) {
        let pink = self.on[1];
        let trap = self.on[2];
        let f = &mut self.flowers[i];
        match to {
            Stage::Opening1 => self.events.push(Event::Opens(i, false)),
            Stage::Opening2 => {
                self.events.push(Event::Opens(i, true));
                // the second night's paint, flooding in from the heart outward
                if pink {
                    for k in RINGS[0]..PETALS {
                        f.petals[k].set(Coat::Pink);
                    }
                }
            }
            Stage::Closing => {
                if !trap {
                    return;
                }
                self.events.push(Event::Closes(i));
            }
            Stage::Sinking => self.events.push(Event::Sinks(i)),
            Stage::Rising => {
                *f = Flower::new(f.slot, Stage::Rising, f.seed);
                self.events.push(Event::Rises(i));
            }
            _ => {}
        }
        self.flowers[i].change(to);
    }

    /// The day's clock passed `at`.
    fn passed(&self, before: f32, at: f32) -> bool {
        let now = self.clock;
        if now >= before {
            before < at && at <= now
        } else {
            at > before || at <= now
        }
    }

    /// Schedules the day's changes as the clock passes their hour; each place a little after the last.
    fn schedule(&mut self, before: f32) {
        let dusk = self.passed(before, 0.0) || self.passed(before, DAY);
        let sink = self.passed(before, SINK_AT);
        let close = self.passed(before, CLOSE_AT) || (dusk && !self.on[2]);
        let rise = self.passed(before, RISE_AT);
        for i in 0..self.flowers.len() {
            let lag = 3.0 * i as f32 + 0.6 * self.flowers[i].seed;
            let f = &mut self.flowers[i];
            if f.wait.is_some() || f.p < 1.0 {
                continue;
            }
            let due = match f.stage {
                Stage::Bud | Stage::Closed => dusk,
                Stage::Pink => sink,
                // with no closing, last night's flower is still open at dusk, and goes on to its second night
                Stage::White => close,
                Stage::Gone => rise,
                _ => false,
            };
            if due {
                f.wait = Some(lag);
            }
        }
    }

    pub fn step(&mut self, dt: f32) {
        let before = self.clock;
        self.clock = (self.clock + dt) % DAY;
        self.schedule(before);
        for i in 0..self.flowers.len() {
            self.grow(i, dt);
        }
        self.floods(dt);
        self.fly(dt);
    }

    /// A change waiting its turn starts when its wait is over.
    fn wake(&mut self, i: usize, dt: f32) {
        let Some(w) = self.flowers[i].wait.as_mut() else {
            return;
        };
        *w -= dt;
        if *w > 0.0 {
            return;
        }
        let to = match self.flowers[i].stage {
            Stage::Bud => Some(Stage::Opening1),
            Stage::Closed => Some(Stage::Opening2),
            Stage::Pink => Some(Stage::Sinking),
            Stage::White if self.on[2] => Some(Stage::Closing),
            Stage::White if self.clock < 20.0 => Some(Stage::Opening2),
            Stage::Gone => Some(Stage::Rising),
            _ => None,
        };
        self.flowers[i].wait = None;
        if let Some(to) = to {
            self.begin(i, to);
        }
    }

    fn grow(&mut self, i: usize, dt: f32) {
        self.wake(i, dt);
        let scented = self.on[0];
        let f = &mut self.flowers[i];
        advance(f, dt);
        // the first night's flower warms and smells from early in its opening until it closes
        let want = if scented && f.is_white() { 1.0 } else { 0.0 };
        f.scent += (want - f.scent) * (dt / 1.2).min(1.0);
        // the opening's white: each petal floods as its whorl leans out of the bud
        if f.stage == Stage::Opening1 {
            for k in RINGS[0]..PETALS {
                let (r, j) = ring_of(k);
                let at = 0.12 + 0.14 * (r - 1) as f32 + 0.012 * j as f32;
                if f.p >= at && f.petals[k].over == Coat::Bare {
                    f.petals[k].set(Coat::White);
                }
            }
        }
    }

    fn floods(&mut self, dt: f32) {
        for (i, f) in self.flowers.iter_mut().enumerate() {
            let second = f.stage == Stage::Opening2;
            for k in 0..PETALS {
                let w = &mut f.petals[k];
                if w.flood >= 1.0 {
                    continue;
                }
                // the second night's pink comes in from the heart: inner whorls first
                if second && w.over == Coat::Pink {
                    let (r, j) = ring_of(k);
                    let at = 0.08 + 0.13 * (4 - r) as f32 + 0.01 * j as f32;
                    if f.p < at {
                        continue;
                    }
                }
                w.flood = (w.flood + dt / FLOOD_S).min(1.0);
                if w.flood >= 1.0 {
                    w.under = w.over;
                    self.events.push(Event::Filled(i, k, w.over));
                }
            }
        }
    }

    /// The reader turned a rule on or off: what it changes shows at once.
    pub fn set(&mut self, i: usize, on: bool) {
        if i >= self.on.len() {
            return;
        }
        self.on[i] = on;
        match i {
            // the pink: last night's flowers are washed and repainted (or painted pink again)
            1 => {
                for f in self.flowers.iter_mut() {
                    if matches!(f.stage, Stage::Opening2 | Stage::Pink | Stage::Sinking) {
                        let c = if on { Coat::Pink } else { Coat::White };
                        for k in RINGS[0]..PETALS {
                            f.petals[k].set(c);
                        }
                    }
                }
            }
            // no closing: a closed flower opens again and its beetles go
            2 if !on => {
                for i in 0..self.flowers.len() {
                    let f = &self.flowers[i];
                    if matches!(f.stage, Stage::Closed | Stage::Closing) && f.inside > 0 {
                        self.flowers[i].change(Stage::Opening1);
                        self.flowers[i].p = 0.5;
                        self.events.push(Event::Opens(i, false));
                    }
                }
            }
            _ => {}
        }
    }

    pub fn white_flowers(&self) -> impl Iterator<Item = usize> + '_ {
        self.flowers
            .iter()
            .enumerate()
            .filter(|(_, f)| f.is_white() && f.scent > 0.3)
            .map(|(i, _)| i)
    }

    /// Spends `dt` on letting beetles out: one every so often from each open flower that should let them go.
    fn release(&mut self, dt: f32) {
        self.released -= dt;
        if self.released > 0.0 {
            return;
        }
        let trap = self.on[2];
        for i in 0..self.flowers.len() {
            let f = &self.flowers[i];
            let lets_go = match f.stage {
                Stage::Opening2 => f.p > 0.45,
                Stage::Pink | Stage::Sinking => true,
                // with no closing, the first night's guests leave at dawn
                Stage::White | Stage::Opening1 => {
                    !trap && self.clock > CLOSE_AT - 1.0 && self.clock < RISE_AT + 4.0
                }
                _ => false,
            };
            if !lets_go || f.inside == 0 {
                continue;
            }
            if let Some(b) = self
                .beetles
                .iter_mut()
                .find(|b| b.doing == Doing::Inside(i))
            {
                b.doing = Doing::Climbing(i, 0.0);
                self.flowers[i].inside -= 1;
                self.released = 0.7;
                return;
            }
        }
    }

    fn fly(&mut self, dt: f32) {
        self.release(dt);
        let whites: Vec<usize> = self.white_flowers().collect();
        let centres: Vec<[f32; 3]> = (0..self.flowers.len()).map(|i| self.centre(i)).collect();
        let open: Vec<bool> = self
            .flowers
            .iter()
            .map(|f| {
                !matches!(
                    f.stage,
                    Stage::Closing | Stage::Closed | Stage::Gone | Stage::Sinking
                )
            })
            .collect();
        let mut lands = Vec::new();
        for (bi, b) in self.beetles.iter_mut().enumerate() {
            match b.doing {
                Doing::Inside(i) => {
                    b.pos = centres[i];
                }
                Doing::Climbing(i, u) => {
                    let u = u + dt / 1.1;
                    let c = centres[i];
                    let a = b.seed * std::f32::consts::TAU;
                    let r = 0.05 + 0.13 * u;
                    b.pos = [
                        c[0] + r * a.cos(),
                        c[1] + 0.03 + 0.03 * u,
                        c[2] + r * a.sin(),
                    ];
                    b.vel = [a.cos() * 0.1, 0.0, a.sin() * 0.1];
                    b.doing = if u >= 1.0 {
                        b.pollen = true;
                        b.vel = [a.cos() * 0.4, 0.9, a.sin() * 0.4];
                        self.events.push(Event::TakeOff(bi));
                        Doing::Flying(None)
                    } else {
                        Doing::Climbing(i, u)
                    };
                }
                Doing::Flying(target) => {
                    b.doing = flight(b, bi, target, dt, &whites, &centres);
                }
                Doing::Diving(t, u) => {
                    if !open[t] {
                        b.doing = Doing::Flying(None);
                        continue;
                    }
                    let u = u + dt / 0.8;
                    let c = centres[t];
                    let a = u * 9.0 + b.seed * 6.0;
                    let r = 0.12 * (1.0 - u);
                    b.pos = [
                        c[0] + r * a.cos(),
                        c[1] + 0.2 * (1.0 - u) + 0.02,
                        c[2] + r * a.sin(),
                    ];
                    b.vel = [-a.sin() * 0.6, -0.25, a.cos() * 0.6];
                    if u >= 1.0 {
                        b.doing = Doing::Inside(t);
                        b.pollen = false;
                        lands.push(t);
                        self.events.push(Event::Lands(bi));
                    } else {
                        b.doing = Doing::Diving(t, u);
                    }
                }
            }
        }
        for t in lands {
            self.flowers[t].inside += 1;
        }
    }

    /// The clock and the rules, to keep while the app is away.
    pub fn save(&self) -> String {
        format!("{{\"clock\":{:.3}}}", self.clock)
    }
}

/// A beetle in flight: toward the nearest white flower that smells (not the one it left), looping in over
/// it and then down; with none calling, about the lake. Clumsy flight: steering with a wobble.
fn flight(
    b: &mut Beetle,
    bi: usize,
    target: Option<usize>,
    dt: f32,
    whites: &[usize],
    centres: &[[f32; 3]],
) -> Doing {
    let wob = bi as f32 * 1.7;
    let mut tgt = target.filter(|t| whites.contains(t));
    if tgt.is_none() {
        let cost = |a: usize| dist2(b.pos, centres[a]) + 0.7 * (a as f32 - b.seed * 6.0).abs();
        tgt = whites
            .iter()
            .copied()
            .min_by(|&a, &c| cost(a).total_cmp(&cost(c)));
    }
    let goal = match tgt {
        Some(t) => {
            let c = centres[t];
            [c[0], c[1] + 0.22, c[2]]
        }
        None => {
            b.roam_t -= dt;
            if b.roam_t <= 0.0 {
                // about the nearer flowers, where it can be seen
                let s = SLOTS[(b.seed * 97.0 + bi as f32) as usize % 4];
                let k = (bi as f32 * 3.1 + b.pos[0] * 7.0).sin();
                b.roam = [
                    s.x + 0.6 * k,
                    0.35 + 0.3 * (k * 3.0).cos().abs(),
                    s.z + 0.5 * (k * 5.0).sin(),
                ];
                b.roam_t = 2.2;
            }
            b.roam
        }
    };
    let d = [goal[0] - b.pos[0], goal[1] - b.pos[1], goal[2] - b.pos[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
    let speed = if tgt.is_some() { 1.1 } else { 0.7 };
    let wx = (b.roam_t * 3.0 + wob).sin() * 0.5;
    let wy = (b.roam_t * 2.3 + wob * 0.7).cos() * 0.35;
    for (k, w) in [wx, wy, -wx].iter().enumerate() {
        let want = d[k] / len * speed + w;
        b.vel[k] += (want - b.vel[k]) * (dt * 2.2).min(1.0);
    }
    if tgt.is_some() {
        b.roam_t -= dt;
    }
    for k in 0..3 {
        b.pos[k] += b.vel[k] * dt;
    }
    b.pos[1] = b.pos[1].max(0.12);
    b.pos[2] = b.pos[2].max(0.6);
    match tgt {
        Some(t) if len < 0.18 => Doing::Diving(t, 0.0),
        _ => Doing::Flying(tgt),
    }
}

/// A change under way goes on, and ends in the stage it leads to.
fn advance(f: &mut Flower, dt: f32) {
    let span = match f.stage {
        Stage::Opening1 => OPEN1_S,
        Stage::Opening2 => OPEN2_S,
        Stage::Closing => CLOSE_S,
        Stage::Sinking => SINK_S,
        Stage::Rising => RISE_S,
        _ => 0.0,
    };
    if f.p >= 1.0 || span <= 0.0 {
        return;
    }
    f.p = (f.p + dt * f.pace / span).min(1.0);
    if f.p >= 1.0 {
        f.stage = match f.stage {
            Stage::Opening1 => Stage::White,
            Stage::Opening2 => Stage::Pink,
            Stage::Closing => Stage::Closed,
            Stage::Sinking => Stage::Gone,
            Stage::Rising => Stage::Bud,
            s => s,
        };
    }
}

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_opens_and_closes_every_place_in_turn() {
        let mut l = Life::new(7);
        let mut seen_white = false;
        let mut seen_pink = false;
        let mut landed = 0;
        for _ in 0..(DAY as usize * 2 * 30) {
            l.step(1.0 / 30.0);
            seen_white |= l.flowers.iter().any(|f| f.stage == Stage::White);
            seen_pink |= l.flowers.iter().any(|f| f.stage == Stage::Pink);
            landed += l
                .events
                .iter()
                .filter(|e| matches!(e, Event::Lands(_)))
                .count();
            l.events.clear();
        }
        assert!(seen_white && seen_pink);
        assert!(landed >= 5, "beetles landed {landed}");
        // the beetles are all still somewhere
        assert_eq!(l.beetles.len(), 9);
    }

    #[test]
    fn a_storm_of_taps_and_switches_breaks_nothing() {
        let mut l = Life::new(3);
        let mut r = Rng(99);
        for step in 0..20_000 {
            if step % 3 == 0 {
                l.nudge((r.unit() * 8.0) as usize);
            }
            if step % 97 == 0 {
                l.set((r.unit() * 4.0) as usize, r.unit() > 0.5);
            }
            l.step(r.range(0.0, 0.1));
            l.events.clear();
            let inside: u32 = l.flowers.iter().map(|f| f.inside).sum();
            let held = l
                .beetles
                .iter()
                .filter(|b| matches!(b.doing, Doing::Inside(_)))
                .count() as u32;
            assert_eq!(inside, held, "step {step}");
            assert!(l
                .beetles
                .iter()
                .all(|b| b.pos.iter().all(|v| v.is_finite())));
        }
    }

    #[test]
    fn a_nudge_moves_a_bud_on() {
        let mut l = Life::new(7);
        assert!(l.nudge(0));
        assert_eq!(l.flowers[0].stage, Stage::Opening1);
    }
}
