//! Ilulissat Icefjord in section, from the front of Sermeq Kujalleq (right) to the sill at the fjord's mouth
//! (left), its length squeezed to a kilometre (the real fjord is about 50 km long; its depths and the ice are
//! at true scale). The glacier flows in from the right; crevasses open in it and deepen as they near the front
//! (the ice is pulled apart there); the sea eats at its foot, a notch at the waterline where seracs come away
//! and a hollow at the bed where the meltwater plume rises; when a crevasse reaches the bed, the slab ahead of it
//! goes, full height, and floats (`body.rs`): rolling over if it is narrower than about three quarters of its
//! height. The bergs drift down the fjord and ground on the sill (about 250 m deep) until they melt enough to
//! cross it (SOURCES.md).

use crate::body::{self, Body, Kind};
use crate::sea::{self, Sea};

/// The ice's top above the sea at the front (m) and how much it rises inland (m a metre).
pub const FREEBOARD: f32 = 72.0;
const SURFACE_RISE: f32 = 0.05;
/// How fast the glacier comes on (m/s of the toy's time; the real one moves tens of metres a day).
pub const FLOW: f32 = 5.0;
/// Crevasses: how far apart they open (m), how fast they deepen near the front.
const CREV_MIN: f32 = 130.0;
const CREV_MAX: f32 = 400.0;
const CREV_RATE: f32 = 26.0;
const CREV_REACH: f32 = 260.0;
/// Seracs on the cliff: their widths (m) and how fast the outermost one's crack runs (a second⁻¹).
const SERAC_MIN: f32 = 24.0;
const SERAC_MAX: f32 = 46.0;
const SERAC_RATE: f32 = 0.16;
/// The sea's undercutting (m/s): the waterline notch, the plume's hollow at the bed.
const NOTCH_RATE: f32 = 1.3;
const HOLLOW_RATE: f32 = 2.4;
/// The current down the fjord the bergs drift on (m/s), and how fast they melt below the water (m/s).
const DRIFT: f32 = -12.0;
const MELT: f32 = 0.35;
/// At most this many bergs: past it, the oldest melts away faster.
const MAX_BODIES: usize = 7;
/// The plate's left edge is x = 0; it runs about this far (m).
pub const VIEW_W: f32 = 640.0;
/// The world x the plate is centred on (m): between the sill and the front.
pub const VIEW_CX: f32 = 490.0;

/// The rules as switches, in order.
pub const RULES: [&str; 4] = [
    "The sea eats away the foot",
    "A slab taller than it is wide rolls over",
    "A roll throws a wave",
    "The sill holds the deep bergs",
];

/// A berg aground on the sill (not on the glacier's shoal).
pub fn on_sill(b: &Body) -> bool {
    b.aground > 0.0 && b.pos[0] < 340.0
}

/// The fjord's bed (m, negative below the sea), from the sill to the glacier: the sill's crest about 250 m
/// down, the basin behind it about 700 m, and the shoal the glacier stands on (its moraine), about 330 m.
pub fn bed(x: f32, sill: bool) -> f32 {
    const P: [(f32, f32); 10] = [
        (-285.0, -380.0),
        (15.0, -330.0),
        (200.0, -245.0),
        (290.0, -300.0),
        (380.0, -560.0),
        (470.0, -700.0),
        (600.0, -640.0),
        (700.0, -330.0),
        (900.0, -320.0),
        (1600.0, -310.0),
    ];
    let mut y = P[P.len() - 1].1;
    if x <= P[0].0 {
        y = P[0].1;
    } else {
        for w in P.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            if x <= x1 {
                let t = (x - x0) / (x1 - x0);
                let s = t * t * (3.0 - 2.0 * t);
                y = y0 + (y1 - y0) * s;
                break;
            }
        }
    }
    // a little rubble on the moraine (fixed)
    y += (x * 0.031).sin() * 6.0 + (x * 0.093 + 1.3).sin() * 3.0;
    if !sill && x < 380.0 {
        // the sill switched off: the mouth as deep as the basin
        let k = ((380.0 - x) / 200.0).clamp(0.0, 1.0);
        y = y + (-700.0 - y) * k;
    }
    y
}

#[derive(Clone, Copy)]
pub struct Crev {
    pub x: f32,
    pub depth: f32,
}

/// What happened this step, for the sound and the spray.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a crack ran (x, y, how far it got 0..1)
    Crack([f32; 2], f32),
    /// a serac came off the cliff (x, its size m)
    Serac(f32, f32),
    /// a slab came off the front (x, its height m, will it roll)
    Calve(f32, f32, bool),
    /// something hit the water (x, how hard)
    Splash(f32, f32),
    /// a finger in the water (x, y)
    Drop([f32; 2]),
}

pub struct Glacier {
    /// the face under water and the cliff above (x, m); the cliff stands back where seracs came off
    pub front: f32,
    pub cliff: f32,
    pub crevs: Vec<Crev>,
    /// the seracs' cracks between the cliff and the first crevasse (x), and how far the outermost has run
    pub seracs: Vec<f32>,
    pub serac_crack: f32,
    /// the waterline notch and the hollow at the bed (m into the face)
    pub notch: f32,
    pub hollow: f32,
    /// where the next crevasse opens
    next_crev: f32,
    /// how far the ice has come (m), for the lines rolled on it to ride with it
    pub travel: f32,
}

pub struct Fjord {
    pub glacier: Glacier,
    pub sea: Sea,
    pub bodies: Vec<Body>,
    pub on: [bool; 4],
    pub events: Vec<Event>,
    pub t: f32,
    rng: u64,
    next_id: u32,
    scratch: Vec<[f32; 2]>,
    /// the loudest grinding on rock and the hardest knock this frame (for the sound)
    pub grind: f32,
    pub knock: f32,
    /// the strongest roll going now (its power, for the thunder)
    pub roll: f32,
    /// When the last slab came off (s): the front needs a moment before the next.
    calved_at: f32,
}

impl Fjord {
    pub fn new(seed: u64) -> Fjord {
        let mut f = Fjord {
            glacier: Glacier {
                front: 700.0,
                cliff: 700.0,
                crevs: Vec::new(),
                seracs: Vec::new(),
                serac_crack: 0.0,
                notch: 0.0,
                hollow: 0.0,
                next_crev: 0.0,
                travel: 0.0,
            },
            sea: Sea::new(),
            bodies: Vec::new(),
            on: [true; 4],
            events: Vec::new(),
            t: 0.0,
            rng: seed | 1,
            next_id: 1,
            scratch: Vec::with_capacity(32),
            grind: 0.0,
            knock: 0.0,
            roll: 0.0,
            calved_at: -10.0,
        };
        f.opening();
        f
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// The glacier's top at `x` (m above the sea).
    pub fn surface(&self, x: f32) -> f32 {
        FREEBOARD + (x - self.glacier.front).max(0.0) * SURFACE_RISE
    }

    /// Where the glacier's face stands at height `y` (x, m): the cliff above the water (its notch at the
    /// waterline), the face below, hollowed at the bed.
    pub fn face(&self, y: f32) -> f32 {
        let g = &self.glacier;
        if y > self.surface(g.cliff) + 1.0 {
            return 1e9;
        }
        if y >= 0.0 {
            let notch = g.notch * (1.0 - (y / 14.0).min(1.0));
            return g.cliff + notch.max(0.0);
        }
        let b = bed(g.front, true);
        let up = (y - b) / 140.0;
        let hollow = if up < 1.0 {
            g.hollow * (1.0 - up.max(0.0)).sqrt()
        } else {
            0.0
        };
        let notch = g.notch * (1.0 - (-y / 10.0).min(1.0));
        // the foot under the cliff runs out to the face
        g.front + hollow + notch
    }

    /// The opening: a slab just off the front already going over, its wave running into the brash; behind
    /// it the front loaded again, its first crevasse most of the way down (a tap brings the next slab off;
    /// left alone it goes in a few seconds), a serac about to go; and a towering berg stranded on the sill.
    fn opening(&mut self) {
        self.glacier.next_crev = self.glacier.front + 175.0;
        while self.glacier.next_crev < 1500.0 {
            self.spawn_crev();
        }
        let h_front = FREEBOARD - bed(self.glacier.front, true);
        if let Some(c) = self.glacier.crevs.first_mut() {
            c.depth = 0.64 * h_front;
        }
        self.new_seracs();
        self.glacier.serac_crack = 0.82;
        self.glacier.notch = 6.0;
        self.glacier.hollow = 30.0;
        // the slab that has just gone, full height, its top already falling toward the sea
        let top = FREEBOARD;
        let bot = top - h_front + 6.0;
        let slab = slab_outline_full(440.0, 440.0, 580.0, bot, top, &[495.0, 545.0], 0.0, 0.0);
        let mut b = Body::new(&slab, Kind::Slab, self.id());
        b.ang = 0.5;
        b.w = 0.25;
        b.vel = [-6.0, 0.0];
        self.bodies.push(b);
        // a berg stranded on the sill, leaning where it grounded: deeper than the sill is
        let stranded = rect(70.0, -282.0, 300.0, 40.0);
        let mut a = Body::new(&stranded, Kind::Slab, self.id());
        a.rolled = true;
        a.ang = -0.1;
        self.bodies.push(a);
        // the wave the slab threw, running down the fjord
        for i in 0..sea::N {
            let x = sea::X0 + i as f32 * sea::DX;
            let d = (x - 380.0) / 45.0;
            self.sea.h[i] = 9.0 * (-d * d).exp();
        }
    }

    fn id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1);
        self.next_id
    }

    fn spawn_crev(&mut self) {
        let wide = self.rand() < 0.16;
        let gap = if wide {
            // now and then a block wider than three quarters of its height: it won't roll
            520.0 + 60.0 * self.rand()
        } else {
            CREV_MIN + (CREV_MAX - CREV_MIN) * self.rand()
        };
        let x = self.glacier.next_crev;
        self.glacier.crevs.push(Crev { x, depth: 0.0 });
        self.glacier.next_crev = x + gap;
    }

    fn new_seracs(&mut self) {
        let g_end = self
            .glacier
            .crevs
            .first()
            .map(|c| c.x)
            .unwrap_or(self.glacier.cliff + 300.0);
        let mut s = Vec::new();
        let mut x = self.glacier.cliff;
        loop {
            x += SERAC_MIN + (SERAC_MAX - SERAC_MIN) * self.rand();
            if x > g_end - 20.0 {
                break;
            }
            s.push(x);
        }
        self.glacier.seracs = s;
        self.glacier.serac_crack = 0.0;
    }

    /// One step of `dt` (s of the toy's time).
    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        self.flow(dt);
        self.sea.wall = self.glacier.front;
        let upright = !self.on[1];
        let waves = self.on[2];
        let mut grind = 0.0f32;
        let mut roll = 0.0f32;
        let sill = self.on[3];
        let mut bodies = std::mem::take(&mut self.bodies);
        for b in bodies.iter_mut() {
            let was_dry = b.sub <= 1.0;
            let vy = b.vel[1];
            b.float(&mut self.sea, dt, &mut self.scratch, upright);
            if was_dry && b.sub > 1.0 && vy < -5.0 {
                let x = b.pos[0];
                self.events
                    .push(Event::Splash(x, (-vy * b.area.sqrt()) / 400.0));
                self.sea.stir(x, 20.0, 0.6, b.area.sqrt());
            }
            // the current down the fjord, felt by what is in the water
            let k = (b.sub / b.area).clamp(0.0, 1.0) * 0.4;
            let drift = if b.age > 12.0 { DRIFT * 2.2 } else { DRIFT };
            b.vel[0] += (drift - b.vel[0]) * k * dt;
            let g = b.touch_ground(|x| bed(x, sill), |y| self.face(y));
            grind = grind.max(g);
            b.aground = if b.touched {
                0.6
            } else {
                (b.aground - dt).max(0.0)
            };
            roll = roll.max(b.power);
            // a roll churns the water round it
            if b.power > 0.02 {
                let (lo, hi) = b.extent();
                let d = (-lo[1]).max(0.0) * 0.6;
                self.sea.stir(
                    b.pos[0],
                    d,
                    b.power.min(2.0) * dt * 0.7,
                    (hi[0] - lo[0]) * 0.5,
                );
            }
        }
        for i in 0..bodies.len() {
            let (l, r) = bodies.split_at_mut(i + 1);
            let a = &mut l[i];
            for b in r.iter_mut() {
                // a berg stranded on the sill stands to one side of the fjord, nearer the eye: the others
                // drift past behind it, as they do past the real ones (the fjord is kilometres wide)
                if on_sill(a) != on_sill(b) {
                    continue;
                }
                // a berg aground elsewhere holds: what hits it rebounds and grinds along it
                let held = [a.aground > 0.0, b.aground > 0.0];
                // two aground give alike: neither holds against the other
                let held = if held[0] && held[1] {
                    [false, false]
                } else {
                    held
                };
                body::touch_pair(a, b, held);
            }
        }
        self.bodies = bodies;
        if !waves {
            // the wave switched off: the water stays flat whatever rolls in it
            self.sea.calm();
        }
        self.sea.step(dt);
        let bf = bed(self.glacier.front, true);
        self.sea.murk_step(dt, self.on[0], bf);
        self.grind = self.grind.max(grind);
        self.roll = self.roll.max(roll);
        self.melt(dt);
    }

    fn flow(&mut self, dt: f32) {
        let foot = self.on[0];
        let g = &mut self.glacier;
        // the front holds about where the plate shows it: the toy's flow quickens when calving has cut it
        // back and slackens when it has run far out (the real front's place swings with the seasons)
        let mut dx = (FLOW + (g.front - 690.0) * 0.15).clamp(2.0, 40.0) * dt;
        if g.front < 640.0 {
            // run out to the shoal's edge it waits there (held by the bergs before it) until it breaks
            dx = 0.0;
        }
        g.front -= dx;
        g.travel += dx;
        g.cliff -= dx;
        g.next_crev -= dx;
        for c in g.crevs.iter_mut() {
            c.x -= dx;
        }
        for s in g.seracs.iter_mut() {
            *s -= dx;
        }
        if foot {
            g.notch = (g.notch + NOTCH_RATE * dt).min(16.0);
            g.hollow = (g.hollow + HOLLOW_RATE * dt).min(120.0);
        }
        // crevasses deepen as they near the front, faster the more the foot is cut away
        let h_front = FREEBOARD - bed(g.front, true);
        let cut = 1.0 + g.hollow / 60.0 + g.notch / 20.0;
        for (i, c) in g.crevs.iter_mut().enumerate() {
            let near = (-(c.x - g.front) / CREV_REACH).exp();
            let floor = if i == 0 { 9.0 } else { 0.0 };
            c.depth = (c.depth + dt * (CREV_RATE * near * cut + floor)).min(h_front + 40.0);
        }
        // the outermost serac's crack runs, faster with the notch under it
        if !g.seracs.is_empty() {
            g.serac_crack += dt * SERAC_RATE * (0.4 + g.notch / 8.0);
        }
        if g.serac_crack >= 1.0 && !g.seracs.is_empty() {
            self.drop_serac();
        }
        let h_front = FREEBOARD - bed(self.glacier.front, true);
        if self
            .glacier
            .crevs
            .first()
            .is_some_and(|c| c.depth >= h_front - 2.0)
            // run out off its shoal over the deep basin, the front floats and breaks whatever its cracks
            || self.glacier.front < 642.0
        {
            self.calve();
        }
        while self.glacier.next_crev < self.glacier.front + 1600.0 {
            self.spawn_crev();
        }
    }

    /// The outermost serac comes off the cliff and falls.
    pub fn drop_serac(&mut self) {
        let Some(&back) = self.glacier.seracs.first() else {
            return;
        };
        // the water already crowded with ice: the serac hangs on, cracked, until some has melted
        let fallen = self.bodies.iter().filter(|b| b.kind == Kind::Serac).count();
        if fallen >= 4 || self.bodies.len() >= MAX_BODIES + 3 {
            self.glacier.serac_crack = self.glacier.serac_crack.min(1.0);
            return;
        }
        let x0 = self.glacier.cliff;
        let top = self.surface(x0);
        let base = (top - FREEBOARD * 0.9).max(2.0);
        let r = self.rand();
        let outline = vec![
            [x0, base],
            [back, base + 4.0],
            [back - 2.0, top - 3.0 * r],
            [x0 + (back - x0) * 0.6, top + 4.0 * r],
            [x0 + 2.0, top - 6.0],
        ];
        let mut b = Body::new(&outline, Kind::Serac, self.id());
        b.vel = [-4.0, 0.0];
        b.w = 0.5 + 0.4 * r;
        self.bodies.push(b);
        self.glacier.cliff = back;
        self.glacier.seracs.remove(0);
        self.glacier.serac_crack = 0.0;
        self.glacier.notch *= 0.3;
        self.events.push(Event::Serac(x0, back - x0));
    }

    /// The slab ahead of the first crevasse breaks off, full height.
    pub fn calve(&mut self) {
        // cut far back past the plate's edge: the front waits to come on
        if self.glacier.crevs.is_empty()
            || self.glacier.front > 860.0
            || self.t - self.calved_at < 3.0
            || self.choked()
        {
            return;
        }
        self.calved_at = self.t;
        let c = self.glacier.crevs.remove(0);
        let g = &self.glacier;
        let x0 = g.front;
        let x1 = c.x;
        let top = FREEBOARD;
        let bot = bed(x0, true).max(bed(x1, true)) + 6.0;
        let outline = slab_outline_full(x0, g.cliff, x1, bot, top, &g.seracs, g.hollow, g.notch);
        let h = top - bot;
        let rolls = (x1 - x0) / h < 0.75;
        let mut b = Body::new(&outline, Kind::Slab, self.id());
        // it leaves with the shove of its own weight on the hollowed foot
        b.vel = [-9.0, 0.0];
        // undercut at the waterline, it leans out as it goes: its top falls toward the sea
        b.w = 0.06 + 0.02 * self.rand();
        if rolls {
            // already leaning and clear of the face as it breaks, so its foot doesn't catch
            b.ang = 0.12;
            b.pos[0] -= 18.0;
        }
        self.bodies.push(b);
        self.glacier.front = x1;
        self.glacier.cliff = x1;
        self.glacier.hollow = 0.0;
        self.glacier.notch = 0.0;
        self.new_seracs();
        self.events.push(Event::Calve(x0, h, rolls));
        self.sea.stir((x0 + x1) * 0.5, 300.0, 0.8, 200.0);
    }

    /// The basin choked with bergs wall to wall: the mélange holds the front, and nothing more comes off
    /// until it clears (Peters et al. on jamming).
    fn choked(&self) -> bool {
        // the bergs afloat in the basin, wall to wall (the one stranded on the sill is the basin's mouth)
        let span: f32 = self
            .bodies
            .iter()
            .filter(|b| b.aground <= 0.0 && b.pos[0] > 150.0)
            .map(|b| {
                let (lo, hi) = b.extent();
                hi[0] - lo[0]
            })
            .sum();
        span > 640.0
    }

    /// Underwater melt and the bergs that leave: past the plate's left edge (over the sill into Disko Bay),
    /// or melted small.
    fn melt(&mut self, dt: f32) {
        // too many, or the basin choked wall to wall: the oldest goes fast
        let crowd = self.bodies.len() > MAX_BODIES || self.choked();
        let oldest = self
            .bodies
            .iter()
            .enumerate()
            .max_by(|a, b| {
                a.1.age
                    .partial_cmp(&b.1.age)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i);
        for (i, b) in self.bodies.iter_mut().enumerate() {
            let rate = MELT
                * if crowd && Some(i) == oldest {
                    80.0
                } else {
                    1.0
                };
            let (s, c) = b.ang.sin_cos();
            let mut changed = false;
            for p in b.pts.iter_mut() {
                let wy = b.pos[1] + p[0] * s + p[1] * c;
                if wy < -2.0 {
                    let l = (p[0] * p[0] + p[1] * p[1]).sqrt().max(1.0);
                    let k = (rate * dt / l).min(0.01);
                    p[0] -= p[0] * k;
                    p[1] -= p[1] * k;
                    changed = true;
                }
            }
            if changed && (b.age * 4.0).fract() < dt * 4.0 {
                let world = b.world();
                let id = b.id;
                let mut nb = Body::new(&world, b.kind, id);
                nb.ang = 0.0;
                // keep the motion and the history
                nb.vel = b.vel;
                nb.w = b.w;
                nb.wet = b.wet.clone();
                nb.age = b.age;
                nb.sub = b.sub;
                nb.rolled = true;
                nb.start_ang = b.start_ang - b.ang;
                *b = nb;
            }
        }
        self.bodies
            .retain(|b| b.pos[0] > -320.0 && b.area > 300.0 && b.pos[1].abs() < 2000.0);
    }

    /// A finger on the glacier at (x, y): the serac it touched comes off if its crack has run half way, else
    /// the crack runs on; below the cliff's top, the first crevasse runs deeper, and the slab goes if it is
    /// most of the way.
    pub fn hasten(&mut self, q: [f32; 2]) -> bool {
        let g = &self.glacier;
        let first = g.crevs.first().map(|c| c.x).unwrap_or(1e9);
        let near_top = q[1] > FREEBOARD * 0.15 && q[0] < first;
        if near_top
            && !g.seracs.is_empty()
            && q[0] < g.seracs.last().copied().unwrap_or(g.cliff) + 30.0
        {
            if self.glacier.serac_crack > 0.45 {
                self.drop_serac();
            } else {
                self.glacier.serac_crack += 0.5;
                let x = self.glacier.cliff;
                self.events
                    .push(Event::Crack([x, FREEBOARD * 0.5], self.glacier.serac_crack));
            }
            return true;
        }
        let h_front = FREEBOARD - bed(self.glacier.front, true);
        if let Some(c) = self.glacier.crevs.first_mut() {
            if c.depth > 0.6 * h_front {
                self.calve();
            } else {
                c.depth += 0.3 * h_front;
                let p = [c.x, FREEBOARD - c.depth];
                let k = c.depth / h_front;
                self.events.push(Event::Crack(p, k));
            }
            return true;
        }
        false
    }

    /// The berg under (x, y), if any (nearest the eye first: the last drawn).
    pub fn body_at(&self, q: [f32; 2]) -> Option<usize> {
        (0..self.bodies.len())
            .rev()
            .find(|&i| body::inside(&self.bodies[i].world(), q))
    }

    /// Whether (x, y) is in the glacier.
    pub fn in_glacier(&self, q: [f32; 2]) -> bool {
        q[1] < self.surface(q[0])
            && q[1] > bed(q[0], true)
            && q[0] > self.face(q[1].min(self.surface(q[0]) - 1.0)) - 6.0
    }

    /// The chaos check's invariant: everything finite and in bounds.
    pub fn sane(&self) -> bool {
        self.sea.finite()
            && self.bodies.len() <= 32
            && self
                .bodies
                .iter()
                .all(|b| b.pos[0].is_finite() && b.pos[1].is_finite() && b.ang.is_finite())
    }
}

/// An axis-aligned box (m).
pub fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<[f32; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// The slab as it leaves the front: the face under water (hollowed at the bed, notched at the waterline),
/// the foot running out under the cliff, the cliff and its seracs, the crevasse's wall behind.
#[allow(clippy::too_many_arguments)] // the slab's every edge is one measure; a struct would only rename them
fn slab_outline_full(
    front: f32,
    cliff: f32,
    back: f32,
    bot: f32,
    top: f32,
    seracs: &[f32],
    hollow: f32,
    notch: f32,
) -> Vec<[f32; 2]> {
    let mut p = vec![[front + hollow * 0.9, bot], [back, bot], [back, top]];
    for &s in seracs.iter().rev() {
        if s > cliff + 6.0 && s < back - 6.0 {
            p.push([s + 3.0, top]);
            p.push([s, top - 9.0]);
            p.push([s - 3.0, top]);
        }
    }
    p.push([cliff, top]);
    p.push([cliff, 12.0]);
    p.push([cliff + notch, 2.0]);
    if cliff - front > 3.0 {
        p.push([cliff + notch * 0.5, -6.0]);
        p.push([front, -14.0]);
    } else {
        p.push([front + notch * 0.4, -8.0]);
    }
    p.push([front, bot + 140.0]);
    p.push([front + hollow, bot + 40.0]);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fingers hammering the seracs and the front, and shakes, for a minute: the fjord never holds more
    /// bergs than `sane` allows (so the reset never fires from crowding), and stays finite.
    #[test]
    fn hammering_never_crowds_the_fjord_past_sane() {
        let mut f = Fjord::new(7);
        let mut most = 0;
        for k in 0..(240 * 60) {
            if k % 12 == 0 {
                let x = f.glacier.seracs.first().copied().unwrap_or(f.glacier.cliff) - 3.0;
                f.hasten([x, FREEBOARD * 0.6]);
            }
            if k % 240 == 0 {
                f.hasten([f.glacier.front + 30.0, -100.0]);
                f.calve();
            }
            f.step(1.0 / 240.0);
            most = most.max(f.bodies.len());
            assert!(
                f.sane(),
                "not sane at step {k} with {} bergs",
                f.bodies.len()
            );
        }
        assert!(most <= MAX_BODIES + 6, "{most} bergs at once");
    }
}
