//! Catatumbo (a working title): night over Lake Maracaibo, where the Catatumbo river meets the lake and
//! lightning flickers on most nights of the year. Your finger is the ground: touch the lake and a
//! stroke grows down to it, forking by the rule real lightning follows (`bolt.rs`), and flashes on the
//! water; hold and it strikes again down the same channel. The thunder is the bolt's own (`sound.rs`):
//! every piece of the channel cracks, and each crack reaches you after sound has crossed the distance.
//! Touch the sky and a crawler spreads under the cloud. Left alone, it opens on a near stroke that lights
//! the lake, then a storm cell wanders along the shore, striking and flickering inside its deck.
//! painting-company row 327.
//!
//! Drawn on an oscilloscope as Mary Ellen Bute drew *Abstronic* (New York, 1952; `scope.rs`): the lake a
//! beam swept by the storm's own sound, the deck Lissajous figures, the bolts the beam led down the channel.

pub mod bolt;
pub mod scope;
pub mod sound;

use bolt::{Bolt, Brewer, Rng, CELL_M, NZ};
use sound::{Pulse, Thunder, SOUND_MS};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the mouth of the Catatumbo, south-west Lake Maracaibo (lon, lat).
pub const PLACE: (f64, f64) = (-71.65, 9.45);

/// The horizon, a share of the screen's height from the top.
const HORIZON: f64 = 0.44;
/// The eye is this high over the water (metres), and the screen's bottom edge is this far out.
const EYE_M: f64 = 60.0;
const NEAREST_M: f64 = 150.0;
/// The leader's descent, seconds (a real one takes a few hundredths; slowed so it is seen).
const LEAD_S: f64 = 0.42;
/// A held finger draws strokes down the channel, this far apart (seconds), at most this many.
const RESTRIKE_S: (f64, f64) = (0.09, 0.26);
const MAX_STROKES: usize = 9;
/// A stroke's light dies in this long.
const STROKE_S: f64 = 0.16;
/// When the storm's opening stroke comes down (seconds).
const OPENING_S: f64 = 0.5;

/// The rules the sheet can switch off.
pub const RULES: [&str; 3] = [
    "A stroke forks",
    "Held, it strikes again",
    "Thunder comes at sound's speed",
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Ground,
    Sheet,
}

struct Strike {
    kind: Kind,
    bolt: Bolt,
    /// the foot (ground) or the start (sheet), points on screen
    at: [f64; 2],
    /// metres to it
    dist: f64,
    born: f64,
    /// the return strokes' times (seconds)
    strokes: Vec<f64>,
    finger: Option<u64>,
    /// how bright its strokes are (the storm's own far ones are dimmer)
    power: f32,
    thundered: usize,
    seed: u64,
}

pub struct Catatumbo {
    /// the oscilloscope the storm is drawn on (`scope`), and the film its frames are on
    scope: scope::Scope,
    film: Layer,
    painter: Painter,
    thunder: Thunder,
    strikes: Vec<Strike>,
    rng: Rng,
    t: f64,
    size_pt: [f64; 2],
    next_storm: f64,
    flicker: (f64, [f64; 2], f64),
    reduce_motion: bool,
    brewer: Brewer,
    /// whether the opening stroke has come
    opened: bool,
    /// which of `RULES` hold
    on: [bool; 3],
}

impl Catatumbo {
    fn horizon(&self) -> f64 {
        self.size_pt[1] * HORIZON
    }

    /// Points a metre at one metre's distance (the lens), so the bottom edge is `NEAREST_M` out.
    fn focal(&self) -> f64 {
        NEAREST_M * (self.size_pt[1] - self.horizon()) / EYE_M
    }

    /// Metres out to the water under a point below the horizon.
    fn distance_at(&self, y: f64) -> f64 {
        EYE_M * self.focal() / (y - self.horizon()).max(1.5)
    }

    /// The screen point (points) of a place `lateral` metres right of the foot's line and `alt` metres
    /// up, at `dist` metres out, for a foot drawn at `foot_x`.
    fn screen(&self, foot_x: f64, lateral: f64, alt: f64, dist: f64) -> [f64; 2] {
        let f = self.focal() / dist;
        [foot_x + lateral * f, self.horizon() + (EYE_M - alt) * f]
    }

    fn strike_at(&mut self, ctx: &mut Ctx, p: [f64; 2], finger: Option<u64>, power: f32) {
        let seed = self.rng.next_u64();
        if p[1] > self.horizon() + 1.0 {
            let (seed, bolt) = self.brewer.take();
            let dist = self.distance_at(p[1]);
            self.strikes.push(Strike {
                kind: Kind::Ground,
                bolt,
                at: p,
                dist,
                born: self.t,
                strokes: vec![self.t + LEAD_S],
                finger,
                power,
                thundered: 0,
                seed,
            });
        } else {
            let bolt = Bolt::sheet(seed, 420);
            // the cloud base is ~1.2 km up: the higher on the screen, the nearer overhead
            let up = (self.horizon() - p[1]).max(4.0) / self.focal();
            let dist = ((NZ as f64 - 1.0) * CELL_M - EYE_M) / up.max(0.05);
            self.strikes.push(Strike {
                kind: Kind::Sheet,
                bolt,
                at: p,
                dist,
                born: self.t,
                strokes: vec![self.t + LEAD_S * 0.8],
                finger,
                power,
                thundered: 0,
                seed,
            });
            if finger.is_some() {
                ctx.haptic();
            }
        }
    }

    /// The points (points on screen) of a strike's cells.
    fn cell_points(&self, s: &Strike) -> Vec<[f64; 2]> {
        let b = &s.bolt;
        match s.kind {
            Kind::Ground => {
                let foot = b.foot() as f64;
                b.cells
                    .iter()
                    .enumerate()
                    .map(|(k, c)| {
                        // each cell nudged off the grid, so no run of the channel keeps to its
                        // right angles (but the one that touched the water stays under the finger)
                        let (jx, jz) = if Some(k) == b.ground {
                            (0.0, 0.0)
                        } else {
                            (jitter(s.seed, k, 1), jitter(s.seed, k, 2))
                        };
                        let lateral = (c.x as f64 - foot + jx) * CELL_M;
                        // the cell that touched the ground is at the water (row nz - 2: the last row is the boundary)
                        let alt = (b.nz as f64 - 2.0 - c.z as f64 + jz) * CELL_M;
                        self.screen(s.at[0], lateral, alt.max(0.0), s.dist)
                    })
                    .collect()
            }
            Kind::Sheet => {
                // flat under the deck, foreshortened: wide across, shallow in depth
                let k = (self.focal() / s.dist * CELL_M * 0.8).clamp(7.0, 16.0);
                let (cx, cz) = (b.nx as f64 * 0.5, b.nz as f64 * 0.5);
                b.cells
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        [
                            s.at[0] + (c.x as f64 - cx + jitter(s.seed, i, 1)) * k,
                            s.at[1] + (c.z as f64 - cz + jitter(s.seed, i, 2)) * k * 0.35,
                        ]
                    })
                    .collect()
            }
        }
    }

    /// The thunder of one stroke: a crack from every piece of the channel, after its distance.
    fn thunder_of(&self, s: &Strike, first: bool) -> Vec<Pulse> {
        let b = &s.bolt;
        let foot_lateral = (s.at[0] - self.size_pt[0] * 0.5) * s.dist / self.focal();
        let foot = b.foot() as f64;
        let mut out = Vec::new();
        for (k, c) in b.cells.iter().enumerate().skip(1) {
            if (!first || !self.on[0]) && !c.main {
                continue;
            }
            let (x, alt, depth) = match s.kind {
                Kind::Ground => (
                    foot_lateral + (c.x as f64 - foot) * CELL_M,
                    ((b.nz as f64 - 2.0 - c.z as f64) * CELL_M).max(0.0),
                    s.dist,
                ),
                Kind::Sheet => (
                    foot_lateral + (c.x as f64 - b.nx as f64 * 0.5) * CELL_M,
                    (NZ as f64 - 1.0) * CELL_M,
                    s.dist + (c.z as f64 - b.nz as f64 * 0.5) * CELL_M,
                ),
            };
            let d = (x * x + (alt - EYE_M).powi(2) + depth * depth)
                .sqrt()
                .max(20.0);
            let strength = if c.main { 1.0 } else { 0.35 + c.current };
            // a little jitter: the channel's kinks spread each piece's arrival
            let j = (hash(s.seed ^ k as u64) - 0.5) * 0.02;
            out.push(Pulse {
                // with the rule off, every piece's crack arrives at once, as the flash does
                delay: if self.on[2] {
                    d / SOUND_MS + j
                } else {
                    0.05 + j
                },
                amp: (0.7 * strength as f64 * (220.0 / d).min(1.6)) as f32
                    * if first { 1.0 } else { 0.5 }
                    * s.power,
                tau: (0.03 + d / 9_000.0).min(0.6) as f32,
                bright: (1.0 - d / 2500.0).clamp(0.0, 1.0) as f32,
                pan: (x / d) as f32,
            });
        }
        sound::gather(out, 140)
    }

    /// The storm on its own. It opens with a near stroke that lights the lake and the deck, so the first
    /// thing seen is what a touch does; then a storm cell that wanders along the lake: strokes to the
    /// water, far and middling, crawlers spreading under the deck, and the deck flickering from inside
    /// (most of Catatumbo's flashes never leave the cloud).
    fn storm(&mut self, ctx: &mut Ctx) {
        if !self.opened && self.t >= OPENING_S {
            self.opened = true;
            let s = self.size_pt;
            // (0.9: as bright as a touch's, but no buzz, since nobody touched)
            self.strike_at(ctx, [s[0] * 0.5, s[1] * 0.6], None, 0.9);
            if let Some(o) = self.strikes.last_mut().filter(|_| !self.reduce_motion) {
                // it strikes again down the same channel, as a held finger's does
                let first = o.strokes[0];
                o.strokes.extend([first + 0.11, first + 0.27, first + 0.42]);
            }
            self.next_storm = self.t + 1.6;
            return;
        }
        if self.t < self.next_storm {
            return;
        }
        self.next_storm = self.t + self.rng.range(0.35, 1.5);
        let w = self.size_pt[0];
        let hy = self.horizon();
        // where the cell is: it wanders along the lake, so the storm has a place and moves
        let cell = w * self.cell_at(self.t);
        let near = |rng: &mut Rng, spread: f64| {
            (cell + rng.range(-spread, spread)).clamp(w * 0.05, w * 0.95)
        };
        let roll = self.rng.f();
        let lake = self.size_pt[1] - hy;
        if roll < 0.22 {
            // a far ground stroke, just below the horizon
            let p = [near(&mut self.rng, w * 0.3), hy + self.rng.range(4.0, 26.0)];
            self.strike_at(ctx, p, None, 0.6);
        } else if roll < 0.44 {
            // a middling one, out on the water toward the eye
            let p = [
                near(&mut self.rng, w * 0.2),
                hy + self.rng.range(0.06, 0.4) * lake,
            ];
            self.strike_at(ctx, p, None, 0.85);
        } else if roll < 0.60 {
            // a crawler spreading under the deck
            let p = [
                near(&mut self.rng, w * 0.25),
                self.rng.range(hy * 0.35, hy * 0.85),
            ];
            self.strike_at(ctx, p, None, 0.75);
        } else {
            let p = [
                near(&mut self.rng, w * 0.35),
                self.rng.range(hy * 0.2, hy * 0.9),
            ];
            self.flicker = (self.t, p, self.rng.range(0.9, 1.8));
        }
    }

    /// Where the storm is this frame, for the scope: the cell, the brightest flash, the deck's flicker.
    fn storm_now(&self, ppp: f64, cap: f32) -> scope::Storm {
        let t = self.t;
        let hy = self.horizon();
        let w = self.size_pt[0];
        let mut flash = [0.0f32, (w * 0.5 * ppp) as f32, (hy * 0.5 * ppp) as f32];
        for s in &self.strikes {
            let l = self.light(s, t);
            if l > flash[0] {
                let up = match s.kind {
                    Kind::Ground => self.screen(s.at[0], 0.0, 900.0, s.dist)[1].max(hy * 0.12),
                    Kind::Sheet => s.at[1],
                };
                flash = [l, (s.at[0] * ppp) as f32, (up * ppp) as f32];
            }
        }
        flash[0] = flash[0].min(1.6) * cap;
        let (ft, fp, fa) = self.flicker;
        let fage = t - ft;
        let flick = if fage < 0.6 {
            // a flicker comes as two or three quick pulses
            fa * ((fage * 31.0).sin().max(0.0) * (-fage * 5.0).exp())
        } else {
            0.0
        } as f32;
        scope::Storm {
            horizon: (hy * ppp) as f32,
            size: [(w * ppp) as f32, (self.size_pt[1] * ppp) as f32],
            cell_x: (w * ppp * self.cell_at(t)) as f32,
            flash,
            flicker: [flick * cap, (fp[0] * ppp) as f32, (fp[1] * ppp) as f32],
            ppp: ppp as f32,
        }
    }

    /// Where the storm cell is along the lake at `t`, a share of the screen's width.
    fn cell_at(&self, t: f64) -> f64 {
        0.5 + 0.34 * (t * 0.045).sin() + 0.08 * (t * 0.13).cos()
    }

    /// How bright a strike is at time t (0 dark), and whether its leader is still coming.
    fn light(&self, s: &Strike, t: f64) -> f32 {
        let mut l = 0.0f32;
        for &st in &s.strokes {
            let a = t - st;
            if a >= 0.0 {
                l += (-(a / STROKE_S) * 3.0).exp() as f32;
            }
        }
        l * s.power
    }
}

/// A cell's nudge off the grid (cells, -0.45..0.45), the same every frame.
fn jitter(seed: u64, k: usize, axis: u64) -> f64 {
    (hash(seed ^ (k as u64).wrapping_mul(0x9E37) ^ axis << 40) - 0.5) * 0.9
}

fn hash(x: u64) -> f64 {
    let mut r = Rng(x.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    r.f()
}

/// A segment broken into a jagged line, finer the longer it is on screen: lightning is crooked at
/// every scale. Midpoints pushed sideways by a seeded amount; stops below `min` points.
fn jag(a: [f64; 2], b: [f64; 2], seed: u64, min: f64, out: &mut Vec<[f64; 2]>) {
    let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    if d < min {
        out.push(b);
        return;
    }
    let n = [-(b[1] - a[1]) / d, (b[0] - a[0]) / d];
    let off = (hash(seed) - 0.5) * d * 0.32;
    let m = [
        (a[0] + b[0]) * 0.5 + n[0] * off,
        (a[1] + b[1]) * 0.5 + n[1] * off,
    ];
    jag(a, m, seed.wrapping_mul(31).wrapping_add(1), min, out);
    jag(m, b, seed.wrapping_mul(37).wrapping_add(2), min, out);
}

impl Toy for Catatumbo {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let thunder = Thunder::new();
        thunder.rain(1.0);
        Ok(Catatumbo {
            painter: Painter::new(&ctx.gpu),
            scope: scope::Scope::default(),
            film: Layer::new(&ctx.gpu, [ctx.width, ctx.height]),
            thunder,
            strikes: Vec::new(),
            rng: Rng(0xCA7A_7B00),
            t: 0.0,
            size_pt: ctx.points(),
            next_storm: 2.0,
            flicker: (-10.0, [0.0, 0.0], 0.0),
            reduce_motion: ctx.reduce_motion,
            brewer: Brewer::new(0xCA7A_7B30),
            opened: false,
            on: [true; 3],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.film = Layer::new(&ctx.gpu, [ctx.width, ctx.height]);
        self.scope.drawn = None;
        self.size_pt = ctx.points();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => self.strike_at(ctx, p, Some(e.id), 1.0),
            Phase::Move => {
                // a finger dragged far from its stroke calls a new one there
                let held = self.strikes.iter().rposition(|s| s.finger == Some(e.id));
                if let Some(i) = held {
                    let s = &self.strikes[i];
                    let far = ((s.at[0] - p[0]).powi(2) + (s.at[1] - p[1]).powi(2)).sqrt() > 44.0;
                    if far && self.t - s.born > LEAD_S + 0.12 {
                        self.strikes[i].finger = None;
                        self.strike_at(ctx, p, Some(e.id), 1.0);
                    }
                }
            }
            _ => {
                for s in &mut self.strikes {
                    if s.finger == Some(e.id) {
                        s.finger = None;
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        self.storm(ctx);
        let st = self.storm_now(1.0, 1.0);
        self.thunder.deck(st.flicker[0] + 0.6 * st.flash[0]);
        let reduce = self.reduce_motion;
        let mut pulses = Vec::new();
        let mut buzz = false;
        for i in 0..self.strikes.len() {
            // a held finger keeps the channel striking
            let s = &self.strikes[i];
            let last = *s.strokes.last().unwrap_or(&s.born);
            if s.finger.is_some()
                && self.on[1]
                && !reduce
                && t > last
                && s.strokes.len() < MAX_STROKES
            {
                let gap = RESTRIKE_S.0
                    + (RESTRIKE_S.1 - RESTRIKE_S.0) * hash(s.seed ^ s.strokes.len() as u64);
                if t - last > gap {
                    self.strikes[i].strokes.push(t);
                }
            }
            let s = &self.strikes[i];
            let due = s.strokes.iter().filter(|&&st| st <= t).count();
            if due > s.thundered {
                pulses.extend(self.thunder_of(s, s.thundered == 0));
                self.thunder.beam(&beam_of(&s.bolt));
                buzz |= s.power > 0.9;
                self.strikes[i].thundered = due;
            }
        }
        if buzz {
            ctx.haptic();
        }
        if !pulses.is_empty() {
            self.thunder.send(&pulses);
            self.scope.hear(t, &pulses);
        }
        self.strikes.retain(|s| {
            s.finger.is_some() || t - s.strokes.last().copied().unwrap_or(s.born) < 1.6
        });
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        // a new frame twenty-four times a second, drawn by the beam and filmed; between, the last shows
        let t = self.t;
        if let Some(d) = self.scope.due(t) {
            let ppp = ctx.ppp;
            let cap = if self.reduce_motion { 0.3 } else { 1.0 };
            let storm = self.storm_now(ppp, cap);
            self.scope.lake(&mut self.painter, &storm, t);
            self.scope.deck(&mut self.painter, &storm, t);
            let strikes = std::mem::take(&mut self.strikes);
            for s in &strikes {
                self.paint_strike(s, ppp, cap);
            }
            self.strikes = strikes;
            let size = [ctx.width, ctx.height];
            let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
            self.painter.render(
                &ctx.gpu,
                &mut enc,
                &self.film.view,
                size,
                Some([0.004, 0.005, 0.010, 1.0]),
            );
            ctx.gpu.queue.submit([enc.finish()]);
            self.scope.drawn = Some(d);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.film.composite(&mut enc, out);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.thunder.synth())
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Lake Maracaibo's storm. Tap the water.",
            vec![info::Stroke::tap(0.5, [s[0] * 0.55, s[1] * 0.72])],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Abstronic",
            maker: "Mary Ellen Bute",
            place: "New York",
            year: 1952,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Over Lake Maracaibo, in Venezuela, lightning flashes most nights of the year.",
            "A stroke breaks the air step by step, likeliest where the pull is strongest, so it forks. Your finger is the ground it reaches for. Hold, and it strikes again.",
            "Every piece of the channel thunders. Sound takes 3 seconds a kilometre: near pieces crack first, far ones roll in. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
    }
}

impl Catatumbo {
    fn paint_strike(&mut self, s: &Strike, ppp: f64, cap: f32) {
        let t = self.t;
        let pts = self.cell_points(s);
        let age = t - s.born;
        let first = s.strokes[0];
        let leading = t < first;
        let reveal = if leading {
            (age / (first - s.born)).clamp(0.0, 1.0) as f32
        } else {
            1.0
        };
        let light = self.light(s, t).min(1.6) * cap;
        let after = if leading {
            0.0
        } else {
            (-(t - s.strokes.last().copied().unwrap_or(first)) * 1.6).exp() as f32
        };
        let near = (self.focal() / s.dist).clamp(0.05, 8.0);
        let width = (0.8 + near * 0.6).min(3.0);
        let foot_y = s.at[1];
        let ground = s.kind == Kind::Ground;
        let mut line = Vec::new();
        // (with the forks switched off, only the main channel)
        let forks = self.on[0];
        let cells = s.bolt.cells.iter().enumerate().skip(1);
        for (k, c) in cells.filter(|(_, c)| c.main || forks) {
            if c.order > reveal {
                break;
            }
            // after the stroke, only the channels that carried current still show
            let cur = c.current;
            let (alpha, core) = if leading {
                (0.22 + 0.25 * cur, false)
            } else {
                let a = light * cur.powf(0.8) + after * 0.25 * cur;
                if a < 0.01 {
                    continue;
                }
                (a, true)
            };
            let a = pts[c.parent];
            let b = pts[k];
            line.clear();
            line.push(a);
            jag(a, b, s.seed ^ (k as u64) << 7, 12.0, &mut line);
            let r = (width * (0.35 + 0.9 * cur as f64)) as f32;
            let p = ppp as f32;
            // the beam led down the channel: a hard trace, its light the beam's dwell, thicker where the
            // current ran (the intensity knob turned up), never a soft glow
            let z = if core {
                (alpha * 1.8).min(2.4)
            } else {
                alpha * 1.2
            };
            let tint = [0.80, 0.74, 1.0];
            for (j, w) in line.windows(2).enumerate() {
                let (pa, pb) = (w[0], w[1]);
                let (qa, qb) = (px(pa, ppp), px(pb, ppp));
                let even = ((qb[0] - qa[0]).powi(2) + (qb[1] - qa[1]).powi(2)).sqrt();
                scope::beam(
                    &mut self.painter,
                    qa,
                    qb,
                    z,
                    tint,
                    p * (1.0 + 0.6 * r),
                    even,
                );
                if core && c.main && near > 0.7 && self.on[0] {
                    let seed = s.seed ^ (k as u64) << 3 ^ (j as u64) << 24;
                    self.paint_fork([pa, pb], seed, [near, foot_y], z.min(1.0), ppp);
                }
            }
            // while the leader comes, the beam's head where it has got to
            if leading && c.order + 0.02 > reveal {
                let q = px(pts[k], ppp);
                self.painter.glow(q, q, 0.0, 2.5 * p, [0.9, 0.85, 1.0, 0.8]);
            }
        }
        if ground {
            self.paint_foot(s, ppp, [reveal, light, after], leading);
        }
    }

    /// Where a stroke meets the water, once the leader has landed: the trace's end burns brighter where
    /// the beam dwells. `lit` is (how far the leader has come, the stroke's light, its afterglow).
    fn paint_foot(&mut self, s: &Strike, ppp: f64, lit: [f32; 3], leading: bool) {
        let [_, light, after] = lit;
        if !leading {
            // where it meets the lake the beam dwells a moment: the trace's end burns brighter
            let f = px(s.at, ppp);
            let hot = (light * 1.2 + after * 0.2).min(1.0);
            self.painter
                .glow(f, f, 0.0, (2.2 * ppp) as f32, [1.0, 0.97, 1.0, hot]);
        }
    }
}

impl Catatumbo {
    /// A short fork off the main channel of a near stroke, where the far ones show their branches in
    /// the bolt itself: angled down and away, crooked, thinning to nothing.
    fn paint_fork(
        &mut self,
        seg: [[f64; 2]; 2],
        seed: u64,
        near_floor: [f64; 2],
        v: f32,
        ppp: f64,
    ) {
        let [near, floor] = near_floor;
        let [pa, pb] = seg;
        if hash(seed) > 0.16 {
            return;
        }
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let side = if hash(seed ^ 0x55) > 0.5 { 1.0 } else { -1.0 };
        let ang = side * (0.45 + 0.6 * hash(seed ^ 0x77));
        let (sa, ca) = ang.sin_cos();
        let dir = [(d[0] * ca - d[1] * sa) / l, (d[0] * sa + d[1] * ca) / l];
        let len = (12.0 + 30.0 * hash(seed ^ 0x99)) * near.min(3.0);
        // (never below the water it strikes)
        let len = if dir[1] > 0.0 {
            len.min((floor - pb[1]) / dir[1] * 0.9)
        } else {
            len
        };
        if len < 4.0 {
            return;
        }
        let end = [pb[0] + dir[0] * len, pb[1] + dir[1] * len];
        let mut line = vec![pb];
        jag(pb, end, seed.wrapping_mul(13), 6.0, &mut line);
        let n = line.len() as f32;
        for (i, w) in line.windows(2).enumerate() {
            let thin = 1.0 - i as f32 / n;
            let (qa, qb) = (px(w[0], ppp), px(w[1], ppp));
            let even = ((qb[0] - qa[0]).powi(2) + (qb[1] - qa[1]).powi(2)).sqrt();
            scope::beam(
                &mut self.painter,
                qa,
                qb,
                v * thin,
                [0.8, 0.74, 1.0],
                ppp as f32 * 0.6,
                even,
            );
        }
    }
}

fn px(p: [f64; 2], ppp: f64) -> [f32; 2] {
    [(p[0] * ppp) as f32, (p[1] * ppp) as f32]
}

toy_kit::ios_shell!(Catatumbo);

/// A bolt's main channel for the beam: from the cloud down to where it ends, -1..1 across and up.
fn beam_of(b: &bolt::Bolt) -> Vec<[f32; 2]> {
    let end = b.ground.unwrap_or(b.cells.len().saturating_sub(1));
    let mut path = Vec::new();
    let mut k = end;
    while k < b.cells.len() && path.len() < 4 * sound::BEAM_POINTS {
        let c = &b.cells[k];
        let (nx, nz) = (b.nx.max(2) as f32, b.nz.max(2) as f32);
        path.push([c.x / nx * 2.0 - 1.0, 1.0 - c.z / nz * 2.0]);
        if k == 0 || c.parent == k {
            break;
        }
        k = c.parent;
    }
    path.reverse();
    let step = path.len().div_ceil(sound::BEAM_POINTS).max(1);
    path.into_iter().step_by(step).collect()
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Abstronic",
            "Mary Ellen Bute, New York, 1952",
            "An oscilloscope's beam, turned by knobs to music, filmed and printed through colour filters.",
        ).at(-73.99, 40.73)
        .see("See it at the Center for Visual Music", "https://www.centerforvisualmusic.org/Bute.htm"),
        Exhibit::sound(
            "Lissajous's tuning forks",
            "Jules Antoine Lissajous, France, 1855",
            "Two forks at right angles swing one beam of light. The ratio of their pitches draws the figure.",
        ).at(2.35, 48.86)
        .see("Read about it at the Whipple Museum", "https://www.whipplemuseum.cam.ac.uk/explore-whipple-collections/acoustics/lissajous-tuning-forks-standardisation-musical-sound"),
        Exhibit::real(
            "Catatumbo lightning",
            "Lake Maracaibo, Venezuela",
            "The most lightning-struck place on Earth: about 233 flashes a square kilometre a year.",
        ).here()
        .see("See the satellite study", "https://www.nasa.gov/missions/trmm/earths-new-lightning-capital-revealed/"),
        Exhibit::place(
            "Catatumbo mouth, Lake Maracaibo",
            "Many nights a year, after dark",
            "The UK advises against all but essential travel there. The flashes show for miles around.",
        )
        .see("Read the travel advice", "https://www.gov.uk/foreign-travel-advice/venezuela"),
    ]
}
