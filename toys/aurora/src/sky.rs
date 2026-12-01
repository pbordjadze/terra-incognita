//! The sky over Yellowknife in a substorm: arcs and curtains along the magnetic east–west, each a list of
//! points on the ground beneath its lower border (km: `x` magnetic east, `y` magnetic north of the watcher),
//! carried by the plasma's flow (vortices: the westward travelling surge's head, a finger's stroke) and
//! drawn back toward their rest; and the cycle that drives them (`Stage`): the tail loads under a southward
//! field (growth: the quiet arc drifts equatorward, the others fade), lets go (onset: the arc brightens and
//! breaks into beads), the bulge races poleward and a surge rolls west (expansion), and the sky fades into
//! patches that blink on and off (recovery). Times are the real ones sped up (SOURCES.md says how far);
//! the pulsating patches keep their real periods.

/// Points along a curtain (`score.rs` sends this many a curtain to the instrument).
pub const NODES: usize = 48;
/// The rules, as switches.
pub const RULES: [&str; 4] = [
    "Red oxygen up high",
    "Pink edge when a storm breaks",
    "Rays follow the magnetic field",
    "Storms come and go",
];
pub const RED: usize = 0;
pub const PINK: usize = 1;
pub const RAYS: usize = 2;
pub const STORMS: usize = 3;

/// The onset's sudden brightening (toy seconds; a few minutes in the sky).
const ONSET_S: f32 = 2.2;
/// The expansion (toy seconds; 30–60 minutes in the sky).
const EXPANSION_S: f32 = 12.0;
/// The recovery (toy seconds; an hour or two in the sky).
const RECOVERY_S: f32 = 9.0;
/// The tail loads from empty to letting go in about 1 / LOAD_RATE toy seconds (about an hour in the sky).
const LOAD_RATE: f32 = 0.085;
/// After a gust (a swipe up) the tail lets go this long after (toy seconds).
const GUST_ONSET_S: f32 = 2.4;
/// The quiet arc's rest when a growth phase begins (km north) and where its drift equatorward stops.
const ARC_NORTH: f32 = 230.0;
const ARC_SOUTH: f32 = 25.0;
/// How fast a curtain is drawn back to its rest (1/s) and smoothed along its length (node² a second).
const RELAX: f32 = 0.35;
const SMOOTH: f32 = 3.0;
/// At most this many curtains, and patches.
pub const MAX_CURTAINS: usize = 10;
pub const MAX_PATCHES: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Growth,
    Onset,
    Expansion,
    Recovery,
}

/// A brightening running along a curtain from where it started (node index), both ways.
#[derive(Clone, Copy, Debug)]
pub struct Bead {
    pub at: f32,
    pub age: f32,
    pub amp: f32,
    /// nodes a second
    pub speed: f32,
}

#[derive(Clone, Debug)]
pub struct Curtain {
    pub pts: Vec<[f32; 2]>,
    pub rest: f32,
    /// km a second its rest moves north (negative: toward the equator)
    pub drift: f32,
    pub bright: f32,
    pub target: f32,
    /// seconds it takes to reach its target
    pub ease: f32,
    /// the lower border's height (km) and the ray tops' (km)
    pub h0: f32,
    pub h1: f32,
    pub seed: f32,
    /// seconds left; infinite for the arc
    pub life: f32,
    pub main: bool,
    pub centre: f32,
    pub half: f32,
    pub beads: Vec<Bead>,
    /// a slow wave along it: amplitude (km), wavelength (km), speed (km a second)
    pub wave: [f32; 3],
    /// seconds since a tap set it flaming (waves of light running up it), negative for none
    pub flame: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Vortex {
    pub at: [f32; 2],
    pub vel: [f32; 2],
    /// circulation (km² a second); its sign is the way it turns
    pub gamma: f32,
    pub core: f32,
    pub life: f32,
    pub finger: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub at: [f32; 2],
    pub r: [f32; 2],
    pub period: f32,
    pub clock: f32,
    pub duty: f32,
    pub bright: f32,
    pub seed: f32,
    pub life: f32,
}

/// What happened this step, for the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happened {
    Onset,
    Gust,
    Flare(f32),
    Stage,
    Blink(f32),
}

pub struct Sky {
    pub curtains: Vec<Curtain>,
    pub patches: Vec<Patch>,
    pub vortices: Vec<Vortex>,
    pub stage: Stage,
    pub stage_t: f32,
    /// the tail's stored energy (1: it lets go)
    pub load: f32,
    /// how stormy the sky is now, 0..1 (eased)
    pub storm: f32,
    /// the burst at the storm's breaking (onset and the surge's first seconds), when the hardest electrons
    /// reach low enough for nitrogen's pink fringe, 0..1 (eased)
    pub burst: f32,
    pub on: [bool; 4],
    pub happened: Vec<Happened>,
    onset_in: Option<f32>,
    spawn_in: f32,
    seed: u32,
    pub t: f32,
}

fn smooth(x: f32, to: f32, dt: f32, tau: f32) -> f32 {
    x + (to - x) * (1.0 - (-dt / tau.max(1e-3)).exp())
}

impl Curtain {
    pub fn new(rest: f32, centre: f32, half: f32, seed: f32) -> Curtain {
        let pts = (0..NODES)
            .map(|i| {
                let u = i as f32 / (NODES - 1) as f32;
                [centre - half + 2.0 * half * u, rest]
            })
            .collect();
        Curtain {
            pts,
            rest,
            drift: 0.0,
            bright: 0.0,
            target: 1.0,
            ease: 0.8,
            h0: 105.0,
            h1: 240.0,
            seed,
            life: f32::INFINITY,
            main: false,
            centre,
            half,
            beads: Vec::new(),
            flame: -1.0,
            wave: [
                18.0 + 14.0 * seed.fract(),
                260.0 + 200.0 * (seed * 7.3).fract(),
                -12.0,
            ],
        }
    }

    /// Its brightness at node `i` (the beads running along it, and its two ends fading off).
    pub fn at(&self, i: usize) -> f32 {
        let u = i as f32 / (NODES - 1) as f32;
        let ends = if self.flame >= 0.0 {
            // a ray bundle: its light dies away softly to both sides
            (-((u - 0.5) / 0.2).powi(2)).exp()
        } else {
            (u * (1.0 - u) * 4.0).clamp(0.0, 1.0).powf(1.5)
        };
        let mut b = 1.0;
        for k in &self.beads {
            let fade = (-k.age / 2.2).exp();
            for dir in [-1.0, 1.0] {
                let d = i as f32 - (k.at + dir * k.speed * k.age);
                b += k.amp * fade * (-(d * d) / 6.0).exp();
            }
        }
        self.bright * b * ends
    }

    fn step(&mut self, vortices: &[Vortex], t: f32, dt: f32) {
        self.rest += self.drift * dt;
        let half = self.half;
        let (centre, rest, wave, seed) = (self.centre, self.rest, self.wave, self.seed);
        let rest_at = |x: f32| {
            rest + wave[0]
                * (std::f32::consts::TAU * (x - wave[2] * t) / wave[1] + seed * 6.0).sin()
        };
        let n = self.pts.len();
        for (i, p) in self.pts.iter_mut().enumerate() {
            let mut v = [0.0, 0.0];
            for w in vortices {
                let d = [p[0] - w.at[0], p[1] - w.at[1]];
                let r2 = d[0] * d[0] + d[1] * d[1] + w.core * w.core;
                let k = w.gamma / (std::f32::consts::TAU * r2);
                v[0] += -d[1] * k;
                v[1] += d[0] * k;
            }
            let speed = (v[0] * v[0] + v[1] * v[1]).sqrt();
            if speed > 400.0 {
                v = [v[0] / speed * 400.0, v[1] / speed * 400.0];
            }
            p[0] += v[0] * dt;
            p[1] += v[1] * dt + (rest_at(p[0]) - p[1]) * (1.0 - (-RELAX * dt).exp());
            if i == 0 || i == n - 1 {
                let end = centre + if i == 0 { -half } else { half };
                p[0] += (end - p[0]) * (1.0 - (-2.0 * dt).exp());
            }
        }
        self.smooth(dt);
        resample(&mut self.pts);
        for b in &mut self.beads {
            b.age += dt;
        }
        if self.flame >= 0.0 {
            self.flame += dt;
        }
        self.beads.retain(|b| b.age < 6.0);
        self.bright = smooth(self.bright, self.target, dt, self.ease);
    }

    /// Curve-shortening: a fold or a curl slowly unwinds.
    fn smooth(&mut self, dt: f32) {
        let k = (SMOOTH * dt).min(0.45);
        let old = self.pts.clone();
        for i in 1..old.len() - 1 {
            for c in 0..2 {
                self.pts[i][c] += k * (old[i - 1][c] + old[i + 1][c] - 2.0 * old[i][c]) * 0.5;
            }
        }
    }
}

/// The points spaced evenly along the curve again, its two ends kept.
fn resample(pts: &mut [[f32; 2]]) {
    let n = pts.len();
    let mut acc = Vec::with_capacity(n);
    let mut total = 0.0;
    acc.push(0.0);
    for i in 1..n {
        let d = ((pts[i][0] - pts[i - 1][0]).powi(2) + (pts[i][1] - pts[i - 1][1]).powi(2)).sqrt();
        total += d;
        acc.push(total);
    }
    if !total.is_finite() || total <= 1e-3 {
        return;
    }
    let old = pts.to_vec();
    let mut j = 0;
    for (i, p) in pts.iter_mut().enumerate().take(n - 1).skip(1) {
        let want = total * i as f32 / (n - 1) as f32;
        while j < n - 2 && acc[j + 1] < want {
            j += 1;
        }
        let span = (acc[j + 1] - acc[j]).max(1e-6);
        let f = ((want - acc[j]) / span).clamp(0.0, 1.0);
        *p = [
            old[j][0] + (old[j + 1][0] - old[j][0]) * f,
            old[j][1] + (old[j + 1][1] - old[j][1]) * f,
        ];
    }
}

impl Sky {
    /// The sky a moment after an onset: the arc overhead bright and breaking up, the bulge racing poleward,
    /// a surge rolling west. Never a quiet sky to open on.
    pub fn new(seed: u32) -> Sky {
        let mut sky = Sky {
            curtains: Vec::new(),
            patches: Vec::new(),
            vortices: Vec::new(),
            stage: Stage::Growth,
            stage_t: 0.0,
            load: 0.95,
            storm: 0.0,
            burst: 0.0,
            on: [true; 4],
            happened: Vec::new(),
            onset_in: None,
            spawn_in: 0.0,
            seed: seed | 1,
            t: 0.0,
        };
        let mut arc = Curtain::new(ARC_SOUTH + 15.0, 0.0, 420.0, 0.37);
        arc.main = true;
        arc.bright = 0.7;
        arc.target = 0.7;
        sky.curtains.push(arc);
        sky.onset();
        for _ in 0..75 {
            sky.step(1.0 / 30.0);
        }
        sky.happened.clear();
        sky
    }

    pub fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn main_rest(&self) -> f32 {
        self.curtains
            .iter()
            .find(|c| c.main)
            .map(|c| c.rest)
            .unwrap_or(ARC_SOUTH)
    }

    fn set_stage(&mut self, s: Stage) {
        self.stage = s;
        self.stage_t = 0.0;
        self.happened.push(Happened::Stage);
    }

    /// The tail lets go: the arc brightens and breaks into beads, and a surge begins to roll west.
    fn onset(&mut self) {
        self.set_stage(Stage::Onset);
        self.happened.push(Happened::Onset);
        self.onset_in = None;
        let mut at = 0.0;
        let pick = self.rand();
        if let Some(arc) = self.curtains.iter_mut().find(|c| c.main) {
            arc.target = 2.4;
            arc.ease = 0.5;
            for k in 0..6 {
                arc.beads.push(Bead {
                    at: 8.0 + k as f32 * 6.5 + pick * 3.0,
                    age: 0.0,
                    amp: 1.1,
                    speed: 0.9,
                });
            }
            at = arc.rest;
            arc.drift = 0.0;
        }
        let x = 60.0 + 80.0 * self.rand();
        self.vortices.push(Vortex {
            at: [x, at + 30.0],
            vel: [-34.0, 9.0],
            gamma: -52000.0,
            core: 55.0,
            life: 9.0,
            finger: None,
        });
        self.spawn_in = 0.6;
    }

    /// A curtain thrown poleward of the arc in the expansion.
    fn spawn_poleward(&mut self) {
        if self.curtains.len() >= MAX_CURTAINS - 2 {
            return;
        }
        let base = self.main_rest();
        let (r0, r1, r2) = (self.rand(), self.rand(), self.rand());
        let rest = base + 30.0 + 60.0 * r0;
        let mut c = Curtain::new(rest, -40.0 + 80.0 * r1, 300.0 + 0.8 * rest, r2 * 9.7);
        c.drift = 28.0 + 26.0 * r0;
        c.target = 0.6 + 0.8 * r2;
        c.ease = 0.35;
        c.h0 = 100.0;
        c.life = EXPANSION_S + RECOVERY_S;
        self.curtains.push(c);
    }

    /// A gust of solar wind with its field turned south (a swipe up): the tail loads, and lets go soon.
    pub fn gust(&mut self) {
        self.happened.push(Happened::Gust);
        self.load = (self.load + 0.7).min(2.0);
        if !self.on[STORMS] {
            if let Some(arc) = self.curtains.iter_mut().find(|c| c.main) {
                arc.drift = -30.0;
                arc.target = 1.0;
            }
            return;
        }
        match self.stage {
            Stage::Recovery => self.begin_growth(),
            Stage::Expansion => {
                // a second intensification
                self.spawn_poleward();
                self.onset_in = Some(GUST_ONSET_S * 0.5);
            }
            _ => {}
        }
        if self.stage == Stage::Growth {
            self.onset_in = Some(self.onset_in.unwrap_or(GUST_ONSET_S).min(GUST_ONSET_S));
            if let Some(arc) = self.curtains.iter_mut().find(|c| c.main) {
                arc.drift = -(arc.rest - ARC_SOUTH).max(0.0) / GUST_ONSET_S;
                arc.target = 1.0;
            }
        }
    }

    fn begin_growth(&mut self) {
        self.set_stage(Stage::Growth);
        // the tail never quite empties: the next onset comes some seconds on (a sky left alone should
        // see a storm break about every half minute; SOURCES.md's speed-up)
        if self.on[STORMS] {
            self.load = self.load.max(0.4);
        }
        for c in &mut self.curtains {
            if c.main {
                c.main = false;
                c.life = c.life.min(3.0);
            }
            c.target = 0.0;
            c.ease = 2.5;
        }
        let r = self.rand();
        let mut arc = Curtain::new(ARC_NORTH, -30.0 + 60.0 * r, 600.0, r * 5.3);
        arc.main = true;
        arc.target = 0.75;
        arc.ease = 2.0;
        arc.drift = -(ARC_NORTH - ARC_SOUTH) / 11.0;
        self.curtains.retain(|c| c.bright > 0.02 || c.target > 0.0);
        self.curtains.truncate(MAX_CURTAINS - 3);
        self.curtains.push(arc);
        for p in &mut self.patches {
            p.life = p.life.min(1.5);
        }
    }

    fn begin_recovery(&mut self) {
        self.set_stage(Stage::Recovery);
        for c in &mut self.curtains {
            c.target = if c.main { 0.55 } else { 0.35 };
            c.ease = 4.0;
            c.drift *= 0.2;
        }
        while self.patches.len() < MAX_PATCHES {
            self.add_patch();
        }
    }

    fn add_patch(&mut self) {
        let base = self.main_rest();
        let (a, b, c, d, e) = (
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
        );
        let y = base - 120.0 + 170.0 * a;
        let x = (-0.45 + 0.9 * b) * (140.0 + 0.6 * y.abs());
        self.patches.push(Patch {
            at: [x, y],
            r: [7.0 + 12.0 * c, 6.0 + 8.0 * d],
            // pulsating aurora: periods of 2 to 20 seconds, the real ones
            period: 2.0 + 6.0 * e,
            clock: 10.0 * c,
            duty: 0.35 + 0.2 * d,
            bright: 0.0,
            seed: 13.0 * e,
            life: RECOVERY_S + 2.0,
        });
    }

    fn stages(&mut self, dt: f32) {
        self.stage_t += dt;
        if !self.on[STORMS] {
            if self.stage != Stage::Growth {
                self.set_stage(Stage::Growth);
            }
            self.load = 0.0;
            self.onset_in = None;
            for c in &mut self.curtains {
                if !c.main {
                    c.target = 0.0;
                    c.ease = 0.5;
                    c.life = c.life.min(2.0);
                } else {
                    c.target = c.target.min(0.8);
                    c.ease = 0.6;
                    if c.rest < ARC_SOUTH + 40.0 {
                        c.drift = 25.0;
                    } else if c.rest > ARC_NORTH - 60.0 {
                        c.drift = -10.0;
                    }
                }
            }
            for p in &mut self.patches {
                p.life = p.life.min(0.6);
            }
            if !self.curtains.iter().any(|c| c.main) {
                self.begin_growth();
                self.set_stage(Stage::Growth);
            }
            return;
        }
        match self.stage {
            Stage::Growth => self.growth(dt),
            Stage::Onset => {
                if self.stage_t > ONSET_S {
                    self.set_stage(Stage::Expansion);
                }
            }
            Stage::Expansion => {
                self.load = (self.load - dt * 0.06).max(0.0);
                self.spawn_in -= dt;
                if self.spawn_in <= 0.0 && self.stage_t < EXPANSION_S * 0.7 {
                    self.spawn_poleward();
                    self.spawn_in = 1.6 + 1.6 * self.rand();
                }
                if self.stage_t > EXPANSION_S {
                    self.begin_recovery();
                }
            }
            Stage::Recovery => {
                self.load = (self.load - dt * 0.03).max(0.0);
                if self.stage_t > RECOVERY_S {
                    self.begin_growth();
                }
            }
        }
        if self.stage != Stage::Growth {
            if let Some(t) = self.onset_in.as_mut() {
                *t -= dt;
                if *t <= 0.0 {
                    self.onset();
                }
            }
        }
    }

    fn growth(&mut self, dt: f32) {
        self.load += LOAD_RATE * dt;
        if let Some(arc) = self.curtains.iter_mut().find(|c| c.main) {
            if arc.rest <= ARC_SOUTH {
                arc.drift = 0.0;
            }
            arc.target = arc.target.max(0.5 + 0.35 * self.load.min(1.0));
        }
        if let Some(t) = self.onset_in.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.onset();
                return;
            }
        }
        if self.load >= 1.0 {
            self.onset();
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.stages(dt);
        let stormy = matches!(self.stage, Stage::Onset | Stage::Expansion) && self.on[STORMS];
        self.storm = smooth(
            self.storm,
            if stormy { 1.0 } else { 0.0 },
            dt,
            if stormy { 1.0 } else { 3.0 },
        );
        let bursting = self.on[STORMS]
            && (self.stage == Stage::Onset
                || (self.stage == Stage::Expansion && self.stage_t < 5.0));
        let to = if bursting { 1.0 } else { 0.0 };
        self.burst = smooth(self.burst, to, dt, if bursting { 0.5 } else { 1.8 });
        for w in &mut self.vortices {
            w.at[0] += w.vel[0] * dt;
            w.at[1] += w.vel[1] * dt;
            if w.finger.is_none() {
                w.life -= dt;
                w.gamma *= (-dt / 6.0).exp();
            }
        }
        self.vortices.retain(|w| w.finger.is_some() || w.life > 0.0);
        let (t, storm) = (self.t, self.storm);
        for c in &mut self.curtains {
            c.step(&self.vortices, t, dt);
            c.h0 = smooth(c.h0, 106.0 - 14.0 * storm, dt, 1.0);
            c.h1 = smooth(c.h1, 235.0 + 45.0 * storm, dt, 1.0);
            c.drift *= (-dt / 9.0).exp();
            if c.life.is_finite() {
                c.life -= dt;
                if c.life < 2.5 {
                    c.target = 0.0;
                    c.ease = c.ease.min(1.0);
                }
            }
        }
        self.curtains
            .retain(|c| c.life > 0.0 && c.pts.iter().all(|p| p[0].is_finite() && p[1].is_finite()));
        self.patches_step(dt);
    }

    fn patches_step(&mut self, dt: f32) {
        let mut blinks = Vec::new();
        for p in &mut self.patches {
            let was = (p.clock / p.period).fract() < p.duty;
            p.clock += dt;
            p.life -= dt;
            let on = (p.clock / p.period).fract() < p.duty;
            if on && !was {
                blinks.push(p.at[0]);
            }
            let fade = (p.life / 1.5).clamp(0.0, 1.0);
            let want = if on { 1.3 * fade } else { 0.0 };
            p.bright = smooth(p.bright, want, dt, if on { 0.08 } else { 0.22 });
        }
        for x in blinks {
            self.happened.push(Happened::Blink(x));
        }
        self.patches.retain(|p| p.life > 0.0);
    }

    /// A touch at a point of the ground (km): electrons come down the field line there. A short rayed band
    /// flares, waves of light running up its rays (flaming aurora), and fades; on a curtain, a bead of light
    /// also runs along it both ways.
    pub fn flare(&mut self, at: [f32; 2], reach: f32) {
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        let mut best: Option<(usize, usize, f32)> = None;
        for (ci, c) in self.curtains.iter().enumerate() {
            if c.bright < 0.15 {
                continue;
            }
            for (i, p) in c.pts.iter().enumerate() {
                let d = ((p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2)).sqrt();
                if d < reach && best.is_none_or(|b| d < b.2) {
                    best = Some((ci, i, d));
                }
            }
        }
        self.happened.push(Happened::Flare(at[0]));
        if let Some((ci, i, _)) = best {
            self.curtains[ci].beads.push(Bead {
                at: i as f32,
                age: 0.0,
                amp: 1.6,
                speed: 2.2,
            });
        }
        if self.curtains.len() >= MAX_CURTAINS {
            if let Some(i) = self.curtains.iter().position(|c| !c.main) {
                self.curtains.remove(i);
            }
        }
        let r = self.rand();
        let mut c = Curtain::new(at[1], at[0], 55.0 + 0.15 * at[1].abs(), r * 3.1);
        c.target = 0.75;
        c.ease = 0.12;
        c.life = 3.4;
        c.wave[0] = 4.0;
        c.flame = 0.0;
        self.curtains.push(c);
    }

    /// A finger on the sky at a point of the ground (km): a vortex in the flow that follows it, turning as
    /// hard as it moves, so a curtain it runs along rolls into a fold.
    pub fn finger(&mut self, id: u64, at: [f32; 2], vel: Option<[f32; 2]>) {
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        let vel = vel.filter(|v| v[0].is_finite() && v[1].is_finite());
        let i = match self.vortices.iter().position(|w| w.finger == Some(id)) {
            Some(i) => i,
            None => {
                if self.vortices.len() >= 8 {
                    self.vortices.remove(0);
                }
                self.vortices.push(Vortex {
                    at,
                    vel: [0.0, 0.0],
                    gamma: 0.0,
                    core: 45.0,
                    life: 3.0,
                    finger: Some(id),
                });
                self.vortices.len() - 1
            }
        };
        let w = &mut self.vortices[i];
        w.at = at;
        if let Some(v) = vel {
            let s = (v[0] * v[0] + v[1] * v[1]).sqrt().min(600.0);
            let sign = if v[0] >= 0.0 { 1.0 } else { -1.0 };
            let want = -sign * s * w.core * 7.0;
            w.gamma += (want - w.gamma) * 0.35;
            w.core = (45.0 + 0.15 * at[1].abs()).min(110.0);
        }
    }

    /// The finger lifted: its vortex drifts on and dies away.
    pub fn lift(&mut self, id: u64) {
        for w in &mut self.vortices {
            if w.finger == Some(id) {
                w.finger = None;
                w.life = 2.5;
                w.vel = [0.0, 0.0];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_cycles_and_stays_finite() {
        let mut s = Sky::new(7);
        let mut seen = std::collections::HashSet::new();
        for i in 0..30 * 120 {
            s.step(1.0 / 30.0);
            seen.insert(format!("{:?}", s.stage));
            if i % 400 == 0 {
                s.flare([0.0, 100.0], 80.0);
                s.finger(1, [10.0, 80.0], Some([200.0, 0.0]));
                s.lift(1);
            }
            for c in &s.curtains {
                assert!(c.pts.iter().all(|p| p[0].is_finite() && p[1].is_finite()));
            }
            assert!(s.curtains.len() <= MAX_CURTAINS);
        }
        assert_eq!(seen.len(), 4, "{seen:?}");
    }

    #[test]
    fn a_gust_brings_an_onset_soon() {
        let mut s = Sky::new(3);
        while s.stage != Stage::Recovery {
            s.step(0.05);
        }
        s.gust();
        let mut onset = false;
        for _ in 0..80 {
            s.step(0.05);
            onset |= s.happened.contains(&Happened::Onset);
            s.happened.clear();
        }
        assert!(onset);
    }

    #[test]
    fn huge_steps_and_nan_are_safe() {
        let mut s = Sky::new(1);
        s.step(f32::NAN);
        s.step(1e9);
        s.finger(2, [f32::NAN, 0.0], Some([f32::INFINITY, 0.0]));
        s.step(0.1);
        s.lift(2);
        s.step(0.1);
    }
}
